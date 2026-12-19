//! Sesión de trabajo: una obra abierta con su historial, totales y validaciones.

use std::path::{Path, PathBuf};

use neodapus_calc::BudgetTotals;
use neodapus_domain::ProjectInfo;

use crate::command::{Command, Effect};
use crate::document::ProjectDocument;
use crate::error::AppError;
use crate::history::History;
use crate::messages::MessageLog;
use crate::ports::ProjectStore;
use crate::validation::{Issue, validate};

/// Obra abierta.
#[derive(Debug)]
pub struct Session {
    doc: ProjectDocument,
    history: History,
    path: Option<PathBuf>,
    totals: BudgetTotals,
    issues: Vec<Issue>,
}

impl Session {
    /// Obra nueva sin archivo todavía.
    pub fn new_project(info: ProjectInfo) -> Self {
        Self::from_document(ProjectDocument::new(info), None)
    }

    pub fn from_document(doc: ProjectDocument, path: Option<PathBuf>) -> Self {
        let mut s = Self { doc, history: History::new(), path, totals: BudgetTotals::default(), issues: Vec::new() };
        s.refresh();
        s
    }

    /// Abre una obra desde un archivo.
    pub fn open(store: &dyn ProjectStore, path: &Path) -> Result<Self, AppError> {
        let doc = store.load(path)?;
        Ok(Self::from_document(doc, Some(path.to_path_buf())))
    }

    /// Guarda en el archivo actual.
    pub fn save(&mut self, store: &dyn ProjectStore) -> Result<PathBuf, AppError> {
        let path = self.path.clone().ok_or(AppError::NoFilePath)?;
        store.save(&path, &self.doc)?;
        self.history.mark_saved();
        Ok(path)
    }

    /// Guarda en un archivo nuevo y lo adopta como archivo de la obra.
    pub fn save_as(&mut self, store: &dyn ProjectStore, path: &Path) -> Result<(), AppError> {
        store.save(path, &self.doc)?;
        self.path = Some(path.to_path_buf());
        self.history.mark_saved();
        Ok(())
    }

    /// Ejecuta una modificación registrándola en el historial.
    pub fn execute(&mut self, cmd: Command) -> Result<Effect, AppError> {
        let effect = self.history.execute(cmd, &mut self.doc)?;
        self.refresh();
        Ok(effect)
    }

    pub fn undo(&mut self) -> Result<(String, Effect), AppError> {
        let r = self.history.undo(&mut self.doc)?;
        self.refresh();
        Ok(r)
    }

    pub fn redo(&mut self) -> Result<(String, Effect), AppError> {
        let r = self.history.redo(&mut self.doc)?;
        self.refresh();
        Ok(r)
    }

    /// Recalcula totales y validaciones. Es barato para presupuestos de miles de
    /// conceptos; en M1.3 se hará incremental cuando existan matrices.
    fn refresh(&mut self) {
        self.totals = BudgetTotals::compute(&self.doc.budget, &self.doc.info.rounding);
        self.issues = validate(&self.doc);
        for id in &self.totals.overflow {
            let label = self.doc.budget.get(*id).map(|n| n.code.clone()).unwrap_or_default();
            self.issues.push(crate::validation::Issue {
                severity: crate::validation::Severity::Error,
                node: Some(*id),
                message: format!("{label}: el importe excede el rango que se puede calcular; se muestra en cero."),
            });
        }
    }

    pub fn doc(&self) -> &ProjectDocument {
        &self.doc
    }
    pub fn history(&self) -> &History {
        &self.history
    }
    pub fn totals(&self) -> &BudgetTotals {
        &self.totals
    }
    pub fn issues(&self) -> &[Issue] {
        &self.issues
    }
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }
    pub fn is_dirty(&self) -> bool {
        self.history.is_dirty() || (self.path.is_none() && !self.doc.info.is_demo)
    }
    pub fn title(&self) -> &str {
        &self.doc.info.name
    }
}

/// Servicio de alto nivel usado por la interfaz para registrar mensajes de
/// las operaciones de archivo.
pub fn describe_result<T>(log: &mut MessageLog, ok: &str, r: &Result<T, AppError>) {
    match r {
        Ok(_) => log.success(ok),
        Err(e) => log.error(e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::StoreFailure;
    use neodapus_domain::{BudgetNode, Money, NodeField, NodeValue, Quantity};
    use rust_decimal_macros::dec;
    use std::cell::RefCell;
    use std::collections::HashMap;

    /// Almacén en memoria para probar la sesión sin SQLite.
    #[derive(Default)]
    struct MemStore(RefCell<HashMap<PathBuf, ProjectDocument>>);
    impl ProjectStore for MemStore {
        fn save(&self, path: &Path, doc: &ProjectDocument) -> Result<(), StoreFailure> {
            self.0.borrow_mut().insert(path.into(), doc.clone());
            Ok(())
        }
        fn load(&self, path: &Path) -> Result<ProjectDocument, StoreFailure> {
            self.0.borrow().get(path).cloned().ok_or_else(|| StoreFailure("no existe".into()))
        }
        fn backup(&self, s: &Path, d: &Path) -> Result<(), StoreFailure> {
            let doc = self.load(s)?;
            self.save(d, &doc)
        }
    }

    #[test]
    fn totals_follow_edits_and_undo() {
        let mut s = Session::new_project(ProjectInfo::default());
        let g = s
            .execute(Command::Insert { parent: None, index: None, node: BudgetNode::group("01", "g") })
            .unwrap()
            .created[0];
        let c = s
            .execute(Command::Insert {
                parent: Some(g),
                index: None,
                node: BudgetNode::concept("01.01", "c", "m", Quantity(dec!(2)), Money(dec!(10))),
            })
            .unwrap()
            .created[0];
        assert_eq!(s.totals().direct_cost.0, dec!(20.00));
        s.execute(Command::SetField {
            id: c,
            field: NodeField::Quantity,
            value: NodeValue::Quantity(Quantity(dec!(3))),
        })
        .unwrap();
        assert_eq!(s.totals().amount(g).0, dec!(30.00));
        s.undo().unwrap();
        assert_eq!(s.totals().direct_cost.0, dec!(20.00));
        assert!(s.issues().is_empty());
    }

    #[test]
    fn save_open_roundtrip_through_port() {
        let store = MemStore::default();
        let mut s = Session::from_document(crate::demo::demo_document(), None);
        assert!(matches!(s.save(&store), Err(AppError::NoFilePath)));
        let p = PathBuf::from("/tmp/obra.neodapus");
        s.save_as(&store, &p).unwrap();
        assert!(!s.is_dirty());
        let reopened = Session::open(&store, &p).unwrap();
        assert_eq!(reopened.doc(), s.doc());
        assert_eq!(reopened.totals(), s.totals());
    }
}
