//! Lo que se cotizó o se capturó en una unidad o una moneda no puede terminar leyéndose en
//! otra, tampoco al deshacer después de guardar (RN‑42b, D‑070).
mod revision_base;
use revision_base::*;

/// Una cotización por metro que se quitó, la unidad que pasó a rollo, y otra cotización por
/// rollo que se aplicó y se guardó. Al deshacer, la primera regresa y el recurso sigue en rollo.
#[test]
fn deshacer_no_deja_una_cotizacion_por_metro_en_un_recurso_por_rollo() {
    for misma in [true, false] {
        let mut o = Obra::nueva(false);
        let r = o.recurso("CABLE", "m", Some("9"), None);
        let (a, b) = (o.proveedor("Uno"), o.proveedor("Dos"));
        let q = o.cotiza(a, f(5), NAT, vec![renglon(r, "10", "m", "1", None)]);
        o.guarda_y_abre();
        let viejo = o.renglon1(q);
        o.haz(Command::RemoveQuoteLines { quote: q, ids: vec![viejo] }).unwrap();
        o.unidad(r, "rollo").unwrap();
        let q2 = if misma {
            o.haz(Command::PutQuoteLines { quote: q, lines: vec![renglon(r, "900", "rollo", "1", None)] }).unwrap();
            q
        } else {
            o.cotiza(b, f(6), NAT, vec![renglon(r, "900", "rollo", "1", None)])
        };
        let l2 = o.c().lines_of(q2).last().unwrap().id;
        o.aplica(l2, None).unwrap();
        o.guarda().unwrap();
        let dicho = o.deshaz_todo();
        let regreso = o.c().quote_lines.get(viejo).cloned();
        let guardar = o.guarda();
        println!("unidad {:?}, renglón {:?}, guardar {guardar:?}\n{dicho:#?}", o.u(r), regreso);
        if let Some(l) = regreso {
            println!("resumen: {}", line_summary(&l, &o.u(r), "MXN", RoundingStrategy::default()));
            assert!(same_unit(&o.u(r), "m"), "misma cotización {misma}: $10 por metro se lee por «{}»", o.u(r));
        }
    }
}

/// Lo mismo con la moneda: $10 dólares no pueden leerse como euros.
#[test]
fn deshacer_no_deja_una_cotizacion_en_dolares_leida_en_euros() {
    let mut o = Obra::nueva(true);
    let r = o.recurso("CABLE", "m", Some("9"), None);
    let a = o.proveedor("Uno");
    let q = o.cotiza(a, f(5), EXT, vec![renglon(r, "10", "m", "1", None)]);
    o.guarda_y_abre();
    o.haz(Command::RemoveQuote { id: q }).unwrap();
    o.moneda(Some(("EUR", "0.045"))).unwrap();
    let q2 = o.cotiza(a, f(6), EXT, vec![renglon(r, "11", "m", "1", None)]);
    let l2 = o.renglon1(q2);
    o.aplica(l2, Some(OtherPart::Clear)).unwrap();
    o.guarda().unwrap();
    let dicho = o.deshaz_todo();
    let hay = o.c().quotes.get(q).is_some();
    let cod = o.c().currencies.foreign.as_ref().map(|x| x.code.clone());
    println!("hay {hay}, moneda {cod:?}, guardar {:?}\n{dicho:#?}", o.guarda());
    assert!(!hay || cod.as_deref() == Some("USD"), "una cotización de 10 USD quedó en {cod:?}");
}

/// El precio por metro no puede regresar a un recurso que se quedó en rollo.
#[test]
fn deshacer_no_regresa_el_precio_por_metro_a_un_recurso_por_rollo() {
    let mut o = Obra::nueva(false);
    let r = o.recurso("CABLE", "m", Some("9"), None);
    o.guarda_y_abre();
    // En la ficha se cambia la unidad y su precio a la vez.
    let nuevo = Resource {
        unit: "rollo".into(),
        price: Some(CapturedPrice { national: Some(Money(d("900"))), foreign: None, date: f(3) }),
        ..o.c().resources.get(r).unwrap().clone()
    };
    o.haz(Command::SetResource { resource: Box::new(nuevo), at: ya(), origin: PriceChange::Captured }).unwrap();
    let a = o.proveedor("Uno");
    let q = o.cotiza(a, f(6), NAT, vec![renglon(r, "850", "rollo", "1", None)]);
    let l = o.renglon1(q);
    o.aplica(l, None).unwrap();
    o.guarda().unwrap();
    let dicho = o.deshaz_todo();
    println!("{} {:?} guardar {:?}\n{dicho:#?}", o.u(r), o.precio(r), o.guarda());
    let x = (o.u(r), o.precio(r).0.unwrap());
    assert!(x != ("rollo".to_string(), d("9")), "quedó en $9.00 por rollo; $9.00 era el metro");
}

/// El precio de 10 USD no puede quedar como 10 EUR.
#[test]
fn deshacer_no_regresa_el_precio_en_dolares_a_una_obra_que_se_quedo_en_euros() {
    let mut o = Obra::nueva(true);
    let r = o.recurso("BOMBA", "pza", None, Some("10"));
    let otro = o.recurso("CABLE", "m", Some("9"), None);
    o.guarda_y_abre();
    o.costo(r, CellField::National, "200").unwrap();
    o.costo(r, CellField::Foreign, "").unwrap();
    o.moneda(Some(("EUR", "0.045"))).unwrap();
    let a = o.proveedor("Uno");
    let q = o.cotiza(a, f(6), EXT, vec![renglon(otro, "1", "m", "1", None)]);
    let l = o.renglon1(q);
    o.aplica(l, Some(OtherPart::Clear)).unwrap();
    o.guarda().unwrap();
    let dicho = o.deshaz_todo();
    let cod = o.c().currencies.foreign.as_ref().map(|x| x.code.clone());
    println!("{cod:?} {:?} guardar {:?}\n{dicho:#?}", o.precio(r), o.guarda());
    assert!(!(cod.as_deref() == Some("EUR") && o.precio(r).1 == Some(d("10"))), "10 dólares quedaron como 10 euros");
}

/// Lo mismo, visto en la ventana: rollo de 100 m a $900. Regresa como «$900 por rollo = $9 por
/// rollo» y se deja aplicar sin un solo aviso.
#[test]
fn el_renglon_que_regresa_mal_no_se_puede_aplicar() {
    let mut o = Obra::nueva(false);
    let r = o.recurso("CABLE", "m", Some("9"), None);
    let a = o.proveedor("Uno");
    let q = o.cotiza(a, f(5), NAT, vec![renglon(r, "900", "rollo", "100", None)]);
    o.guarda_y_abre();
    let viejo = o.renglon1(q);
    o.haz(Command::RemoveQuoteLines { quote: q, ids: vec![viejo] }).unwrap();
    o.unidad(r, "rollo").unwrap();
    o.haz(Command::PutQuoteLines { quote: q, lines: vec![renglon(r, "950", "rollo", "1", None)] }).unwrap();
    let nuevo = o.renglon1(q);
    o.aplica(nuevo, None).unwrap();
    o.guarda().unwrap();
    o.deshaz_todo();
    o.guarda().unwrap();
    let Some(l) = o.c().quote_lines.get(viejo) else { return };
    println!(
        "{}; precio de hoy {:?} por {}",
        line_summary(l, &o.u(r), "MXN", RoundingStrategy::default()),
        o.precio(r).0,
        o.u(r)
    );
    println!("validación: {:?}", quote_issues(o.c()).iter().map(|i| &i.message).collect::<Vec<_>>());
    let fila = preview_apply(o.s.doc(), &[(viejo, None)], hoy()).remove(0);
    println!("vista previa: queda {:?}, impide {:?}, avisos {:?}", fila.after, fila.problem, fila.warnings);
    assert!(fila.after.is_none(), "se deja aplicar un precio por metro a un recurso por rollo");
}

/// La unidad y el precio cambiados en dos pasos, celda por celda.
#[test]
fn lo_mismo_con_la_unidad_y_el_precio_en_dos_pasos() {
    let mut o = Obra::nueva(false);
    let r = o.recurso("CABLE", "m", Some("9"), None);
    let a = o.proveedor("Uno");
    o.guarda_y_abre();
    o.unidad(r, "rollo").unwrap();
    o.costo(r, CellField::National, "900").unwrap();
    let q = o.cotiza(a, f(6), NAT, vec![renglon(r, "850", "rollo", "1", None)]);
    let l = o.renglon1(q);
    o.aplica(l, None).unwrap();
    o.guarda().unwrap();
    o.deshaz_todo();
    assert_ne!((o.u(r).as_str(), o.precio(r).0), ("rollo", Some(d("9"))), "$9.00 era el metro");
}
