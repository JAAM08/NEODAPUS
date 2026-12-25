//! Regresiones de la revisión 1 de M1.2.5: Q‑05, Q‑06, Q‑09 y Q‑10, y los bordes de la
//! corrección de Q‑01 a Q‑04 que no están en `significado.rs`.
mod revision_base;
use revision_base::*;

// ------------------------------------------------ Q‑05: copiar en otra moneda

#[test]
fn copying_into_another_currency_asks_like_editing_does() {
    let mut o = Obra::nueva(true);
    let r = o.recurso("A", "m", Some("9"), None);
    let off = o.recurso("B", "m", Some("9"), None);
    let p = o.proveedor("P");
    let q = o.cotiza(p, f(5), EXT, vec![renglon(r, "10", "m", "1", None), renglon(off, "7", "m", "1", None)]);
    // Uno que ya no se cotiza no se copia ni se cuenta.
    let gone = Resource { status: ResourceStatus::Inactive, ..o.c().resources.get(off).unwrap().clone() };
    o.haz(Command::SetResource { resource: Box::new(gone), at: ya(), origin: PriceChange::Captured }).unwrap();
    let (lines, out) = copied_lines(o.c(), q);
    assert_eq!((lines.len(), out), (1, vec!["B".to_string()]));
    let mut x = QuoteForm::for_copy(o.c(), o.c().quotes.get(q).unwrap());
    assert_eq!(x.reinterpreted(o.c()), 0);
    x.currency = Some(NAT);
    assert_eq!(x.reinterpreted(o.c()), 1);
    let before = o.s.doc().clone();
    let e = o.haz(x.command(o.c(), lines.clone(), false).unwrap().unwrap()).unwrap_err();
    assert!(e.contains("otra moneda"), "{e}");
    assert!(before == *o.s.doc());
    // Tampoco entran por el comando de agregar renglones.
    let mine = o.cotiza(p, f(6), NAT, vec![]);
    assert!(o.haz(Command::PutQuoteLines { quote: mine, lines: lines.clone() }).is_err());
    // Confirmado, y en su misma moneda, sí.
    let q2 = o.haz(x.command(o.c(), lines.clone(), true).unwrap().unwrap()).unwrap().quote.unwrap();
    assert_eq!(o.c().lines_of(q2)[0].original_price.0, d("10"));
    x.currency = Some(EXT);
    assert_eq!(x.reinterpreted(o.c()), 0);
    let q3 = o.haz(x.command(o.c(), lines, false).unwrap().unwrap()).unwrap().quote.unwrap();
    assert_eq!((o.c().quotes.get(q3).unwrap().currency, o.c().lines_of(q3).len()), (EXT, 1));
}

// ------------------------------------------------ Q‑06 y Q‑10: captura

fn form(o: &Obra, r: ResourceId, q: u64) -> LineForm {
    LineForm::for_new(o.c().resources.get(r).unwrap(), o.c().quotes.get(q).unwrap())
}

#[test]
fn the_hidden_equivalence_does_not_count_and_comes_back_with_the_box() {
    let mut o = Obra::nueva(false);
    let r = o.recurso("A", "m", Some("9"), None);
    let p = o.proveedor("P");
    let q = o.cotiza(p, f(5), NAT, vec![]);
    let mut x = form(&o, r, q);
    x.price = "900".into();
    let read = |x: &LineForm| x.read(o.c(), RoundingStrategy::default()).map(|l| l.unit_factor);
    for left in ["100", "0", "-3", "abc", ""] {
        (x.unit, x.factor) = ("M".into(), left.into());
        assert_eq!(read(&x), Ok(d("1")), "{left:?}");
    }
    (x.unit, x.factor) = ("caja".into(), "100".into());
    assert_eq!(read(&x), Ok(d("100")));
    // Con otra unidad se sigue pidiendo.
    for bad in ["", "0", "-3", "abc"] {
        x.factor = bad.into();
        assert_eq!(read(&x).unwrap_err()[0].0, LineField::Factor, "{bad:?}");
    }
}

#[test]
fn a_rate_written_as_a_fraction_or_a_factor_is_asked() {
    let mut o = Obra::nueva(false);
    let r = o.recurso("A", "m", Some("9"), None);
    let p = o.proveedor("P");
    let q = o.cotiza(p, f(5), NAT, vec![]);
    let mut x = form(&o, r, q);
    (x.price, x.tax) = ("1160".into(), Some(TaxMode::Included));
    for (t, meant) in [("0.16", "16"), ("1.16", "16"), ("1.08", "8"), ("1.16 %", "16"), ("1.9999", "99.99")] {
        (x.rate, x.small_rate_ok) = (t.into(), false);
        assert!(is_small_rate(t), "{t}");
        let e = x.read(o.c(), RoundingStrategy::default()).unwrap_err();
        assert!(e[0].0 == LineField::Rate && e[0].1.ends_with(&format!("escriba {meant}")), "{t}: {e:?}");
        // Confirmada, vale lo que dice.
        x.small_rate_ok = true;
        let l = x.read(o.c(), RoundingStrategy::default()).unwrap();
        assert_eq!(l.tax_rate, Some(d(t.trim_end_matches(" %"))));
        // El encabezado pregunta igual.
        let mut h = QuoteForm::for_new(o.c(), Some(p), hoy());
        (h.tax, h.rate) = (Some(TaxMode::Included), t.into());
        assert!(h.read(o.c()).unwrap_err().iter().any(|e| e.contains("escriba")), "{t}");
    }
    for t in ["0", "1", "2", "8", "16", "100"] {
        (x.rate, x.small_rate_ok) = (t.into(), false);
        assert!(!is_small_rate(t) && x.read(o.c(), RoundingStrategy::default()).is_ok(), "{t}");
    }
}

// ------------------------------------------------ Q‑09: lo que ya no corresponde

/// Una conexión ajena al programa, con la función que usan sus índices.
fn outside(p: &std::path::Path) -> rusqlite::Connection {
    let db = rusqlite::Connection::open(p).unwrap();
    db.create_scalar_function("neodapus_norm", 1, rusqlite::functions::FunctionFlags::SQLITE_DETERMINISTIC, |c| {
        Ok(norm_v1(&c.get::<String>(0)?))
    })
    .unwrap();
    db
}

fn issues(o: &Obra) -> Vec<String> {
    quote_issues(o.c()).into_iter().map(|i| i.message).collect()
}

#[test]
fn what_no_longer_matches_is_said_and_neither_compared_nor_applied() {
    for (sql, says) in [
        ("UPDATE resource SET unit = 'rollo'", "«CABLE» se cotizó por «m» y ahora es por «rollo»"),
        ("UPDATE resource SET unit = 'caja'", "«CABLE» se cotizó por «m» y ahora es por «caja»"),
        ("UPDATE quote_line SET original_price = '2320', net_price = '2000', comparable_price = '20'", "historial"),
        ("UPDATE quote SET quote_date = '2026-11-06'", "historial"),
        ("UPDATE quote SET currency_role = 'extranjera'", "historial"),
    ] {
        let mut o = Obra::nueva(true);
        let r = o.recurso("CABLE", "m", Some("9"), None);
        let p = o.proveedor("P");
        let q = o.cotiza(p, f(5), NAT, vec![renglon(r, "1160", "caja", "100", Some("16"))]);
        let l = o.renglon1(q);
        o.aplica(l, None).unwrap();
        o.guarda().unwrap();
        assert_eq!(issues(&o), Vec::<String>::new());
        assert_eq!(outside(&o.ruta()).execute(sql, []).unwrap(), 1, "{sql}");
        o.s = Session::open(&SqliteStore, &o.ruta()).unwrap();
        assert!(issues(&o).iter().any(|m| m.contains(says)), "{sql}: {:?}", issues(&o));
        let row = preview_apply(o.s.doc(), &[(l, None)], hoy()).remove(0);
        assert!(row.after.is_none() && row.problem.is_some(), "{sql}");
        let table = compare(o.s.doc(), &[r], hoy());
        assert!(table.rows[0].lowest.is_empty() && table.rows[0].offers[0].why_not().is_some(), "{sql}");
        // Anularla y guardar deja la obra sin ese aviso.
        o.haz(Command::VoidQuote { id: q }).unwrap();
        assert_eq!(issues(&o), Vec::<String>::new(), "{sql}");
        o.guarda().unwrap_or_else(|e| panic!("{sql}: {e}"));
    }
}

/// Un renglón sin aplicar por rollo de 100 m, y el recurso que otro programa pasó a rollo.
#[test]
fn a_line_in_the_unit_of_its_resource_with_an_equivalence_is_not_used() {
    let mut o = Obra::nueva(false);
    let r = o.recurso("CABLE", "m", Some("9"), None);
    let p = o.proveedor("P");
    let q = o.cotiza(p, f(5), NAT, vec![renglon(r, "900", "rollo", "100", None)]);
    let l = o.renglon1(q);
    o.guarda().unwrap();
    outside(&o.ruta()).execute("UPDATE resource SET unit = 'Rollo'", []).unwrap();
    o.s = Session::open(&SqliteStore, &o.ruta()).unwrap();
    assert!(issues(&o)[0].contains("«CABLE» se cotizó con 1 rollo de 100"), "{:?}", issues(&o));
    assert!(preview_apply(o.s.doc(), &[(l, None)], hoy())[0].problem.is_some());
    // Editarlo lo deja en la unidad del recurso, sin equivalencia, y ya se puede usar.
    let x = LineForm::for_edit(o.c().quote_lines.get(l).unwrap());
    let fixed = x.read(o.c(), RoundingStrategy::default()).unwrap();
    assert_eq!(fixed.comparable_price, Some(Money(d("900"))));
    o.haz(Command::PutQuoteLines { quote: q, lines: vec![fixed] }).unwrap();
    assert_eq!(issues(&o), Vec::<String>::new());
    o.aplica(l, None).unwrap();
}

/// La nota del historial se puede cambiar: sin ella no se inventa un aviso.
#[test]
fn an_edited_note_or_a_unit_that_says_without_tax_raise_no_false_alarm() {
    for unit in ["m", "m por día", "pza sin IVA"] {
        let mut o = Obra::nueva(false);
        let r = o.recurso("CABLE", unit, Some("9"), None);
        let p = o.proveedor("P: queda en su bodega");
        let q = o.cotiza(p, f(5), NAT, vec![renglon(r, "900", "rollo", "100", None)]);
        let l = o.renglon1(q);
        o.aplica(l, None).unwrap();
        assert_eq!(issues(&o), Vec::<String>::new(), "{unit}");
        // Escribir distinta la misma unidad tampoco es otra.
        o.unidad(r, &unit.to_uppercase()).unwrap();
        assert_eq!(issues(&o), Vec::<String>::new(), "{unit}");
    }
}

// ------------------------------------------------ bordes de Q‑01 a Q‑04

/// Sin guardar nada, deshacer y rehacer dejan todo igual que antes, sin avisos.
#[test]
fn without_saving_everything_comes_back_exactly() {
    let mut o = Obra::nueva(true);
    let r = o.recurso("CABLE", "m", None, Some("9"));
    let p = o.proveedor("P");
    o.guarda_y_abre();
    let start = o.s.doc().clone();
    o.unidad(r, "rollo").unwrap();
    o.moneda(Some(("EUR", "0.045"))).unwrap();
    o.costo(r, CellField::Foreign, "900").unwrap();
    let q = o.cotiza(p, f(6), EXT, vec![renglon(r, "850", "rollo", "1", None)]);
    let l = o.renglon1(q);
    o.aplica(l, None).unwrap();
    let end = o.s.doc().clone();
    assert_eq!(o.deshaz_todo(), Vec::<String>::new());
    assert_eq!((o.u(r).as_str(), o.precio(r)), ("m", (None, Some(d("9")))));
    let same = |a: &Catalog, b: &Catalog| {
        (a.resources.all(), &a.currencies, a.quotes.all(), a.quote_lines.all())
            == (b.resources.all(), &b.currencies, b.quotes.all(), b.quote_lines.all())
    };
    assert!(same(o.c(), &start.catalog));
    assert_eq!(o.rehaz_todo(), Vec::<String>::new());
    assert!(same(o.c(), &end.catalog));
}

/// Un recurso eliminado que costaba 10 USD, en una obra que se quedó en euros: regresa sin
/// precio, lo dice, y su historial también.
#[test]
fn a_deleted_resource_comes_back_without_a_price_in_another_currency() {
    let mut o = Obra::nueva(true);
    let r = o.recurso("BOMBA", "pza", None, Some("10"));
    let other = o.recurso("CABLE", "m", Some("9"), None);
    let p = o.proveedor("P");
    o.guarda_y_abre();
    o.haz(Command::RemoveResource { id: r }).unwrap();
    o.moneda(Some(("EUR", "0.045"))).unwrap();
    let q = o.cotiza(p, f(6), EXT, vec![renglon(other, "1", "m", "1", None)]);
    let l = o.renglon1(q);
    o.aplica(l, Some(OtherPart::Clear)).unwrap();
    o.guarda().unwrap();
    let said = o.deshaz_todo();
    assert!(said.iter().any(|n| n.contains("«BOMBA» regresa sin su precio")), "{said:?}");
    assert_eq!((o.precio(r), o.c().currencies.foreign.as_ref().unwrap().code.as_str()), ((None, None), "EUR"));
    let history = o.c().prices.of(r).unwrap();
    assert!(history.matches(None) && history.records().len() > 1);
    o.guarda().unwrap();
    assert!(Session::open(&SqliteStore, &o.ruta()).unwrap().doc() == o.s.doc());
    o.rehaz_todo();
    o.guarda().unwrap();
}

/// La cotización que se queda en pesos no recupera el renglón que se le quitó en dólares.
#[test]
fn a_line_does_not_return_to_a_quote_that_stayed_in_another_currency() {
    let mut o = Obra::nueva(true);
    let r = o.recurso("CABLE", "m", Some("9"), None);
    let other = o.recurso("BOMBA", "pza", Some("9"), None);
    let p = o.proveedor("P");
    let q = o.cotiza(p, f(5), EXT, vec![renglon(r, "10", "m", "1", None), renglon(other, "3", "pza", "1", None)]);
    o.guarda_y_abre();
    let (gone, stays) = (o.renglon1(q), o.c().lines_of(q)[1].id);
    o.haz(Command::RemoveQuoteLines { quote: q, ids: vec![gone] }).unwrap();
    let x = Quote { currency: NAT, ..o.c().quotes.get(q).unwrap().clone() };
    o.haz(Command::SetQuote { quote: Box::new(x), keep_amounts: true }).unwrap();
    o.aplica(stays, None).unwrap();
    o.guarda().unwrap();
    let said = o.deshaz_todo();
    assert_eq!(o.c().quotes.get(q).unwrap().currency, NAT);
    assert!(o.c().quote_lines.get(gone).is_none(), "10 USD se leerían como 10 MXN");
    assert!(said.iter().any(|n| n.contains("conserva lo que ya se aplicó")), "{said:?}");
    o.guarda().unwrap();
    o.rehaz_todo();
    o.guarda().unwrap();
}

/// El precio se queda porque su unidad no puede regresar, y está en euros: la moneda tampoco
/// regresa a dólares, aunque ninguna cotización la use.
#[test]
fn currencies_stay_if_a_price_that_stayed_is_written_in_them() {
    let mut o = Obra::nueva(true);
    let r = o.recurso("CABLE", "m", Some("9"), None);
    let p = o.proveedor("P");
    o.guarda_y_abre();
    o.moneda(Some(("EUR", "0.045"))).unwrap();
    let price = CapturedPrice { national: None, foreign: Some(Money(d("900"))), date: f(3) };
    let x = Resource { unit: "rollo".into(), price: Some(price), ..o.c().resources.get(r).unwrap().clone() };
    o.haz(Command::SetResource { resource: Box::new(x), at: ya(), origin: PriceChange::Captured }).unwrap();
    let q = o.cotiza(p, f(6), NAT, vec![renglon(r, "850", "rollo", "1", None)]);
    let l = o.renglon1(q);
    o.aplica(l, Some(OtherPart::Keep)).unwrap();
    o.guarda().unwrap();
    let said = o.deshaz_todo();
    assert_eq!((o.u(r).as_str(), o.precio(r).1), ("rollo", Some(d("900"))));
    assert_eq!(o.c().currencies.foreign.as_ref().unwrap().code, "EUR", "900 EUR se leerían en dólares");
    assert!(said.iter().any(|n| n.contains("Las monedas se quedan") && n.contains("«CABLE»")), "{said:?}");
    o.guarda().unwrap();
    o.rehaz_todo();
    o.guarda().unwrap();
}

/// Un registro que cita un renglón que ya no está regresa sin la cita, no con una rota.
#[test]
fn a_record_never_comes_back_citing_a_line_that_is_gone() {
    let mut o = Obra::nueva(false);
    let r = o.recurso("CABLE", "m", Some("9"), None);
    let p = o.proveedor("P");
    let before = o.c().state_of(r);
    let q = o.cotiza(p, f(6), NAT, vec![renglon(r, "8", "m", "1", None)]);
    let l = o.renglon1(q);
    o.aplica(l, None).unwrap();
    let applied = o.c().state_of(r);
    o.haz(Command::ReturnResource(Box::new(before))).unwrap();
    o.haz(Command::RemoveQuote { id: q }).unwrap();
    o.haz(Command::ReturnResource(Box::new(applied))).unwrap();
    assert_eq!(o.precio(r).0, Some(d("8")));
    assert!(o.c().prices.of(r).unwrap().records().iter().all(|x| x.quote_line.is_none()));
    o.c().check().unwrap();
    o.guarda().unwrap();
    assert!(Session::open(&SqliteStore, &o.ruta()).unwrap().doc() == o.s.doc());
}
