//! Avance y cancelación de una tarea larga: guardar, respaldar, restaurar y copiar con
//! documentos (`docs/DISEÑO_M1.2.md` §5.12, RN‑72 y RN‑73).
//!
//! Cada tarea tiene **un solo momento en que el cambio se hace de verdad**. Antes de él,
//! cancelar no deja nada; al llegar, [`Control::commit`] apaga la cancelación y se termina.

use std::io::{self, Write};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};

const RUNNING: u8 = 0;
const CANCELED: u8 = 1;
const COMMITTED: u8 = 2;

/// Lo comparten la tarea, que va en otro hilo, y la ventana.
#[derive(Debug, Default)]
pub struct Control {
    state: AtomicU8,
    done: AtomicU64,
    total: AtomicU64,
    /// Si se sabe cuánto falta.
    measured: AtomicBool,
}

/// El usuario canceló antes del momento del cambio.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Canceled;

/// Mensaje de una tarea que canceló el usuario.
pub const CANCELED_TEXT: &str = "se canceló; no cambió nada";

impl Control {
    pub fn new() -> Self {
        Self::default()
    }

    /// Pide cancelar. `false` si ya pasó el momento del cambio y la tarea va a terminar.
    pub fn cancel(&self) -> bool {
        self.state.compare_exchange(RUNNING, CANCELED, Ordering::SeqCst, Ordering::SeqCst) != Err(COMMITTED)
    }

    pub fn is_canceled(&self) -> bool {
        self.state.load(Ordering::SeqCst) == CANCELED
    }

    /// `true` mientras el botón Cancelar todavía sirve.
    pub fn can_cancel(&self) -> bool {
        self.state.load(Ordering::SeqCst) == RUNNING
    }

    /// Para llamar entre partes del trabajo.
    pub fn check(&self) -> Result<(), Canceled> {
        if self.is_canceled() { Err(Canceled) } else { Ok(()) }
    }

    /// Llegó el momento del cambio: desde aquí ya no se cancela. Es un error si el usuario
    /// alcanzó a cancelar.
    pub fn commit(&self) -> Result<(), Canceled> {
        match self.state.compare_exchange(RUNNING, COMMITTED, Ordering::SeqCst, Ordering::SeqCst) {
            Err(CANCELED) => Err(Canceled),
            _ => Ok(()),
        }
    }

    /// Lo que se va a hacer, en bytes. Se suma: una tarea puede tener varias partes.
    pub fn expect(&self, bytes: u64) {
        self.total.fetch_add(bytes, Ordering::Relaxed);
        self.measured.store(true, Ordering::Relaxed);
    }

    pub fn advance(&self, bytes: u64) {
        self.done.fetch_add(bytes, Ordering::Relaxed);
    }

    /// Qué parte va, de 0 a 1. `None` si no se sabe cuánto es.
    pub fn progress(&self) -> Option<f32> {
        let (done, total) = (self.done.load(Ordering::Relaxed), self.total.load(Ordering::Relaxed));
        (self.measured.load(Ordering::Relaxed) && total > 0).then(|| (done as f64 / total as f64).min(1.0) as f32)
    }
}

/// Por qué se detuvo una copia por partes.
#[derive(Debug)]
pub enum CopyError {
    /// No se pudo leer el origen.
    Read(io::Error),
    /// No se pudo escribir el destino.
    Write(io::Error),
    Canceled,
}

/// Lleva a `out` lo que escriba `source`, avisando del avance. Distingue de qué lado falló:
/// un documento que no se puede leer no es lo mismo que un disco lleno.
pub fn copy_watched(
    control: &Control,
    out: &mut dyn Write,
    source: impl FnOnce(&mut dyn Write) -> io::Result<()>,
) -> Result<(), CopyError> {
    struct Watched<'a> {
        control: &'a Control,
        out: &'a mut dyn Write,
        stop: Option<CopyError>,
    }
    impl Write for Watched<'_> {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            let stopped = || io::Error::other("copia detenida");
            if self.control.is_canceled() {
                self.stop = Some(CopyError::Canceled);
                return Err(stopped());
            }
            match self.out.write(buf) {
                Ok(n) => {
                    self.control.advance(n as u64);
                    Ok(n)
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => Err(e),
                Err(e) => {
                    self.stop = Some(CopyError::Write(e));
                    Err(stopped())
                }
            }
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let mut w = Watched { control, out, stop: None };
    match source(&mut w) {
        Ok(()) => Ok(()),
        Err(e) => Err(w.stop.unwrap_or(CopyError::Read(e))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canceling_works_only_before_the_moment_of_change() {
        let c = Control::new();
        assert!(c.can_cancel() && c.check().is_ok() && c.cancel());
        assert_eq!((c.check(), c.commit()), (Err(Canceled), Err(Canceled)));
        let c = Control::new();
        c.commit().unwrap();
        assert!(!c.can_cancel() && !c.cancel() && c.check().is_ok());
        c.commit().unwrap();
    }

    #[test]
    fn progress_is_known_only_when_there_is_something_to_measure() {
        let c = Control::new();
        assert_eq!(c.progress(), None);
        c.expect(200);
        c.advance(50);
        assert_eq!(c.progress(), Some(0.25));
        c.advance(500);
        assert_eq!(c.progress(), Some(1.0));
    }

    #[test]
    fn a_failed_copy_says_which_side_failed() {
        struct Full;
        impl Write for Full {
            fn write(&mut self, _: &[u8]) -> io::Result<usize> {
                Err(io::Error::from(io::ErrorKind::StorageFull))
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let c = Control::new();
        let ok = |w: &mut dyn Write| w.write_all(b"abc");
        assert!(matches!(copy_watched(&c, &mut Full, ok), Err(CopyError::Write(_))));
        let bad = |_: &mut dyn Write| Err(io::Error::other("disco"));
        assert!(matches!(copy_watched(&c, &mut Vec::new(), bad), Err(CopyError::Read(_))));
        c.cancel();
        assert!(matches!(copy_watched(&c, &mut Vec::new(), ok), Err(CopyError::Canceled)));
    }
}
