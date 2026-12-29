//! Fallas provocadas en las pruebas del guardado (§10, «Fallo a mitad»). Fuera
//! de las pruebas no hace nada.

#[cfg(not(test))]
#[inline(always)]
pub(crate) fn check(_step: u8) -> rusqlite::Result<()> {
    Ok(())
}

/// Falla al leer el contenido de un documento, a partir de ese byte.
#[cfg(not(test))]
#[inline(always)]
pub(crate) fn reading(_id: i64, _at: usize) -> std::io::Result<()> {
    Ok(())
}

/// Ajustes de prueba de cada conexión: disco lleno y memoria mínima.
#[cfg(not(test))]
#[inline(always)]
pub(crate) fn opened(_conn: &rusqlite::Connection) -> rusqlite::Result<()> {
    Ok(())
}

/// Cambia un byte de lo que se escribe, como un disco que falla sin avisar.
#[cfg(not(test))]
#[inline(always)]
pub(crate) fn writing(_bytes: &mut [u8]) {}

#[cfg(test)]
pub(crate) use testing::{check, opened, reading, writing};

#[cfg(test)]
pub(crate) mod testing {
    use std::cell::{Cell, RefCell};
    use std::sync::Arc;

    use neodapus_app::task::Control;

    #[derive(Clone, Copy, PartialEq, Eq)]
    pub(crate) enum Fault {
        /// Devuelve un error después de ese paso.
        Error(u8),
        /// Termina el proceso después de ese paso, sin cerrar nada.
        Abort(u8),
        /// Se detiene después de ese paso, con la transacción abierta, y avisa creando el
        /// archivo que dice [`READY`]. Espera a que terminen el proceso.
        Wait(u8),
    }

    /// Variable de entorno con el archivo que avisa que el proceso ya está detenido.
    pub(crate) const READY: &str = "NEODAPUS_CRASH_READY";

    thread_local!(static NEXT: Cell<Option<Fault>> = const { Cell::new(None) });

    thread_local!(static UNREADABLE: Cell<Option<(i64, usize)>> = const { Cell::new(None) });

    thread_local!(static SETTINGS: Cell<&'static str> = const { Cell::new("") });

    /// Desde ahora cada conexión empieza con esas instrucciones. `max_page_count` hace que
    /// SQLite dé su error de disco lleno; `cache_size`, que escriba antes de confirmar.
    pub(crate) fn settings(sql: &'static str) {
        SETTINGS.set(sql);
    }

    pub(crate) fn opened(conn: &rusqlite::Connection) -> rusqlite::Result<()> {
        conn.execute_batch(SETTINGS.get())
    }

    /// Desde ahora el documento `id` da un error de disco al llegar a ese byte, siempre en
    /// el mismo punto, hasta quitar la falla con `None`.
    pub(crate) fn unreadable(at: Option<(i64, usize)>) {
        UNREADABLE.set(at);
    }

    pub(crate) fn reading(id: i64, at: usize) -> std::io::Result<()> {
        match UNREADABLE.get() {
            Some((x, from)) if x == id && at >= from => Err(std::io::Error::other("error de E/S provocado")),
            _ => Ok(()),
        }
    }

    thread_local!(static SPOIL: Cell<bool> = const { Cell::new(false) });

    /// El siguiente documento que se escriba lleva un byte cambiado.
    pub(crate) fn spoil_next() {
        SPOIL.set(true);
    }

    pub(crate) fn writing(bytes: &mut [u8]) {
        if SPOIL.replace(false)
            && let Some(b) = bytes.last_mut()
        {
            *b ^= 1;
        }
    }

    thread_local!(static CANCEL: RefCell<Option<(u8, Arc<Control>)>> = const { RefCell::new(None) });

    /// El usuario cancela justo en ese paso.
    pub(crate) fn cancel_at(step: u8, control: &Arc<Control>) {
        CANCEL.set(Some((step, control.clone())));
    }

    type Hook = Box<dyn FnOnce()>;

    thread_local!(static HOOK: RefCell<Option<(u8, Hook)>> = const { RefCell::new(None) });

    /// Justo en ese paso, una vez, pasa otra cosa.
    pub(crate) fn at(step: u8, what: impl FnOnce() + 'static) {
        HOOK.set(Some((step, Box::new(what))));
    }

    /// Prepara una sola falla en este hilo.
    pub(crate) fn arm(f: Fault) {
        NEXT.set(Some(f));
    }

    /// `true` si la falla preparada todavía no ocurre.
    pub(crate) fn pending() -> bool {
        NEXT.get().is_some()
    }

    pub(crate) fn check(step: u8) -> rusqlite::Result<()> {
        if let Some((_, c)) = CANCEL.with_borrow_mut(|x| x.take_if(|(s, _)| *s == step)) {
            c.cancel();
        }
        if let Some((_, what)) = HOOK.with_borrow_mut(|x| x.take_if(|(s, _)| *s == step)) {
            what();
        }
        match NEXT.get() {
            Some(Fault::Error(s)) if s == step => {
                NEXT.set(None);
                Err(rusqlite::Error::InvalidParameterName(format!("falla provocada en el paso {step}")))
            }
            Some(Fault::Abort(s)) if s == step => std::process::abort(),
            Some(Fault::Wait(s)) if s == step => {
                std::fs::write(std::env::var(READY).unwrap(), b"").unwrap();
                loop {
                    std::thread::sleep(std::time::Duration::from_secs(1));
                }
            }
            _ => Ok(()),
        }
    }
}
