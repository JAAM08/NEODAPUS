//! Regresiones de Q‑11 a Q‑14 de la revisión 1 de M1.2.5, y las pruebas que Q‑18 encontró
//! que faltaban.
mod revision_base;
use revision_base::*;

fn note(o: &Obra, r: ResourceId) -> String {
    o.c().prices.of(r).unwrap().last().unwrap().note.clone()
}

// ------------------------------------------------ Q‑11

#[test]
fn a_bad_validity_that_was_already_there_does_not_stop_saving() {
    let mut o = Obra::nueva(false);
    let r = o.recurso("A", "m", Some("9"), None);
    let p = o.proveedor("P");
    let q = o.cotiza(p, f(5), NAT, vec![renglon(r, "8", "m", "1", None)]);
    o.guarda().unwrap();
    outside(&o.ruta()).execute("UPDATE quote SET valid_until = '2026-10-01'", []).unwrap();
    o.s = Session::open(&SqliteStore, &o.ruta()).unwrap();
    // Corregir el folio, o anularla, se puede guardar; el aviso sigue.
    let x = Quote { folio: "B".into(), ..o.c().quotes.get(q).unwrap().clone() };
    o.haz(Command::SetQuote { quote: Box::new(x.clone()), keep_amounts: false }).unwrap();
    assert_eq!(o.guarda(), Ok(()));
    assert!(quote_issues(o.c()).iter().any(|i| i.message.contains("vigencia")));
    // Escribir otra vigencia mala no.
    let bad = Quote { valid_until: Some(f(2)), ..x };
    assert!(o.haz(Command::SetQuote { quote: Box::new(bad), keep_amounts: false }).is_err());
    o.haz(Command::VoidQuote { id: q }).unwrap();
    assert_eq!(o.guarda(), Ok(()));
}

// ------------------------------------------------ Q‑12

/// Lo que se vio al abrir la vista previa es lo que se acepta: si algo de eso cambia antes,
/// no se aplica nada.
#[test]
fn whatever_the_preview_showed_must_still_be_true_when_accepting() {
    type Change = fn(&mut Obra, u64);
    let changes: [(&str, Change); 5] = [
        ("tipo de cambio", |o, _| drop(o.moneda(Some(("USD", "0.5"))).unwrap())),
        ("proveedor", |o, q| {
            let z = o.proveedor("Z");
            let x = Quote { supplier: z, ..o.c().quotes.get(q).unwrap().clone() };
            o.haz(Command::SetQuote { quote: Box::new(x), keep_amounts: false }).unwrap();
        }),
        ("folio", |o, q| {
            let x = Quote { folio: "F-9".into(), ..o.c().quotes.get(q).unwrap().clone() };
            o.haz(Command::SetQuote { quote: Box::new(x), keep_amounts: false }).unwrap();
        }),
        ("vigencia", |o, q| {
            let x = Quote { valid_until: Some(f(6)), ..o.c().quotes.get(q).unwrap().clone() };
            o.haz(Command::SetQuote { quote: Box::new(x), keep_amounts: false }).unwrap();
        }),
        ("nada", |_, _| {}),
    ];
    for (what, change) in changes {
        let mut o = Obra::nueva(true);
        let r = o.recurso("A", "m", None, Some("9"));
        let p = o.proveedor("P");
        let q = o.cotiza(p, f(5), EXT, vec![renglon(r, "10", "m", "1", None)]);
        let l = o.renglon1(q);
        let row = preview_apply(o.s.doc(), &[(l, None)], hoy()).remove(0);
        change(&mut o, q);
        let x = o.haz(Command::ApplyQuotes { items: vec![row.item(true).unwrap()], today: hoy(), at: ya() });
        assert_eq!(x.is_ok(), what == "nada", "{what}: {x:?}");
        assert_eq!(o.precio(r).1, Some(d(if what == "nada" { "10" } else { "9" })), "{what}");
    }
}

// ------------------------------------------------ Q‑13

#[test]
fn applying_what_it_already_has_spends_no_step() {
    let mut o = Obra::nueva(false);
    let r = o.recurso("A", "m", Some("9"), None);
    let b = o.recurso("B", "m", Some("5"), None);
    let p = o.proveedor("P");
    let q = o.cotiza(p, f(1), NAT, vec![renglon(r, "9", "m", "1", None), renglon(b, "6", "m", "1", None)]);
    let lines: Vec<u64> = o.c().lines_of(q).iter().map(|l| l.id).collect();
    o.guarda().unwrap();
    o.proveedor("Dos");
    o.s.undo().unwrap();
    let steps = o.s.history().undo_len();
    let e = o.aplica(lines[0], None).unwrap();
    assert!(e.unchanged && e.notices.iter().any(|n| n.contains("ya tenía ese precio")));
    assert!(o.s.history().can_redo() && !o.s.is_dirty());
    assert_eq!(o.s.history().undo_len(), steps);
    // Junto con uno que sí cambia, es un paso normal.
    let picks: Vec<_> = lines.iter().map(|l| (*l, None)).collect();
    let items = preview_apply(o.s.doc(), &picks, hoy()).iter().filter_map(|r| r.item(true)).collect();
    let e = o.haz(Command::ApplyQuotes { items, today: hoy(), at: ya() }).unwrap();
    assert!(!e.unchanged && o.s.is_dirty() && !o.s.history().can_redo());
    assert_eq!((o.s.history().undo_len(), o.precio(b).0), (steps + 1, Some(d("6"))));
}

// ------------------------------------------------ Q‑14 y Q‑18: lo que dicen los textos

#[test]
fn the_note_says_the_currency_and_hides_no_decimals() {
    let mut o = Obra::nueva(true);
    let r = o.recurso("A", "m", Some("9"), None);
    let p = o.proveedor("P");
    let q = o.cotiza(p, f(5), EXT, vec![renglon(r, "10.123456", "caja", "8", None)]);
    let l = o.renglon1(q);
    o.aplica(l, Some(OtherPart::Clear)).unwrap();
    let n = note(&o, r);
    assert!(n.contains("$10.123456 USD por caja (sin IVA), 1 caja trae 8 m: queda en $1.265432 USD por m"), "{n}");
    assert_eq!(quote_issues(o.c()), vec![], "la nota con moneda se sigue leyendo");
}

// ------------------------------------------------ Q‑18: lo que ninguna prueba notaba

#[test]
fn applying_to_an_inactive_resource_must_be_accepted() {
    let mut o = Obra::nueva(false);
    let r = o.recurso("A", "m", Some("9"), None);
    let p = o.proveedor("P");
    let q = o.cotiza(p, f(5), NAT, vec![renglon(r, "8", "m", "1", None)]);
    let l = o.renglon1(q);
    o.haz(Command::SetResourceStatus { id: r, status: ResourceStatus::Inactive, at: ya() }).unwrap();
    let row = preview_apply(o.s.doc(), &[(l, None)], hoy()).remove(0);
    assert!(row.warnings.iter().any(|w| w.contains("inactivo")), "{:?}", row.warnings);
    let no = Command::ApplyQuotes { items: vec![row.item(false).unwrap()], today: hoy(), at: ya() };
    assert!(o.haz(no).unwrap_err().contains("hace falta aceptarlo"));
    o.haz(Command::ApplyQuotes { items: vec![row.item(true).unwrap()], today: hoy(), at: ya() }).unwrap();
}

/// La que cuenta es la última **vigente**: una más nueva ya vencida no la sustituye (RN‑40a).
#[test]
fn an_expired_quote_does_not_replace_the_current_one() {
    let mut o = Obra::nueva(false);
    let r = o.recurso("A", "m", Some("9"), None);
    let p = o.proveedor("P");
    let old = o.cotiza(p, f(1), NAT, vec![renglon(r, "8", "m", "1", None)]);
    let new = o.cotiza(p, f(20), NAT, vec![renglon(r, "12", "m", "1", None)]);
    let x = Quote { valid_until: Some(f(25)), ..o.c().quotes.get(new).unwrap().clone() };
    o.haz(Command::SetQuote { quote: Box::new(x), keep_amounts: false }).unwrap();
    let row = compare(o.s.doc(), &[r], hoy()).rows.remove(0);
    assert_eq!(row.lowest, vec![o.renglon1(old)]);
    let of = |q| row.offers.iter().find(|x| x.quote == q).unwrap();
    assert!(!of(old).superseded && of(old).counts());
    assert_eq!((of(new).superseded, of(new).why_not()), (false, Some("vencida")));
}

/// Si el segundo precio no se puede poner, el primero tampoco queda.
#[test]
fn if_one_fails_half_way_none_is_applied() {
    let mut o = Obra::nueva(false);
    let r = o.recurso("A", "m", Some("9"), None);
    let b = o.recurso("B", "m", Some("5"), None);
    let p = o.proveedor("P");
    let q = o.cotiza(p, f(5), NAT, vec![renglon(r, "8", "m", "1", None), renglon(b, "6", "m", "1", None)]);
    let picks: Vec<_> = o.c().lines_of(q).iter().map(|l| (l.id, None)).collect();
    // El segundo registro ya no tiene número que usar.
    let mut doc = o.s.doc().clone();
    doc.catalog.prices.set_next_id(MAX_ID).unwrap();
    let items: Vec<_> = preview_apply(&doc, &picks, hoy()).iter().filter_map(|r| r.item(true)).collect();
    assert_eq!(items.len(), 2);
    let resources = doc.catalog.resources.clone();
    let e = Command::ApplyQuotes { items, today: hoy(), at: ya() }.apply(&mut doc).unwrap_err();
    assert!(!e.to_string().is_empty());
    assert_eq!(doc.catalog.resources, resources);
    for id in [r, b] {
        assert_eq!(doc.catalog.prices.of(id).unwrap().records().len(), 1);
    }
}

/// Un recurso que era porcentual y se cotizó como normal: al deshacer sigue siendo normal,
/// con su precio.
#[test]
fn a_resource_quoted_after_being_a_percentage_stays_priced() {
    let mut o = Obra::nueva(false);
    let mut x = Resource::new(neodapus_app::ids::new_uid(), ResourceKind::Tool, "HER", "Herramienta menor", "(%)mo");
    x.percent_base = Some(PercentBase::Labor);
    let r = o.haz(Command::AddResource { resource: Box::new(x), at: ya() }).unwrap().resources[0];
    let p = o.proveedor("P");
    o.guarda_y_abre();
    let price = Some(CapturedPrice { national: Some(Money(d("50"))), foreign: None, date: f(3) });
    let x = Resource { unit: "pza".into(), percent_base: None, price, ..o.c().resources.get(r).unwrap().clone() };
    o.haz(Command::SetResource { resource: Box::new(x), at: ya(), origin: PriceChange::Captured }).unwrap();
    let q = o.cotiza(p, f(5), NAT, vec![renglon(r, "60", "pza", "1", None)]);
    let l = o.renglon1(q);
    o.aplica(l, None).unwrap();
    o.guarda().unwrap();
    o.deshaz_todo();
    let now = o.c().resources.get(r).unwrap();
    assert_eq!((now.unit.as_str(), now.percent_base, now.price.is_some()), ("pza", None, true));
    o.guarda().unwrap();
}

/// Corregir la descripción de un renglón no recalcula su precio, aunque la obra redondee de
/// otra manera que cuando se capturó.
#[test]
fn a_new_description_keeps_the_price_as_it_was_calculated() {
    let mut o = Obra::nueva(false);
    let r = o.recurso("A", "m", Some("9"), None);
    let p = o.proveedor("P");
    // La mitad de 0.000000000005 termina en 5 en el decimal 13: ahí se separan los dos
    // redondeos.
    let q = o.cotiza(p, f(5), NAT, vec![renglon(r, "0.000000000005", "caja", "2", None)]);
    let l = o.c().quote_lines.get(o.renglon1(q)).unwrap().clone();
    let mut info = o.s.doc().info.clone();
    info.rounding.strategy = RoundingStrategy::HalfEven;
    o.haz(Command::SetProjectInfo(Box::new(info))).unwrap();
    let x = QuoteLine { supplier_description: "Cable".into(), ..l.clone() };
    o.haz(Command::PutQuoteLines { quote: q, lines: vec![x.clone()] }).unwrap();
    assert_eq!(o.c().quote_lines.get(l.id), Some(&x));
    // Capturado hoy sí daría otro número: la prueba distingue los dos.
    let y = QuoteLine { id: 0, ..x.clone() };
    o.haz(Command::PutQuoteLines { quote: q, lines: vec![y] }).unwrap();
    assert_ne!(o.c().lines_of(q)[1].comparable_price, l.comparable_price);
}

/// El precio neto que guarda el archivo también tiene que salir de sus datos.
#[test]
fn a_net_price_that_does_not_match_is_noticed() {
    let mut o = Obra::nueva(false);
    let r = o.recurso("A", "m", Some("9"), None);
    let p = o.proveedor("P");
    let q = o.cotiza(p, f(5), NAT, vec![renglon(r, "1160", "caja", "100", Some("16"))]);
    let l = o.c().quote_lines.get(o.renglon1(q)).unwrap().clone();
    assert_eq!(l.net_price, Some(Money(d("1000"))));
    assert_eq!(line_state(&QuoteLine { net_price: Some(Money(d("999"))), ..l }), LineState::Mismatch);
}
