//! Proveedores (RN‑34): la ficha como texto y lo que la lista enseña de cada uno.

use chrono::NaiveDate;
use neodapus_domain::purchasing::rfc_has_valid_form;
use neodapus_domain::{Catalog, DomainError, Supplier, norm_v1};

use crate::command::Command;

/// Ficha de un proveedor en edición.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SupplierForm {
    base: Supplier,
    pub name: String,
    pub rfc: String,
    pub contact: String,
    pub phone: String,
    pub email: String,
    pub city: String,
    pub notes: String,
    pub active: bool,
}

/// Un RFC como se guarda: en mayúsculas y sin los espacios ni guiones con que a veces se
/// escribe.
pub fn tidy_rfc(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace() && *c != '-').flat_map(char::to_uppercase).collect()
}

impl SupplierForm {
    pub fn for_new() -> Self {
        Self::for_edit(&Supplier::new(""))
    }

    pub fn for_edit(s: &Supplier) -> Self {
        Self {
            base: s.clone(),
            name: s.name.clone(),
            rfc: s.rfc.clone(),
            contact: s.contact.clone(),
            phone: s.phone.clone(),
            email: s.email.clone(),
            city: s.city.clone(),
            notes: s.notes.clone(),
            active: s.active,
        }
    }

    pub fn is_new(&self) -> bool {
        self.base.id == 0
    }

    pub fn is_touched(&self) -> bool {
        *self != Self::for_edit(&self.base)
    }

    /// El proveedor que resulta de lo escrito.
    pub fn read(&self) -> Supplier {
        let line = |s: &str| s.trim().to_string();
        Supplier {
            id: self.base.id,
            name: line(&self.name),
            rfc: if self.rfc == self.base.rfc { self.rfc.clone() } else { tidy_rfc(&self.rfc) },
            contact: line(&self.contact),
            phone: line(&self.phone),
            email: line(&self.email),
            city: line(&self.city),
            notes: self.notes.trim_end().to_string(),
            active: self.active,
        }
    }

    /// Lo que impide guardar, un motivo por dato.
    pub fn problems(&self, catalog: &Catalog) -> Vec<String> {
        catalog.supplier_problems(&self.read()).iter().map(reason).collect()
    }

    /// Lo que conviene revisar y no lo impide.
    pub fn warnings(&self, catalog: &Catalog) -> Vec<String> {
        let s = self.read();
        let mut out = Vec::new();
        // Los genéricos del SAT se repiten entre proveedores.
        let generic = ["XAXX010101000", "XEXX010101000"].contains(&s.rfc.as_str());
        if !generic
            && rfc_has_valid_form(&s.rfc)
            && let Some(x) = catalog.suppliers.all().iter().find(|x| x.id != s.id && x.rfc == s.rfc)
        {
            out.push(format!("«{}» tiene el mismo RFC", x.name));
        }
        if !s.active && self.base.active && !self.is_new() {
            let n = catalog.supplier_use(s.id).resources;
            if n > 0 {
                out.push(format!("{n} recurso(s) lo tienen asignado y lo conservan"));
            }
        }
        out
    }

    /// El comando que lo deja así; `None` si no cambió nada.
    pub fn command(&self, catalog: &Catalog) -> Result<Option<Command>, Vec<String>> {
        let p = self.problems(catalog);
        if !p.is_empty() {
            return Err(p);
        }
        let s = self.read();
        Ok(if self.is_new() {
            Some(Command::AddSupplier(Box::new(s)))
        } else if s == self.base {
            None
        } else {
            Some(Command::SetSupplier(Box::new(s)))
        })
    }
}

/// El motivo de un error de captura, con el nombre del dato delante.
pub(crate) fn reason(e: &DomainError) -> String {
    match e {
        DomainError::InvalidValue { field, reason } => format!("{field}: {reason}"),
        e => e.to_string(),
    }
}

/// Un renglón de la lista de proveedores.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SupplierRow {
    pub id: u64,
    pub quotes: usize,
    /// Fecha de su última cotización sin anular.
    pub last_quote: Option<NaiveDate>,
    pub resources: usize,
}

/// Proveedores cuyo nombre, RFC, contacto o ciudad tienen ese texto, por nombre.
pub fn list(catalog: &Catalog, text: &str, inactive: bool) -> Vec<SupplierRow> {
    let words: Vec<String> = norm_v1(text).split_whitespace().map(str::to_string).collect();
    let mut v: Vec<&Supplier> = catalog
        .suppliers
        .all()
        .iter()
        .filter(|s| inactive || s.active)
        .filter(|s| {
            let hay = norm_v1(&format!("{} {} {} {}", s.name, s.rfc, s.contact, s.city));
            words.iter().all(|w| hay.contains(w))
        })
        .collect();
    v.sort_by(|a, b| neodapus_domain::text::natural_cmp(&a.name, &b.name));
    v.into_iter()
        .map(|s| {
            let quotes: Vec<_> = catalog.quotes.all().iter().filter(|q| q.supplier == s.id).collect();
            SupplierRow {
                id: s.id,
                quotes: quotes.len(),
                last_quote: quotes.iter().filter(|q| !q.voided).map(|q| q.date).max(),
                resources: catalog.supplier_use(s.id).resources,
            }
        })
        .collect()
}

/// Proveedores que se pueden elegir en una ficha o una cotización: los activos y, si ya
/// lo tenía, el actual aunque esté inactivo. Por nombre.
pub fn choices(catalog: &Catalog, current: Option<u64>) -> Vec<&Supplier> {
    let mut v: Vec<&Supplier> = catalog.suppliers.all().iter().filter(|s| s.active || Some(s.id) == current).collect();
    v.sort_by(|a, b| neodapus_domain::text::natural_cmp(&a.name, &b.name));
    v
}

/// Qué pasa al pedir que se elimine un proveedor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SupplierRemoval {
    Delete,
    /// Se desactiva, con el motivo.
    Deactivate(String),
    /// Ya está inactivo y no se puede eliminar.
    Stays(String),
}

/// Lo que se puede hacer con él y su comando (RN‑34).
pub fn removal(catalog: &Catalog, id: u64) -> Option<(SupplierRemoval, Option<Command>)> {
    let s = catalog.suppliers.get(id)?;
    let used = catalog.supplier_use(id);
    Some(if used.is_free() {
        (SupplierRemoval::Delete, Some(Command::RemoveSupplier { id }))
    } else if s.active {
        let off = Supplier { active: false, ..s.clone() };
        (SupplierRemoval::Deactivate(used.label()), Some(Command::SetSupplier(Box::new(off))))
    } else {
        (SupplierRemoval::Stays(used.label()), None)
    })
}
