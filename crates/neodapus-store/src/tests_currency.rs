//! Obras de M1.1 que no dicen su moneda (D-072): ninguna ruta la supone, se pregunta
//! antes de actualizar la obra y la respuesta es la primera moneda de todo lo que
//! tenía importes, también de las versiones congeladas.

use std::path::{Path, PathBuf};

use neodapus_app::library::{backup_many, backup_many_zip, restore_zip, scan_folder};
use neodapus_app::{AppError, Command, MissingCurrency, Opening, ProjectDocument, ProjectStore, Session};
use neodapus_domain::{Budget, Currency, CurrencySet};
use rust_decimal_macros::dec;

use crate::SqliteStore;
use crate::testkit::*;
use crate::tests_in_place::check_file;
use crate::tests_m11::rich_document;
use crate::tests_migration::fixture;

fn bytes(p: &Path) -> Vec<u8> {
    std::fs::read(p).unwrap()
}

/// Obra de esquema 4 con versiones (la primera, congelada), sin moneda.
fn unstated(dir: &Path, name: &str, blank: &str) -> (PathBuf, ProjectDocument) {
    let mut doc = rich_document();
    doc.info.financial.currency = blank.into();
    doc.info.financial.secondary_currency = Some("USD".into());
    doc.info.financial.exchange_rate = dec!(20);
    let id = doc.versions.all()[0].id;
    doc.versions.set_frozen(id, true).unwrap();
    let (new, old) = (dir.join("nueva.tmp"), dir.join(format!("{name}.neodapus")));
    let _ = std::fs::remove_file(&old);
    SqliteStore.save(&new, &doc).unwrap();
    write_as_schema(&new, &old, 4);
    std::fs::remove_file(&new).unwrap();
    (old, doc)
}

fn asked(path: &Path) -> MissingCurrency {
    match Session::open(&SqliteStore, path) {
        Err(AppError::NeedsCurrency(m)) => *m,
        Err(e) => panic!("{e}"),
        Ok(s) => panic!("abrió en {} sin preguntar", s.doc().catalog.currencies.project.code),
    }
}

fn prices(b: &Budget) -> Vec<String> {
    b.concepts().iter().map(|n| n.unit_price.0.to_string()).collect()
}

fn priced(b: &Budget) -> usize {
    b.concepts().iter().filter(|n| !n.unit_price.is_zero()).count()
}

fn codes(c: &CurrencySet) -> (&str, &str, Option<&str>) {
    (&c.project.code, &c.national.code, c.foreign.as_ref().map(|f| f.code.as_str()))
}

type Numbers = (Vec<String>, Vec<(bool, Vec<String>)>, Vec<String>);

/// Los números de la obra: hoja, versiones (si está congelada y sus precios) y recursos.
fn numbers(d: &ProjectDocument) -> Numbers {
    (
        prices(&d.budget),
        d.versions.all().iter().map(|v| (v.frozen, prices(&v.budget))).collect(),
        d.catalog.resources.all().iter().map(|r| r.national_cost().0.to_string()).collect(),
    )
}

#[test]
fn it_asks_before_upgrading_and_cancelling_leaves_the_file_intact() {
    let dir = tempfile::tempdir().unwrap();
    for (i, blank) in ["", "   "].into_iter().enumerate() {
        let (path, doc) = unstated(dir.path(), &format!("obra {i}"), blank);
        let before = bytes(&path);
        let m = asked(&path);
        assert_eq!(m.project, doc.info.name);
        assert_eq!(m.secondary, Some(("USD".into(), dec!(20))));
        assert_eq!(m.unit_prices, priced(&doc.budget));
        assert_eq!(m.version_prices, doc.versions.all().iter().map(|v| priced(&v.budget)).sum::<usize>());
        let frozen = doc.versions.all().iter().filter(|v| v.frozen && priced(&v.budget) > 0).count();
        assert_eq!((m.frozen_versions, m.first_records), (frozen, doc.catalog.resources.len()));
        assert!(m.unit_prices > 0 && m.version_prices > 0 && frozen > 0 && m.resource_costs > 0);
        // Cancelar es no volver a llamar. Tampoco cambia al preguntar otra vez.
        assert_eq!(asked(&path), m);
        assert_eq!(bytes(&path), before);
        // La capa de datos tampoco la entrega por otro camino.
        assert!(matches!(SqliteStore.open(&path, None).unwrap(), Opening::NeedsCurrency(_)));
        let e = SqliteStore.load(&path).unwrap_err();
        assert!(e.0.contains("no dice en qué moneda"), "{e}");
        assert_eq!(bytes(&path), before);
    }
}

#[test]
fn the_chosen_currency_reaches_every_amount_and_no_number_moves() {
    let dir = tempfile::tempdir().unwrap();
    // La secundaria era el dólar, a 20 por 1: con otra base es 1/20; con el dólar, 1.
    for (code, foreign) in [("MXN", dec!(0.05)), ("USD", dec!(1)), ("EUR", dec!(0.05)), ("CAD", dec!(0.05))] {
        let (path, _) = unstated(dir.path(), code, "");
        let (stated, _) = unstated(dir.path(), "con moneda", "MXN");
        let expected = numbers(Session::open(&SqliteStore, &stated).unwrap().doc());
        let before = bytes(&path);

        // Confirmar no toca el archivo; cerrar sin guardar tampoco.
        let mut s = Session::open_with_currency(&SqliteStore, &path, &format!(" {} ", code.to_lowercase())).unwrap();
        assert_eq!(bytes(&path), before);
        assert!(s.is_dirty(), "la elección todavía no está en el archivo");
        assert_eq!(codes(&s.doc().catalog.currencies), (code, code, Some("USD")));
        assert_eq!(s.doc().catalog.currencies.foreign.as_ref().unwrap().factor, foreign);
        assert_eq!(numbers(s.doc()), expected);
        // El historial nace ya con esa moneda.
        let records: Vec<_> = s.doc().catalog.prices.all().collect();
        assert_eq!(records.len(), s.doc().catalog.resources.len());
        assert!(records.iter().all(|r| {
            let x = &r.snapshot;
            (x.currency_project.as_str(), x.currency_national.as_str()) == (code, code)
        }));
        assert_eq!(asked(&path).project, s.doc().info.name, "sin guardar, vuelve a preguntar");

        // Guardada, ya no pregunta y vuelve igual.
        s.save(&SqliteStore).unwrap();
        assert!(!s.is_dirty());
        check_file(&path, s.doc());
        let mut back = Session::open(&SqliteStore, &path).unwrap();
        assert!(!back.is_dirty() && back.notices().is_empty(), "{:?}", back.notices());
        assert_eq!(back.doc(), s.doc());
        // Y desde aquí D-070 protege la versión congelada, como en cualquier obra.
        let to = if code == "EUR" { "MXN" } else { "EUR" };
        let set = CurrencySet {
            project: Currency::described(to, dec!(1)),
            national: Currency::described(to, dec!(1)),
            foreign: Some(Currency::described("USD", dec!(0.05))),
        };
        let e = back.execute(Command::SetCurrencies { set: Box::new(set), keep_amounts: true }).unwrap_err();
        assert!(e.to_string().contains("versión congelada"), "{e}");
        assert_eq!(back.doc(), s.doc());
    }
}

#[test]
fn files_of_every_previous_schema_ask_too() {
    for version in 1..=4 {
        let dir = tempfile::tempdir().unwrap();
        let (path, _) = fixture(dir.path(), version);
        let expected = numbers(Session::open(&SqliteStore, &path).unwrap().doc());
        external(&path).execute("UPDATE project SET currency = ''", []).unwrap();
        let before = bytes(&path);
        let m = asked(&path);
        assert_eq!((m.unit_prices > 0, m.first_records, m.frozen_versions), (true, 30, 0), "esquema {version}");
        assert_eq!(m.secondary, Some(("USD".into(), dec!(18.5))));
        assert_eq!(bytes(&path), before);
        let mut s = Session::open_with_currency(&SqliteStore, &path, "EUR").unwrap();
        assert_eq!(numbers(s.doc()), expected, "esquema {version}");
        s.save(&SqliteStore).unwrap();
        assert_eq!(Session::open(&SqliteStore, &path).unwrap().doc(), s.doc());
    }
}

/// El archivo lo escribió el programa de M1.1 con el campo de moneda vacío.
#[test]
fn a_file_written_by_m11_with_a_frozen_version_takes_the_chosen_currency() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("obra.neodapus");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/datos/m11-sin-moneda.neodapus");
    std::fs::copy(source, &path).unwrap();
    let m = asked(&path);
    assert_eq!((m.unit_prices, m.version_prices, m.frozen_versions, m.secondary), (18, 18, 1, None));
    let mut s = Session::open_with_currency(&SqliteStore, &path, "USD").unwrap();
    let (sheet, versions, _) = numbers(s.doc());
    assert_eq!(versions, [(true, sheet)]);
    assert_eq!(s.totals().direct_cost.0, dec!(467750.65));
    s.save(&SqliteStore).unwrap();
    let back = Session::open(&SqliteStore, &path).unwrap();
    assert_eq!((back.doc(), codes(&back.doc().catalog.currencies)), (s.doc(), ("USD", "USD", None)));
}

#[test]
fn only_a_real_code_for_a_project_without_one_is_accepted() {
    let dir = tempfile::tempdir().unwrap();
    let (path, _) = unstated(dir.path(), "obra", "");
    let before = bytes(&path);
    for bad in ["", "PESOS", "U$D", "MX"] {
        let e = Session::open_with_currency(&SqliteStore, &path, bad).unwrap_err().to_string();
        assert!(e.contains("tres letras"), "{bad}: {e}");
    }
    let e = Session::open_with_currency(&SqliteStore, &path, "MXM").unwrap_err().to_string();
    assert!(e.contains("no es una moneda vigente"), "{e}");
    // Otra sesión contestó antes: la suya manda y no se sustituye en silencio.
    let mut first = Session::open_with_currency(&SqliteStore, &path, "USD").unwrap();
    let mut second = Session::open_with_currency(&SqliteStore, &path, "MXN").unwrap();
    assert_eq!(bytes(&path), before);
    first.save(&SqliteStore).unwrap();
    let saved = bytes(&path);
    let e = second.save(&SqliteStore).unwrap_err().to_string();
    assert!(e.contains("otra sesión"), "{e}");
    let e = Session::open_with_currency(&SqliteStore, &path, "MXN").unwrap_err().to_string();
    assert!(e.contains("ya definió la moneda"), "{e}");
    assert_eq!(bytes(&path), saved);
    // Una obra que sí la dice, aunque sea «PESOS», no pregunta ni admite otra.
    let (pesos, _) = unstated(dir.path(), "pesos", "PESOS");
    assert_eq!(Session::open(&SqliteStore, &pesos).unwrap().doc().catalog.currencies.project.code, "PESOS");
    assert!(Session::open_with_currency(&SqliteStore, &pesos, "MXN").is_err());
}

#[test]
fn looking_at_the_file_never_gives_it_a_currency() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("obras");
    let dest = dir.path().join("respaldos");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::create_dir_all(&dest).unwrap();
    let (path, doc) = unstated(&folder, "obra", "");
    let before = bytes(&path);

    let peek = SqliteStore.peek(&path).unwrap();
    assert_eq!(peek.currencies(), None);
    assert_eq!((prices(peek.budget()), peek.info()), (prices(&doc.budget), &doc.info));
    // Buscarla, respaldarla y restaurarla sigue funcionando, y la copia también pregunta.
    let scan = scan_folder(&SqliteStore, &folder, true, "").unwrap();
    assert_eq!((scan.found.len(), scan.unreadable.len()), (1, 0));
    let copy = backup_many(&SqliteStore, std::slice::from_ref(&path), &dest, "hoy").remove(0).result.unwrap();
    assert_eq!(asked(&copy), asked(&path));
    let zip = dest.join("r.zip");
    assert!(backup_many_zip(&SqliteStore, std::slice::from_ref(&path), &zip).zip.is_some());
    let restored = restore_zip(&SqliteStore, &zip, &dest).unwrap().remove(0).result.unwrap();
    assert_eq!(asked(&restored), asked(&path));
    assert_eq!(bytes(&path), before);
    // Guardar otra obra encima sí la sustituye, con la moneda de la nueva.
    let new = project(rich_catalog(neodapus_domain::FileKind::Project));
    SqliteStore.save(&copy, &new).unwrap();
    assert_eq!(SqliteStore.load(&copy).unwrap(), new);
}
