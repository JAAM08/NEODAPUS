//! Deshacer regresa. Sin guardar, cada Ctrl+Z deja la obra exactamente como estaba y cada
//! Ctrl+Y la vuelve a dejar igual, sin avisos. Guardando a ratos, mientras no se avise que
//! algo se quedó, también regresa igual.
mod revision_base;
use revision_base::*;

/// Números al azar que se repiten con la misma semilla.
struct Dado(u64);
impl Dado {
    fn tira(&mut self, caras: usize) -> usize {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as usize % caras.max(1)
    }
    fn uno<T: Clone>(&mut self, v: &[T]) -> Option<T> {
        (!v.is_empty()).then(|| v[self.tira(v.len())].clone())
    }
}

/// En qué se parecen dos catálogos: nada, si son el mismo. `historial`: también sus
/// registros, que después de guardar crecen en lugar de quitarse. Los contadores no cuentan.
fn distintos(a: &Catalog, b: &Catalog, historial: bool) -> Vec<&'static str> {
    // La fecha de modificación de un recurso sí avanza cuando su historial guardado crece.
    let recursos = |c: &Catalog| {
        let sin_hora = |r: &Resource| Resource { updated: r.updated.filter(|_| historial), ..r.clone() };
        let mut v: Vec<_> = c.resources.all().iter().map(sin_hora).collect();
        v.sort_by_key(|r| r.id);
        v
    };
    let renglones = |c: &Catalog| {
        let mut v = c.quote_lines.all().to_vec();
        v.sort_by_key(|l| l.id);
        v
    };
    let cotizaciones = |c: &Catalog| {
        let mut v = c.quotes.all().to_vec();
        v.sort_by_key(|q| q.id);
        v
    };
    [
        ("recursos", recursos(a) == recursos(b)),
        ("renglones", renglones(a) == renglones(b)),
        ("cotizaciones", cotizaciones(a) == cotizaciones(b)),
        ("proveedores", a.suppliers.all() == b.suppliers.all()),
        ("monedas", a.currencies == b.currencies),
        ("historial", !historial || a.prices.all().eq(b.prices.all())),
    ]
    .into_iter()
    .filter_map(|(que, igual)| (!igual).then_some(que))
    .collect()
}

fn algo(o: &mut Obra, x: &mut Dado) {
    let c = o.c();
    let recursos: Vec<_> = c.resources.all().iter().map(|r| r.id).collect();
    let cotizaciones: Vec<_> = c.quotes.all().iter().map(|q| q.id).collect();
    let renglones: Vec<_> = c.quote_lines.all().iter().map(|l| (l.quote, l.id)).collect();
    let proveedores: Vec<_> = c.suppliers.all().iter().filter(|s| s.active).map(|s| s.id).collect();
    let Some(r) = x.uno(&recursos) else { return };
    let unidad = ["m", "rollo", "pza"][x.tira(3)];
    // Lo que no se pueda se rechaza, y entonces no hay paso que deshacer.
    let _ = match x.tira(16) {
        0 | 1 => match set_cell(o.c(), r, CellField::Unit, unidad, ya(), hoy()) {
            Ok(Some(c)) => o.haz(c),
            _ => return,
        },
        2 => {
            let campo = [CellField::National, CellField::Foreign][x.tira(2)];
            let costo = if x.tira(4) == 0 { String::new() } else { (100 + x.tira(900)).to_string() };
            match set_cell(o.c(), r, campo, &costo, ya(), hoy()) {
                Ok(Some(c)) => o.haz(c),
                _ => return,
            }
        }
        3 => {
            let price = Some(CapturedPrice {
                national: Some(Money((1_000 + x.tira(900) as i64).into())),
                foreign: None,
                date: f(3),
            });
            let resource = Resource { unit: unidad.into(), price, ..o.c().resources.get(r).unwrap().clone() };
            o.haz(Command::SetResource { resource: Box::new(resource), at: ya(), origin: PriceChange::Captured })
        }
        4 => o.moneda([None, Some(("USD", "0.05")), Some(("EUR", "0.045"))][x.tira(3)]),
        5..=7 => {
            let Some(p) = x.uno(&proveedores) else { return };
            let moneda = if o.c().currencies.foreign.is_some() && x.tira(3) == 0 { EXT } else { NAT };
            let quote = Quote {
                id: 0,
                supplier: p,
                date: f(1 + x.tira(28) as u32),
                valid_until: None,
                folio: String::new(),
                currency: moneda,
                default_tax_mode: TaxMode::Without,
                default_tax_rate: None,
                voided: false,
                notes: String::new(),
            };
            let lines = recursos
                .iter()
                .filter_map(|r| match x.tira(3) {
                    0 => None,
                    1 => Some(renglon(*r, "90", &o.u(*r), "1", None)),
                    _ => Some(renglon(*r, "116", "caja", "10", Some("16"))),
                })
                .collect();
            o.haz(Command::AddQuote { quote: Box::new(quote), lines })
        }
        8..=10 => {
            let Some((_, l)) = x.uno(&renglones) else { return };
            o.aplica(l, [None, Some(OtherPart::Keep), Some(OtherPart::Clear)][x.tira(3)])
        }
        11 => {
            let Some((quote, l)) = x.uno(&renglones) else { return };
            o.haz(Command::RemoveQuoteLines { quote, ids: vec![l] })
        }
        12 => {
            let Some(id) = x.uno(&cotizaciones) else { return };
            o.haz(if x.tira(2) == 0 { Command::RemoveQuote { id } } else { Command::VoidQuote { id } })
        }
        13 => {
            let Some(q) = x.uno(o.c().quotes.all()) else { return };
            let currency = if q.currency == NAT { EXT } else { NAT };
            let quote = if x.tira(2) == 0 { Quote { date: f(28), ..q } } else { Quote { currency, ..q } };
            o.haz(Command::SetQuote { quote: Box::new(quote), keep_amounts: true })
        }
        14 => o.haz(Command::RemoveResource { id: r }),
        _ => {
            let Some(id) = x.uno(&proveedores) else { return };
            o.haz(Command::RemoveSupplier { id })
        }
    };
}

/// Lo que no regresó igual, o nada.
fn ida_y_vuelta(semilla: u64, guarda: bool) -> Result<usize, String> {
    let mut x = Dado(semilla.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let mut o = Obra::nueva(x.tira(2) == 0);
    o.recurso("R0", "m", Some("10"), None);
    o.recurso("R1", "m", Some("20"), None);
    o.proveedor("P1");
    o.proveedor("P2");
    o.guarda_y_abre();
    let mut fotos = vec![o.c().clone()];
    for _ in 0..40 {
        let pasos = o.s.history().undo_len();
        algo(&mut o, &mut x);
        if o.s.history().undo_len() != pasos {
            fotos.push(o.c().clone());
        }
        if guarda && x.tira(6) == 0 {
            o.guarda()?;
        }
    }
    let mut avisado = false;
    let mut revisa = |o: &mut Obra, x: &mut Dado, foto: &Catalog, que: String, avisos: Vec<String>| {
        avisado |= !avisos.is_empty();
        let mal = distintos(o.c(), foto, !guarda);
        if (!mal.is_empty() && !(guarda && avisado)) || (avisado && !guarda) {
            return Err(format!("semilla {semilla}, {que}: {mal:?} {avisos:?}"));
        }
        if guarda && x.tira(5) == 0 { o.guarda() } else { Ok(()) }
    };
    for foto in fotos.iter().rev().skip(1) {
        let (que, e) = o.s.undo().map_err(|e| format!("semilla {semilla}, se atoró: {e}"))?;
        revisa(&mut o, &mut x, foto, format!("deshacer «{que}»"), e.notices)?;
    }
    for foto in fotos.iter().skip(1) {
        let (que, e) = o.s.redo().map_err(|e| format!("semilla {semilla}, se atoró: {e}"))?;
        revisa(&mut o, &mut x, foto, format!("rehacer «{que}»"), e.notices)?;
    }
    Ok(fotos.len() - 1)
}

/// `OBRAS_AL_AZAR=2000` prueba más.
fn muchas(guarda: bool) {
    let n: u64 = std::env::var("OBRAS_AL_AZAR").ok().and_then(|n| n.parse().ok()).unwrap_or(100) / 4;
    let hilos: Vec<_> = (0..4)
        .map(|h| std::thread::spawn(move || (h * n..(h + 1) * n).map(|s| ida_y_vuelta(s, guarda)).collect::<Vec<_>>()))
        .collect();
    let todo: Vec<_> = hilos.into_iter().flat_map(|h| h.join().unwrap()).collect();
    let mal: Vec<_> = todo.iter().filter_map(|r| r.as_ref().err()).collect();
    for m in mal.iter().take(10) {
        println!("{m}");
    }
    assert!(mal.is_empty(), "{} de {} obras", mal.len(), todo.len());
    let pasos: usize = todo.iter().flatten().sum();
    assert!(pasos as u64 > n * 4 * 15, "casi nada se hizo: {pasos} pasos");
}

#[test]
fn sin_guardar_cada_deshacer_y_rehacer_deja_la_obra_exactamente_igual() {
    muchas(false);
}

#[test]
fn guardando_a_ratos_regresa_igual_mientras_no_se_avise() {
    muchas(true);
}

/// Q‑19: la unidad cambió, llegó la cotización y se aplicó. Sin guardar, Ctrl+Z quita el
/// precio; ya guardado, el historial lo cita: se conserva y se dice.
#[test]
fn deshacer_lo_recien_aplicado_despues_de_cambiar_la_unidad() {
    for guardado in [false, true] {
        let mut o = Obra::nueva(false);
        let r = o.recurso("MAT-001", "pza", Some("7"), None);
        let p = o.proveedor("P");
        o.guarda_y_abre();
        let inicio = o.c().clone();
        o.unidad(r, "caja").unwrap();
        let q = o.cotiza(p, f(6), NAT, vec![renglon(r, "850", "caja", "1", None)]);
        o.aplica(o.renglon1(q), None).unwrap();
        assert_eq!(o.precio(r).0, Some(d("850")));
        if guardado {
            o.guarda().unwrap();
        }
        let (_, e) = o.s.undo().unwrap();
        if guardado {
            assert_eq!((o.u(r).as_str(), o.precio(r).0), ("caja", Some(d("850"))));
            assert!(e.notices.iter().any(|n| n.contains("conserva su precio de hoy")), "{:?}", e.notices);
        } else {
            assert_eq!((o.u(r).as_str(), o.precio(r).0, e.notices.len()), ("caja", Some(d("7")), 0));
            assert_eq!(o.deshaz_todo(), Vec::<String>::new());
            assert_eq!(distintos(o.c(), &inicio, true), Vec::<&str>::new());
            assert_eq!(o.rehaz_todo(), Vec::<String>::new());
            assert_eq!(o.precio(r).0, Some(d("850")));
        }
    }
}
