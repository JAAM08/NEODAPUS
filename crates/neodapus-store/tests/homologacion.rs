//! Homologar y revertir: los casos que intentan romperlo (`docs/PLAN_M1.2.7.md`, sección 8,
//! paso 1). Cada uno dice qué debe pasar.

mod copia_datos;
mod homologar_aparte;

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;

use chrono::{DateTime, NaiveDate, Utc};
use copia_datos::*;
use homologar_aparte::{File, cell, faults, links, text};
use neodapus_app::command::Command;
use neodapus_app::merge::{
    self, DateProof, Draft, DraftRow, MergeRow, NoProposal, Review, date_proof, proposed_target,
};
use neodapus_app::transfer::{self, Pick};
use neodapus_app::usage::{ResourceUse, SimulatedUsage, UseSite};
use neodapus_app::{ProjectDocument, Session};
use neodapus_domain::ResourceKind as K;
use neodapus_domain::*;
use neodapus_store::{SqliteLibraryStore, SqliteStore};
use rusqlite::Connection;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

const N: CostPart = CostPart::National;
const E: CostPart = CostPart::Foreign;

fn mxn(name: &str) -> Session {
    project(name, "MXN", ("MXN", dec!(1)), Some(("USD", dec!(0.05))))
}
fn mat(code: &str, unit: &str, national: i64) -> Resource {
    Resource { price: Some(price(Some(Decimal::from(national)), None, 10)), ..res(K::Material, code, unit) }
}
fn get(s: &Session, id: ResourceId) -> &Resource {
    s.doc().catalog.resources.get(id).unwrap()
}
fn status(s: &Session, id: ResourceId) -> (ResourceStatus, Option<ResourceId>) {
    (get(s, id).status, get(s, id).merged_into)
}
fn accept_all(ids: &[ResourceId]) -> BTreeSet<ResourceId> {
    ids.iter().copied().collect()
}

/// Por la vista previa, aceptando lo que falte.
fn merge_at(s: &mut Session, target: ResourceId, sources: &[ResourceId], at: DateTime<Utc>) -> Result<(), String> {
    let v = merge::preview(s.doc(), s.usage(), s.costs(), target, sources, day(300)).unwrap();
    let why = v.block.clone().or_else(|| v.rows.iter().find_map(|r| r.block.clone()));
    let cmd = v.command(&accept_all(sources), at).filter(|_| why.is_none()).ok_or(why.unwrap_or("nada".into()))?;
    s.execute(cmd).map(|_| ()).map_err(|e| e.to_string())
}
fn merged(s: &mut Session, target: ResourceId, sources: &[ResourceId]) -> Result<(), String> {
    merge_at(s, target, sources, now())
}
/// Armado a mano: el candado no puede estar solo en la vista previa.
fn by_hand(s: &mut Session, target: ResourceId, sources: &[ResourceId]) -> Result<(), String> {
    let item = |id: &ResourceId| MergeItem {
        expected: get(s, *id).clone(),
        missing_accepted: true,
        moved_uses: String::new(),
    };
    let sources = sources.iter().map(item).collect();
    let m = MergeRequest { target: get(s, target).clone(), sources, at: now() };
    s.execute(Command::MergeResources(Box::new(m))).map(|_| ()).map_err(|e| e.to_string())
}
/// Los dos caminos rechazan, con el mismo motivo, y nada cambia.
fn refused(s: &mut Session, target: ResourceId, source: ResourceId) -> String {
    let before = s.doc().clone();
    let a = merged(s, target, &[source]).unwrap_err();
    let b = by_hand(s, target, &[source]).unwrap_err();
    assert!(b.contains(&a), "vista previa: {a}; comando: {b}");
    assert_eq!(*s.doc(), before);
    a
}
fn revert(s: &mut Session, id: ResourceId) {
    let cmd = merge::revert_command(&s.doc().catalog, id, now()).unwrap();
    s.execute(cmd).unwrap();
}
fn dump(doc: &ProjectDocument) -> File {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("copia.neodapus");
    Session::from_document(doc.clone(), None).save_as(&SqliteStore, &p).unwrap();
    File::read(&p)
}
fn legacy(s: &Session, codes: &[(ResourceId, &str)]) -> Session {
    let mut doc = s.doc().clone();
    let mut all = doc.catalog.resources.all().to_vec();
    for r in &mut all {
        if let Some((_, code)) = codes.iter().find(|(id, _)| *id == r.id) {
            r.code = code.to_string();
        }
    }
    let marks = legacy_duplicates(all.iter().map(|r| (r.id, r.kind, r.code.as_str())));
    doc.catalog.resources = ResourceCatalog::from_stored(all, marks).unwrap();
    Session::from_document(doc, None)
}

#[test]
fn only_the_same_unit_and_kind_are_merged() {
    let mut s = mxn("Obra");
    for (i, (a, b, same)) in [
        ("m", "M", true),
        ("PZA", "pza", true),
        (" kg", "KG ", true),
        ("m2", "M2", true),
        ("m", "rollo", false),
        ("m", "ml", false),
        ("m2", "m", false),
        ("pza", "pieza", false),
    ]
    .into_iter()
    .enumerate()
    {
        let x = add(&mut s, mat(&format!("A{i}"), a, 1));
        let y = add(&mut s, mat(&format!("B{i}"), b, 2));
        if same {
            merged(&mut s, x, &[y]).unwrap_or_else(|e| panic!("{a} y {b}: {e}"));
            assert_eq!(status(&s, y), (ResourceStatus::Merged, Some(x)));
        } else {
            assert!(refused(&mut s, x, y).contains("las unidades son distintas"), "{a} y {b}");
        }
    }
    let same_code = add(&mut s, Resource { kind: K::Labor, ..mat("A0", "m", 1) });
    let a = s.doc().catalog.resources.find_code(K::Material, "A0").unwrap();
    assert!(refused(&mut s, a, same_code).contains("misma naturaleza"));
    assert!(by_hand(&mut s, a, &[a]).is_err(), "en sí mismo");
    // Con varios, los que no se pueden no detienen a los demás en la vista previa; un comando
    // que los traiga se rechaza entero.
    let (x, y, z) = (add(&mut s, mat("X", "m", 1)), add(&mut s, mat("Y", "m", 1)), add(&mut s, mat("Z", "rollo", 1)));
    let before = s.doc().clone();
    assert!(by_hand(&mut s, x, &[y, z]).is_err());
    assert_eq!(*s.doc(), before);
    let v = merge::preview(s.doc(), s.usage(), s.costs(), x, &[y, z], day(300)).unwrap();
    s.execute(v.command(&BTreeSet::new(), now()).unwrap()).unwrap();
    assert_eq!((status(&s, y).0, status(&s, z).0), (ResourceStatus::Merged, ResourceStatus::Active));
}

/// Pesos, dólares, $0.00 y sin precio, en el que se queda y en el sustituido.
#[test]
fn a_missing_part_is_accepted_one_by_one_and_no_price_changes() {
    type P = (Option<Decimal>, Option<Decimal>);
    let zero = Decimal::ZERO;
    let five = dec!(5);
    let mut all: Vec<Option<P>> = vec![None];
    for n in [None, Some(zero), Some(five)] {
        for e in [None, Some(zero), Some(five)] {
            if n.is_some() || e.is_some() {
                all.push(Some((n, e)));
            }
        }
    }
    let mut asked = 0;
    for target in &all {
        for source in &all {
            let mut s = mxn("Obra");
            let make = |code: &str, p: &Option<P>| Resource {
                price: p.map(|(n, e)| price(n, e, 10)),
                is_compound: p.is_none(),
                ..res(K::Material, code, "m")
            };
            let t = add(&mut s, make("T", target));
            let x = add(&mut s, make("X", source));
            let clean = add(&mut s, make("Y", target));
            let (tn, te) = target.unwrap_or_default();
            let (sn, se) = source.unwrap_or_default();
            // Escrito aquí: falta si uno lo tiene, aunque sea en cero, y el otro no.
            let mut lacks = Vec::new();
            if sn.is_some() && tn.is_none() {
                lacks.push(N);
            }
            if se.is_some() && te.is_none() {
                lacks.push(E);
            }
            let what = format!("{target:?} ← {source:?}");
            let v = merge::preview(s.doc(), s.usage(), s.costs(), t, &[x, clean], day(300)).unwrap();
            assert_eq!(v.rows[0].missing, lacks, "{what}");
            assert_eq!(v.rows[1].missing, [], "{what}");
            let zeroed: Vec<CostPart> = [(N, tn, sn), (E, te, se)]
                .into_iter()
                .filter(|(_, t, s)| *t == Some(zero) && *s == Some(five))
                .map(|(p, ..)| p)
                .collect();
            assert_eq!(v.rows[0].zeroed, zeroed, "{what}");
            let none = BTreeSet::new();
            assert_eq!(v.waiting(&none), usize::from(!lacks.is_empty()));
            assert_eq!(v.ready(&none).len(), if lacks.is_empty() { 2 } else { 1 }, "{what}");
            // Aceptar a otro no vale por este.
            assert_eq!(v.ready(&accept_all(&[clean])).len(), v.ready(&none).len(), "{what}");
            assert_eq!(v.ready(&accept_all(&[x])).len(), 2, "{what}");
            if !lacks.is_empty() {
                asked += 1;
                let Some(Command::MergeResources(mut m)) = v.command(&accept_all(&[x]), now()) else { panic!() };
                m.sources.iter_mut().for_each(|i| i.missing_accepted = false);
                let e = s.execute(Command::MergeResources(m)).unwrap_err().to_string();
                assert!(e.contains("le falta una parte del precio"), "{e}");
            }
            let before = dump(s.doc());
            merged(&mut s, t, &[x, clean]).unwrap();
            let touched = [x.0, clean.0].into();
            assert_eq!(faults(&before, &dump(s.doc()), &touched), Vec::<String>::new(), "{what}");
            revert(&mut s, x);
            assert_eq!(faults(&before, &dump(s.doc()), &touched), Vec::<String>::new(), "{what}");
        }
    }
    assert!(asked > 20, "{asked}");
}

#[test]
fn there_are_no_chains_by_any_path() {
    let mut s = mxn("Obra");
    let [a, b, c, d] = ["A", "B", "C", "D"].map(|x| add(&mut s, mat(x, "m", 1)));
    merged(&mut s, b, &[a]).unwrap();
    let why = refused(&mut s, c, b);
    assert!(why.contains("«B» sustituye a «A»") && why.contains("Primero revierta esa homologación"), "{why}");
    assert!(refused(&mut s, c, a).contains("«A» ya está homologado en «B»"));
    assert!(refused(&mut s, a, c).contains("ya está homologado"), "un sustituido no puede quedarse");
    merged(&mut s, b, &[c]).unwrap();
    assert_eq!(merge::reverts_with(&s.doc().catalog, a), [], "se hicieron por separado");
    let why = refused(&mut s, d, b);
    assert!(why.contains("«A», «C». Primero revierta esas homologaciones"), "{why}");
    // En el mismo comando tampoco: ni al derecho ni al revés.
    revert(&mut s, a);
    revert(&mut s, c);
    merged(&mut s, c, &[a, b]).unwrap();
    assert_eq!(merge::reverts_with(&s.doc().catalog, a), [b]);
    // Dos órdenes en un lote que juntas harían una cadena.
    revert(&mut s, a);
    let item =
        |s: &Session, id| MergeItem { expected: get(s, id).clone(), missing_accepted: true, moved_uses: String::new() };
    let one = |s: &Session, t, x| {
        Command::MergeResources(Box::new(MergeRequest {
            target: get(s, t).clone(),
            sources: vec![item(s, x)],
            at: now(),
        }))
    };
    let commands = vec![one(&s, b, a), one(&s, c, b)];
    let before = s.doc().clone();
    assert!(s.execute(Command::Batch { label: "Dos".into(), commands }).is_err());
    assert_eq!(s.doc().catalog.resources, before.catalog.resources);
    assert_eq!(s.doc().catalog.merges.all(), before.catalog.merges.all());
    // Lo que ya es una cadena en el papel no pasa la revisión del catálogo.
    let mut cat = s.doc().catalog.clone();
    let mut all = cat.resources.all().to_vec();
    (all[0].status, all[0].merged_into) = (ResourceStatus::Merged, Some(b));
    (all[1].status, all[1].merged_into) = (ResourceStatus::Merged, Some(c));
    cat.resources = ResourceCatalog::from_stored(all, BTreeSet::new()).unwrap();
    assert!(cat.check().unwrap_err().to_string().contains("no se admiten cadenas"));
}

/// Un archivo cambiado con otro programa.
#[test]
fn a_file_with_a_chain_or_mixed_units_is_not_opened() {
    let d = tempfile::tempdir().unwrap();
    let mut s = mxn("Obra");
    let [a, b, c] = ["A", "B", "C"].map(|x| add(&mut s, mat(x, "m", 1)));
    merged(&mut s, b, &[a]).unwrap();
    let file = d.path().join("buena.neodapus");
    s.save_as(&SqliteStore, &file).unwrap();
    let open = |sql: String| {
        let p = d.path().join("cambiada.neodapus");
        std::fs::copy(&file, &p).unwrap();
        tamper(&p, &sql);
        Session::open(&SqliteStore, &p).map(|_| ()).map_err(|e| e.to_string())
    };
    open("UPDATE app_meta SET value = value".into()).unwrap();
    let before = std::fs::read(&file).unwrap();
    // Dice en simple qué pasó, que el archivo sigue igual y qué hacer.
    let e = open(format!("UPDATE resource SET unit = 'rollo' WHERE id = {}", b.0)).unwrap_err();
    for part in [
        "sus homologaciones y sus recursos no coinciden: ",
        "se cambió con otro programa o con una versión anterior de NEODAPUS",
        "El archivo quedó como estaba: abra un respaldo",
    ] {
        assert!(e.contains(part), "{e}");
    }
    assert!(!e.contains("valor inválido") && !e.contains("inconsistente"), "{e}");
    assert_eq!(std::fs::read(&file).unwrap(), before);
    let chain = format!("UPDATE resource SET status = 'homologado', merged_into = {} WHERE id = {}", c.0, b.0);
    let e = open(chain).unwrap_err();
    assert!(e.contains("«A» está homologado en «B», que a su vez está homologado"), "{e}");
    let e = open(format!("UPDATE resource SET unit = 'rollo' WHERE id = {}", b.0)).unwrap_err();
    assert!(e.contains("las unidades son distintas"), "{e}");
    let e = open(format!("UPDATE resource SET kind = 'mano_obra' WHERE id = {}", b.0)).unwrap_err();
    assert!(e.contains("es de otra naturaleza"), "{e}");
    // El registro y el recurso no dicen lo mismo: ya no se podría revertir.
    let e = open("UPDATE merge_record SET reverted_at = '2026-12-27T00:00:00Z'".into()).unwrap_err();
    assert!(e.contains("«A» está homologado en «B» y no hay un registro vigente"), "{e}");
    let e = open(format!("UPDATE resource SET status = 'activo', merged_into = NULL WHERE id = {}", a.0)).unwrap_err();
    assert!(e.contains("el registro dice que «A» está homologado en «B», y el recurso no"), "{e}");
    let e = open(format!("UPDATE resource SET merged_into = {} WHERE id = {}", c.0, a.0)).unwrap_err();
    assert!(e.contains("el registro dice que «A»"), "{e}");
    // Dos registros vigentes del mismo recurso.
    let twice = "INSERT INTO merge_record SELECT 99, target_id, merged_at, NULL, note FROM merge_record;
        INSERT INTO merge_source SELECT 99, source_id, prev_status, moved_uses FROM merge_source;
        UPDATE app_meta SET value = '100' WHERE key = 'next_merge_id'";
    let e = open(twice.into()).unwrap_err();
    assert!(e.contains("«A» tiene dos registros vigentes de su homologación en «B»"), "{e}");
    for sql in ["SET merged_into = NULL", "SET status = 'activo'", "SET merged_into = id"] {
        assert!(open(format!("UPDATE resource {sql} WHERE id = {}", a.0)).is_err(), "{sql}");
    }
}

/// El rechazo dice si lo que se cambió con otro programa es una obra o una biblioteca. No se
/// guarda nada sobre el archivo, ni al abrirlo ni al guardar encima desde otra sesión.
#[test]
fn a_changed_project_and_a_changed_library_are_told_apart() {
    let d = tempfile::tempdir().unwrap();
    let mut s = mxn("Obra");
    let [a, b] = ["A", "B"].map(|x| add(&mut s, mat(x, "m", 1)));
    merged(&mut s, b, &[a]).unwrap();
    let (work, library) = (d.path().join("obra.neodapus"), d.path().join("maestra.neodapuslib"));
    s.save_as(&SqliteStore, &work).unwrap();
    as_library(&s, &library, "Maestra");
    let unit = format!("UPDATE resource SET unit = 'rollo' WHERE id = {}", b.0);
    // Este lo rechaza el registro mismo, no la comparación con los recursos.
    let itself = format!("UPDATE merge_record SET target_id = {}", a.0);
    for (path, own, other) in [(&work, "la obra", "la biblioteca"), (&library, "la biblioteca", "la obra")] {
        let is_library = *path == library;
        let open = || {
            if is_library {
                Session::open_library(&SqliteLibraryStore, path)
            } else {
                Session::open(&SqliteStore, path)
            }
        };
        let good = std::fs::read(path).unwrap();
        for sql in [&unit, &itself] {
            std::fs::write(path, &good).unwrap();
            // Ya estaba abierto, con un cambio sin guardar, cuando otro lo cambió y guardó.
            let mut before = open().unwrap();
            add(&mut before, mat("C", "m", 1));
            tamper(path, &format!("{sql}; UPDATE app_meta SET value = 'otra' WHERE key = 'save_token'"));
            let (bytes, content) = (std::fs::read(path).unwrap(), File::read(path));
            let e = open().map(|_| ()).unwrap_err().to_string();
            assert!(e.contains(&format!("Pasa si {own} se cambió con otro programa")), "{e}");
            assert!(!e.contains(other), "{e}");
            assert!(e.contains("El archivo quedó como estaba: abra un respaldo"), "{e}");
            assert_eq!(std::fs::read(path).unwrap(), bytes, "abrirlo no lo cambia");
            let saved = if is_library {
                before.save_library(&SqliteLibraryStore).map(|_| ())
            } else {
                before.save(&SqliteStore).map(|_| ())
            };
            let e = saved.unwrap_err().to_string();
            assert!(e.contains("otra sesión modificó este archivo") && e.contains("No se escribió nada"), "{e}");
            assert_eq!(File::read(path), content, "y no cambia nada");
        }
    }
}

/// Cambia un archivo como quien quita las protecciones y las vuelve a poner.
fn tamper(path: &Path, sql: &str) {
    let c = Connection::open(path).unwrap();
    c.pragma_update(None, "foreign_keys", false).unwrap();
    let mut q = c.prepare("SELECT name, sql FROM sqlite_master WHERE type = 'trigger'").unwrap();
    let all: Vec<(String, String)> =
        q.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
    for (name, _) in &all {
        c.execute_batch(&format!("DROP TRIGGER {name}")).unwrap();
    }
    c.execute_batch(sql).unwrap();
    for (_, sql) in &all {
        c.execute_batch(sql).unwrap();
    }
}

#[test]
fn what_changed_since_the_preview_stops_it() {
    let mut s = mxn("Obra");
    let [a, b] = ["A", "B"].map(|x| add(&mut s, mat(x, "m", 1)));
    let v = merge::preview(s.doc(), s.usage(), s.costs(), b, &[a], day(300)).unwrap();
    let cmd = v.command(&BTreeSet::new(), now()).unwrap();
    for id in [a, b] {
        for change in [
            &(|r: &mut Resource| r.description.push('!')) as &dyn Fn(&mut Resource),
            &|r| r.price = Some(price(Some(dec!(1)), None, 11)),
            &|r| r.code.push('2'),
            &|r| r.status = ResourceStatus::Inactive,
        ] {
            let mut r = get(&s, id).clone();
            change(&mut r);
            let set = Command::SetResource { resource: Box::new(r), at: now(), origin: PriceChange::Captured };
            s.execute(set).unwrap();
            let before = s.doc().clone();
            let e = s.execute(cmd.clone()).unwrap_err().to_string();
            assert!(e.contains("cambió mientras se veía"), "{e}");
            assert_eq!(*s.doc(), before);
            s.undo().unwrap();
        }
        s.execute(Command::RemoveResource { id }).unwrap();
        let e = s.execute(cmd.clone()).unwrap_err().to_string();
        assert!(e.contains("ya no existe"), "{e}");
        s.undo().unwrap();
    }
    s.execute(cmd.clone()).unwrap();
    // Otra vez, con la misma vista previa.
    assert!(s.execute(cmd).is_err());
}

#[test]
fn an_inactive_one_is_replaced_but_does_not_stay_and_returns_inactive() {
    let mut s = mxn("Obra");
    let [a, b, c] = ["A", "B", "C"].map(|x| add(&mut s, mat(x, "m", 1)));
    s.execute(Command::SetResourceStatus { id: a, status: ResourceStatus::Inactive, at: now() }).unwrap();
    assert!(refused(&mut s, a, b).contains("está inactivo"));
    let later = now() + chrono::Duration::hours(3);
    merge_at(&mut s, b, &[a, c], later).unwrap();
    assert_eq!(get(&s, a).updated, Some(later));
    let m = s.doc().catalog.merges.all()[0].clone();
    assert_eq!(m.note, "Claves al homologar: «A», «C» en «B»");
    revert(&mut s, a);
    assert_eq!(status(&s, a), (ResourceStatus::Inactive, None));
    assert_eq!(status(&s, c), (ResourceStatus::Active, None));
    let kept = &s.doc().catalog.merges.all()[0];
    assert_eq!((kept.reverted_at, &kept.note, kept.merged_at), (Some(now()), &m.note, later));
    // La clave original se sigue viendo aunque cambie.
    let r = Resource { code: "A-NUEVA".into(), ..get(&s, a).clone() };
    s.execute(Command::SetResource { resource: Box::new(r), at: now(), origin: PriceChange::Captured }).unwrap();
    assert!(s.doc().catalog.merges.of(a)[0].note.contains("«A»"));
    // Una revertida no se revierte otra vez.
    assert!(merge::revert_command(&s.doc().catalog, a, now()).is_none());
    assert!(s.execute(Command::RevertMerge { id: m.id, at: now() }).is_err());
}

/// Mientras sustituye a otros, su unidad no cambia (§8.6).
#[test]
fn the_unit_of_the_one_that_stays_is_fixed_until_reverted() {
    let mut s = mxn("Obra");
    let [a, b, c] = ["A", "B", "C"].map(|x| add(&mut s, mat(x, "m", 1)));
    merged(&mut s, c, &[a, b]).unwrap();
    let with = |s: &Session, unit: &str| {
        let mut r = get(s, c).clone();
        r.set_unit(unit);
        Command::SetResource { resource: Box::new(r), at: now(), origin: PriceChange::Captured }
    };
    let e = s.execute(with(&s, "rollo")).unwrap_err().to_string();
    assert!(e.contains("sustituye a «A» y 1 más; revierta la homologación"), "{e}");
    // Lo demás sí: clave, precio, descripción, estado y la misma unidad escrita distinto.
    s.execute(with(&s, "M")).unwrap();
    let r = Resource { code: "C2".into(), price: Some(price(Some(dec!(9)), None, 50)), ..get(&s, c).clone() };
    s.execute(Command::SetResource { resource: Box::new(r), at: now(), origin: PriceChange::Captured }).unwrap();
    s.execute(Command::SetResourceStatus { id: c, status: ResourceStatus::Inactive, at: now() }).unwrap();
    revert(&mut s, a);
    s.execute(with(&s, "rollo")).unwrap();
}

/// Un sustituido no se edita ni se elimina, y nada de lo suyo se pierde, ni con otro programa.
#[test]
fn nothing_related_to_a_merge_is_ever_deleted() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("obra.neodapus");
    let mut s = mxn("Obra");
    let [a, b, _] = ["A", "B", "C"].map(|x| add(&mut s, mat(x, "m", 1)));
    merged(&mut s, b, &[a]).unwrap();
    s.save_as(&SqliteStore, &path).unwrap();
    let outside = |reverted: bool| {
        let c = Connection::open(&path).unwrap();
        c.pragma_update(None, "foreign_keys", true).unwrap();
        let norm = rusqlite::functions::FunctionFlags::SQLITE_DETERMINISTIC;
        c.create_scalar_function("neodapus_norm", 1, norm, |x| Ok(norm_v1(&x.get::<String>(0)?))).unwrap();
        for id in [a, b] {
            assert!(c.execute("DELETE FROM resource WHERE id = ?1", [id.0 as i64]).is_err(), "{reverted}");
        }
        for sql in [
            "DELETE FROM merge_record",
            "DELETE FROM merge_source",
            "UPDATE merge_source SET prev_status = 'inactivo'",
            "UPDATE merge_record SET target_id = 3",
            "UPDATE merge_record SET reverted_at = NULL",
        ] {
            assert!(c.execute(sql, []).is_err(), "{sql}, revertida: {reverted}");
        }
    };
    let inside = |s: &mut Session| {
        for id in [a, b] {
            let before = s.doc().clone();
            assert!(s.execute(Command::RemoveResource { id }).is_err());
            assert_eq!(*s.doc(), before);
        }
    };
    let r = Resource { description: "otra".into(), ..get(&s, a).clone() };
    let e = s.execute(Command::SetResource { resource: Box::new(r), at: now(), origin: PriceChange::Captured });
    assert!(e.unwrap_err().to_string().contains("está homologado; no se edita"));
    let on = Command::SetResourceStatus { id: a, status: ResourceStatus::Active, at: now() };
    assert!(s.execute(on).is_err(), "no se reactiva sin revertir");
    outside(false);
    inside(&mut s);
    revert(&mut s, a);
    s.save(&SqliteStore).unwrap();
    outside(true);
    inside(&mut s);
    // Sí se desactivan.
    for id in [a, b] {
        s.execute(Command::SetResourceStatus { id, status: ResourceStatus::Inactive, at: now() }).unwrap();
    }
}

/// Deshacer y rehacer con guardados en medio, según RN‑54.
#[test]
fn what_is_saved_is_kept_when_undoing() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("obra.neodapus");
    let mut s = mxn("Obra");
    let [a, b] = ["A", "B"].map(|x| add(&mut s, mat(x, "m", 1)));
    s.save_as(&SqliteStore, &path).unwrap();
    let clean = s.doc().clone();
    let count = |s: &Session| {
        let all = s.doc().catalog.merges.all();
        (all.len(), all.iter().filter(|m| m.is_live()).count())
    };
    // Sin guardar: se va y regresa exacto.
    merged(&mut s, b, &[a]).unwrap();
    let done = s.doc().clone();
    s.undo().unwrap();
    assert_eq!(s.doc().catalog.resources, clean.catalog.resources);
    assert_eq!(count(&s), (0, 0));
    s.redo().unwrap();
    assert_eq!(*s.doc(), done);
    // Guardada: deshacer la revierte y su registro queda.
    s.save(&SqliteStore).unwrap();
    let (_, effect) = s.undo().unwrap();
    assert!(effect.notices[0].contains("se conserva"), "{:?}", effect.notices);
    assert_eq!(count(&s), (1, 0));
    assert_eq!(s.doc().catalog.resources, clean.catalog.resources);
    // Rehacer antes de guardar esa reversión: es la misma homologación.
    s.redo().unwrap();
    assert_eq!(*s.doc(), done);
    s.undo().unwrap();
    s.save(&SqliteStore).unwrap();
    // Con la reversión guardada, rehacer hace una nueva.
    let (_, effect) = s.redo().unwrap();
    assert!(effect.notices[0].contains("registro nuevo"), "{:?}", effect.notices);
    assert_eq!(count(&s), (2, 1));
    assert_eq!(status(&s, a), (ResourceStatus::Merged, Some(b)));
    // Y deshacerla sin guardar la quita sin dejar rastro, sin tocar la primera.
    s.undo().unwrap();
    assert_eq!((count(&s), status(&s, a)), ((1, 0), (ResourceStatus::Active, None)));
    s.redo().unwrap();
    s.save(&SqliteStore).unwrap();
    // Revertir, guardar y deshacer la reversión: también es nueva.
    revert(&mut s, a);
    s.save(&SqliteStore).unwrap();
    s.undo().unwrap();
    assert_eq!(count(&s), (3, 1));
    // Todo hasta el principio: las guardadas quedan revertidas y ninguna suelta. Fue la falla
    // que encontró el segundo cálculo el 27 de diciembre.
    while s.undo().is_ok() {}
    assert_eq!(count(&s).1, 0);
    s.save(&SqliteStore).unwrap();
    assert_eq!(links(&File::read(&path)).len(), 0);
    let doc = s.doc().clone();
    assert_eq!(*Session::open(&SqliteStore, &path).unwrap().doc(), doc);
}

/// A en B, se revierte, y después A y B en C.
#[test]
fn after_reverting_both_can_go_to_another() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("obra.neodapus");
    for save in [false, true] {
        let mut s = mxn("Obra");
        let [a, b, c] = ["A", "B", "C"].map(|x| add(&mut s, mat(x, "m", 1)));
        s.save_as(&SqliteStore, &path).unwrap();
        let keep = |s: &mut Session| {
            if save {
                s.save(&SqliteStore).unwrap();
            }
        };
        merged(&mut s, b, &[a]).unwrap();
        keep(&mut s);
        revert(&mut s, a);
        keep(&mut s);
        merged(&mut s, c, &[a, b]).unwrap();
        keep(&mut s);
        assert_eq!(links(&dump(s.doc())), [(a.0, c.0), (b.0, c.0)].into());
        for _ in 0..2 {
            for expected in [vec![], vec![(a.0, b.0)], vec![]] {
                s.undo().unwrap();
                assert_eq!(links(&dump(s.doc())), expected.into_iter().collect());
            }
            for expected in [vec![(a.0, b.0)], vec![], vec![(a.0, c.0), (b.0, c.0)]] {
                s.redo().unwrap();
                assert_eq!(links(&dump(s.doc())), expected.into_iter().collect());
            }
            keep(&mut s);
        }
        s.save(&SqliteStore).unwrap();
        assert_eq!(*Session::open(&SqliteStore, &path).unwrap().doc(), *s.doc());
    }
}

fn used(site: UseSite, quantity: Decimal) -> ResourceUse {
    ResourceUse { quantity: Some(Quantity(quantity)), ..ResourceUse::at(site) }
}

/// Los usos de la obra se mueven y regresan; los de una versión, nunca.
#[test]
fn uses_move_with_the_merge_and_come_back() {
    let d = tempfile::tempdir().unwrap();
    let mut s = mxn("Obra");
    let (a, b) = (add(&mut s, mat("A", "m", 10)), add(&mut s, mat("B", "m", 12)));
    let (n1, n2, v) = (
        UseSite::ConceptMatrix { node: NodeId(1) },
        UseSite::ConceptMatrix { node: NodeId(2) },
        UseSite::Version { version: VersionId(1) },
    );
    let mut sim = SimulatedUsage::default();
    sim.0.insert(a, vec![used(n1, dec!(3)), used(v, dec!(3))]);
    sim.0.insert(b, vec![used(n2, dec!(5))]);
    let sim = Arc::new(sim);
    s.set_usage(sim.clone());
    let sites = |s: &Session, id| s.usage().uses(s.doc(), id).iter().map(|u| u.site).collect::<Vec<_>>();
    let view = merge::preview(s.doc(), s.usage(), s.costs(), b, &[a], day(300)).unwrap();
    assert_eq!(view.rows[0].uses.iter().map(|u| u.site).collect::<Vec<_>>(), [n1]);
    // 3 de 10 pasan a 3 de 12.
    assert_eq!(view.effect(&BTreeSet::new()), Some(Money(dec!(6))));
    assert_eq!(
        (view.rows[0].uses[0].before, view.rows[0].uses[0].after),
        (Some(Money(dec!(30))), Some(Money(dec!(36))))
    );
    merged(&mut s, b, &[a]).unwrap();
    assert_eq!((sites(&s, a), sites(&s, b)), (vec![v], vec![n1, n2]));
    assert_eq!(s.doc().catalog.merges.all()[0].sources[0].moved_uses, "[{\"concepto\":1}]");
    let path = d.path().join("obra.neodapus");
    s.save_as(&SqliteStore, &path).unwrap();
    let mut s = Session::open(&SqliteStore, &path).unwrap();
    s.set_usage(sim.clone());
    assert_eq!(sites(&s, b), [n1, n2]);
    revert(&mut s, a);
    assert_eq!((sites(&s, a), sites(&s, b)), (vec![n1, v], vec![n2]));
    s.undo().unwrap();
    assert_eq!(sites(&s, b), [n1, n2]);
    // Sin usos, sin efecto.
    s.set_usage(Arc::new(neodapus_app::usage::NoUsage));
    revert(&mut s, a);
    let view = merge::preview(s.doc(), s.usage(), s.costs(), b, &[a], day(300)).unwrap();
    assert_eq!(view.effect(&BTreeSet::new()), Some(Money(Decimal::ZERO)));
}

/// Una matriz que contiene al otro, directo o a través de otras, daría una vuelta sin fin.
#[test]
fn a_matrix_is_not_merged_with_what_it_contains() {
    let mut s = mxn("Obra");
    let matrix = |code: &str| Resource { price: None, ..res(K::Matrix, code, "m") };
    let [a, b, c, d] = ["A", "B", "C", "D"].map(|x| add(&mut s, matrix(x)));
    let inside = |m| vec![used(UseSite::MatrixComponent { matrix: m }, dec!(1))];
    // A está en B, B en C. D no tiene que ver.
    let sim = SimulatedUsage([(a, inside(b)), (b, inside(c))].into());
    s.set_usage(Arc::new(sim));
    for (t, x) in [(b, a), (a, b), (c, a), (a, c)] {
        assert!(refused(&mut s, t, x).contains("contiene a"), "{t:?} {x:?}");
        // Se dice desde la vista previa, no hasta terminar.
        let v = merge::preview(s.doc(), s.usage(), s.costs(), t, &[x], day(300)).unwrap();
        assert!(v.rows[0].block.as_ref().is_some_and(|b| b.contains("contiene a")), "{t:?} {x:?}");
    }
    // Entre dos sustituidos también.
    let before = s.doc().clone();
    assert!(by_hand(&mut s, d, &[a, c]).unwrap_err().contains("contiene a"));
    assert_eq!(*s.doc(), before);
    merged(&mut s, d, &[a]).unwrap();
    // Ahora D está en B.
    let why = refused(&mut s, d, c);
    assert!(why.contains("«C» contiene a «D»"), "{why}");
    let why = by_hand(&mut s, c, &[d]).unwrap_err();
    assert!(why.contains("«C» contiene a «D»"), "{why}");
}

fn proof(s: &Session, id: ResourceId) -> DateProof {
    date_proof(&s.doc().catalog, get(s, id))
}
fn capture(s: &mut Session, id: ResourceId, d: u64, amount: i64) {
    let r = Resource { price: Some(price(Some(Decimal::from(amount)), None, d)), ..get(s, id).clone() };
    s.execute(Command::SetResource { resource: Box::new(r), at: now(), origin: PriceChange::Captured }).unwrap();
}

/// Precisión 2 y decisión F: lo importado enseña su fecha pero no cuenta.
#[test]
fn an_imported_date_never_counts_as_recent() {
    let d = tempfile::tempdir().unwrap();
    let today = 359;
    for (n, date) in [("vieja", 5), ("de hoy", today), ("futura", 364)] {
        let mut other = mxn("Otra");
        add(&mut other, Resource { price: Some(price(Some(dec!(7)), None, date)), ..mat("X", "m", 7) });
        let lib = as_library(&other, &d.path().join(format!("l{date}.neodapuslib")), "Maestra");
        let obra = as_project(&mut other, &d.path().join(format!("o{date}.neodapus")));
        for (from, linked) in [(&lib, true), (&lib, false), (&obra, false)] {
            // Copiado, y solo su precio.
            let mut s = mxn("Obra");
            let here = add(&mut s, mat("AQUI", "m", 3));
            let picks = [Pick::new(0, from.id("X"))];
            let cmd = transfer::command(s.doc(), linked, &[from.source()], &picks, true, now()).unwrap();
            s.execute(cmd).unwrap();
            let x = s.doc().catalog.resources.find_code(K::Material, "X").unwrap();
            assert_eq!(get(&s, x).origin.is_some(), linked);
            assert_eq!(proof(&s, x), DateProof::Imported, "{n}, con liga {linked}");
            assert_eq!(proof(&s, here), DateProof::Usable);
            assert_eq!(proposed_target(&s.doc().catalog, &[here, x]), Some(here), "{n}");
            // Solo importados: elige el usuario.
            assert_eq!(proposed_target(&s.doc().catalog, &[x]), None);
            // Después se captura aquí otro: ese sí cuenta. Y deshacerlo lo regresa.
            capture(&mut s, x, 200, 8);
            assert_eq!(proof(&s, x), DateProof::Usable);
            assert_eq!(proposed_target(&s.doc().catalog, &[here, x]), Some(x));
            s.undo().unwrap();
            assert_eq!(proof(&s, x), DateProof::Imported);
            // Capturar otro importe con la misma fecha importada no la comprueba.
            capture(&mut s, x, date, 9);
            assert_eq!(proof(&s, x), DateProof::Imported, "{n}");
            // Guardar y abrir no cambia nada de esto.
            let p = d.path().join("vuelta.neodapus");
            s.save_as(&SqliteStore, &p).unwrap();
            assert_eq!(proof(&Session::open(&SqliteStore, &p).unwrap(), x), DateProof::Imported);

            let mut s = mxn("Obra");
            let x = add(&mut s, mat("X", "m", 3));
            let mut pick = Pick::new(0, from.id("X"));
            pick.update_price = true;
            let cmd = transfer::command(s.doc(), linked, &[from.source()], &[pick], true, now()).unwrap();
            s.execute(cmd).unwrap();
            assert_eq!(get(&s, x).cost_date(), Some(day(date)));
            assert_eq!(proof(&s, x), DateProof::Imported, "solo su precio, {n}");
        }
    }
}

/// Obras de M1.1: con fecha, sin fecha, y con la del mismo día en que se abren.
#[test]
fn dates_from_an_old_project_say_only_what_can_be_known() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("vieja.neodapus");
    std::fs::copy("tests/datos/esquema-4.neodapus", &p).unwrap();
    let today = chrono::Local::now().date_naive();
    let ids: Vec<(i64, Option<String>)> = {
        let c = Connection::open(&p).unwrap();
        // Uno con la fecha de hoy, escrita en M1.1.
        c.execute(
            "UPDATE resource SET cost_date = ?1 WHERE id = (SELECT min(id) FROM resource WHERE cost_date IS NOT NULL)",
            [today.to_string()],
        )
        .unwrap();
        let mut q = c.prepare("SELECT id, cost_date FROM resource").unwrap();
        q.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect()
    };
    let mut s = Session::open(&SqliteStore, &p).unwrap();
    let mut seen = BTreeSet::new();
    let mut check = |s: &Session| {
        for (id, date) in &ids {
            let r = get(s, ResourceId(*id as u64));
            if r.price.is_none() {
                continue;
            }
            let expected = match date {
                None => DateProof::AutoSet,
                Some(x) if *x == today.to_string() => DateProof::Unproven,
                Some(_) => DateProof::Usable,
            };
            seen.insert(format!("{expected:?}"));
            assert_eq!(proof(s, r.id), expected, "{}", r.code);
            assert_eq!(date_proof(&s.doc().catalog, r).note().is_none(), expected == DateProof::Usable);
        }
    };
    check(&s);
    // Ninguna sin comprobar se propone, aunque su fecha sea la más reciente.
    let c = &s.doc().catalog;
    let of = |want: DateProof| {
        c.resources
            .all()
            .iter()
            .filter(|r| r.status == ResourceStatus::Active && date_proof(c, r) == want)
            .map(|r| r.id)
            .collect::<Vec<_>>()
    };
    let (sure, auto, same_day) = (of(DateProof::Usable), of(DateProof::AutoSet), of(DateProof::Unproven));
    assert_eq!(proposed_target(c, &[sure[0], auto[0], same_day[0]]), Some(sure[0]));
    assert_eq!(proposed_target(c, &[auto[0], same_day[0]]), None);
    s.save(&SqliteStore).unwrap();
    check(&Session::open(&SqliteStore, &p).unwrap());
    // Cambiar el importe y dejar la fecha que puso el programa no la comprueba.
    let id = auto[0];
    let auto_date = get(&s, id).cost_date().unwrap();
    let r = Resource {
        price: Some(CapturedPrice { date: auto_date, ..price(Some(dec!(1.5)), None, 0) }),
        ..get(&s, id).clone()
    };
    s.execute(Command::SetResource { resource: Box::new(r), at: now(), origin: PriceChange::Captured }).unwrap();
    assert!(!proof(&s, id).counts());
    assert_eq!(seen.len(), 3, "{seen:?}");
}

/// Alrededor de la medianoche y en otra zona horaria: se admite un día antes y uno después.
#[test]
fn the_day_of_the_update_is_compared_with_a_margin() {
    let mut s = mxn("Obra");
    let id = add(&mut s, mat("A", "m", 1));
    let base = s.doc().catalog.clone();
    let on = NaiveDate::from_ymd_opt(2026, 12, 20).unwrap();
    for (dated, offset, expected) in [
        (false, 0, DateProof::AutoSet),
        (false, 1, DateProof::AutoSet),
        (false, -1, DateProof::AutoSet),
        (true, 0, DateProof::Unproven),
        (true, 1, DateProof::Unproven),
        (true, -1, DateProof::Unproven),
        (false, 2, DateProof::Usable),
        (true, -2, DateProof::Usable),
        (true, 400, DateProof::Usable),
    ] {
        let mut c = base.clone();
        let mut r = c.resources.get(id).unwrap().clone();
        r.price = Some(CapturedPrice { date: on, ..r.price.unwrap() });
        r.date = dated.then_some(on);
        c.resources.replace(r).unwrap();
        let mut x = c.prices.all().next().unwrap().clone();
        x.origin = PriceChange::Migration;
        x.recorded_at = (on + chrono::Duration::days(offset)).and_hms_opt(5, 0, 0).unwrap().and_utc();
        x.price.as_mut().unwrap().captured.date = on;
        c.prices = PriceBook::from_stored(vec![x]).unwrap();
        assert_eq!(date_proof(&c, c.resources.get(id).unwrap()), expected, "{dated} {offset}");
    }
}

/// Lo que el archivo no permite identificar cuenta con su fecha, y nunca se dice comprobado
/// (decisión final 1).
#[test]
fn a_price_without_a_trace_shows_its_date_and_claims_nothing() {
    let mut s = mxn("Obra");
    let [a, b] = ["A", "B"].map(|x| add(&mut s, mat(x, "m", 1)));
    for (origin, d) in [(PriceChange::Pasted, 60), (PriceChange::Bulk, 70)] {
        let r = Resource { price: Some(price(Some(dec!(4)), None, d)), ..get(&s, a).clone() };
        s.execute(Command::SetResource { resource: Box::new(r), at: now(), origin }).unwrap();
        assert_eq!((proof(&s, a), proof(&s, a).note()), (DateProof::Usable, None));
    }
    assert_eq!(proposed_target(&s.doc().catalog, &[a, b]), Some(a));
    // Empate: elige el usuario.
    capture(&mut s, b, 70, 4);
    assert_eq!(proposed_target(&s.doc().catalog, &[a, b]), None);
    // El inactivo no se propone.
    s.execute(Command::SetResourceStatus { id: a, status: ResourceStatus::Inactive, at: now() }).unwrap();
    assert_eq!(proposed_target(&s.doc().catalog, &[a, b]), Some(b));
    for p in [DateProof::NoPrice, DateProof::Usable, DateProof::AutoSet, DateProof::Imported, DateProof::Unproven] {
        assert!(!p.note().unwrap_or_default().contains("comprobada"), "{p:?}");
    }
}

/// Precisión 3: a quién lleva la clave de un sustituido.
#[test]
fn a_code_leads_to_one_or_to_none() {
    let mut s = mxn("Obra");
    let [a, b, c, d] = ["A", "B", "C", "D"].map(|x| add(&mut s, mat(x, "m", 1)));
    let owner = |s: &Session, code: &str| s.doc().catalog.code_owner(K::Material, code);
    let one = |id, own| CodeOwner::One { id, own };
    assert_eq!((owner(&s, "A"), owner(&s, "Z")), (one(a, true), CodeOwner::Free));
    assert_eq!(s.doc().catalog.code_owner(K::Labor, "A"), CodeOwner::Free);
    merged(&mut s, b, &[a]).unwrap();
    assert_eq!((owner(&s, "a"), owner(&s, "B")), (one(b, false), one(b, true)));
    // Cambiar la clave del que se queda, o desactivarlo, no cambia a quién lleva.
    let r = Resource { code: "B-NUEVA".into(), ..get(&s, b).clone() };
    s.execute(Command::SetResource { resource: Box::new(r), at: now(), origin: PriceChange::Captured }).unwrap();
    s.execute(Command::SetResourceStatus { id: b, status: ResourceStatus::Inactive, at: now() }).unwrap();
    assert_eq!((owner(&s, "A"), owner(&s, "B")), (one(b, false), CodeOwner::Free));
    s.undo().unwrap();
    s.undo().unwrap();
    s.undo().unwrap();
    assert_eq!(owner(&s, "A"), one(a, true), "al deshacer deja de llevar");
    merged(&mut s, b, &[a]).unwrap();
    revert(&mut s, a);
    assert_eq!(owner(&s, "A"), one(a, true));

    // Claves repetidas desde M1.1: A y B se llaman «001».
    let two = legacy(&s, &[(a, "001"), (b, "001")]);
    assert_eq!(owner(&two, "001"), CodeOwner::Several(vec![a, b]));
    for (t, x) in [(a, b), (b, a)] {
        let mut s = legacy(&two, &[]);
        merged(&mut s, t, &[x]).unwrap();
        assert_eq!(owner(&s, "001"), one(t, true), "es también su propia clave");
        dump(s.doc());
    }
    // Tres: una en otro de los tres, y las tres en uno solo.
    let three = legacy(&s, &[(a, "001"), (b, "001"), (c, "001")]);
    let mut s = legacy(&three, &[]);
    merged(&mut s, b, &[a]).unwrap();
    assert_eq!(owner(&s, "001"), CodeOwner::Several(vec![b, c]));
    merged(&mut s, b, &[c]).unwrap();
    assert_eq!(owner(&s, "001"), one(b, true));
    // Todas en uno de otra clave.
    let mut s = legacy(&three, &[]);
    merged(&mut s, d, &[a, b, c]).unwrap();
    assert_eq!(owner(&s, "001"), one(d, false));
    // Dos en destinos distintos.
    let mut s = legacy(&s, &[]);
    revert(&mut s, a);
    let two = legacy(&s, &[(c, "OTRA")]);
    let mut s = legacy(&two, &[]);
    merged(&mut s, d, &[a]).unwrap();
    merged(&mut s, c, &[b]).unwrap();
    assert_eq!(owner(&s, "001"), CodeOwner::Several(vec![c, d]));
}

/// En una biblioteca igual que en una obra, y sin tocar las obras ya copiadas.
#[test]
fn a_library_merges_too() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("maestra.neodapuslib");
    let mut base = mxn("Base");
    let [a, b] = ["A", "B"].map(|x| add(&mut base, mat(x, "m", 1)));
    as_library(&base, &path, "Maestra");
    let mut l = Session::open_library(&SqliteLibraryStore, &path).unwrap();
    let before = File::read(&path);
    merged(&mut l, b, &[a]).unwrap();
    l.save_library(&SqliteLibraryStore).unwrap();
    let after = File::read(&path);
    assert_eq!(faults(&before, &after, &[a.0].into()), Vec::<String>::new());
    assert_eq!(links(&after), [(a.0, b.0)].into());
    let mut l = Session::open_library(&SqliteLibraryStore, &path).unwrap();
    revert(&mut l, a);
    l.save_library(&SqliteLibraryStore).unwrap();
    let end = File::read(&path);
    assert_eq!(links(&end).len(), 0);
    let kept: Vec<_> = end.table("merge_record").iter().map(|m| cell(m, "reverted_at").is_some()).collect();
    assert_eq!(kept, [true]);
    // Todo regresó, salvo la hora y el registro.
    let blank = |f: &File| {
        let rows = f.table("resource").iter().cloned();
        rows.map(|mut r| (r.insert("updated".into(), None), r).1).collect::<Vec<_>>()
    };
    assert_eq!(blank(&end), blank(&before));
}

/// Otra sesión guardó antes: no se escribe nada.
#[test]
fn another_session_is_not_overwritten() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("obra.neodapus");
    let mut one = mxn("Obra");
    let [a, b, c] = ["A", "B", "C"].map(|x| add(&mut one, mat(x, "m", 1)));
    one.save_as(&SqliteStore, &path).unwrap();
    let mut two = Session::open(&SqliteStore, &path).unwrap();
    merged(&mut one, b, &[a]).unwrap();
    one.save(&SqliteStore).unwrap();
    let file = File::read(&path);
    merged(&mut two, c, &[a]).unwrap();
    let e = two.save(&SqliteStore).unwrap_err().to_string();
    assert!(e.contains("otra sesión modificó este archivo"), "{e}");
    assert_eq!(File::read(&path), file);
}

/// El sustituido conserva su ficha, su liga, su historial y su cotización.
#[test]
fn everything_of_the_replaced_one_stays_with_it() {
    let d = tempfile::tempdir().unwrap();
    let mut other = mxn("Otra");
    add(&mut other, mat("A", "m", 7));
    let lib = as_library(&other, &d.path().join("l.neodapuslib"), "Maestra");
    let mut s = mxn("Obra");
    let cmd = transfer::command(s.doc(), true, &[lib.source()], &[lib.pick("A")], true, now()).unwrap();
    s.execute(cmd).unwrap();
    let a = s.doc().catalog.resources.find_code(K::Material, "A").unwrap();
    let b = add(&mut s, mat("B", "m", 9));
    capture(&mut s, a, 100, 8);
    let supplier = supplier(&mut s, "Proveedor");
    let q = Quote {
        id: 0,
        supplier,
        date: day(110),
        valid_until: None,
        folio: String::new(),
        currency: N,
        default_tax_mode: TaxMode::Without,
        default_tax_rate: None,
        voided: false,
        notes: String::new(),
    };
    let quote = s.execute(Command::AddQuote { quote: Box::new(q), lines: vec![] }).unwrap().quote.unwrap();
    let line = QuoteLine {
        id: 0,
        quote: 0,
        resource: a,
        sort_index: 0,
        supplier_description: String::new(),
        quoted_unit: "m".into(),
        original_price: Money(dec!(6)),
        tax_mode: TaxMode::Without,
        tax_rate: None,
        unit_factor: dec!(1),
        net_price: None,
        comparable_price: None,
    };
    s.execute(Command::PutQuoteLines { quote, lines: vec![line] }).unwrap();
    let before = dump(s.doc());
    let view = merge::preview(s.doc(), s.usage(), s.costs(), b, &[a], day(120)).unwrap();
    assert_eq!(view.rows[0].offers, 1, "se avisa cuántas cotizaciones dejan de verse");
    merged(&mut s, b, &[a]).unwrap();
    let after = dump(s.doc());
    assert_eq!(faults(&before, &after, &[a.0].into()), Vec::<String>::new());
    assert!(get(&s, a).origin.is_some() && s.doc().catalog.prices.of(a).unwrap().records().len() == 2);
    assert_eq!(after.table("quote_line").len(), 1);
    // Su cotización no se aplica mientras esté sustituido.
    let line = s.doc().catalog.quote_lines.all()[0].id;
    let rows = neodapus_app::quotes::preview_apply(s.doc(), &[(line, None)], day(120));
    assert!(rows[0].problem.is_some());
    assert_eq!(text(after.resource(a.0), "status"), "homologado");
}

// ---------------------------------------------------------------- la ventana de homologar

fn review(s: &Session, d: &Draft) -> Option<Review> {
    d.review(s.doc(), s.usage(), s.costs(), day(300))
}
fn line(r: &Review, id: ResourceId) -> &DraftRow {
    r.rows.iter().find(|x| x.merge.resource.id == id).unwrap()
}

/// Lo que se pierde se acepta recurso por recurso, y solo frente a ese que se conserva.
#[test]
fn what_is_lost_is_accepted_one_by_one() {
    let mut s = mxn("Obra");
    // Un compuesto puede no tener precio todavía.
    let aux = |code: &str, n| Resource { is_compound: true, ..mat(code, "m", n) };
    let both = |code: &str, d| Resource { price: Some(price(Some(dec!(10)), Some(dec!(2.30)), d)), ..aux(code, 0) };
    let zero = |p: Option<Decimal>, e, d| Some(price(p, e, d));
    let only = add(&mut s, aux("SOLO", 9));
    let [a, b] = ["A", "B"].map(|c| add(&mut s, both(c, 5)));
    let none = add(&mut s, Resource { price: None, ..aux("NADA", 0) });
    let blank = add(&mut s, Resource { price: zero(Some(Decimal::ZERO), Some(dec!(1)), 4), ..aux("CERO", 0) });
    let mut d = Draft::new([only, a, b, none], true);
    d.choose(Some(only));
    let r = review(&s, &d).unwrap();
    assert_eq!(line(&r, a).merge.missing, [E]);
    assert!(line(&r, a).waits() && line(&r, b).waits() && line(&r, none).acts());
    // El que no se acepta no se sustituye; los demás sí, y se dice cuáles quedan fuera.
    let sources = |c: Option<Command>| match c {
        Some(Command::MergeResources(m)) => m.sources.iter().map(|x| x.expected.id).collect(),
        _ => Vec::new(),
    };
    let out = |r: &Review| r.left_out().iter().map(|x| x.merge.resource.id).collect::<Vec<_>>();
    assert_eq!((sources(d.command(&r, now())), out(&r)), (vec![none], vec![a, b]));
    d.include(none, false);
    assert_eq!(d.command(&review(&s, &d).unwrap(), now()), None, "sin ninguno aceptado no hay nada que hacer");
    d.include(none, true);
    d.accept(a, true);
    let r = review(&s, &d).unwrap();
    assert!(line(&r, a).acts() && line(&r, b).waits());
    assert_eq!((sources(d.command(&r, now())), out(&r)), (vec![a, none], vec![b]), "aceptar uno no acepta el otro");
    // Al desmarcarlo ya no espera respuesta; al marcarlo otra vez, se vuelve a preguntar.
    d.include(b, false);
    let r = review(&s, &d).unwrap();
    assert!(!line(&r, b).included && !line(&r, b).waits());
    let ready = d.command(&r, now()).unwrap();
    d.include(a, false);
    d.include(a, true);
    assert!(line(&review(&s, &d).unwrap(), a).waits());
    // Elegir otro que se conserve y regresar olvida lo aceptado.
    d.accept(a, true);
    d.choose(Some(only));
    assert!(line(&review(&s, &d).unwrap(), a).acts(), "elegir el mismo no cambia nada");
    d.choose(Some(b));
    d.choose(Some(only));
    assert!(line(&review(&s, &d).unwrap(), a).waits());
    // Sin precio en ninguna parte se pierde todo; el cero escrito solo se avisa.
    d.choose(Some(none));
    d.include(only, true);
    assert_eq!(line(&review(&s, &d).unwrap(), a).merge.missing, [N, E]);
    let mut z = Draft::new([blank, a], true);
    z.choose(Some(blank));
    let r = review(&s, &z).unwrap();
    assert_eq!((line(&r, a).merge.missing.len(), line(&r, a).merge.zeroed.clone()), (0, vec![N]));
    assert!(z.command(&r, now()).is_some());
    // Lo que se confirma es lo revisado, en un solo paso.
    let before = s.doc().clone();
    s.execute(ready).unwrap();
    assert_eq!([a, none, b].map(|x| status(&s, x).1), [Some(only), Some(only), None]);
    s.undo().unwrap();
    assert_eq!(s.doc().catalog.resources, before.catalog.resources);
}

/// Los que solo se parecen empiezan sin marcar, y los que no se pueden no detienen a los demás.
#[test]
fn only_what_is_marked_is_replaced() {
    let mut s = mxn("Obra");
    let [a, b, c] = ["A", "B", "C"].map(|x| add(&mut s, mat(x, "m", 1)));
    // Además tiene dólares, que los otros no: como no se puede, tampoco espera respuesta.
    let roll = Resource { price: Some(price(Some(dec!(1)), Some(dec!(2)), 1)), ..mat("R", "rollo", 1) };
    let roll = add(&mut s, roll);
    capture(&mut s, b, 40, 2);
    let mut d = Draft::new([a, b, c, roll, a], false);
    assert_eq!(d.items(), [a, b, c, roll]);
    assert_eq!(d.propose(&s.doc().catalog), Ok(b));
    let r = review(&s, &d).unwrap();
    assert!(r.preview.rows.is_empty() && r.rows.len() == 3 && d.command(&r, now()).is_none());
    assert!(line(&r, roll).merge.block.as_ref().unwrap().contains("unidades"));
    d.include(a, true);
    d.include(roll, true);
    let r = review(&s, &d).unwrap();
    assert!(
        line(&r, a).acts()
            && !line(&r, c).included
            && !line(&r, c).acts()
            && !line(&r, roll).acts()
            && !line(&r, roll).waits()
    );
    s.execute(d.command(&r, now()).unwrap()).unwrap();
    assert_eq!([a, b, c, roll].map(|x| status(&s, x).0 == ResourceStatus::Merged), [true, false, false, false]);
    // Con dos matrices, que una contenga a la otra solo importa si las dos están marcadas.
    let matrix = |code: &str| Resource { price: None, ..res(K::Matrix, code, "m") };
    let [x, y, z] = ["X", "Y", "Z"].map(|m| add(&mut s, matrix(m)));
    let inside = vec![used(UseSite::MatrixComponent { matrix: y }, dec!(1))];
    s.set_usage(Arc::new(SimulatedUsage([(x, inside)].into())));
    let mut d = Draft::new([x, y, z], false);
    d.choose(Some(z));
    d.include(x, true);
    assert!(line(&review(&s, &d).unwrap(), x).acts());
    d.include(y, true);
    assert!(line(&review(&s, &d).unwrap(), x).merge.block.as_ref().unwrap().contains("contiene a"));
}

/// Cuál se propone, y por qué a veces ninguno.
#[test]
fn the_proposal_says_why_there_is_none() {
    let mut s = mxn("Obra");
    let aux = |code: &str, n| Resource { is_compound: true, ..mat(code, "m", n) };
    let [a, b, off] = ["A", "B", "C"].map(|x| add(&mut s, aux(x, 1)));
    let none = add(&mut s, Resource { price: None, ..aux("N", 0) });
    capture(&mut s, off, 90, 5);
    s.execute(Command::SetResourceStatus { id: off, status: ResourceStatus::Inactive, at: now() }).unwrap();
    let c = |s: &Session| s.doc().catalog.clone();
    let mut d = Draft::new([a, b, off, none], true);
    assert_eq!(d.propose(&c(&s)), Err(NoProposal::Tie), "el inactivo no se propone aunque sea el más reciente");
    assert_eq!(d.target(), None);
    assert!(review(&s, &d).is_none());
    assert!(d.target_block(&c(&s), off).unwrap().contains("inactivo"));
    capture(&mut s, a, 50, 7);
    assert_eq!(d.propose(&c(&s)), Ok(a));
    assert_eq!(Draft::new([none, off], true).propose(&c(&s)), Err(NoProposal::NoDate));
    // Aunque se elija a mano, un inactivo no se puede quedar.
    d.choose(Some(off));
    let r = review(&s, &d).unwrap();
    assert!(r.preview.block.is_some() && d.command(&r, now()).is_none());
}

/// Reemplazar por otro: el que se quita nunca se queda, y se propone el otro.
#[test]
fn replacing_moves_everything_to_the_other_one() {
    let mut s = mxn("Obra");
    let [a, b, c] = ["A", "B", "C"].map(|x| add(&mut s, mat(x, "m", 10)));
    capture(&mut s, a, 80, 30);
    let site = UseSite::ConceptMatrix { node: NodeId(1) };
    s.set_usage(Arc::new(SimulatedUsage([(a, vec![used(site, dec!(2))])].into())));
    let mut d = Draft::replacing(&[a]);
    d.toggle(a);
    assert!(d.holds(a), "no se puede quitar el que se reemplaza");
    assert!(d.target_block(&s.doc().catalog, a).is_some());
    d.choose(Some(a));
    d.toggle(b);
    assert_eq!(d.command(&review(&s, &d).unwrap(), now()), None);
    assert_eq!(d.propose(&s.doc().catalog), Ok(b), "aunque el otro sea más reciente");
    let r = review(&s, &d).unwrap();
    assert_eq!(d.effect(&r), Some(Money(dec!(-40))));
    // Quitar el que se conserva deja la elección pendiente.
    d.toggle(b);
    assert_eq!((d.target(), d.items()), (None, &[a][..]));
    d.toggle(c);
    d.propose(&s.doc().catalog).unwrap();
    let r = review(&s, &d).unwrap();
    s.execute(d.command(&r, now()).unwrap()).unwrap();
    assert_eq!(status(&s, a).1, Some(c));
    assert_eq!(s.usage().uses(s.doc(), c).len(), 1);
    // El otro ya se eligió: no hace falta que su fecha cuente.
    let none = add(&mut s, Resource { price: None, is_compound: true, ..mat("N", "m", 0) });
    let mut d = Draft::replacing(&[b]);
    d.toggle(none);
    assert_eq!(d.propose(&s.doc().catalog), Ok(none));
}

/// Al eliminar varios, solo se reemplazan los que están en uso.
#[test]
fn only_what_is_used_needs_replacing() {
    let mut s = mxn("Obra");
    let [a, b, c] = ["A", "B", "C"].map(|x| add(&mut s, mat(x, "m", 1)));
    let site = UseSite::ConceptMatrix { node: NodeId(1) };
    s.set_usage(Arc::new(SimulatedUsage([(b, vec![used(site, dec!(1))])].into())));
    let plan = neodapus_app::resources::removal_plan(s.doc(), s.usage(), &[a, b, c]);
    assert_eq!(plan.blocked(), [b]);
}

/// La obra cambia con la ventana abierta: lo revisado ya no se puede confirmar.
#[test]
fn a_change_meanwhile_stops_what_was_reviewed() {
    let mut s = mxn("Obra");
    let [a, b, c] = ["A", "B", "C"].map(|x| add(&mut s, mat(x, "m", 1)));
    capture(&mut s, a, 50, 4);
    let mut d = Draft::new([a, b, c], true);
    d.propose(&s.doc().catalog).unwrap();
    let old = d.command(&review(&s, &d).unwrap(), now()).unwrap();
    for id in [a, b] {
        capture(&mut s, id, 60, 9);
        let before = s.doc().clone();
        assert!(s.execute(old.clone()).is_err());
        assert_eq!(*s.doc(), before);
        s.undo().unwrap();
    }
    s.execute(Command::RemoveResource { id: b }).unwrap();
    let before = s.doc().clone();
    assert!(s.execute(old).is_err());
    assert_eq!(*s.doc(), before);
    assert!(d.prune(&s.doc().catalog) && !d.prune(&s.doc().catalog));
    assert_eq!((d.items(), d.target()), (&[a, c][..], Some(a)));
    let r = review(&s, &d).unwrap();
    s.execute(d.command(&r, now()).unwrap()).unwrap();
    // El que se conservaba se fue: hay que elegir otro.
    let mut s2 = mxn("Otra");
    let [x, y] = ["X", "Y"].map(|n| add(&mut s2, mat(n, "m", 1)));
    let mut d = Draft::new([x, y], true);
    d.choose(Some(x));
    s2.execute(Command::RemoveResource { id: x }).unwrap();
    assert!(d.prune(&s2.doc().catalog));
    assert_eq!(d.target(), None);
}

/// Lo que se ve antes de revertir es lo que pasa.
#[test]
fn reverting_shows_everything_that_comes_back() {
    let mut s = mxn("Obra");
    let [a, b, c, other] = ["A", "B", "C", "D"].map(|x| add(&mut s, mat(x, "m", 10)));
    capture(&mut s, c, 50, 16);
    s.execute(Command::SetResourceStatus { id: b, status: ResourceStatus::Inactive, at: now() }).unwrap();
    let node = |n| UseSite::ConceptMatrix { node: NodeId(n) };
    let old = used(UseSite::Version { version: VersionId(1) }, dec!(9));
    let sim =
        [(a, vec![used(node(1), dec!(2)), old]), (b, vec![used(node(2), dec!(1))]), (c, vec![used(node(3), dec!(5))])];
    s.set_usage(Arc::new(SimulatedUsage(sim.into())));
    merged(&mut s, c, &[a, b]).unwrap();
    merged(&mut s, c, &[other]).unwrap();
    let v = |s: &Session, id| merge::revert_preview(s.doc(), s.usage(), s.costs(), id);
    assert!(v(&s, c).is_none(), "del que se quedó no: es de uno de los sustituidos");
    let p = v(&s, b).unwrap();
    assert_eq!((p.target.id, p.rows.iter().map(|r| r.resource.id).collect::<Vec<_>>()), (c, vec![a, b]));
    assert_eq!([p.rows[0].back_to, p.rows[1].back_to], [ResourceStatus::Active, ResourceStatus::Inactive]);
    let sites: Vec<Vec<UseSite>> = p.rows.iter().map(|r| r.uses.iter().map(|u| u.site).collect()).collect();
    assert_eq!(sites, [vec![node(1)], vec![node(2)]]);
    // 3 a 16 regresan a 10.
    assert_eq!(p.effect(), Some(Money(dec!(-18))));
    s.execute(Command::RevertMerge { id: p.id, at: now() }).unwrap();
    assert_eq!(
        [a, b, other].map(|x| status(&s, x).0),
        [ResourceStatus::Active, ResourceStatus::Inactive, ResourceStatus::Merged]
    );
    assert!(v(&s, a).is_none() && v(&s, other).is_some());
}

/// El importe que se enseña no esconde decimales, y «sin precio» no es cero.
#[test]
fn a_price_is_shown_whole() {
    use neodapus_app::compare::exact_price;
    let s = mxn("Obra");
    let (set, r) = (&s.doc().catalog.currencies, &s.doc().info.rounding);
    let show = |n, e| exact_price(Some(&price(n, e, 0)), set, r);
    assert_eq!(show(Some(dec!(1234.5)), None), "$1,234.50 MXN");
    assert_eq!(show(Some(dec!(0.123456)), Some(dec!(2.3))), "$0.123456 MXN + US$2.30 USD");
    assert_eq!(show(Some(Decimal::ZERO), None), "$0.00 MXN");
    assert_eq!(exact_price(None, set, r), "sin precio");
}

/// Una nota con texto antes, o en minúsculas, sigue diciendo de dónde llegó el precio.
#[test]
fn an_edited_note_still_says_where_the_price_came_from() {
    let d = tempfile::tempdir().unwrap();
    let mut other = mxn("Otra");
    add(&mut other, Resource { price: Some(price(Some(dec!(7)), None, 340)), ..mat("X", "m", 7) });
    let o = as_project(&mut other, &d.path().join("otra.neodapus"));
    let mut s = mxn("Obra");
    let here = add(&mut s, mat("AQUI", "m", 3));
    s.execute(transfer::command(s.doc(), false, &[o.source()], &[o.pick("X")], true, now()).unwrap()).unwrap();
    let x = s.doc().catalog.resources.find_code(K::Material, "X").unwrap();
    let mut with = |note: &str| {
        s.execute(Command::SetPriceNote { resource: x, record: 0, note: note.into() }).unwrap();
        proof(&s, x)
    };
    for note in [
        "Copiado de la obra «Otra» (revisado)",
        "Revisado. Copiado de la obra «Otra»",
        " copiado de la obra Otra",
        "OJO: COPIADO DE LA BIBLIOTECA «L»",
        "Revisado. Precio de la biblioteca «L»",
    ] {
        assert_eq!(with(note), DateProof::Imported, "{note}");
    }
    for note in ["", "Precio de la obra pasada", "Cotizado para la obra"] {
        assert_eq!(with(note), DateProof::Usable, "{note}");
    }
    with("Revisado. Copiado de la obra «Otra»");
    assert_eq!(proposed_target(&s.doc().catalog, &[here, x]), Some(here));
}

/// Cada renglón dice lo que trae, sin elegirlo: el que queda en cero, la medida distinta, la
/// fecha sin comprobar y lo que se deja de contar.
#[test]
fn each_row_says_what_to_look_at() {
    let mut s = mxn("Obra");
    let cable = |code: &str, gauge: &str, n, d| Resource {
        description: format!("Cable de cobre con aislamiento THW-LS 75 grados 600 V calibre {gauge}"),
        price: Some(price(Some(n), None, d)),
        ..mat(code, "m", 0)
    };
    let [a, b, c, z] = [
        cable("A", "14", dec!(5), 40),
        cable("B", "12", dec!(6), 30),
        Resource { is_compound: true, price: None, ..cable("C", "14", dec!(1), 1) },
        cable("Z", "14", dec!(0), 50),
    ]
    .map(|r| add(&mut s, r));
    let mut d = Draft::new([a, b, c, z], true);
    d.propose(&s.doc().catalog).unwrap();
    assert_eq!(d.target(), Some(z), "el más reciente");
    let r = review(&s, &d).unwrap();
    let told = |r: &Review, id| -> Vec<(String, bool)> {
        line(r, id).merge.notices().into_iter().map(|n| (n.text, n.serious)).collect()
    };
    let zero = ("Su costo nacional quedaría en cero".to_string(), true);
    let gauge = ("Medidas: calibre 12, y se conserva calibre 14".to_string(), true);
    assert_eq!(told(&r, a), vec![zero.clone()]);
    let words = ("Otras palabras: 12, y se conserva 14".to_string(), false);
    assert_eq!(told(&r, b), [zero, gauge.clone(), words]);
    assert!(line(&r, b).merge.differs() && !line(&r, a).merge.differs());
    assert_eq!(told(&r, c), [("Compuesto: Sí, y se conserva No".to_string(), true)]);
    // Al elegir otro, los avisos son frente a ese.
    d.choose(Some(a));
    let r = review(&s, &d).unwrap();
    assert_eq!((told(&r, z), told(&r, b)[0].clone()), (vec![], gauge));
    // Una parte que se perdería, y un dato que no se puede comprobar.
    let usd =
        add(&mut s, Resource { price: Some(price(Some(dec!(3)), Some(dec!(2)), 9)), ..cable("USD", "14", dec!(0), 1) });
    let at = now();
    let fix = Resource { price: Some(price(Some(dec!(4)), None, 45)), ..get(&s, b).clone() };
    s.execute(Command::SetResource { resource: Box::new(fix), at, origin: PriceChange::Correction }).unwrap();
    d.toggle(usd);
    let r = review(&s, &d).unwrap();
    assert_eq!(told(&r, usd), [("El que se conserva no tiene costo extranjero".to_string(), true)]);
    assert!(told(&r, b).contains(&("Fecha sin comprobar".to_string(), true)));
}

/// Los datos de la ficha y las cotizaciones: cuáles son importantes y cuáles solo se mencionan.
#[test]
fn each_row_tells_the_card_and_the_quotes_apart() {
    let mut s = mxn("Obra");
    let card = |code: &str, brand: &str, country: &str| {
        let mut r = mat(code, "m", 5);
        r.description = "Contacto dúplex".into();
        r.data = KindData::Material(MaterialData {
            brand: brand.into(),
            country: country.into(),
            ..MaterialData::default()
        });
        r
    };
    let [t, brand, none, country, one, two] = [
        card("T", "Viakon", "México"),
        card("MARCA", "Condumex", "México"),
        card("SIN", "", "México"),
        card("PAIS", "Viakon", "Canadá"),
        card("UNA", "Viakon", "México"),
        card("DOS", "Viakon", "México"),
    ]
    .map(|r| add(&mut s, r));
    let [p, q] = ["P", "Q"].map(|x| supplier(&mut s, x));
    for (p, x) in [(p, one), (p, two), (q, two)] {
        quote_line(&mut s, p, x, "m");
    }
    let v = merge::preview(s.doc(), s.usage(), s.costs(), t, &[brand, none, country, one, two], day(341)).unwrap();
    let told: Vec<Vec<(String, bool)>> =
        v.rows.iter().map(|r| r.notices().into_iter().map(|n| (n.text, n.serious)).collect()).collect();
    let say = |text: &str, serious| vec![(text.to_string(), serious)];
    assert_eq!(
        told,
        [
            say("Marca: Condumex, y se conserva Viakon", true),
            say("Marca: no lo dice, y se conserva Viakon", true),
            say("También es distinto en: país", false),
            say("1 cotización vigente deja de contar", true),
            say("2 cotizaciones vigentes dejan de contar", true),
        ]
    );
    let differs: Vec<bool> = v.rows.iter().map(MergeRow::differs).collect();
    assert_eq!(differs, [true, true, false, false, false]);
}

/// Los marcados que no se van a sustituir se dicen todos: por su unidad o por no aceptarlos.
#[test]
fn everyone_left_out_is_told() {
    let mut s = mxn("Obra");
    let usd = Resource { price: Some(price(Some(dec!(1)), Some(dec!(1)), 1)), ..mat("USD", "m", 1) };
    let [t, ok, roll, usd, off] =
        [mat("T", "m", 1), mat("OK", "m", 1), mat("ROLLO", "rollo", 1), usd, mat("NO", "rollo", 1)]
            .map(|r| add(&mut s, r));
    let mut d = Draft::new([t, ok, roll, usd, off], true);
    d.choose(Some(t));
    d.include(off, false);
    let out = |r: &Review| r.left_out().iter().map(|r| r.merge.resource.id).collect::<Vec<_>>();
    assert_eq!(out(&review(&s, &d).unwrap()), [roll, usd], "el que no se marcó no se dice");
    d.accept(usd, true);
    let r = review(&s, &d).unwrap();
    assert_eq!(out(&r), [roll]);
    s.execute(d.command(&r, now()).unwrap()).unwrap();
    assert_eq!([ok, roll, usd, off].map(|x| status(&s, x).1), [Some(t), None, Some(t), None]);
}

/// La propuesta no dice «el más reciente» si hay otro más nuevo que no se tomó en cuenta.
#[test]
fn the_proposal_tells_of_a_later_price_left_out() {
    let mut s = mxn("Obra");
    let at = |code: &str, d| Resource { price: Some(price(Some(dec!(5)), None, d)), ..mat(code, "m", 0) };
    let [a, b, c, off] = [at("A", 14), at("B", 3), at("C", 20), at("OFF", 25)].map(|r| add(&mut s, r));
    let say = |s: &Session, ids: &[ResourceId]| {
        let c = &s.doc().catalog;
        merge::proposal_text(c, ids.iter().copied(), merge::propose(c, ids.iter().copied()))
    };
    assert_eq!(say(&s, &[a, b]), "Se propone «A», el de precio más reciente (15/01/2026). Puede elegir otro.");
    let fix = Resource { price: Some(price(Some(dec!(4)), None, 20)), ..get(&s, c).clone() };
    s.execute(Command::SetResource { resource: Box::new(fix), at: now(), origin: PriceChange::Correction }).unwrap();
    let text = say(&s, &[a, b, c]);
    assert!(text.contains("entre los que se pueden tomar en cuenta (15/01/2026). «C» tiene otra posterior"), "{text}");
    assert!(text.contains("21/01/2026, sin comprobar. Puede elegir otro."), "{text}");
    let inactive = Resource { status: ResourceStatus::Inactive, ..get(&s, off).clone() };
    s.execute(Command::SetResource { resource: Box::new(inactive), at: now(), origin: PriceChange::Captured }).unwrap();
    assert!(say(&s, &[a, off]).contains("«OFF» tiene otra posterior, 26/01/2026, pero no puede quedarse"));
    assert!(say(&s, &[c]).starts_with("No se propone ninguno: no hay una fecha"));
}

/// Una cotización guardada deja fija la unidad: al deshacer la reversión ya no se pueden
/// juntar metros con kilos. Se avisa, no se homologa y los pasos anteriores siguen.
#[test]
fn undoing_a_revert_never_mixes_units() {
    for on_target in [false, true] {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("obra.neodapus");
        let mut s = mxn("Obra");
        let [a, b] = ["A", "B"].map(|x| add(&mut s, mat(x, "m", 1)));
        let supplier = supplier(&mut s, "Prov");
        s.save_as(&SqliteStore, &p).unwrap();
        let mut s = Session::open(&SqliteStore, &p).unwrap();
        let first = s.doc().clone();
        merged(&mut s, b, &[a]).unwrap();
        revert(&mut s, a);
        let x = if on_target { b } else { a };
        let kilos = Resource { unit: "kg".into(), ..get(&s, x).clone() };
        s.execute(Command::SetResource { resource: Box::new(kilos), at: now(), origin: PriceChange::Captured })
            .unwrap();
        quote_in(&mut s, supplier, x, "kg");
        s.save(&SqliteStore).unwrap();
        let saved = s.doc().catalog.merges.all().to_vec();
        let mut notices = Vec::new();
        while s.history().can_undo() {
            notices.extend(s.undo().unwrap().1.notices);
            assert_eq!((status(&s, a).1, status(&s, b).1), (None, None));
            s.doc().catalog.check().unwrap();
        }
        assert!(
            notices.iter().any(|n| n.contains("No se homologaron otra vez") && n.contains("unidades")),
            "{notices:?}"
        );
        assert!(
            !notices.iter().any(|n| n.starts_with("La homologación se revirtió")),
            "ya estaba revertida: {notices:?}"
        );
        assert_eq!(
            get(&s, if on_target { a } else { b }),
            &first.catalog.resources.get(if on_target { a } else { b }).unwrap().clone()
        );
        // Rehacer todo tampoco los junta, y lo guardado abre.
        while s.history().can_redo() {
            s.redo().unwrap();
            s.doc().catalog.check().unwrap();
        }
        // El registro queda como se guardó, y se puede volver a deshacer y rehacer.
        assert_eq!(s.doc().catalog.merges.all(), saved);
        for _ in 0..2 {
            while s.history().can_undo() {
                s.undo().unwrap();
                assert_eq!((status(&s, a).1, status(&s, b).1), (None, None));
            }
            while s.history().can_redo() {
                s.redo().unwrap();
            }
            assert_eq!(s.doc().catalog.merges.all(), saved);
        }
        s.save(&SqliteStore).unwrap();
        let s = Session::open(&SqliteStore, &p).unwrap();
        assert_eq!((status(&s, a).1, status(&s, b).1), (None, None));
    }
}

/// Cotiza un recurso en una unidad, sin aplicar el precio.
fn quote_line(s: &mut Session, supplier: u64, x: ResourceId, unit: &str) {
    let q = Quote {
        id: 0,
        supplier,
        date: day(340),
        valid_until: None,
        folio: String::new(),
        currency: CostPart::National,
        default_tax_mode: TaxMode::Without,
        default_tax_rate: None,
        voided: false,
        notes: String::new(),
    };
    let quote = s.execute(Command::AddQuote { quote: Box::new(q), lines: vec![] }).unwrap().quote.unwrap();
    let line = QuoteLine {
        id: 0,
        quote: 0,
        resource: x,
        sort_index: 0,
        supplier_description: String::new(),
        quoted_unit: unit.into(),
        original_price: Money(dec!(6)),
        tax_mode: TaxMode::Without,
        tax_rate: None,
        unit_factor: dec!(1),
        net_price: None,
        comparable_price: None,
    };
    s.execute(Command::PutQuoteLines { quote, lines: vec![line] }).unwrap();
}

/// Cotiza un recurso en una unidad y aplica ese precio.
fn quote_in(s: &mut Session, supplier: u64, x: ResourceId, unit: &str) {
    quote_line(s, supplier, x, unit);
    let l = s.doc().catalog.quote_lines.all()[0].id;
    let rows = neodapus_app::quotes::preview_apply(s.doc(), &[(l, None)], day(350));
    let items = rows.iter().map(|r| r.item(true)).collect::<Option<Vec<_>>>().unwrap();
    s.execute(Command::ApplyQuotes { items, today: day(350), at: now() }).unwrap();
}

/// La orden que regresa una homologación revisa la cadena aunque llegue armada a mano.
#[test]
fn returning_a_merge_by_hand_never_makes_a_chain() {
    let mut s = mxn("Obra");
    let [a, b, c] = ["A", "B", "C"].map(|x| add(&mut s, mat(x, "m", 1)));
    merged(&mut s, b, &[a]).unwrap();
    let id = s.doc().catalog.merges.all()[0].id;
    let back = |s: &Session, x, t| {
        let mut state = s.doc().catalog.merge_state(id, [x]);
        for y in &mut state.resources {
            (y.status, y.merged_into) = (ResourceStatus::Merged, Some(t));
        }
        Command::ReturnMerge(Box::new(state))
    };
    let before = s.doc().clone();
    let (one, two) = (back(&s, b, c), back(&s, c, a));
    let e = s.execute(one).unwrap_err().to_string();
    assert!(e.contains("«B» sustituye a «A»"), "{e}");
    let e = s.execute(two).unwrap_err().to_string();
    assert!(e.contains("«A» ya está homologado en «B»"), "{e}");
    assert_eq!(*s.doc(), before);
}

/// La hora se guarda sin fracciones: en memoria queda igual que en el archivo.
#[test]
fn the_time_in_memory_is_the_one_in_the_file() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("obra.neodapus");
    let mut s = mxn("Obra");
    let [a, b] = ["A", "B"].map(|x| add(&mut s, mat(x, "m", 1)));
    let at = |n: i64| now() + chrono::Duration::milliseconds(n * 1000 + 789);
    merge_at(&mut s, b, &[a], at(5)).unwrap();
    let read = |s: &mut Session| {
        s.save_as(&SqliteStore, &p).unwrap();
        Session::open(&SqliteStore, &p).unwrap().doc().catalog.clone()
    };
    assert_eq!(read(&mut s), s.doc().catalog);
    s.execute(merge::revert_command(&s.doc().catalog, a, at(9)).unwrap()).unwrap();
    assert_eq!(read(&mut s), s.doc().catalog);
    s.undo().unwrap();
    assert_eq!(read(&mut s), s.doc().catalog);
}

/// Miles a la vez: se revisan y se homologan sin comparar todos contra todos.
#[test]
fn thousands_at_once() {
    let mut doc = mxn("Obra").doc().clone();
    let all: Vec<Resource> = (1..=20_000)
        .map(|i| Resource { id: ResourceId(i), uid: neodapus_app::ids::new_uid(), ..mat(&format!("M{i}"), "m", 1) })
        .collect();
    doc.catalog.resources = ResourceCatalog::from_stored(all, BTreeSet::new()).unwrap();
    let mut s = Session::from_document(doc, None);
    let begun = std::time::Instant::now();
    let mut d = Draft::new((1..=20_000).map(ResourceId), true);
    d.choose(Some(ResourceId(1)));
    let r = review(&s, &d).unwrap();
    assert_eq!(r.rows.len(), 19_999);
    s.execute(d.command(&r, now()).unwrap()).unwrap();
    assert_eq!(s.doc().catalog.replaced_by(ResourceId(1)).len(), 19_999);
    s.undo().unwrap();
    // Con todos contra todos tardaba más de un minuto sin optimizar.
    assert!(begun.elapsed().as_secs() < 30, "{:?}", begun.elapsed());
    println!("{:?}", begun.elapsed());
}
