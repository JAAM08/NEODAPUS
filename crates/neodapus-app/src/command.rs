//! Comandos reversibles. Toda modificación de datos de una obra pasa por aquí.
//!
//! Aplicar un comando devuelve su inverso: el comando que deja el documento
//! como estaba. El historial guarda esos inversos para deshacer y rehacer.

use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, Utc};
use neodapus_domain::{
    Attachment, Budget, BudgetNode, BudgetVersion, CapturedPrice, ColumnSpec, CostPart, CurrencySet, CustomField,
    DomainError, Family, FamilyState, FieldEntry, FieldId, FieldState, FieldValue, MergeRequest, MergeState, NodeField,
    NodeId, NodeValue, PriceChange, PriceMeta, ProjectInfo, Quote, QuoteLine, QuoteState, ReadAs, RemovedSubtree,
    Resource, ResourceColumnSpec, ResourceFamily, ResourceField, ResourceId, ResourceKind, ResourceList, ResourceState,
    ResourceStatus, ResourceSubkind, Returned, SheetSettings, Supplier, VersionId,
};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::document::ProjectDocument;
use crate::error::AppError;
use crate::quotes::QuoteApply;

/// Fórmulas particulares e índices de un recurso (RN‑16, RN‑22).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResourceFormulas {
    pub id: ResourceId,
    /// Vacía = se usa la general de su naturaleza.
    pub national: String,
    pub foreign: String,
    pub indices: [Option<Decimal>; 6],
    /// Fecha de modificación que queda en la ficha.
    pub updated: Option<DateTime<Utc>>,
}

/// Modificación de una obra.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Command {
    /// Cambia un campo de un elemento del presupuesto.
    SetField { id: NodeId, field: NodeField, value: NodeValue },
    /// Inserta un elemento nuevo.
    Insert { parent: Option<NodeId>, index: Option<usize>, node: BudgetNode },
    /// Inserta varios elementos conservando su jerarquía. Cada elemento trae su
    /// profundidad relativa (0 = junto a `parent`); los de mayor profundidad
    /// quedan dentro del agrupador anterior. Lo usa el pegado.
    InsertTree { parent: Option<NodeId>, index: Option<usize>, nodes: Vec<(BudgetNode, usize)> },
    /// Elimina un elemento y todo lo que contiene.
    Remove { id: NodeId },
    /// Restaura un subárbol eliminado (inverso de `Remove`).
    Restore(RemovedSubtree),
    /// Mueve un elemento a otro agrupador o posición.
    Move { id: NodeId, parent: Option<NodeId>, index: usize },
    /// Reemplaza los datos generales de la obra.
    SetProjectInfo(Box<ProjectInfo>),
    /// Inverso de `SetProjectInfo`: restaura los datos anteriores sin volver a
    /// validarlos, para que deshacer funcione aunque la obra se haya abierto
    /// con datos incompletos.
    RestoreProjectInfo(Box<ProjectInfo>),
    /// Varios comandos que se deshacen como uno solo.
    Batch { label: String, commands: Vec<Command> },
    /// Agrupa hermanos dentro de un agrupador nuevo (o restaurado, si `group`
    /// ya trae identificador) que se inserta en `parent`/`index`. Los miembros
    /// quedan dentro en el orden dado.
    Wrap { parent: Option<NodeId>, index: usize, group: Box<BudgetNode>, members: Vec<NodeId> },
    /// Inverso de `Wrap`: saca a los miembros a sus posiciones originales y
    /// retira el agrupador, que debe quedar vacío.
    Unwrap { group: NodeId, places: Vec<(NodeId, usize)> },
    /// Cambia (o quita) el valor de un campo personalizado en un elemento.
    SetExtra { id: NodeId, field: FieldId, value: Option<FieldValue> },
    /// Reemplaza la configuración de la hoja (columnas, campos, estilos).
    SetSheet(Box<SheetSettings>),
    /// Inverso de `SetSheet`, sin volver a validar.
    RestoreSheet(Box<SheetSettings>),
    /// Elimina un campo personalizado con su columna y sus valores.
    RemoveField { id: FieldId },
    /// Inverso de `RemoveField`.
    RestoreField {
        field: Box<CustomField>,
        field_index: usize,
        column: ColumnSpec,
        column_index: usize,
        values: Vec<(NodeId, FieldValue)>,
    },
    /// Guarda una versión del presupuesto.
    CreateVersion(Box<BudgetVersion>),
    /// Elimina una versión no congelada.
    DeleteVersion { id: VersionId },
    /// Inverso de `DeleteVersion`.
    RestoreVersion { index: usize, version: Box<BudgetVersion> },
    /// Cambia nombre y notas de una versión no congelada.
    RenameVersion { id: VersionId, name: String, notes: String },
    /// Congela (o, solo al deshacer, descongela) una versión.
    FreezeVersion { id: VersionId, frozen: bool },
    /// Reemplaza el presupuesto de trabajo completo (restaurar una versión).
    ReplaceBudget(Box<Budget>),
    /// Cambia las monedas de la obra y sus tipos de cambio. Recalcula los costos
    /// derivados; no toca precios capturados ni historial (RN‑16).
    /// Si un importe guardado pasaría a leerse en otra moneda, solo se acepta con
    /// `keep_amounts`: quien lo pide sabe que los números no se convierten (D-070).
    SetCurrencies { set: Box<CurrencySet>, keep_amounts: bool },
    /// Inverso de `SetCurrencies`: regresa las anteriores aunque su código no
    /// cumpla la forma de una captura (obras de M1.1).
    /// `read` son los costos que el cambio hizo leer en otra moneda, como estaban.
    RestoreCurrencies { set: Box<CurrencySet>, read: BTreeMap<ResourceId, CapturedPrice> },
    /// Fija la fórmula general de una naturaleza y parte; vacía la quita.
    SetCostFormula { kind: ResourceKind, part: CostPart, expression: String },
    /// Inverso de `SetCostFormula`, sin volver a validar.
    RestoreCostFormula { kind: ResourceKind, part: CostPart, expression: String },
    /// Cambia las fórmulas particulares y los índices de un recurso.
    SetResourceFormulas(Box<ResourceFormulas>),
    /// Alta de un recurso, con su registro inicial (RN‑21).
    AddResource { resource: Box<Resource>, at: DateTime<Utc> },
    /// Deja la ficha de un recurso como se da, precio incluido. La naturaleza no
    /// cambia por aquí. `origin` es el del registro de precio, si cambia.
    SetResource { resource: Box<Resource>, at: DateTime<Utc>, origin: PriceChange },
    /// Activa o desactiva un recurso (RN‑49).
    SetResourceStatus { id: ResourceId, status: ResourceStatus, at: DateTime<Utc> },
    /// Convierte un recurso a otra naturaleza (RN‑09).
    ConvertResource { id: ResourceId, kind: ResourceKind, subkind: Option<ResourceSubkind>, at: DateTime<Utc> },
    /// Elimina un recurso sin información relacionada (RN‑45). Qué se elimina y qué
    /// se desactiva lo decide [`crate::resources::removal_plan`].
    RemoveResource { id: ResourceId },
    /// Columnas de una lista de recursos. Su inverso es él mismo.
    SetResourceColumns { list: ResourceList, columns: Vec<ResourceColumnSpec> },
    /// Agrega una familia, o una subfamilia si trae `parent` (RN‑29, RN‑30).
    AddFamily { parent: Option<u64>, name: String },
    /// Cambia el nombre o el lugar de una familia.
    SetFamily(Box<Family>),
    /// Elimina una familia ya vacía. Lo que tuviera lo mueve antes
    /// [`crate::families::remove`] (RN‑32).
    RemoveFamily { id: u64 },
    /// Inverso de los tres anteriores: deja la familia como estaba, con su identificador.
    ReturnFamily(Box<Family>),
    /// Regresar varias familias a la vez, ver [`neodapus_domain::Catalog::return_family_over`].
    ReturnFamilies(Box<FamilyState>),
    /// Inverso de `AddFamily`: la quita si nadie la usa. Si un recurso protegido se quedó
    /// con ella (RN‑20), la familia también se queda y deshacer sigue adelante.
    UndoFamily { id: u64 },
    /// Inverso de `UndoFamily`: la familia existe otra vez, con su identificador.
    RedoFamily(Box<Family>),
    /// Cambia la familia de varios recursos. Su inverso es él mismo.
    SetFamilies { items: Vec<ResourceFamily> },
    /// Nota de un registro del historial, lo único que se puede cambiar de él (RN‑20).
    /// `record` es su lugar en el historial del recurso: un registro que se rehace tiene
    /// otro identificador, pero el mismo lugar.
    SetPriceNote { resource: ResourceId, record: usize, note: String },
    /// Regresa la nota que tenía, sin revisarla.
    ReturnPriceNote { resource: ResourceId, record: usize, note: String },
    /// Agrega un proveedor (RN‑34).
    AddSupplier(Box<Supplier>),
    /// Cambia los datos de un proveedor, o lo activa o desactiva.
    SetSupplier(Box<Supplier>),
    /// Elimina un proveedor sin cotizaciones, recursos ni documentos.
    RemoveSupplier { id: u64 },
    /// Inverso de los tres anteriores. `None` = no existía. Si algo guardado todavía lo
    /// usa, se queda inactivo y deshacer sigue adelante.
    ReturnSupplier { id: u64, state: Option<Box<Supplier>> },
    /// Agrega una cotización con sus renglones (RN‑35, RN‑36). Los precios neto y
    /// comparable los calcula el comando, no quien lo pide.
    AddQuote { quote: Box<Quote>, lines: Vec<QuoteLine> },
    /// Cambia el encabezado de una cotización. Los importes no se convierten: cambiar su
    /// moneda con renglones solo se acepta con `keep_amounts`.
    SetQuote { quote: Box<Quote>, keep_amounts: bool },
    /// Agrega renglones (`id` 0) o cambia los que ya están.
    PutQuoteLines { quote: u64, lines: Vec<QuoteLine> },
    /// Quita renglones que no se han aplicado.
    RemoveQuoteLines { quote: u64, ids: Vec<u64> },
    /// Anula una cotización: queda a la vista y ya no cambia (RN‑42).
    VoidQuote { id: u64 },
    /// Elimina una cotización sin renglones aplicados, con sus renglones y documentos.
    RemoveQuote { id: u64 },
    /// Inverso de los seis anteriores. Lo que el historial guardado cita se queda.
    ReturnQuote(Box<QuoteState>),
    /// Pasa precios cotizados al catálogo (RN‑41), todos o ninguno.
    ApplyQuotes { items: Vec<QuoteApply>, today: NaiveDate, at: DateTime<Utc> },
    /// Inverso de los anteriores: regresa un recurso a como estaba. Si el archivo ya
    /// guarda el cambio, deja constancia en lugar de borrarla (RN‑20, §8.7).
    ReturnResource(Box<ResourceState>),
    /// Copia recursos de otro archivo o toma de ahí sus precios, todos o ninguno.
    ImportResources(Box<crate::transfer::Import>),
    /// Pasar a recursos que ya están los datos elegidos de otro archivo (§4.2).
    UpdateResources(Box<crate::compare::Update>),
    /// Homologa: uno se queda y sustituye a los demás (RN‑51 a RN‑53). Los usos que se
    /// mueven los pone la sesión, no quien lo pide.
    MergeResources(Box<MergeRequest>),
    /// Agrega un campo personalizado al catálogo (RN‑64 a RN‑66).
    AddCatalogField(Box<ResourceField>),
    /// Cambia su definición. Renombrarlo corrige las fórmulas que lo citan, todas o ninguna.
    /// `confirmed`: el usuario ya dijo qué quieren decir los valores que hay
    /// ([`crate::catalog_fields::ChangePlan::confirm`]).
    SetCatalogField { field: Box<ResourceField>, confirmed: bool },
    /// Elimina un campo del catálogo con sus valores (RN‑67).
    RemoveCatalogField { id: u64 },
    /// Pone o quita valores de campos del catálogo, todos o ninguno.
    SetCatalogValues { items: Vec<FieldEntry>, at: DateTime<Utc> },
    /// Inverso de los cuatro anteriores.
    ReturnCatalogFields(Box<FieldState>),
    /// Agrega documentos que ya preparó [`crate::attachments::plan_add`], todos o ninguno.
    AddAttachments(Vec<Attachment>),
    /// Quita documentos. Su contenido se conserva mientras se pueda deshacer.
    RemoveAttachments { ids: Vec<u64> },
    /// Cambia la descripción de un documento.
    DescribeAttachment { id: u64, text: String },
    /// Inverso de los tres anteriores.
    ReturnAttachments(crate::attachments::DocumentState),
    /// Revierte una homologación completa y conserva su registro (RN‑54).
    RevertMerge { id: u64, at: DateTime<Utc> },
    /// Inverso de los dos anteriores.
    ReturnMerge(Box<MergeState>),
}

/// Efecto visible de un comando, útil para que la interfaz ajuste la selección.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Effect {
    /// Elementos creados o restaurados.
    pub created: Vec<NodeId>,
    /// Elementos eliminados.
    pub removed: Vec<NodeId>,
    /// Recursos agregados, cambiados o restaurados que siguen en el catálogo.
    pub resources: Vec<ResourceId>,
    /// Proveedor y cotización que se agregaron o cambiaron, para dejarlos a la vista.
    pub supplier: Option<u64>,
    pub quote: Option<u64>,
    /// Lo que conviene decirle al usuario además del resultado.
    pub notices: Vec<String>,
    /// No cambió nada: no hay qué deshacer.
    pub unchanged: bool,
}

impl Effect {
    fn merge(&mut self, other: Effect) {
        self.resources.extend(other.resources);
        self.supplier = other.supplier.or(self.supplier);
        self.quote = other.quote.or(self.quote);
        self.notices.extend(other.notices);
        self.created.extend(other.created);
        self.removed.extend(other.removed);
    }
}

impl Command {
    /// Al deshacer, da otra clave a los recursos que ya no pueden regresar con la
    /// suya (RN‑05).
    pub(crate) fn with_codes(self, codes: &BTreeMap<ResourceId, String>) -> Result<Self, AppError> {
        Ok(match self {
            Command::ReturnResource(mut s) => {
                if let (Some(code), Some(r)) = (codes.get(&s.id), s.resource.as_mut()) {
                    let code = code.trim();
                    neodapus_domain::check::check_code(code)?;
                    r.code = code.to_string();
                }
                Command::ReturnResource(s)
            }
            Command::Batch { label, commands } => {
                let commands = commands.into_iter().map(|c| c.with_codes(codes)).collect::<Result<_, _>>()?;
                Command::Batch { label, commands }
            }
            other => other,
        })
    }

    /// Descripción breve para el historial y los mensajes.
    pub fn label(&self) -> String {
        match self {
            Command::SetField { field, .. } => format!("Editar {}", field.label().to_lowercase()),
            Command::Insert { node, .. } => {
                if node.is_group() {
                    "Insertar agrupador".into()
                } else {
                    "Insertar concepto".into()
                }
            }
            Command::InsertTree { nodes, .. } => format!("Pegar {} renglón(es)", nodes.len()),
            Command::Remove { .. } => "Eliminar".into(),
            Command::Restore(_) => "Restaurar".into(),
            Command::Move { .. } => "Mover".into(),
            Command::SetProjectInfo(_) | Command::RestoreProjectInfo(_) => "Modificar datos de la obra".into(),
            Command::Batch { label, .. } => label.clone(),
            Command::Wrap { members, .. } => format!("Agrupar {} elemento(s)", members.len()),
            Command::Unwrap { .. } => "Desagrupar".into(),
            Command::SetExtra { .. } => "Editar campo personalizado".into(),
            Command::SetSheet(_) | Command::RestoreSheet(_) => "Configurar la hoja".into(),
            Command::RemoveField { .. } => "Eliminar campo personalizado".into(),
            Command::RestoreField { .. } => "Restaurar campo personalizado".into(),
            Command::CreateVersion(v) => format!("Guardar versión «{}»", v.name),
            Command::DeleteVersion { .. } | Command::RestoreVersion { .. } => "Eliminar versión".into(),
            Command::RenameVersion { .. } => "Renombrar versión".into(),
            Command::FreezeVersion { .. } => "Congelar versión".into(),
            Command::ReplaceBudget(_) => "Restaurar versión como presupuesto de trabajo".into(),
            Command::SetCurrencies { .. } | Command::RestoreCurrencies { .. } => "Cambiar monedas de la obra".into(),
            Command::SetCostFormula { kind, .. } | Command::RestoreCostFormula { kind, .. } => {
                format!("Cambiar fórmula de costo de {}", kind.catalog_label())
            }
            Command::SetResourceFormulas(_) => "Cambiar fórmulas e índices del recurso".into(),
            Command::AddResource { resource, .. } => format!("Agregar recurso «{}»", resource.code),
            Command::SetResource { resource, .. } => format!("Modificar recurso «{}»", resource.code),
            Command::SetResourceStatus { status, .. } => {
                if *status == ResourceStatus::Active { "Reactivar recurso" } else { "Desactivar recurso" }.into()
            }
            Command::ConvertResource { kind, .. } => format!("Convertir recurso a {}", kind.catalog_label()),
            Command::RemoveResource { .. } => "Eliminar recurso".into(),
            Command::ReturnResource(_) => "Restaurar recurso".into(),
            Command::ImportResources(i) => i.label(),
            Command::UpdateResources(u) => u.to_string(),
            Command::MergeResources(m) => format!("Homologar {} recurso(s) en «{}»", m.sources.len(), m.target.code),
            Command::AddCatalogField(f) => format!("Agregar campo «{}»", f.name.trim()),
            Command::SetCatalogField { field, .. } => format!("Cambiar campo «{}»", field.name.trim()),
            Command::RemoveCatalogField { .. } => "Eliminar campo del catálogo".into(),
            Command::SetCatalogValues { items, .. } => match items.len() {
                1 => "Cambiar un campo de un recurso".into(),
                n => format!("Cambiar {n} valores de campos"),
            },
            Command::ReturnCatalogFields(_) => "Restaurar campos del catálogo".into(),
            Command::AddAttachments(items) => match items.as_slice() {
                [one] => format!("Agregar documento «{}»", one.file_name),
                many => format!("Agregar {} documentos", many.len()),
            },
            Command::RemoveAttachments { ids } if ids.len() > 1 => format!("Quitar {} documentos", ids.len()),
            Command::RemoveAttachments { .. } => "Quitar documento".into(),
            Command::DescribeAttachment { .. } => "Cambiar la descripción de un documento".into(),
            Command::ReturnAttachments(_) => "Restaurar documentos".into(),
            Command::RevertMerge { .. } => "Revertir homologación".into(),
            Command::ReturnMerge(_) => "Restaurar homologación".into(),
            Command::SetResourceColumns { list, .. } => format!("Cambiar columnas de {}", list.label()),
            Command::AddFamily { parent, name } => {
                format!("Agregar {} «{}»", if parent.is_none() { "familia" } else { "subfamilia" }, name.trim())
            }
            Command::SetFamily(f) => format!("Cambiar familia «{}»", f.name),
            Command::RemoveFamily { .. } => "Eliminar familia".into(),
            Command::ReturnFamily(_) | Command::ReturnFamilies(_) | Command::RedoFamily(_) => {
                "Restaurar familia".into()
            }
            Command::UndoFamily { .. } => "Quitar familia".into(),
            Command::SetPriceNote { .. } | Command::ReturnPriceNote { .. } => "Cambiar una nota del historial".into(),
            Command::AddSupplier(s) => format!("Agregar proveedor «{}»", s.name),
            Command::SetSupplier(s) => format!("Cambiar proveedor «{}»", s.name),
            Command::RemoveSupplier { .. } => "Eliminar proveedor".into(),
            Command::ReturnSupplier { .. } => "Restaurar proveedor".into(),
            Command::AddQuote { .. } => "Agregar cotización".into(),
            Command::SetQuote { .. } => "Cambiar cotización".into(),
            Command::PutQuoteLines { lines, .. } => match lines.iter().filter(|l| l.id == 0).count() {
                0 => format!("Cambiar {} renglón(es) de cotización", lines.len()),
                n if n == lines.len() => format!("Agregar {n} renglón(es) de cotización"),
                _ => format!("Agregar o cambiar {} renglón(es) de cotización", lines.len()),
            },
            Command::RemoveQuoteLines { ids, .. } => format!("Quitar {} renglón(es) de cotización", ids.len()),
            Command::VoidQuote { .. } => "Anular cotización".into(),
            Command::RemoveQuote { .. } => "Eliminar cotización".into(),
            Command::ReturnQuote(_) => "Restaurar cotización".into(),
            Command::ApplyQuotes { items, .. } => format!("Aplicar {} precio(s) cotizado(s)", items.len()),
            Command::SetFamilies { items } => format!("Cambiar la familia de {} recurso(s)", items.len()),
        }
    }

    /// Aplica el comando y devuelve `(inverso, efecto)`. Si falla, el
    /// documento queda sin cambios.
    pub fn apply(self, doc: &mut ProjectDocument) -> Result<(Command, Effect), AppError> {
        let budget = &mut doc.budget;
        Ok(match self {
            Command::SetField { id, field, value } => {
                let old = budget.set_field(id, field, value)?;
                (Command::SetField { id, field, value: old }, Effect::default())
            }
            Command::Insert { parent, index, node } => {
                let id = budget.insert(parent, index, node)?;
                (Command::Remove { id }, Effect { created: vec![id], ..Effect::default() })
            }
            Command::InsertTree { parent, index, nodes } => {
                let count = nodes.len();
                // Pila de agrupadores abiertos: stack[d] es el padre de la profundidad d + 1.
                let mut stack: Vec<NodeId> = Vec::new();
                let mut tops: Vec<NodeId> = Vec::new();
                let mut created: Vec<NodeId> = Vec::new();
                let mut next_index = index;
                let mut failure: Option<AppError> = None;
                for (node, depth) in nodes {
                    if depth > stack.len() {
                        failure = Some(AppError::Invalid(format!(
                            "el renglón «{}» no tiene un agrupador que lo contenga",
                            node.description
                        )));
                        break;
                    }
                    stack.truncate(depth);
                    let is_group = node.is_group();
                    let result = if depth == 0 {
                        let r = budget.insert(parent, next_index, node);
                        next_index = next_index.map(|i| i + 1);
                        r
                    } else {
                        budget.insert(Some(stack[depth - 1]), None, node)
                    };
                    match result {
                        Ok(id) => {
                            if depth == 0 {
                                tops.push(id);
                            }
                            created.push(id);
                            if is_group {
                                stack.push(id);
                            }
                        }
                        Err(e) => {
                            failure = Some(e.into());
                            break;
                        }
                    }
                }
                if let Some(e) = failure {
                    // Atómico: se retira lo que alcanzó a insertarse.
                    for id in tops.into_iter().rev() {
                        let _ = budget.remove_subtree(id);
                    }
                    return Err(e);
                }
                let inverse = Command::Batch {
                    label: format!("Pegar {count} renglón(es)"),
                    commands: tops.into_iter().rev().map(|id| Command::Remove { id }).collect(),
                };
                (inverse, Effect { created, ..Effect::default() })
            }
            Command::Remove { id } => {
                let removed = budget.remove_subtree(id)?;
                let ids = removed.nodes.iter().map(|n| n.id).collect();
                (Command::Restore(removed), Effect { removed: ids, ..Effect::default() })
            }
            Command::Restore(subtree) => {
                let root = subtree.nodes.first().map(|n| n.id);
                let ids: Vec<NodeId> = subtree.nodes.iter().map(|n| n.id).collect();
                budget.restore_subtree(subtree)?;
                let root = root.ok_or_else(|| AppError::Invalid("subárbol vacío".into()))?;
                (Command::Remove { id: root }, Effect { created: ids, ..Effect::default() })
            }
            Command::Move { id, parent, index } => {
                let (old_parent, old_index) = budget.move_node(id, parent, index)?;
                (Command::Move { id, parent: old_parent, index: old_index }, Effect::default())
            }
            Command::SetProjectInfo(mut info) => {
                // El tipo de cambio de M1.1 ya no se usa ni se captura (DP‑18): uno
                // inválido no debe impedir guardar los demás datos.
                if info.financial.exchange_rate <= Decimal::ZERO {
                    info.financial.exchange_rate = Decimal::ONE;
                }
                let problems = info.problems();
                if !problems.is_empty() {
                    return Err(AppError::Invalid(problems.join(" ")));
                }
                let old = std::mem::replace(&mut doc.info, *info);
                (Command::RestoreProjectInfo(Box::new(old)), Effect::default())
            }
            Command::RestoreProjectInfo(info) => {
                let old = std::mem::replace(&mut doc.info, *info);
                (Command::RestoreProjectInfo(Box::new(old)), Effect::default())
            }
            Command::Batch { label, commands } => {
                let mut inverses = Vec::with_capacity(commands.len());
                let mut effect = Effect::default();
                for cmd in commands {
                    match cmd.apply(doc) {
                        Ok((inv, eff)) => {
                            inverses.push(inv);
                            effect.merge(eff);
                        }
                        Err(e) => {
                            // Revertir lo aplicado para que el lote sea atómico.
                            for inv in inverses.into_iter().rev() {
                                let _ = inv.apply(doc);
                            }
                            return Err(e);
                        }
                    }
                }
                inverses.reverse();
                (Command::Batch { label, commands: inverses }, effect)
            }
            Command::Wrap { parent, index, group, members } => apply_wrap(doc, parent, index, *group, members)?,
            Command::Unwrap { group, places } => apply_unwrap(doc, group, places)?,
            Command::SetExtra { id, field, value } => {
                let def = doc
                    .sheet
                    .field(field)
                    .ok_or_else(|| AppError::Invalid(format!("el {field} no existe en la obra")))?;
                if let Some(v) = &value {
                    def.check_value(v)?;
                }
                let old = doc.budget.set_extra(id, field, value)?;
                (Command::SetExtra { id, field, value: old }, Effect::default())
            }
            Command::SetSheet(sheet) => {
                check_sheet(&sheet)?;
                // Los valores capturados deben corresponder al tipo de su campo.
                for id in doc.budget.ids().collect::<Vec<_>>() {
                    let n = doc.budget.get(id).expect("id existente");
                    for (fid, v) in &n.extra {
                        let def = sheet.field(*fid).ok_or_else(|| {
                            AppError::Invalid(format!("el {fid} tiene valores y no está en la configuración"))
                        })?;
                        def.check_value(v).map_err(|e| {
                            AppError::Invalid(format!("{e}; borre los valores antes de cambiar el tipo del campo"))
                        })?;
                    }
                }
                let old = std::mem::replace(&mut doc.sheet, *sheet);
                (Command::RestoreSheet(Box::new(old)), Effect::default())
            }
            Command::RestoreSheet(sheet) => {
                let old = std::mem::replace(&mut doc.sheet, *sheet);
                (Command::RestoreSheet(Box::new(old)), Effect::default())
            }
            Command::RemoveField { id } => {
                let field_index = doc
                    .sheet
                    .fields
                    .iter()
                    .position(|f| f.id == id)
                    .ok_or_else(|| AppError::Invalid(format!("el {id} no existe en la obra")))?;
                let mut probe = doc.sheet.clone();
                let field = probe.fields.remove(field_index);
                let column_index =
                    probe
                        .columns
                        .iter()
                        .position(|c| c.key == neodapus_domain::ColumnKey::Custom(id))
                        .ok_or_else(|| AppError::Invalid(format!("el campo «{}» no tiene columna", field.name)))?;
                let column = probe.columns.remove(column_index);
                if let Some(user) = neodapus_calc::formula_problems(&probe).first() {
                    return Err(AppError::Invalid(format!(
                        "no se puede eliminar «{}» porque lo usa una fórmula ({user})",
                        field.name
                    )));
                }
                doc.sheet = probe;
                let values = doc.budget.take_field(id);
                (
                    Command::RestoreField { field: Box::new(field), field_index, column, column_index, values },
                    Effect::default(),
                )
            }
            Command::RestoreField { field, field_index, column, column_index, values } => {
                let id = field.id;
                if field_index > doc.sheet.fields.len() || column_index > doc.sheet.columns.len() {
                    return Err(AppError::Invalid("posición del campo fuera de rango".into()));
                }
                doc.sheet.fields.insert(field_index, *field);
                doc.sheet.columns.insert(column_index, column);
                doc.sheet.next_field_id = doc.sheet.next_field_id.max(id.0 + 1);
                for (node, v) in values {
                    // Los elementos existen: el campo se quitó sin tocar el árbol.
                    doc.budget.set_extra(node, id, Some(v))?;
                }
                (Command::RemoveField { id }, Effect::default())
            }
            Command::CreateVersion(v) => {
                let id = if v.id.0 == 0 {
                    doc.versions.add(*v)?
                } else {
                    let id = v.id;
                    let at = doc.versions.len();
                    doc.versions.restore(at, *v)?;
                    id
                };
                (Command::DeleteVersion { id }, Effect::default())
            }
            Command::DeleteVersion { id } => {
                let (index, version) = doc.versions.remove(id)?;
                (Command::RestoreVersion { index, version: Box::new(version) }, Effect::default())
            }
            Command::RestoreVersion { index, version } => {
                let id = version.id;
                doc.versions.restore(index, *version)?;
                (Command::DeleteVersion { id }, Effect::default())
            }
            Command::RenameVersion { id, name, notes } => {
                let (old_name, old_notes) = doc.versions.rename(id, name, notes)?;
                (Command::RenameVersion { id, name: old_name, notes: old_notes }, Effect::default())
            }
            Command::FreezeVersion { id, frozen } => {
                let old = doc.versions.set_frozen(id, frozen)?;
                (Command::FreezeVersion { id, frozen: old }, Effect::default())
            }
            Command::ReplaceBudget(mut budget) => {
                // El presupuesto restaurado no reutiliza identificadores ya usados.
                budget.ensure_next_id(doc.budget.next_id())?;
                // Los valores personalizados de la versión deben existir en la hoja actual.
                for id in budget.ids() {
                    let n = budget.get(id).expect("id existente");
                    for fid in n.extra.keys() {
                        if doc.sheet.field(*fid).is_none() {
                            return Err(AppError::Invalid(format!(
                                "la versión usa el {fid}, que ya no existe en la obra"
                            )));
                        }
                    }
                }
                let removed: Vec<NodeId> = doc.budget.ids().collect();
                let old = std::mem::replace(&mut doc.budget, *budget);
                let created: Vec<NodeId> = doc.budget.ids().collect();
                (Command::ReplaceBudget(Box::new(old)), Effect { created, removed, ..Effect::default() })
            }
            Command::SetCurrencies { set, keep_amounts } => {
                let new = set.tidy();
                new.check_form(&doc.catalog.currencies)?;
                crate::cost_ops::check_currency_change(doc, &new, keep_amounts)?;
                let read = doc.catalog.prices_read_as(&new);
                let old = doc.catalog.set_currencies(new)?;
                (Command::RestoreCurrencies { set: Box::new(old), read }, Effect::default())
            }
            Command::RestoreCurrencies { set: new, read } => {
                // Lo que ya está guardado en una moneda no puede pasar a leerse en otra.
                if let Some(why) = doc.catalog.currencies_stay(&new, &read) {
                    let now = doc.catalog.currencies.clone();
                    let effect = Effect { notices: vec![why], ..Effect::default() };
                    return Ok((Command::RestoreCurrencies { set: Box::new(now), read: BTreeMap::new() }, effect));
                }
                let read = doc.catalog.prices_read_as(&new);
                let old = doc.catalog.restore_currencies(*new);
                (Command::RestoreCurrencies { set: Box::new(old), read }, Effect::default())
            }
            Command::SetCostFormula { kind, part, expression } => {
                check_cost_formula(part, &expression)?;
                let old = doc.catalog.formulas.set(kind, part, &expression)?.unwrap_or_default();
                (Command::RestoreCostFormula { kind, part, expression: old }, Effect::default())
            }
            Command::RestoreCostFormula { kind, part, expression } => {
                let old = doc.catalog.formulas.set(kind, part, &expression)?.unwrap_or_default();
                (Command::RestoreCostFormula { kind, part, expression: old }, Effect::default())
            }
            Command::SetResourceFormulas(new) => {
                let missing = DomainError::NotFound { what: "recursos", id: new.id.0 };
                let r = doc.catalog.resources.get(new.id).cloned().ok_or(missing)?;
                let r = Resource {
                    formula_national: new.national.trim().to_string(),
                    formula_foreign: new.foreign.trim().to_string(),
                    indices: new.indices,
                    ..r
                };
                set_resource(doc, r, PriceChange::Captured, new.updated.unwrap_or_else(Utc::now))?
            }
            Command::AddResource { resource, at } => {
                check_new_formulas(doc, &resource)?;
                let costing = neodapus_calc::costing(doc.info.rounding.strategy);
                let before = doc.catalog.state_of(ResourceId(doc.catalog.resources.next_id()));
                let id = doc.catalog.create_resource(*resource, at, costing)?;
                (Command::ReturnResource(Box::new(before)), Effect { resources: vec![id], ..Effect::default() })
            }
            Command::SetResource { resource, at, origin } => set_resource(doc, *resource, origin, at)?,
            Command::SetResourceStatus { id, status, at } => {
                let missing = DomainError::NotFound { what: "recursos", id: id.0 };
                let r = doc.catalog.resources.get(id).cloned().ok_or(missing)?;
                set_resource(doc, Resource { status, ..r }, PriceChange::Captured, at)?
            }
            Command::ConvertResource { id, kind, subkind, at } => {
                let costing = neodapus_calc::costing(doc.info.rounding.strategy);
                let before = doc.catalog.state_of(id);
                let meta = PriceMeta::new(PriceChange::Captured, at, costing);
                doc.catalog.convert_resource(id, kind, subkind, meta)?;
                (Command::ReturnResource(Box::new(before)), Effect { resources: vec![id], ..Effect::default() })
            }
            Command::SetResourceColumns { list, columns } => {
                let columns = doc.resource_columns.set(list, columns)?;
                (Command::SetResourceColumns { list, columns }, Effect::default())
            }
            Command::AddFamily { parent, name } => {
                let id = doc.catalog.families.add(parent, &name)?;
                (Command::UndoFamily { id }, Effect::default())
            }
            Command::SetFamily(f) => {
                let old = doc.catalog.families.update(*f)?;
                (Command::ReturnFamily(Box::new(old)), Effect::default())
            }
            Command::RemoveFamily { id } => {
                let old = doc.catalog.remove_family(id)?;
                (Command::ReturnFamily(Box::new(old)), Effect::default())
            }
            Command::ReturnFamily(f) => {
                let id = f.id;
                match doc.catalog.families.put_back((*f).clone()) {
                    Ok(Some(old)) => (Command::ReturnFamily(Box::new(old)), Effect::default()),
                    Ok(None) => (Command::RemoveFamily { id }, Effect::default()),
                    // Su lugar lo ocupa una que se quedó al deshacer (D‑196).
                    Err(e) => {
                        let state = doc.catalog.return_family_over(*f).map_err(|_| e)?;
                        let name = doc.catalog.families.label(Some(id));
                        let notices = vec![format!(
                            "La familia «{name}» regresó y se quedó con los recursos ya guardados que ocupaban su \
                             lugar."
                        )];
                        (Command::ReturnFamilies(Box::new(state)), Effect { notices, ..Effect::default() })
                    }
                }
            }
            Command::ReturnFamilies(state) => {
                (Command::ReturnFamilies(Box::new(doc.catalog.swap_families(*state))), Effect::default())
            }
            Command::UndoFamily { id } => {
                let f = doc.catalog.families.get(id).cloned();
                let f = f.ok_or(DomainError::NotFound { what: "familias", id })?;
                let mut effect = Effect::default();
                let used = doc.catalog.resources.all().iter().filter(|r| r.family == Some(id)).count();
                if used > 0 || doc.catalog.families.all().iter().any(|x| x.parent == Some(id)) {
                    let name = doc.catalog.families.label(Some(id));
                    effect.notices.push(format!("La familia «{name}» se queda: todavía la usa un recurso guardado."));
                } else {
                    doc.catalog.remove_family(id)?;
                }
                (Command::RedoFamily(Box::new(f)), effect)
            }
            Command::RedoFamily(f) => {
                let id = f.id;
                doc.catalog.families.put_back(*f)?;
                (Command::UndoFamily { id }, Effect::default())
            }
            Command::SetFamilies { items } => {
                // La selección se queda como estaba: clasificar no lleva a otro lado.
                let items = doc.catalog.set_families(items)?;
                (Command::SetFamilies { items }, Effect::default())
            }
            Command::SetPriceNote { resource, record, note } => {
                neodapus_domain::check_price_note(&note)?;
                return Command::ReturnPriceNote { resource, record, note: note.trim_end().to_string() }.apply(doc);
            }
            Command::ReturnPriceNote { resource, record, note } => {
                let note = set_price_note(doc, resource, record, note)?;
                let effect = Effect { resources: vec![resource], ..Effect::default() };
                (Command::ReturnPriceNote { resource, record, note }, effect)
            }
            Command::AddSupplier(s) => {
                let id = doc.catalog.add_supplier(*s)?;
                (Command::ReturnSupplier { id, state: None }, Effect { supplier: Some(id), ..Effect::default() })
            }
            Command::SetSupplier(s) => {
                let id = s.id;
                let old = doc.catalog.set_supplier(*s)?;
                (
                    Command::ReturnSupplier { id, state: Some(Box::new(old)) },
                    Effect { supplier: Some(id), ..Effect::default() },
                )
            }
            Command::RemoveSupplier { id } => {
                let old = doc.catalog.remove_supplier(id)?;
                (Command::ReturnSupplier { id, state: Some(Box::new(old)) }, Effect::default())
            }
            Command::ReturnSupplier { id, state } => {
                let now = doc.catalog.suppliers.get(id).cloned().map(Box::new);
                let notice = doc.catalog.return_supplier(id, state.map(|s| *s))?;
                let supplier = doc.catalog.suppliers.get(id).map(|s| s.id);
                let effect = Effect { supplier, notices: notice.into_iter().collect(), ..Effect::default() };
                (Command::ReturnSupplier { id, state: now }, effect)
            }
            Command::AddQuote { quote, lines } => {
                let lines = priced_lines(doc, lines)?;
                let id = doc.catalog.add_quote(*quote, lines)?;
                let none = QuoteState {
                    id,
                    quote: None,
                    lines: Vec::new(),
                    attachments: Vec::new(),
                    read_as: ReadAs::default(),
                };
                (Command::ReturnQuote(Box::new(none)), Effect { quote: Some(id), ..Effect::default() })
            }
            Command::SetQuote { quote, keep_amounts } => {
                change_quote(doc, quote.id, |c| c.set_quote(*quote, keep_amounts))?
            }
            Command::PutQuoteLines { quote, lines } => {
                let lines = priced_lines(doc, lines)?;
                change_quote(doc, quote, |c| c.put_quote_lines(quote, lines).map(drop))?
            }
            Command::RemoveQuoteLines { quote, ids } => {
                change_quote(doc, quote, |c| c.remove_quote_lines(quote, &ids))?
            }
            Command::VoidQuote { id } => {
                let priced: Vec<String> = crate::quotes::still_priced_by(&doc.catalog, id)
                    .into_iter()
                    .filter_map(|r| doc.catalog.resources.get(r).map(|r| format!("«{}»", r.code)))
                    .collect();
                let (inverse, mut effect) = change_quote(doc, id, |c| c.void_quote(id))?;
                if !priced.is_empty() {
                    let more = if priced.len() > 5 { "…" } else { "" };
                    let list = priced.iter().take(5).cloned().collect::<Vec<_>>().join(", ");
                    effect.notices.push(format!(
                        "{} recurso(s) conservan el precio que salió de esta cotización: {list}{more}.",
                        priced.len()
                    ));
                }
                (inverse, effect)
            }
            Command::RemoveQuote { id } => {
                let (inverse, _) = change_quote(doc, id, |c| c.remove_quote(id))?;
                (inverse, Effect::default())
            }
            Command::ReturnQuote(state) => {
                let id = state.id;
                let now = doc.catalog.quote_state(id);
                let notices = doc.catalog.return_quote(*state)?;
                let quote = doc.catalog.quotes.get(id).map(|q| q.id);
                let effect = Effect { quote, notices, ..Effect::default() };
                (Command::ReturnQuote(Box::new(now)), effect)
            }
            Command::ApplyQuotes { items, today, at } => {
                let label = format!("Aplicar {} precio(s) cotizado(s)", items.len());
                let (commands, resources, notices) = crate::quotes::apply(doc, items, today, at)?;
                let unchanged = commands.is_empty();
                (Command::Batch { label, commands }, Effect { resources, notices, unchanged, ..Effect::default() })
            }
            Command::ImportResources(import) => crate::transfer::apply(doc, *import)?,
            Command::UpdateResources(update) => crate::compare::apply(doc, *update)?,
            Command::MergeResources(m) => {
                let touched: Vec<ResourceId> = m.sources.iter().map(|s| s.expected.id).collect();
                let before = doc.catalog.merge_state(0, touched);
                let id = doc.catalog.merge_resources(&m)?;
                let effect = Effect { resources: vec![m.target.id], ..Effect::default() };
                (Command::ReturnMerge(Box::new(MergeState { id, ..before })), effect)
            }
            Command::AddCatalogField(f) => {
                let (_, state) = crate::catalog_fields::add(&mut doc.catalog, *f)?;
                (Command::ReturnCatalogFields(Box::new(state)), Effect::default())
            }
            Command::SetCatalogField { field, confirmed } => {
                let (state, notices) = crate::catalog_fields::change(&mut doc.catalog, *field, confirmed)?;
                let unchanged = state.fields.is_empty();
                (Command::ReturnCatalogFields(Box::new(state)), Effect { notices, unchanged, ..Effect::default() })
            }
            Command::RemoveCatalogField { id } => {
                let state = crate::catalog_fields::remove(&mut doc.catalog, id)?;
                (Command::ReturnCatalogFields(Box::new(state)), Effect::default())
            }
            Command::SetCatalogValues { items, at } => {
                let state = doc.catalog.set_values(items, at)?;
                let resources = state.updated.iter().map(|(id, _)| *id).collect();
                let unchanged = state.values.is_empty();
                (Command::ReturnCatalogFields(Box::new(state)), Effect { resources, unchanged, ..Effect::default() })
            }
            Command::ReturnCatalogFields(state) => {
                let resources = state.updated.iter().map(|(id, _)| *id).collect();
                let (now, notices) = doc.catalog.return_fields(*state)?;
                (Command::ReturnCatalogFields(Box::new(now)), Effect { resources, notices, ..Effect::default() })
            }
            Command::AddAttachments(items) => {
                (Command::ReturnAttachments(crate::attachments::add(&mut doc.catalog, items)?), Effect::default())
            }
            Command::RemoveAttachments { ids } => {
                (Command::ReturnAttachments(crate::attachments::remove(&mut doc.catalog, &ids)?), Effect::default())
            }
            Command::DescribeAttachment { id, text } => {
                let state = crate::attachments::describe(&mut doc.catalog, id, &text)?;
                let unchanged = state.is_empty();
                (Command::ReturnAttachments(state), Effect { unchanged, ..Effect::default() })
            }
            Command::ReturnAttachments(state) => {
                (Command::ReturnAttachments(crate::attachments::put_back(&mut doc.catalog, state)?), Effect::default())
            }
            Command::RevertMerge { id, at } => {
                let touched: Vec<ResourceId> =
                    doc.catalog.merges.get(id).into_iter().flat_map(|m| m.sources.iter().map(|s| s.resource)).collect();
                let before = doc.catalog.merge_state(id, touched.iter().copied());
                doc.catalog.revert_merge(id, at)?;
                (Command::ReturnMerge(Box::new(before)), Effect { resources: touched, ..Effect::default() })
            }
            Command::ReturnMerge(state) => {
                let resources = state.resources.iter().map(|x| x.id).collect();
                let (inverse, notice) = doc.catalog.return_merge(*state, Utc::now())?;
                let effect = Effect { resources, notices: notice.into_iter().collect(), ..Effect::default() };
                (Command::ReturnMerge(Box::new(inverse)), effect)
            }
            Command::RemoveResource { id } => {
                let before = doc.catalog.state_of(id);
                doc.catalog.remove_resource(id)?;
                (Command::ReturnResource(Box::new(before)), Effect::default())
            }
            Command::ReturnResource(mut state) => {
                let costing = neodapus_calc::costing(doc.info.rounding.strategy);
                let (id, before) = (state.id, doc.catalog.state_of(state.id));
                let kept = doc.catalog.keep_readings(&mut state);
                let returned = doc.catalog.return_to(*state, Utc::now(), costing)?;
                let mut effect = Effect { notices: kept.into_iter().collect(), ..Effect::default() };
                if let Some(r) = doc.catalog.resources.get(id) {
                    effect.resources.push(id);
                    if let Returned::Deactivated(why) = returned {
                        effect.notices.push(format!("El recurso «{}» quedó inactivo: {why}.", r.code));
                    }
                }
                (Command::ReturnResource(Box::new(before)), effect)
            }
        })
    }
}

/// Una fórmula de costo que se captura debe poder leerse; vacía es «sin fórmula».
fn check_cost_formula(part: CostPart, expression: &str) -> Result<(), AppError> {
    if expression.trim().is_empty() {
        return Ok(());
    }
    neodapus_calc::parse_cost_formula(part, expression)
        .map(drop)
        .map_err(|e| AppError::Invalid(format!("fórmula {}: {e}", part.key())))
}

/// Las fórmulas particulares nuevas o cambiadas se deben poder leer; las demás
/// reglas de la ficha las comprueba el dominio.
fn check_new_formulas(doc: &ProjectDocument, r: &Resource) -> Result<(), AppError> {
    let bad = crate::resources::formula_problems(&doc.catalog, r).into_iter().next();
    bad.map_or(Ok(()), |p| Err(AppError::Invalid(p.to_string())))
}

fn set_resource(
    doc: &mut ProjectDocument,
    r: Resource,
    origin: PriceChange,
    at: DateTime<Utc>,
) -> Result<(Command, Effect), AppError> {
    let id = r.id;
    let inverse = set_resource_from(doc, r, origin, at, None, "")?;
    Ok((inverse, Effect { resources: vec![id], ..Effect::default() }))
}

/// Cambia una ficha diciendo, si su precio cambia, de qué renglón de cotización salió.
pub(crate) fn set_resource_from(
    doc: &mut ProjectDocument,
    r: Resource,
    origin: PriceChange,
    at: DateTime<Utc>,
    quote_line: Option<u64>,
    note: &str,
) -> Result<Command, AppError> {
    check_new_formulas(doc, &r)?;
    let before = doc.catalog.state_of(r.id);
    let costing = neodapus_calc::costing(doc.info.rounding.strategy);
    doc.catalog.update_resource(r, PriceMeta { quote_line, note, ..PriceMeta::new(origin, at, costing) })?;
    Ok(Command::ReturnResource(Box::new(before)))
}

/// Renglones con su precio neto y su comparable recién calculados.
fn priced_lines(doc: &ProjectDocument, lines: Vec<QuoteLine>) -> Result<Vec<QuoteLine>, AppError> {
    let rounding = doc.info.rounding.strategy;
    lines.into_iter().map(|l| crate::quotes::priced(&doc.catalog, l, rounding)).collect()
}

/// Hace un cambio en una cotización y devuelve cómo regresarla entera.
fn change_quote(
    doc: &mut ProjectDocument,
    id: u64,
    f: impl FnOnce(&mut neodapus_domain::Catalog) -> Result<(), DomainError>,
) -> Result<(Command, Effect), AppError> {
    let before = doc.catalog.quote_state(id);
    f(&mut doc.catalog)?;
    Ok((Command::ReturnQuote(Box::new(before)), Effect { quote: Some(id), ..Effect::default() }))
}

/// Valida una configuración de hoja completa (estructura y fórmulas).
pub fn check_sheet(sheet: &SheetSettings) -> Result<(), AppError> {
    sheet.check()?;
    let problems = neodapus_calc::formula_problems(sheet);
    if !problems.is_empty() {
        return Err(AppError::Invalid(problems.join(" ")));
    }
    Ok(())
}

fn apply_wrap(
    doc: &mut ProjectDocument,
    parent: Option<NodeId>,
    index: usize,
    group: BudgetNode,
    members: Vec<NodeId>,
) -> Result<(Command, Effect), AppError> {
    let budget = &mut doc.budget;
    if members.is_empty() {
        return Err(AppError::Invalid("no hay elementos que agrupar".into()));
    }
    // Todos los miembros deben ser hermanos bajo `parent` y no repetirse.
    let mut places = Vec::with_capacity(members.len());
    for m in &members {
        let n = budget.get(*m).ok_or(neodapus_domain::DomainError::NodeNotFound(*m))?;
        if n.parent != parent {
            return Err(AppError::Invalid("solo se pueden agrupar elementos del mismo agrupador".into()));
        }
        if places.iter().any(|(x, _)| x == m) {
            return Err(AppError::Invalid("un elemento aparece dos veces".into()));
        }
        places.push((*m, budget.index_in_parent(*m).expect("existe")));
    }
    let snapshot = budget.clone();
    let gid = if group.id.0 == 0 {
        budget.insert(parent, Some(index), group)?
    } else {
        let id = group.id;
        budget.restore_subtree(RemovedSubtree { parent, index, nodes: vec![group] })?;
        id
    };
    for (i, m) in members.iter().enumerate() {
        if let Err(e) = budget.move_node(*m, Some(gid), i) {
            *budget = snapshot;
            return Err(e.into());
        }
    }
    // Para deshacer, las posiciones originales se aplican de menor a mayor.
    places.sort_by_key(|(_, i)| *i);
    Ok((Command::Unwrap { group: gid, places }, Effect { created: vec![gid], ..Effect::default() }))
}

fn apply_unwrap(
    doc: &mut ProjectDocument,
    group: NodeId,
    mut places: Vec<(NodeId, usize)>,
) -> Result<(Command, Effect), AppError> {
    let budget = &mut doc.budget;
    let g = budget.get(group).ok_or(neodapus_domain::DomainError::NodeNotFound(group))?;
    let parent = g.parent;
    let index = budget.index_in_parent(group).expect("existe");
    let members: Vec<NodeId> = g.children().to_vec();
    let mut expected: Vec<NodeId> = places.iter().map(|(m, _)| *m).collect();
    expected.sort();
    let mut actual = members.clone();
    actual.sort();
    if expected != actual {
        return Err(AppError::Invalid("el agrupador cambió de contenido; no se puede desagrupar".into()));
    }
    let snapshot = budget.clone();
    let result = (|| -> Result<RemovedSubtree, AppError> {
        // El agrupador pasa al final para no estorbar las posiciones originales.
        let end = budget.children_of(parent).len() - 1;
        budget.move_node(group, parent, end)?;
        places.sort_by_key(|(_, i)| *i);
        for (m, i) in &places {
            budget.move_node(*m, parent, *i)?;
        }
        Ok(budget.remove_subtree(group)?)
    })();
    match result {
        Ok(mut removed) => {
            let mut node = removed.nodes.remove(0);
            // `restore_subtree` exige que venga sin hijos (ya salieron todos).
            node = clear_children(node);
            Ok((
                Command::Wrap { parent, index, group: Box::new(node), members },
                Effect { removed: vec![group], ..Effect::default() },
            ))
        }
        Err(e) => {
            *budget = snapshot;
            Err(e)
        }
    }
}

/// Copia de un agrupador sin hijos.
fn clear_children(node: BudgetNode) -> BudgetNode {
    let mut fresh = BudgetNode::group(node.code.clone(), node.description.clone());
    fresh.id = node.id;
    fresh.notes = node.notes;
    fresh.extra = node.extra;
    fresh
}

/// Cambia la nota de un registro y devuelve la que tenía.
fn set_price_note(
    doc: &mut ProjectDocument,
    resource: ResourceId,
    record: usize,
    note: String,
) -> Result<String, AppError> {
    let missing = DomainError::NotFound { what: "historial de precios", id: resource.0 };
    let old = doc.catalog.prices.of(resource).and_then(|h| h.records().get(record)).ok_or(missing)?;
    let (id, old) = (old.id, old.note.clone());
    doc.catalog.prices.set_note(resource, id, &note)?;
    Ok(old)
}

#[cfg(test)]
mod tests {
    use super::*;
    use neodapus_domain::{Money, Quantity};
    use rust_decimal_macros::dec;

    fn doc_with_group() -> (ProjectDocument, NodeId) {
        let mut d = ProjectDocument::default();
        let g = d.budget.insert(None, None, BudgetNode::group("01", "g")).unwrap();
        (d, g)
    }

    #[test]
    fn insert_then_inverse_restores_state() {
        let (mut d, g) = doc_with_group();
        let before = d.clone();
        let node = BudgetNode::concept("01.01", "c", "m", Quantity(dec!(1)), Money(dec!(1)));
        let (inv, eff) = Command::Insert { parent: Some(g), index: None, node }.apply(&mut d).unwrap();
        assert_eq!(eff.created.len(), 1);
        let (redo, _) = inv.apply(&mut d).unwrap();
        assert_eq!(d.budget.preorder(), before.budget.preorder());
        // Rehacer recupera el mismo identificador.
        let (_, eff2) = redo.apply(&mut d).unwrap();
        assert_eq!(eff2.created, eff.created);
    }

    #[test]
    fn project_data_no_longer_touches_the_currencies() {
        let mut d = ProjectDocument::new(ProjectInfo::default());
        let currencies = d.catalog.currencies.clone();
        let mut info = d.info.clone();
        info.financial.secondary_currency = Some("USD".into());
        // Un tipo de cambio inválido de M1.1 no estorba: ya no se usa.
        info.financial.exchange_rate = dec!(0);
        info.city = "Salamanca".into();
        let (inverse, _) = Command::SetProjectInfo(Box::new(info)).apply(&mut d).unwrap();
        assert_eq!((d.info.city.as_str(), d.info.financial.exchange_rate), ("Salamanca", dec!(1)));
        assert_eq!(d.catalog.currencies, currencies);
        inverse.apply(&mut d).unwrap();
        assert_eq!(d, ProjectDocument::new(ProjectInfo::default()));
    }

    #[test]
    fn failing_batch_is_atomic() {
        let (mut d, g) = doc_with_group();
        let before = d.clone();
        let batch = Command::Batch {
            label: "lote".into(),
            commands: vec![
                Command::SetField { id: g, field: NodeField::Description, value: NodeValue::Text("nuevo".into()) },
                Command::Remove { id: NodeId(999) },
            ],
        };
        assert!(batch.apply(&mut d).is_err());
        assert_eq!(d, before);
    }

    fn shape(d: &ProjectDocument) -> Vec<(NodeId, Option<NodeId>, usize)> {
        d.budget
            .preorder()
            .into_iter()
            .map(|id| (id, d.budget.get(id).unwrap().parent, d.budget.index_in_parent(id).unwrap()))
            .collect()
    }

    #[test]
    fn wrap_and_unwrap_roundtrip_with_non_contiguous_members() {
        let mut d = ProjectDocument::default();
        let mut ids = Vec::new();
        for c in ["a", "m0", "b", "m1", "c"] {
            ids.push(
                d.budget.insert(None, None, BudgetNode::concept(c, c, "m", Quantity(dec!(1)), Money(dec!(1)))).unwrap(),
            );
        }
        let before = d.clone();
        let mut h = crate::history::History::new();
        let cmd = Command::Wrap {
            parent: None,
            index: 1,
            group: Box::new(BudgetNode::group("G", "Grupo")),
            members: vec![ids[1], ids[3]],
        };
        let eff = h.execute(cmd, &mut d).unwrap();
        let g = eff.created[0];
        assert_eq!(d.budget.roots(), &[ids[0], g, ids[2], ids[4]]);
        assert_eq!(d.budget.children_of(Some(g)), &[ids[1], ids[3]]);
        let after = shape(&d);
        h.undo(&mut d).unwrap();
        assert_eq!(shape(&d), shape(&before));
        h.redo(&mut d).unwrap();
        assert_eq!(shape(&d), after, "rehacer recupera el mismo agrupador");
        h.undo(&mut d).unwrap();
        assert_eq!(d.budget.preorder(), before.budget.preorder());
    }

    #[test]
    fn wrap_rejects_members_of_different_parents() {
        let (mut d, g) = doc_with_group();
        let c =
            d.budget.insert(Some(g), None, BudgetNode::concept("x", "x", "m", Quantity::ZERO, Money::ZERO)).unwrap();
        let before = d.clone();
        let cmd =
            Command::Wrap { parent: None, index: 0, group: Box::new(BudgetNode::group("", "n")), members: vec![g, c] };
        assert!(cmd.apply(&mut d).is_err());
        assert_eq!(d, before);
    }

    #[test]
    fn custom_fields_values_and_removal_undo() {
        use neodapus_domain::{ColumnKey, CustomFieldKind};
        let (mut d, g) = doc_with_group();
        let c =
            d.budget.insert(Some(g), None, BudgetNode::concept("x", "x", "m", Quantity::ZERO, Money::ZERO)).unwrap();
        let mut h = crate::history::History::new();
        let mut sheet = d.sheet.clone();
        let fid = sheet.allocate_field_id().unwrap();
        sheet.fields.push(CustomField { id: fid, name: "Peso".into(), kind: CustomFieldKind::Number { decimals: 2 } });
        sheet.columns.push(ColumnSpec { key: ColumnKey::Custom(fid), visible: true, width: None });
        h.execute(Command::SetSheet(Box::new(sheet)), &mut d).unwrap();
        // Tipo equivocado: se rechaza.
        assert!(
            h.execute(Command::SetExtra { id: c, field: fid, value: Some(FieldValue::Text("x".into())) }, &mut d)
                .is_err()
        );
        h.execute(Command::SetExtra { id: c, field: fid, value: Some(FieldValue::Number(dec!(4))) }, &mut d).unwrap();
        // Cambiar el campo a texto con valores numéricos capturados no se permite.
        let mut to_text = d.sheet.clone();
        to_text.fields[0].kind = CustomFieldKind::Text;
        assert!(h.execute(Command::SetSheet(Box::new(to_text)), &mut d).is_err());
        let with_value = d.clone();
        h.execute(Command::RemoveField { id: fid }, &mut d).unwrap();
        assert!(d.sheet.fields.is_empty() && d.budget.get(c).unwrap().extra.is_empty());
        h.undo(&mut d).unwrap();
        assert_eq!(d, with_value);
    }

    #[test]
    fn field_used_by_formula_cannot_be_removed() {
        use neodapus_domain::{ColumnKey, CustomFieldKind};
        let (mut d, _) = doc_with_group();
        let mut sheet = d.sheet.clone();
        let a = sheet.allocate_field_id().unwrap();
        let b = sheet.allocate_field_id().unwrap();
        sheet.fields.push(CustomField { id: a, name: "Peso".into(), kind: CustomFieldKind::Number { decimals: 2 } });
        sheet.fields.push(CustomField {
            id: b,
            name: "Total".into(),
            kind: CustomFieldKind::Formula { expression: "[Peso]*cantidad".into(), decimals: 2, sum_in_groups: true },
        });
        for f in [a, b] {
            sheet.columns.push(ColumnSpec { key: ColumnKey::Custom(f), visible: true, width: None });
        }
        Command::SetSheet(Box::new(sheet.clone())).apply(&mut d).unwrap();
        let err = Command::RemoveField { id: a }.apply(&mut d).unwrap_err();
        assert!(err.to_string().contains("fórmula"), "{err}");
        // Una fórmula con errores tampoco se acepta.
        sheet.fields[1].kind =
            CustomFieldKind::Formula { expression: "[Nada]".into(), decimals: 2, sum_in_groups: false };
        assert!(Command::SetSheet(Box::new(sheet)).apply(&mut d).is_err());
    }

    #[test]
    fn versions_create_freeze_delete_and_restore_budget() {
        use neodapus_domain::{RoundingPolicy, VersionKind};
        let (mut d, g) = doc_with_group();
        let mut h = crate::history::History::new();
        let v = BudgetVersion {
            id: VersionId(0),
            kind: VersionKind::Tender,
            name: "Concurso".into(),
            created: chrono::NaiveDate::from_ymd_opt(2027, 1, 1).unwrap().and_hms_opt(9, 0, 0).unwrap(),
            notes: String::new(),
            frozen: false,
            rounding: RoundingPolicy::default(),
            budget: d.budget.clone(),
        };
        h.execute(Command::CreateVersion(Box::new(v)), &mut d).unwrap();
        let vid = d.versions.all()[0].id;
        h.execute(Command::FreezeVersion { id: vid, frozen: true }, &mut d).unwrap();
        assert!(h.execute(Command::DeleteVersion { id: vid }, &mut d).is_err());
        // Se cambia el presupuesto y luego se restaura la versión.
        h.execute(Command::Remove { id: g }, &mut d).unwrap();
        assert!(d.budget.is_empty());
        let snap = d.versions.get(vid).unwrap().budget.clone();
        h.execute(Command::ReplaceBudget(Box::new(snap)), &mut d).unwrap();
        assert_eq!(d.budget.roots(), &[g]);
        h.undo(&mut d).unwrap();
        assert!(d.budget.is_empty());
        h.undo(&mut d).unwrap();
        h.undo(&mut d).unwrap();
        assert!(!d.versions.get(vid).unwrap().frozen);
        h.undo(&mut d).unwrap();
        assert!(d.versions.is_empty());
        h.redo(&mut d).unwrap();
        assert_eq!(d.versions.all()[0].id, vid, "rehacer conserva el identificador");
    }

    #[test]
    fn invalid_project_info_is_rejected() {
        let (mut d, _) = doc_with_group();
        let bad = ProjectInfo { name: String::new(), ..Default::default() };
        assert!(Command::SetProjectInfo(Box::new(bad)).apply(&mut d).is_err());
    }

    #[test]
    fn undo_restores_project_info_even_if_it_was_invalid() {
        // Obra abierta con datos que no pasan la validación (sin nombre).
        let (mut d, _) = doc_with_group();
        d.info.name.clear();
        let before = d.clone();
        let mut h = crate::history::History::new();
        let good = ProjectInfo { name: "Obra".into(), ..Default::default() };
        h.execute(Command::SetProjectInfo(Box::new(good)), &mut d).unwrap();
        assert_eq!(d.info.name, "Obra");
        h.undo(&mut d).unwrap();
        assert_eq!(d, before);
        h.redo(&mut d).unwrap();
        assert_eq!(d.info.name, "Obra");
    }
}
