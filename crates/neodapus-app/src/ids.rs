//! Generación de identificadores universales (RN‑01, DP‑8).
//!
//! El dominio los recibe ya hechos y solo comprueba su forma, así sus pruebas
//! son deterministas.

/// UUID v4 nuevo, en minúsculas y con guiones.
pub fn new_uid() -> String {
    uuid::Uuid::new_v4().hyphenated().to_string()
}

#[cfg(test)]
mod tests {
    #[test]
    fn uids_are_valid_and_different() {
        let all: std::collections::BTreeSet<String> = (0..1000).map(|_| super::new_uid()).collect();
        assert_eq!(all.len(), 1000);
        assert!(all.iter().all(|u| neodapus_domain::is_uuid_v4(u)));
    }
}
