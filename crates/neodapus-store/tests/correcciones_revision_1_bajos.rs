//! Regresiones de Q‑11 a Q‑14 de la revisión 1 de M1.2.5, y las pruebas que Q‑18 encontró
//! que faltaban.
mod revision_base;
use revision_base::*;
use std::collections::{BTreeMap, BTreeSet};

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
    assert_eq!((row.lowest, row.to_decide), (vec![], vec![o.renglon1(old)]), "sigue a la vista, pero no se elige sola");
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

// ------------------------------------------------ Q‑07 y Q‑08: decide el usuario (RN‑40b)

/// Una cotización más nueva que no cuenta, por lo que sea, no deja que la anterior gane
/// sola. Se dice por qué, y se puede elegir y aplicar a mano.
#[test]
fn an_older_quote_never_wins_alone_if_the_newer_one_does_not_count() {
    for why in ["vencida", "incompleta: falta la tasa de IVA", "precio en cero", "su fecha todavía no llega"] {
        let mut o = Obra::nueva(false);
        let r = o.recurso("A", "m", Some("9"), None);
        let (p, z) = (o.proveedor("P"), o.proveedor("Z"));
        let old = o.cotiza(p, f(1), NAT, vec![renglon(r, "8", "m", "1", None)]);
        o.cotiza(z, f(2), NAT, vec![renglon(r, "8.50", "m", "1", None)]);
        let mut l = renglon(r, if why == "precio en cero" { "0" } else { "12" }, "m", "1", None);
        if why.starts_with("incompleta") {
            l.tax_mode = TaxMode::Included;
        }
        let date = if why.starts_with("su fecha") { hoy() + chrono::Days::new(1) } else { f(20) };
        let new = o.cotiza(p, date, NAT, vec![l]);
        if why == "vencida" {
            let x = Quote { valid_until: Some(f(25)), ..o.c().quotes.get(new).unwrap().clone() };
            o.haz(Command::SetQuote { quote: Box::new(x), keep_amounts: false }).unwrap();
        }
        let line = o.renglon1(old);
        let row = compare(o.s.doc(), &[r], hoy()).rows.remove(0);
        assert_eq!((&row.lowest, &row.to_decide), (&vec![], &vec![line]), "{why}");
        let offer = row.offers.iter().find(|x| x.line == line).unwrap();
        assert!(offer.counts(), "{why}: se sigue mostrando");
        assert_eq!(offer.doubt, Some(Doubt::Newer(date, why)));
        assert!(row.offers.iter().filter(|x| x.line != line).all(|x| x.doubt.is_none()), "{why}: solo ella");
        // A mano sí.
        o.aplica(line, None).unwrap();
        assert_eq!(o.precio(r).0, Some(d("8")), "{why}");
        // Anular la que no sirve quita la duda.
        o.haz(Command::VoidQuote { id: new }).unwrap();
        let row = compare(o.s.doc(), &[r], hoy()).rows.remove(0);
        assert_eq!((row.lowest, row.to_decide), (vec![line], vec![]), "{why}: anulada");
    }
}

/// Si la que tiene la duda no es la más baja, la más baja de otro proveedor se señala igual.
#[test]
fn a_doubt_in_a_dearer_offer_does_not_stop_the_lowest() {
    let mut o = Obra::nueva(false);
    let r = o.recurso("A", "m", Some("9"), None);
    let (p, z) = (o.proveedor("P"), o.proveedor("Z"));
    for price in ["8", "9"] {
        o.cotiza(p, f(5), NAT, vec![renglon(r, price, "m", "1", None)]);
    }
    let low = o.cotiza(z, f(2), NAT, vec![renglon(r, "7", "m", "1", None)]);
    let row = compare(o.s.doc(), &[r], hoy()).rows.remove(0);
    assert_eq!((row.lowest, row.to_decide), (vec![o.renglon1(low)], vec![]));
    // Con el mismo precio que una con duda, tampoco se señala sola.
    o.cotiza(z, f(3), NAT, vec![renglon(r, "8", "m", "1", None)]);
    let row = compare(o.s.doc(), &[r], hoy()).rows.remove(0);
    assert_eq!((row.lowest.len(), row.to_decide.len()), (0, 2));
}

/// Dos del mismo proveedor y la misma fecha: se marcan las dos y no se elige ninguna.
#[test]
fn two_quotes_of_the_same_day_are_both_marked_and_none_is_chosen() {
    let mut o = Obra::nueva(false);
    let r = o.recurso("A", "m", Some("9"), None);
    let p = o.proveedor("P");
    let wrong = o.cotiza(p, f(5), NAT, vec![renglon(r, "0.90", "m", "1", None)]);
    let right = o.cotiza(p, f(5), NAT, vec![renglon(r, "9.10", "m", "1", None)]);
    let row = compare(o.s.doc(), &[r], hoy()).rows.remove(0);
    assert!(row.offers.iter().all(|x| x.counts() && x.doubt == Some(Doubt::SameDay)));
    assert_eq!((row.offers.len(), row.lowest, row.to_decide), (2, vec![], vec![o.renglon1(wrong)]));
    // A mano, la que el usuario diga.
    o.aplica(o.renglon1(right), None).unwrap();
    assert_eq!(o.precio(r).0, Some(d("9.10")));
    // Una más nueva que sí cuenta sustituye a las dos y ya no hay duda.
    let last = o.cotiza(p, f(9), NAT, vec![renglon(r, "9.50", "m", "1", None)]);
    let row = compare(o.s.doc(), &[r], hoy()).rows.remove(0);
    assert_eq!((row.lowest, row.to_decide), (vec![o.renglon1(last)], vec![]));
    assert!(row.offers.iter().all(|x| x.doubt.is_none()));
}

// ------------------------------------------------ Q‑22: lo ya elegido que se vuelve dudoso

/// Aplicar una cotización que tiene otra del mismo proveedor que mirar pide aceptarlo, sin
/// importar cómo se eligió. Vale para el comando, así que cubre todas las ventanas.
#[test]
fn applying_a_doubtful_offer_says_it_and_must_be_accepted() {
    // Fecha y vigencia de la otra, y lo que dice el aviso.
    let cases = [
        (f(20), Some(f(25)), Some("tiene una más nueva, del 20/11/2026, que no cuenta: vencida")),
        (f(20), None, Some("tiene una más nueva, del 20/11/2026")),
        (f(5), None, Some("otra cotización de la misma fecha")),
        (f(1), None, None),
    ];
    for (date, valid_until, says) in cases {
        let mut o = Obra::nueva(false);
        let r = o.recurso("CABLE-12", "m", Some("9"), None);
        let (p, z) = (o.proveedor("P"), o.proveedor("Z"));
        let first = o.cotiza(p, f(5), NAT, vec![renglon(r, "8", "m", "1", None)]);
        let line = o.renglon1(first);
        // La de otro proveedor no hace dudar.
        o.cotiza(z, f(20), NAT, vec![renglon(r, "8.20", "m", "1", None)]);
        assert!(preview_apply(o.s.doc(), &[(line, None)], hoy())[0].warnings.is_empty());
        let before = preview_apply(o.s.doc(), &[(line, None)], hoy())[0].item(true).unwrap();
        let other = o.cotiza(p, date, NAT, vec![renglon(r, "12", "m", "1", None)]);
        let x = Quote { valid_until, ..o.c().quotes.get(other).unwrap().clone() };
        if valid_until.is_some() {
            o.haz(Command::SetQuote { quote: Box::new(x), keep_amounts: false }).unwrap();
        }
        let row = preview_apply(o.s.doc(), &[(line, None)], hoy()).remove(0);
        let Some(says) = says else {
            assert!(row.warnings.is_empty(), "una más vieja no hace dudar: {:?}", row.warnings);
            continue;
        };
        assert!(row.warnings.len() == 1 && row.warnings[0].contains(says), "{says}: {:?}", row.warnings);
        assert_eq!(row.warnings[0].contains("no cuenta"), valid_until.is_some());
        let mut apply = |item| o.haz(Command::ApplyQuotes { items: vec![item], today: hoy(), at: ya() });
        // Lo que se vio antes de la otra cotización ya no vale, aunque se haya aceptado.
        assert!(apply(before).unwrap_err().contains("revísela otra vez"), "{says}");
        assert!(apply(row.item(false).unwrap()).unwrap_err().contains("hace falta aceptarlo"), "{says}");
        apply(row.item(true).unwrap()).unwrap();
        assert_eq!(o.precio(r).0, Some(d("8")));
    }
}

/// «Elegir los más bajos» suelta lo que él mismo eligió y ya no es seguro, y lo cuenta. Lo
/// que eligió el usuario se queda.
#[test]
fn choosing_the_lowest_again_releases_only_what_the_button_chose() {
    let mut o = Obra::nueva(false);
    let (a, b) = (o.recurso("A", "m", Some("9"), None), o.recurso("B", "m", Some("9"), None));
    let p = o.proveedor("P");
    let both = |x: &str, y: &str| vec![renglon(a, x, "m", "1", None), renglon(b, y, "m", "1", None)];
    let q = o.cotiza(p, f(5), NAT, both("8", "7"));
    let line = |o: &Obra, q, r| o.c().lines_of(q).iter().find(|l| l.resource == r).unwrap().id;
    let (la, lb) = (line(&o, q, a), line(&o, q, b));
    let shown = BTreeSet::from([a, b]);
    let table = |o: &Obra| compare(o.s.doc(), &[a, b], hoy());
    let mut picks = Picks::default();
    // B lo elige el usuario; A, el botón. Apretarlo otra vez no cambia nada.
    picks.toggle(b, lb);
    for _ in 0..2 {
        assert_eq!(picks.choose_lowest(&table(&o), &shown), 0);
        assert_eq!(picks.lines(), &BTreeMap::from([(a, la), (b, lb)]));
    }
    let new = o.cotiza(p, f(20), NAT, both("12", "12"));
    let x = Quote { valid_until: Some(f(25)), ..o.c().quotes.get(new).unwrap().clone() };
    o.haz(Command::SetQuote { quote: Box::new(x), keep_amounts: false }).unwrap();
    // Solo ver no cambia lo elegido. Se suelta aunque un filtro lo tape, y se cuenta.
    let mut hidden = picks.clone();
    hidden.keep_offered(&table(&o));
    assert_eq!(hidden.lines().len(), 2);
    assert_eq!(hidden.choose_lowest(&table(&o), &BTreeSet::from([b])), 1);
    assert_eq!(hidden.lines(), &BTreeMap::from([(b, lb)]));
    assert_eq!(picks.choose_lowest(&table(&o), &shown), 1);
    assert_eq!(picks.lines(), &BTreeMap::from([(b, lb)]));
    // El usuario elige A a mano: el botón ya no se lo quita ni lo cuenta.
    picks.toggle(a, la);
    assert_eq!(picks.choose_lowest(&table(&o), &shown), 0);
    assert_eq!(picks.lines(), &BTreeMap::from([(a, la), (b, lb)]));
    // Otro clic lo quita.
    picks.toggle(a, la);
    assert_eq!(picks.lines(), &BTreeMap::from([(b, lb)]));
    // Una más nueva que sí cuenta: el botón pasa a la que hoy es la más baja.
    let last = o.cotiza(p, f(21), NAT, both("10", "10"));
    assert_eq!(picks.choose_lowest(&table(&o), &shown), 0);
    assert_eq!(picks.lines(), &BTreeMap::from([(a, line(&o, last, a)), (b, lb)]));
    // Un empate con otro proveedor también se suelta y se cuenta.
    let z = o.proveedor("Z");
    let tie = o.cotiza(z, f(21), NAT, vec![renglon(a, "10", "m", "1", None)]);
    let mut tied = picks.clone();
    assert_eq!(tied.choose_lowest(&table(&o), &shown), 1);
    assert_eq!(tied.lines(), &BTreeMap::from([(b, lb)]));
    assert_eq!(Picks::default().choose_lowest(&table(&o), &shown), 1, "nadie lo había elegido");
    o.haz(Command::VoidQuote { id: tie }).unwrap();
    // Y si ya no queda ninguna que cuente, lo que eligió el botón no se pierde callado.
    let mut none = table(&o);
    for r in &mut none.rows {
        r.lowest.clear();
        r.to_decide.clear();
    }
    assert_eq!(picks.clone().choose_lowest(&none, &shown), 1);
    // Una cotización anulada deja de ofrecerse, y lo elegido de ella se suelta.
    o.haz(Command::VoidQuote { id: q }).unwrap();
    picks.keep_offered(&table(&o));
    assert_eq!(picks.lines().keys().collect::<Vec<_>>(), [&a]);
}
