//! Los diez pasos de «Qué probar de M1.2.5 en Windows», con la obra de demostración: los
//! resultados que promete la hoja salen de aquí. No sustituye la prueba a mano.
mod revision_base;
use neodapus_app::demo::demo_document;
use revision_base::*;

/// Una obra es costo directo, proveedores y cotizaciones.
fn resumen(o: &Obra) -> (String, usize, usize) {
    (o.s.totals().direct_cost.0.to_string(), o.c().suppliers.all().len(), o.c().quotes.all().len())
}

#[test]
fn the_ten_steps_of_the_sheet_give_what_it_says() {
    let mut o = Obra::nueva(false);
    o.s = Session::from_document(demo_document(), None);
    o.guarda_y_abre();
    let r = o.c().resources.all().iter().find(|r| r.code == "MAT-007").unwrap().id;
    let pesos = |o: &Obra| o.precio(r).0;
    let hoy = hoy();
    let ventana = |o: &Obra| compare(o.s.doc(), &[r], hoy);
    assert_eq!((pesos(&o), resumen(&o).0.as_str()), (Some(d("9.10")), "467750.65"));

    // 1. Dos proveedores; un nombre repetido no se acepta.
    let (a, b) = (o.proveedor("Proveedor A"), o.proveedor("Proveedor B"));
    assert!(o.haz(Command::AddSupplier(Box::new(Supplier::new("proveedor a")))).is_err());

    // 2. $1,160 por caja de 100 m con IVA son $10.00 por metro.
    let qa = o.cotiza(a, hoy, NAT, vec![renglon(r, "1160", "caja", "100", Some("16"))]);
    let la = o.c().lines_of(qa)[0].clone();
    assert_eq!(la.comparable_price, Some(Money(d("10"))));

    // 3. $9.80 sin IVA es el más bajo.
    let qb = o.cotiza(b, hoy, NAT, vec![renglon(r, "9.80", "m", "1", None)]);
    let lb = o.renglon1(qb);
    assert_eq!(ventana(&o).rows[0].lowest, [lb]);

    // 4. La vista previa dice $9.10 y $9.80, sin avisos; se aplica.
    let mut picks = Picks::default();
    picks.choose_lowest(&ventana(&o), &[r].into());
    assert_eq!(picks.lines().get(&r), Some(&lb));
    let fila = preview_apply(o.s.doc(), &[(lb, None)], hoy).remove(0);
    assert_eq!(fila.before.and_then(|p| p.national), Some(Money(d("9.10"))));
    assert_eq!(fila.after.and_then(|p| p.national), Some(Money(d("9.80"))));
    assert!(fila.warnings.is_empty() && fila.problem.is_none(), "{fila:?}");
    o.aplica(lb, None).unwrap();
    assert_eq!(pesos(&o), Some(d("9.80")));

    // 5. Ctrl+Z y Ctrl+Y.
    o.s.undo().unwrap();
    assert_eq!(pesos(&o), Some(d("9.10")));
    o.s.redo().unwrap();
    assert_eq!(pesos(&o), Some(d("9.80")));

    // 6. Otra del mismo proveedor y del mismo día, a $0.98: ninguna se elige sola, y a mano
    // pide aceptar dos avisos.
    let qc = o.cotiza(b, hoy, NAT, vec![renglon(r, "0.98", "m", "1", None)]);
    let lc = o.renglon1(qc);
    let t = ventana(&o);
    assert!(t.rows[0].lowest.is_empty());
    for l in [lb, lc] {
        assert_eq!(t.rows[0].offers.iter().find(|x| x.line == l).unwrap().doubt, Some(Doubt::SameDay));
    }
    let mut picks = Picks::default();
    picks.choose_lowest(&t, &[r].into());
    assert!(picks.lines().is_empty());
    let avisos = &preview_apply(o.s.doc(), &[(lc, None)], hoy)[0].warnings;
    assert!(avisos.iter().any(|w| w.contains("es 10 veces más bajo")), "{avisos:?}");
    assert!(avisos.iter().any(|w| w.contains("misma fecha")), "{avisos:?}");

    // 7. Lo aplicado no se cambia ni se elimina; anularlo conserva el precio.
    let cambiada = QuoteLine { original_price: Money(d("5")), ..o.c().quote_lines.get(lb).unwrap().clone() };
    assert!(o.haz(Command::PutQuoteLines { quote: qb, lines: vec![cambiada] }).is_err());
    assert!(o.haz(Command::RemoveQuote { id: qb }).is_err());
    o.haz(Command::VoidQuote { id: qb }).unwrap();
    assert_eq!(pesos(&o), Some(d("9.80")));

    // 8. La nota cambia y Ctrl+Z la regresa; el precio y el comparativo no se mueven.
    let nota = |o: &Obra| o.c().prices.of(r).unwrap().last().unwrap().note.clone();
    let (antes, tabla) = (nota(&o), ventana(&o));
    let record = o.c().prices.of(r).unwrap().records().len() - 1;
    let dice = "queda en $8.00 por kg sin IVA";
    o.haz(Command::SetPriceNote { resource: r, record, note: dice.into() }).unwrap();
    assert_eq!((nota(&o).as_str(), pesos(&o)), (dice, Some(d("9.80"))));
    assert_eq!(ventana(&o), tabla);
    o.s.undo().unwrap();
    assert_eq!(nota(&o), antes);

    // 9. MAT-007 tiene precio de hoy; los demás son del 1 de diciembre de 2026.
    let fecha = |code: &str| o.c().resources.all().iter().find(|x| x.code == code).unwrap().price.unwrap().date;
    assert_eq!((fecha("MAT-007"), fecha("MAT-006")), (hoy, NaiveDate::from_ymd_opt(2026, 12, 1).unwrap()));

    // 10. Guardar, cerrar y abrir: lo mismo.
    let antes = (resumen(&o), o.c().clone());
    assert_eq!(antes.0, ("467750.65".into(), 2, 3));
    o.guarda_y_abre();
    assert_eq!((resumen(&o), o.c().clone()), antes);

    // Aparte, lo que la hoja invita a ver de Q‑29: con el Proveedor A inactivo sus $10.00 se
    // ven, no cuentan solos y se pueden incluir; reactivado, todo queda como estaba.
    let estado = |o: &Obra, incluidas: &[u64]| {
        let t = compare_with(o.s.doc(), &[r], hoy, &incluidas.iter().copied().collect()).rows.remove(0);
        let x = t.offers.iter().find(|x| x.quote == qa).unwrap().clone();
        (t.lowest, x.in_project, x.inactive, x.counts())
    };
    let activo = |o: &mut Obra, active: bool| {
        let s = Supplier { active, ..o.c().suppliers.get(a).unwrap().clone() };
        o.haz(Command::SetSupplier(Box::new(s))).unwrap();
    };
    activo(&mut o, false);
    assert_eq!(estado(&o, &[]), (vec![lc], Some(d("10")), true, false));
    assert_eq!(estado(&o, &[qa]), (vec![lc], Some(d("10")), true, true));
    activo(&mut o, true);
    assert_eq!(estado(&o, &[]), (vec![lc], Some(d("10")), false, true));
    assert_eq!(*o.c(), antes.1);
}
