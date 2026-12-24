//! Correcciones de la auditoría de M1.2.3 autorizadas por Antonio el 23/12/2026,
//! cada una con una obra de verdad: guardar, cerrar y volver a abrir.

use neodapus_app::resources::{CellField, Removal, ResourceForm, removal_plan, set_cell};
use neodapus_app::{Command, ProjectStore, Session};
use neodapus_domain::*;

use crate::SqliteStore;
use crate::testkit::*;
use ResourceKind as K;

fn form(kind: K, subkind: Option<ResourceSubkind>, code: &str, cost: &str) -> ResourceForm {
    let mut f = ResourceForm::for_new(kind, day(10));
    (f.code, f.description, f.unit, f.national) = (code.into(), code.into(), "pza".into(), cost.into());
    f.subkind = subkind;
    f
}

fn accept(s: &mut Session, f: &ResourceForm) -> Result<ResourceId, String> {
    let c = f.command(&s.doc().catalog, at(3), day(10)).map_err(|p| format!("{p:?}"))?.ok_or("sin cambios")?;
    s.execute(c).map(|e| e.resources[0]).map_err(|e| e.to_string())
}

fn cell(s: &mut Session, id: ResourceId, field: CellField, text: &str) -> Result<(), String> {
    let c = set_cell(&s.doc().catalog, id, field, text, at(4), day(11)).map_err(|e| e.to_string())?;
    s.execute(c.ok_or("sin cambios")?).map(drop).map_err(|e| e.to_string())
}

fn new() -> Session {
    Session::from_document(project(Catalog::default()), None)
}

#[test]
fn punto_1_un_costo_horario_se_da_de_alta_sin_costo() {
    accept(&mut new(), &form(K::Equipment, Some(ResourceSubkind::EquipmentHourly), "EQ", "")).unwrap();
}

#[test]
fn punto_2_la_fecha_escrita_sin_costo_no_se_descarta() {
    let mut f = form(K::Matrix, None, "M", "");
    f.date = "05/01/2027".into();
    let c = f.command(&Catalog::default(), at(3), day(10)).unwrap();
    assert!(format!("{c:?}").contains("2027-01-05"), "se perdió la fecha: {c:?}");
}

#[test]
fn punto_2_una_fecha_ilegible_sin_costo_se_reclama() {
    let mut f = form(K::Matrix, None, "M", "");
    f.date = "31/02/2027".into();
    assert!(f.command(&Catalog::default(), at(3), day(10)).is_err());
}

#[test]
fn punto_5_la_herramienta_tiene_el_factor_estandar() {
    assert!(ResourceSubkind::ALL.iter().any(|s| s.kind() == K::Tool && s.label() == "Estándar"));
}

#[test]
fn punto_5_el_equipo_tiene_propietario() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.neodapus");
    SqliteStore.save(&path, new().doc()).unwrap();
    let c = conn(&path);
    let n: i64 = c
        .query_row("SELECT count(*) FROM pragma_table_info('resource_equipment') WHERE name = 'owner'", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(n, 1);
}

#[test]
fn los_datos_del_equipo_cambian_en_un_recurso_ya_guardado() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.neodapus");
    let mut s = new();
    let mut f = form(K::Equipment, Some(ResourceSubkind::EquipmentHourly), "EQ", "");
    f.owner = "Rentas del Bajío".into();
    let id = accept(&mut s, &f).unwrap();
    s.save_as(&SqliteStore, &path).unwrap();
    // Cambiar cada dato, y después vaciarlos, siempre sobre el renglón que ya existe.
    for round in ["dos", ""] {
        let mut f = ResourceForm::for_edit(s.doc().catalog.resources.get(id).unwrap());
        for field in [&mut f.owner, &mut f.brand, &mut f.model, &mut f.plates, &mut f.serial, &mut f.country] {
            *field = round.into();
        }
        f.capacity = round.into();
        (f.useful_life, f.hours_used) =
            if round.is_empty() { ("".into(), "".into()) } else { ("900".into(), "7".into()) };
        f.ownership = (!round.is_empty()).then_some(Ownership::Rented);
        f.provenance = (!round.is_empty()).then_some(Provenance::Foreign);
        f.date = if round.is_empty() { String::new() } else { "02/01/2026".into() };
        accept(&mut s, &f).unwrap();
        s.save(&SqliteStore).unwrap();
        let back = SqliteStore.load(&path).unwrap();
        let (saved, shown) = (back.catalog.resources.get(id).unwrap(), s.doc().catalog.resources.get(id).unwrap());
        assert_eq!((saved, saved.date.is_some()), (shown, !round.is_empty()));
        assert!(format!("{saved:?}").contains(&format!("owner: {round:?}")));
    }
}

#[test]
fn punto_6_quitar_un_precio_se_admite_y_queda_en_el_historial() {
    let mut s = new();
    let id = accept(&mut s, &form(K::Matrix, None, "M", "10")).unwrap();
    cell(&mut s, id, CellField::National, "").unwrap();
    assert_eq!(s.doc().catalog.resources.get(id).unwrap().price, None);
    assert_eq!(s.doc().catalog.prices.of(id).unwrap().records().len(), 2);
}

#[test]
fn punto_6_pasar_a_porcentual_tambien_queda_en_el_historial() {
    let mut s = new();
    let id = accept(&mut s, &form(K::Tool, None, "H", "10")).unwrap();
    let mut f = ResourceForm::for_edit(s.doc().catalog.resources.get(id).unwrap());
    (f.unit, f.national) = ("%mo".into(), String::new());
    accept(&mut s, &f).unwrap();
    assert_eq!(s.doc().catalog.prices.of(id).unwrap().records().len(), 2);
}

#[test]
fn punto_8_el_primer_costo_capturado_despues_del_alta_no_impide_eliminar() {
    let mut s = new();
    let id = accept(&mut s, &form(K::Matrix, None, "M", "")).unwrap();
    cell(&mut s, id, CellField::National, "10").unwrap();
    assert_eq!(removal_plan(s.doc(), s.usage(), &[id]).items[0].outcome, Removal::Delete);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.neodapus");
    s.save_as(&SqliteStore, &path).unwrap();
    s.execute(Command::RemoveResource { id }).unwrap();
    s.save(&SqliteStore).unwrap();
}
