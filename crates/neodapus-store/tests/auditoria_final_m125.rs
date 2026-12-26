//! Regresiones de la auditoría final de M1.2.5: Q‑21 (una nota no es un dato) Q‑23 (una
//! obra con las columnas acomodadas en M1.2.5, abierta con M1.2.4), Q‑25 y Q‑26 (avisos que
//! faltaban al aplicar).
mod revision_base;
use revision_base::*;

// ------------------------------------------------ Q‑21

/// Una obra con un precio aplicado de una cotización: $8.00 por metro.
fn aplicado() -> (Obra, ResourceId, u64) {
    let mut o = Obra::nueva(false);
    let r = o.recurso("A", "m", Some("9"), None);
    let p = o.proveedor("P");
    let q = o.cotiza(p, f(5), NAT, vec![renglon(r, "8", "m", "1", None)]);
    let l = o.renglon1(q);
    o.aplica(l, None).unwrap();
    o.guarda_y_abre();
    (o, r, l)
}

fn anota(o: &mut Obra, r: ResourceId, nota: &str) {
    let record = o.c().prices.of(r).unwrap().records().len() - 1;
    o.haz(Command::SetPriceNote { resource: r, record, note: nota.into() }).unwrap();
}

/// Lo que se escriba a mano en la nota no cambia si la cotización cuenta, ni el precio, la
/// unidad, el IVA o el historial.
#[test]
fn a_note_written_by_hand_never_changes_what_a_quote_says() {
    let (mut o, r, l) = aplicado();
    let generada = o.c().prices.of(r).unwrap().last().unwrap().note.clone();
    let antes = o.c().clone();
    for nota in [
        "queda en $8.00 por kg sin IVA".to_string(),
        "Comparado con otro: queda en $8.00 por kg sin IVA".into(),
        "Total: queda en 5 por caja".into(),
        "Precio comparable sin IVA. Cotización de P: queda en $8.00 MXN por kg sin IVA".into(),
        "Precio comparable sin IVA. Cotización de P. $8.00 MXN por kg (sin IVA): queda en $9.00 MXN por kg sin IVA"
            .into(),
        format!("{generada}. El otro: queda en $8.00 MXN por kg sin IVA"),
        format!("{generada} Revisado con Juan"),
        generada.replace("por m sin IVA", "por kg sin IVA"),
        // Un resumen completo, copiado para otra unidad, sin ser la nota del programa.
        "Comparar. $8.00 MXN por m (sin IVA), 1 m trae 1 kg: queda en $8.00 MXN por kg sin IVA".into(),
        String::new(),
    ] {
        anota(&mut o, r, &nota);
        for abierta in [false, true] {
            if abierta {
                o.guarda_y_abre();
            }
            assert!(outdated_lines(o.c()).is_empty(), "«{nota}»: {:?}", outdated_lines(o.c()));
            assert_eq!(compare(o.s.doc(), &[r], hoy()).rows[0].lowest, [l], "«{nota}»");
            assert_eq!(o.c().quote_lines.get(l), antes.quote_lines.get(l), "el renglón, con su IVA");
            assert_eq!(o.c().resources.get(r), antes.resources.get(r), "unidad y precio");
            let (h, a) = (o.c().prices.of(r).unwrap().records(), antes.prices.of(r).unwrap().records());
            assert_eq!(h.len(), a.len());
            for (x, y) in h.iter().zip(a) {
                assert_eq!((&x.price, &x.snapshot, x.quote_line), (&y.price, &y.snapshot, y.quote_line));
            }
            assert_eq!(h.last().unwrap().note, nota);
        }
    }
}

/// La protección de Q‑09 sigue: si otro programa cambió la unidad, el texto que escribió
/// NEODAPUS lo descubre, también si el proveedor cambió de nombre o la unidad es rara.
#[test]
fn a_unit_changed_outside_is_still_found() {
    for (unidad, cotizada, trae) in [("m", "m", "1"), ("m", "caja", "8"), ("m sin IVA", "caja", "2.5")] {
        for iva in [None, Some("16")] {
            let mut o = Obra::nueva(true);
            let r = o.recurso("A", unidad, None, Some("9"));
            let p = o.proveedor("P: queda en su bodega. S.A.");
            let q = o.cotiza(p, f(5), EXT, vec![renglon(r, "80.123456", cotizada, trae, iva)]);
            let l = o.renglon1(q);
            o.aplica(l, None).unwrap();
            o.guarda_y_abre();
            assert!(outdated_lines(o.c()).is_empty());
            outside(&o.ruta())
                .execute_batch("UPDATE resource SET unit = 'rollo'; UPDATE supplier SET name = 'Otro'")
                .unwrap();
            o.s = Session::open(&SqliteStore, &o.ruta()).unwrap();
            let dice = outdated_lines(o.c());
            assert_eq!(
                dice.get(&l).map(String::as_str),
                Some(format!("«A» se cotizó por «{unidad}» y ahora es por «rollo»").as_str()),
                "{cotizada} {iva:?}"
            );
        }
    }
}

// ------------------------------------------------ Q‑23

/// Todo lo que dice el archivo, tabla por tabla, menos la marca de guardado.
fn contenido(o: &Obra) -> std::collections::BTreeMap<String, Vec<String>> {
    let db = outside(&o.ruta());
    let mut names = db.prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name").unwrap();
    let names: Vec<String> = names.query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect();
    names
        .into_iter()
        .map(|t| {
            let mut s = db.prepare(&format!("SELECT * FROM \"{t}\"")).unwrap();
            let n = s.column_count();
            let rows = s
                .query_map([], |r| {
                    let v: Result<Vec<rusqlite::types::Value>, _> = (0..n).map(|i| r.get(i)).collect();
                    Ok(format!("{:?}", v?))
                })
                .unwrap()
                .map(Result::unwrap)
                .filter(|r| !r.contains("save_token"))
                .collect();
            (t, rows)
        })
        .collect()
}

/// M1.2.4 no conoce la columna del proveedor y por eso avisa. Lo que está en juego es solo
/// el acomodo: mover y mostrar columnas no escribe nada fuera de `resource_column`.
#[test]
fn arranging_columns_writes_nothing_but_the_arrangement() {
    let lista = ResourceList::Kind(ResourceKind::Material);
    let (mut o, _, _) = aplicado();
    let antes = contenido(&o);
    let mut cols = o.s.doc().resource_columns.of(lista);
    cols.swap(4, 5);
    let i = cols.iter().position(|c| c.column == ResourceColumn::Supplier).unwrap();
    (cols[i].visible, cols[i].width) = (true, Some(140));
    o.haz(Command::SetResourceColumns { list: lista, columns: cols.clone() }).unwrap();
    o.guarda_y_abre();
    assert_eq!(o.s.doc().resource_columns.of(lista), cols, "aquí no se pierde nada");
    let mut despues = contenido(&o);
    assert_eq!(despues.insert("resource_column".into(), Vec::new()).unwrap().len(), cols.len());
    assert_eq!(despues, antes);
}

// ------------------------------------------------ Q‑25 y Q‑26

fn avisos(o: &Obra, l: u64, otra: Option<OtherPart>) -> Vec<String> {
    preview_apply(o.s.doc(), &[(l, otra)], hoy())[0].warnings.clone()
}

/// Un salto de diez veces se avisa aunque la cotización esté en la otra moneda, y una vez.
#[test]
fn a_big_jump_is_said_also_across_currencies_and_only_once() {
    // El dólar vale 20: precio de hoy en pesos, cotizado, su moneda, qué hacer con la otra
    // parte y cuántas veces cambia el costo.
    for (hoy_n, hoy_e, cotizado, moneda, otra, veces) in [
        (Some("100"), None, "100", EXT, Some(OtherPart::Clear), Some("20 veces más alto")),
        (Some("100"), None, "100", EXT, Some(OtherPart::Keep), Some("21 veces más alto")),
        (Some("100"), None, "50", EXT, Some(OtherPart::Clear), Some("10 veces más alto")),
        (Some("100"), None, "49.99", EXT, Some(OtherPart::Clear), None),
        (Some("100"), None, "5", EXT, Some(OtherPart::Clear), None),
        (None, Some("5"), "5", NAT, Some(OtherPart::Clear), Some("20 veces más bajo")),
        (None, Some("5"), "100", NAT, Some(OtherPart::Clear), None),
        // En la misma moneda sigue saliendo el de siempre, y no los dos.
        (Some("100"), None, "2000", NAT, None, Some("20 veces más alto")),
        // Mientras falta contestar no hay costo nuevo que comparar.
        (Some("100"), None, "100", EXT, None, None),
        // Un cero tiene su propio aviso.
        (Some("0"), None, "100", EXT, Some(OtherPart::Clear), None),
    ] {
        let mut o = Obra::nueva(true);
        let r = o.recurso("A", "m", hoy_n, hoy_e);
        let p = o.proveedor("P");
        let q = o.cotiza(p, f(5), moneda, vec![renglon(r, cotizado, "m", "1", None)]);
        let l = o.renglon1(q);
        let saltos: Vec<_> = avisos(&o, l, otra).into_iter().filter(|w| w.contains(" veces ")).collect();
        let caso = format!("{hoy_n:?} {hoy_e:?} {cotizado} {otra:?}: {saltos:?}");
        assert_eq!(saltos.len(), usize::from(veces.is_some()), "{caso}");
        assert!(veces.is_none_or(|v| saltos[0].contains(v)), "{caso}");
        if veces.is_some() {
            let x = preview_apply(o.s.doc(), &[(l, otra)], hoy())[0].item(false).unwrap();
            let sin = Command::ApplyQuotes { items: vec![x], today: hoy(), at: ya() };
            assert!(o.haz(sin).unwrap_err().contains("hace falta aceptarlo"), "{caso}");
        }
    }
}

/// Un precio que la fórmula del recurso no admite lo dice, con su motivo.
#[test]
fn a_price_that_breaks_the_formula_is_said_before_applying() {
    let mut o = Obra::nueva(false);
    let r = o.recurso("A", "m", Some("100"), None);
    let x = Resource { formula_national: "100 / (costo - 50)".into(), ..o.c().resources.get(r).unwrap().clone() };
    o.haz(Command::SetResource { resource: Box::new(x), origin: PriceChange::Captured, at: ya() }).unwrap();
    let p = o.proveedor("P");
    let mut l = Vec::new();
    for (dia, precio) in [(5, "50"), (6, "60")] {
        let q = o.cotiza(p, f(dia), NAT, vec![renglon(r, precio, "m", "1", None)]);
        l.push(o.renglon1(q));
    }
    let malo = avisos(&o, l[0], None);
    let dice = malo.iter().find(|w| w.contains("queda con error")).expect("avisa");
    assert!(dice.contains("cero"), "{dice}");
    assert!(avisos(&o, l[1], None).iter().all(|w| !w.contains("error")));
}

// ------------------------------------------------ Q‑27

/// Dos precios que se ven iguales empatan, estén en la moneda que estén; uno que se ve
/// distinto, aunque sea por una diezmilésima, no.
#[test]
fn prices_that_look_the_same_are_a_tie() {
    for (pesos, empatan) in [("99.255", true), ("99.2549", false), ("99.2551", false)] {
        let mut o = Obra::nueva(false);
        // 19.8510 pesos por dólar, escrito al revés con doce decimales.
        o.moneda(Some(("USD", "0.050375295955"))).unwrap();
        let r = o.recurso("A", "m", Some("100"), None);
        let (p, z) = (o.proveedor("P"), o.proveedor("Z"));
        let a = o.cotiza(p, f(5), NAT, vec![renglon(r, pesos, "m", "1", None)]);
        let b = o.cotiza(z, f(5), EXT, vec![renglon(r, "5", "m", "1", None)]);
        let (a, b) = (o.renglon1(a), o.renglon1(b));
        let t = compare(o.s.doc(), &[r], hoy());
        let bajo = &t.rows[0].lowest;
        assert_eq!(bajo.len(), if empatan { 2 } else { 1 }, "{pesos}: {bajo:?}");
        assert!(empatan || *bajo == [if pesos == "99.2549" { a } else { b }]);
        let mut picks = Picks::default();
        picks.choose_lowest(&t, &[r].into());
        assert_eq!(picks.lines().is_empty(), empatan, "un empate no se decide solo");
        // Lo que se aplica es el precio completo, no el que se enseña.
        o.aplica(b, Some(OtherPart::Clear)).unwrap();
        assert_eq!(o.precio(r), (None, Some(d("5"))));
    }
}

/// Q‑31: el motivo se lee como se escribió, con «IVA» en mayúsculas.
#[test]
fn the_reason_keeps_its_capitals() {
    let mut o = Obra::nueva(false);
    let r = o.recurso("A", "m", Some("10"), None);
    let p = o.proveedor("P");
    let mut l = renglon(r, "116", "m", "1", None);
    l.tax_mode = neodapus_domain::TaxMode::Included;
    l.tax_rate = None;
    o.cotiza(p, f(5), NAT, vec![l]);
    let t = compare(o.s.doc(), &[r], hoy());
    let text = t.rows[0].offers[0].explained("Así".into());
    assert!(text.starts_with("Así. No cuenta: ") && text.contains("IVA") && !text.contains("iva"), "{text}");
}
