//! Fallas provocadas en las pruebas del guardado (§10, «Fallo a mitad»). Fuera
//! de las pruebas no hace nada.

#[cfg(not(test))]
#[inline(always)]
pub(crate) fn check(_step: u8) -> rusqlite::Result<()> {
    Ok(())
}

#[cfg(test)]
pub(crate) use testing::check;

#[cfg(test)]
pub(crate) mod testing {
    use std::cell::Cell;

    #[derive(Clone, Copy, PartialEq, Eq)]
    pub(crate) enum Fault {
        /// Devuelve un error después de ese paso.
        Error(u8),
        /// Termina el proceso después de ese paso, sin cerrar nada.
        Abort(u8),
    }

    thread_local!(static NEXT: Cell<Option<Fault>> = const { Cell::new(None) });

    /// Prepara una sola falla en este hilo.
    pub(crate) fn arm(f: Fault) {
        NEXT.set(Some(f));
    }

    /// `true` si la falla preparada todavía no ocurre.
    pub(crate) fn pending() -> bool {
        NEXT.get().is_some()
    }

    pub(crate) fn check(step: u8) -> rusqlite::Result<()> {
        match NEXT.get() {
            Some(Fault::Error(s)) if s == step => {
                NEXT.set(None);
                Err(rusqlite::Error::InvalidParameterName(format!("falla provocada en el paso {step}")))
            }
            Some(Fault::Abort(s)) if s == step => std::process::abort(),
            _ => Ok(()),
        }
    }
}
