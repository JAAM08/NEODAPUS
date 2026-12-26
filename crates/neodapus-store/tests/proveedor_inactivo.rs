//! Q‑29 (RN‑40c): las cotizaciones de un proveedor inactivo se ven, no cuentan solas y se
//! incluyen a mano. Decisión de Antonio, 26/12/2026.
mod revision_base;
use revision_base::*;
use std::collections::BTreeSet;

fn activo(o: &mut Obra, id: u64, active: bool) {
    let s = Supplier { active, ..o.c().suppliers.get(id).unwrap().clone() };
    o.haz(Command::SetSupplier(Box::new(s))).unwrap();
}

/// Compara un recurso con esas cotizaciones incluidas.
fn tabla(o: &Obra, r: ResourceId, incluidas: &[u64]) -> CompareRow {
    compare_with(o.s.doc(), &[r], hoy(), &incluidas.iter().copied().collect()).rows.remove(0)
}

fn oferta(t: &CompareRow, l: u64) -> &Offer {
    t.offers.iter().find(|o| o.line == l).expect("se ve")
}

/// «Viejo» cotizó $8 y quedó inactivo; «Vivo», $9. El recurso cuesta $10.
struct Caso {
    o: Obra,
    r: ResourceId,
    viejo: u64,
    q: u64,
    l: u64,
    vivo: u64,
}

fn caso() -> Caso {
    let mut o = Obra::nueva(true);
    let r = o.recurso("A", "m", Some("10"), None);
    let (viejo, b) = (o.proveedor("Viejo"), o.proveedor("Vivo"));
    let q = o.cotiza(viejo, f(5), NAT, vec![renglon(r, "8", "m", "1", None)]);
    let qb = o.cotiza(b, f(5), NAT, vec![renglon(r, "9", "m", "1", None)]);
    let (l, vivo) = (o.renglon1(q), o.renglon1(qb));
    activo(&mut o, viejo, false);
    Caso { o, r, viejo, q, l, vivo }
}

#[test]
fn an_inactive_supplier_is_seen_whole_but_never_wins_alone() {
    let x = caso();
    let t = tabla(&x.o, x.r, &[]);
    let of = oferta(&t, x.l);
    assert_eq!((of.in_project, of.date, of.supplier), (Some(d("8")), f(5), x.viejo), "con sus datos");
    assert!(of.inactive && !of.included && !of.counts() && !of.can_pick() && of.can_include());
    assert_eq!(of.why_not(), Some("proveedor inactivo, sin incluir"));
    assert_eq!((&t.lowest, t.to_decide.len()), (&vec![x.vivo], 0));
    assert_eq!(compare(x.o.s.doc(), &[x.r], hoy()).rows[0], t, "sin incluir nada es lo de siempre");
    assert_eq!(compare(x.o.s.doc(), &[x.r], hoy()).suppliers.len(), 2, "su columna sigue");
    let mut picks = Picks::default();
    let left = picks.choose_lowest(&compare(x.o.s.doc(), &[x.r], hoy()), &[x.r].into());
    assert_eq!((left, picks.lines().get(&x.r)), (0, Some(&x.vivo)));
}

#[test]
fn if_only_inactive_suppliers_quoted_nothing_is_chosen() {
    let mut x = caso();
    let b = x.o.c().quotes.all().iter().find(|q| q.id != x.q).unwrap().supplier;
    activo(&mut x.o, b, false);
    let t = compare(x.o.s.doc(), &[x.r], hoy());
    assert!(t.rows[0].lowest.is_empty() && t.rows[0].to_decide.is_empty() && !t.rows[0].mixed);
    let mut picks = Picks::default();
    assert_eq!(picks.choose_lowest(&t, &[x.r].into()), 0);
    assert!(picks.lines().is_empty());
}

#[test]
fn included_by_hand_it_counts_and_still_says_it_is_inactive() {
    let x = caso();
    let antes = x.o.s.doc().clone();
    let t = tabla(&x.o, x.r, &[x.q]);
    let of = oferta(&t, x.l);
    assert!(of.inactive && of.included && of.counts() && of.can_pick() && !of.can_include());
    assert_eq!(t.lowest, [x.l]);
    assert_eq!(*x.o.s.doc(), antes, "incluirla no toca la obra");
    assert!(!x.o.c().suppliers.get(x.viejo).unwrap().active);
    // Aplicarla vuelve a decir que está inactivo, y sin aceptarlo no pasa.
    let fila = preview_apply(x.o.s.doc(), &[(x.l, None)], hoy()).remove(0);
    assert_eq!(fila.warnings, ["el proveedor «Viejo» está inactivo"]);
}

/// Las reglas de siempre siguen para una incluida: la más nueva, las del mismo día, las
/// vencidas y los empates.
#[test]
fn the_other_rules_apply_to_an_included_one() {
    let mut x = caso();
    // Otra más nueva del mismo proveedor inactivo: la vieja no cuenta aunque se incluya.
    activo(&mut x.o, x.viejo, true);
    let q2 = x.o.cotiza(x.viejo, f(7), NAT, vec![renglon(x.r, "8.5", "m", "1", None)]);
    let l2 = x.o.renglon1(q2);
    activo(&mut x.o, x.viejo, false);
    let t = tabla(&x.o, x.r, &[x.q]);
    assert_eq!(oferta(&t, x.l).why_not(), Some("hay una más reciente del mismo proveedor"));
    assert_eq!(t.lowest, [x.vivo]);
    assert_eq!(tabla(&x.o, x.r, &[x.q, q2]).lowest, [l2]);
    // Otra del mismo día: con duda, decide el usuario.
    activo(&mut x.o, x.viejo, true);
    let q3 = x.o.cotiza(x.viejo, f(7), NAT, vec![renglon(x.r, "8.6", "m", "1", None)]);
    activo(&mut x.o, x.viejo, false);
    let t = tabla(&x.o, x.r, &[q2]);
    assert_eq!((t.lowest.len(), &t.to_decide), (0, &vec![l2]));
    assert_eq!(oferta(&t, l2).doubt, Some(Doubt::SameDay));
    // Sin incluirlas, esas dudas no estorban al que sí cuenta.
    assert_eq!(tabla(&x.o, x.r, &[]).lowest, [x.vivo]);
    // Vencida: ni incluida cuenta, y dice por qué.
    for q in [q2, q3] {
        let y = Quote { valid_until: Some(f(8)), ..x.o.c().quotes.get(q).unwrap().clone() };
        x.o.haz(Command::SetQuote { quote: Box::new(y), keep_amounts: false }).unwrap();
    }
    let t = tabla(&x.o, x.r, &[q2]);
    assert_eq!((oferta(&t, l2).why_not(), &t.lowest), (Some("vencida"), &vec![x.vivo]));
    // Empate entre una incluida y una activa: se dice y no se decide solo.
    let mut y = caso();
    let c = y.o.proveedor("Otro");
    let qc = y.o.cotiza(c, f(5), NAT, vec![renglon(y.r, "8", "m", "1", None)]);
    let lc = y.o.renglon1(qc);
    assert_eq!(tabla(&y.o, y.r, &[]).lowest, [lc]);
    let empate: BTreeSet<_> = tabla(&y.o, y.r, &[y.q]).lowest.into_iter().collect();
    assert_eq!(empate, [y.l, lc].into());
}

/// Una en dólares de un inactivo no hace decir que hay dos monedas en juego.
#[test]
fn a_left_out_currency_does_not_make_the_comparison_mixed() {
    let mut x = caso();
    activo(&mut x.o, x.viejo, true);
    let q = x.o.cotiza(x.viejo, f(9), EXT, vec![renglon(x.r, "0.1", "m", "1", None)]);
    activo(&mut x.o, x.viejo, false);
    assert!(!tabla(&x.o, x.r, &[]).mixed);
    assert!(tabla(&x.o, x.r, &[q]).mixed);
}

/// Se elija desde donde se elija, aplicarla sin aceptar el aviso no se puede.
#[test]
fn no_way_to_apply_it_skips_the_warning() {
    let mut x = caso();
    let sin = preview_apply(x.o.s.doc(), &[(x.l, None)], hoy())[0].item(false).unwrap();
    let e = x.o.haz(Command::ApplyQuotes { items: vec![sin], today: hoy(), at: ya() }).unwrap_err();
    assert!(e.contains("«Viejo» está inactivo") && e.contains("hace falta aceptarlo"), "{e}");
    assert_eq!(x.o.precio(x.r).0, Some(d("10")));
    let historia = x.o.c().prices.of(x.r).unwrap().records().len();
    x.o.aplica(x.l, None).unwrap();
    assert_eq!(x.o.precio(x.r).0, Some(d("8")));
    assert_eq!(x.o.c().prices.of(x.r).unwrap().records().len(), historia + 1);
    assert!(!x.o.c().suppliers.get(x.viejo).unwrap().active, "aplicar no lo reactiva");
}

/// Si se desactiva o se reactiva con la vista previa abierta, no se aplica nada.
#[test]
fn a_change_of_the_supplier_after_the_preview_applies_nothing() {
    for estaba in [true, false] {
        let mut x = caso();
        activo(&mut x.o, x.viejo, estaba);
        let visto = preview_apply(x.o.s.doc(), &[(x.l, None)], hoy())[0].item(true).unwrap();
        activo(&mut x.o, x.viejo, !estaba);
        let antes = x.o.s.doc().clone();
        assert!(x.o.haz(Command::ApplyQuotes { items: vec![visto], today: hoy(), at: ya() }).is_err());
        assert_eq!(*x.o.s.doc(), antes);
    }
}

/// Lo ya elegido se suelta al desactivar a su proveedor, y lo incluido se conserva.
#[test]
fn a_pick_of_a_supplier_that_became_inactive_is_released() {
    let mut x = caso();
    activo(&mut x.o, x.viejo, true);
    for a_mano in [true, false] {
        let mut picks = Picks::default();
        if a_mano {
            picks.toggle(x.r, x.l);
        } else {
            picks.choose_lowest(&compare(x.o.s.doc(), &[x.r], hoy()), &[x.r].into());
        }
        assert_eq!(picks.lines().get(&x.r), Some(&x.l));
        assert_eq!(picks.keep_offered(&compare(x.o.s.doc(), &[x.r], hoy())), 0);
        activo(&mut x.o, x.viejo, false);
        let mut incluida = picks.clone();
        assert_eq!(incluida.keep_offered(&compare_with(x.o.s.doc(), &[x.r], hoy(), &[x.q].into())), 0);
        assert_eq!(incluida.lines().get(&x.r), Some(&x.l));
        assert_eq!(picks.keep_offered(&compare(x.o.s.doc(), &[x.r], hoy())), 1);
        assert!(picks.lines().is_empty());
        activo(&mut x.o, x.viejo, true);
    }
}

fn filas(o: &Obra, sql: &str) -> Vec<String> {
    let db = outside(&o.ruta());
    let mut s = db.prepare(sql).unwrap();
    let n = s.column_count();
    s.query_map([], |r| {
        let v: Result<Vec<rusqlite::types::Value>, _> = (0..n).map(|i| r.get(i)).collect();
        Ok(format!("{:?}", v?))
    })
    .unwrap()
    .map(Result::unwrap)
    .collect()
}

/// Desactivar, incluir, aplicar otra cosa, reactivar, guardar y abrir: cotizaciones e
/// historial quedan letra por letra como estaban, en la obra y en el archivo.
#[test]
fn turning_a_supplier_off_and_on_rewrites_nothing() {
    let mut x = caso();
    activo(&mut x.o, x.viejo, true);
    x.o.aplica(x.l, None).unwrap();
    x.o.guarda_y_abre();
    let tablas = ["quote", "quote_line", "price_record", "resource", "attachment"];
    let archivo = |o: &Obra| tablas.map(|t| filas(o, &format!("SELECT * FROM {t} ORDER BY id")));
    let (doc, disco) = (x.o.s.doc().clone(), archivo(&x.o));
    for active in [false, true] {
        activo(&mut x.o, x.viejo, active);
        tabla(&x.o, x.r, &[x.q]);
        x.o.guarda_y_abre();
        assert_eq!(archivo(&x.o), disco, "activo: {active}");
        let c = x.o.c();
        assert_eq!((c.quotes.all(), c.quote_lines.all()), (doc.catalog.quotes.all(), doc.catalog.quote_lines.all()));
        assert_eq!(c.prices.of(x.r), doc.catalog.prices.of(x.r));
        assert_eq!(c.resources.all(), doc.catalog.resources.all());
    }
    assert_eq!(*x.o.s.doc(), doc, "reactivado, todo es igual");
    // Y vuelve a contar sin incluir nada.
    assert_eq!(tabla(&x.o, x.r, &[]).lowest, [x.l]);
}

#[test]
fn undo_and_redo_of_the_supplier_change_only_whether_it_counts() {
    let mut x = caso();
    let doc = x.o.s.doc().clone();
    for _ in 0..3 {
        x.o.s.undo().unwrap();
        assert_eq!(tabla(&x.o, x.r, &[]).lowest, [x.l], "activo otra vez");
        x.o.s.redo().unwrap();
        assert_eq!(tabla(&x.o, x.r, &[]).lowest, [x.vivo]);
        assert_eq!(*x.o.s.doc(), doc);
    }
}

/// Dos ventanas con la misma obra: si una desactiva al proveedor y guarda, la otra no puede
/// guardar encima un precio que aplicó sin saberlo.
#[test]
fn another_window_that_turned_it_off_stops_the_save() {
    let mut x = caso();
    activo(&mut x.o, x.viejo, true);
    x.o.guarda_y_abre();
    let mut otra = Session::open(&SqliteStore, &x.o.ruta()).unwrap();
    let s = Supplier { active: false, ..x.o.c().suppliers.get(x.viejo).unwrap().clone() };
    otra.execute(Command::SetSupplier(Box::new(s))).unwrap();
    otra.save(&SqliteStore).unwrap();
    x.o.aplica(x.l, None).unwrap();
    let e = x.o.guarda().unwrap_err();
    assert!(e.contains("otra sesión modificó este archivo"), "{e}");
    let disco = Session::open(&SqliteStore, &x.o.ruta()).unwrap();
    assert!(!disco.doc().catalog.suppliers.get(x.viejo).unwrap().active);
    assert_eq!(disco.doc().catalog.prices.of(x.r).unwrap().records().len(), 1);
}

/// Mil comparativos al azar contra la regla escrita otra vez, aparte.
#[test]
fn a_thousand_random_comparisons_follow_the_rule() {
    let mut n = 0x9E37_79B9_7F4A_7C15_u64;
    let mut azar = |m: u64| {
        n ^= n << 13;
        n ^= n >> 7;
        n ^= n << 17;
        n % m
    };
    let (mut con, mut solos) = (0, 0);
    for _ in 0..1000 {
        let mut o = Obra::nueva(false);
        let r = o.recurso("A", "m", Some("10"), None);
        let ps: Vec<u64> = (0..1 + azar(4)).map(|i| o.proveedor(&format!("P{i}"))).collect();
        // (cotización, proveedor, día, precio, vencida)
        let mut qs = Vec::new();
        for _ in 0..1 + azar(6) {
            let (p, dia, precio) = (ps[azar(ps.len() as u64) as usize], 1 + azar(4) as u32, 5 + azar(4));
            let q = o.cotiza(p, f(dia), NAT, vec![renglon(r, &precio.to_string(), "m", "1", None)]);
            let vencida = azar(5) == 0;
            if vencida {
                let y = Quote { valid_until: Some(f(20)), ..o.c().quotes.get(q).unwrap().clone() };
                o.haz(Command::SetQuote { quote: Box::new(y), keep_amounts: false }).unwrap();
            }
            qs.push((q, p, dia, precio, vencida));
        }
        let fuera: BTreeSet<u64> = ps.iter().copied().filter(|_| azar(2) == 0).collect();
        for p in &fuera {
            activo(&mut o, *p, false);
        }
        let incluidas: BTreeSet<u64> = qs.iter().map(|q| q.0).filter(|_| azar(2) == 0).collect();
        // La regla: vigente, la última vigente de su proveedor, y activo o incluida.
        let cuenta = |q: &&(u64, u64, u32, u64, bool)| {
            !q.4 && !qs.iter().any(|z| z.1 == q.1 && !z.4 && z.2 > q.2)
                && (!fuera.contains(&q.1) || incluidas.contains(&q.0))
        };
        let min = qs.iter().filter(cuenta).map(|q| q.3).min();
        let mejores: Vec<_> = qs.iter().filter(cuenta).filter(|q| Some(q.3) == min).collect();
        // Con duda: otra más nueva (que no cuenta) o del mismo día, del mismo proveedor.
        let duda = mejores.iter().any(|q| qs.iter().any(|z| z.0 != q.0 && z.1 == q.1 && z.2 >= q.2));
        let esperado: BTreeSet<u64> = mejores.iter().map(|q| o.renglon1(q.0)).collect();
        let t = compare_with(o.s.doc(), &[r], hoy(), &incluidas).rows.remove(0);
        let (bajo, decidir): (BTreeSet<u64>, BTreeSet<u64>) =
            (t.lowest.iter().copied().collect(), t.to_decide.iter().copied().collect());
        assert_eq!(if duda { &decidir } else { &bajo }, &esperado, "{qs:?} fuera {fuera:?} incluidas {incluidas:?}");
        assert!(if duda { bajo.is_empty() } else { decidir.is_empty() });
        assert_eq!(t.offers.len(), qs.len(), "todas se ven");
        for of in &t.offers {
            assert_eq!(of.inactive, fuera.contains(&of.supplier));
        }
        con += usize::from(!fuera.is_empty() && !esperado.is_empty());
        solos += usize::from(esperado.is_empty());
    }
    assert!(con > 300 && solos > 50, "{con} {solos}");
}
