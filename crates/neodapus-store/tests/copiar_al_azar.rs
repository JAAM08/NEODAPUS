//! Lo mismo que `significado_al_azar.rs`, con copias de otros archivos mezcladas: de una
//! biblioteca y de otra obra, con y sin extranjera. Pase lo que pase, ningún precio se lee en
//! otra unidad ni en otra moneda. La escribió la revisión independiente de M1.2.6 (T-7).
mod copia_datos;
mod revision_base;
use revision_base::*;
use std::collections::{BTreeMap, BTreeSet};

use neodapus_app::transfer::{self, MissingPart, Pick};
/// Tres orígenes: sin extranjera, con USD y con EUR; biblioteca u obra.
fn origenes(d: &tempfile::TempDir) -> Vec<copia_datos::Origin> {
    use copia_datos as cd;
    let mut v = Vec::new();
    for (n, x) in [None, Some(("USD", Decimal::new(5, 2))), Some(("EUR", Decimal::new(45, 3)))].into_iter().enumerate()
    {
        let mut s = cd::project(&format!("O{n}"), "MXN", ("MXN", Decimal::ONE), x);
        let fam = cd::family(&mut s, None, &format!("F{n}"));
        for i in 0..7u32 {
            let mut r =
                cd::res(ResourceKind::Material, &format!("R{i}"), ["m", "pza", "rollo", "kg"][(i as usize + n) % 4]);
            let e = x.filter(|_| i % 2 == 0).map(|_| Decimal::from(20_000 + 100 * n as u32 + i));
            let na = (i % 3 != 0 || e.is_none()).then(|| Decimal::from(30_000 + 100 * n as u32 + i));
            r.price = Some(cd::price(na, e, 40 + u64::from(i)));
            r.family = Some(fam);
            cd::add(&mut s, r);
        }
        v.push(if n % 2 == 0 {
            cd::as_library(&s, &d.path().join(format!("{n}.neodapuslib")), "L")
        } else {
            cd::as_project(&mut s, &d.path().join(format!("{n}.neodapus")))
        });
    }
    v
}

struct Azar(u64);
impl Azar {
    fn n(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % n.max(1)
    }
    fn de<T: Clone>(&mut self, v: &[T]) -> Option<T> {
        (!v.is_empty()).then(|| v[self.n(v.len())].clone())
    }
}

/// Cómo se lee un renglón: la unidad de su recurso, el código de su moneda y quién lo ofrece.
type Lectura = (String, String, u64);

/// Cada renglón que existe, con el número que dice.
fn lee(o: &Obra) -> BTreeMap<(u64, Decimal), Lectura> {
    let c = o.c();
    c.quote_lines
        .all()
        .iter()
        .map(|l| {
            let q = c.quotes.get(l.quote).unwrap();
            let cod = match q.currency {
                CostPart::National => c.currencies.national.code.clone(),
                CostPart::Foreign => c.currencies.foreign.as_ref().map(|f| f.code.clone()).unwrap_or("NINGUNA".into()),
            };
            let unidad = norm_v1(&c.resources.get(l.resource).unwrap().unit);
            ((l.id, l.original_price.0), (unidad, cod, q.supplier))
        })
        .collect()
}

/// Precio de un recurso, y las unidades y monedas en que alguien lo dejó a propósito.
type Precios = BTreeMap<(ResourceId, Option<Decimal>, Option<Decimal>), BTreeSet<(String, String)>>;

static COPIAS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
fn corre(semilla: u64, pasos: usize, fuentes: &[copia_datos::Origin]) -> Vec<String> {
    let mut a = Azar(semilla * 7919 + 13);
    let mut o = Obra::nueva(a.n(2) == 0);
    let mut dice: BTreeMap<(u64, Decimal), BTreeSet<Lectura>> = BTreeMap::new();
    let mut mal = Vec::new();
    // Precio de cada recurso → unidades y monedas en que alguien lo dejó a propósito.
    let mut precios = Precios::new();
    let mut n = 0;
    o.recurso("R0", "m", Some("10"), None);
    o.recurso("R1", "pza", Some("20"), None);
    let p = o.proveedor("P");
    let p2 = o.proveedor("P2");
    o.guarda_y_abre();
    let mut revisa = |o: &Obra, dice: &mut BTreeMap<(u64, Decimal), BTreeSet<Lectura>>, que: &str, confirma: bool| {
        o.c().check().unwrap_or_else(|e| panic!("semilla {semilla} {que}: {e}"));
        for (id, x) in lee(o) {
            let ya = dice.entry(id).or_default();
            // Solo se lee de otra manera si alguien lo captura o confirma que así se lee.
            if !ya.is_empty() && !ya.contains(&x) && !confirma {
                mal.push(format!("semilla {semilla}, {que}: renglón {id:?} era {ya:?} y se lee {x:?}"));
            }
            ya.insert(x);
        }
        let c = o.c();
        for r in c.resources.all().iter().filter(|r| r.price.is_some()) {
            let p = o.precio(r.id);
            let cod = p
                .1
                .map_or(String::new(), |_| c.currencies.foreign.as_ref().map(|f| f.code.clone()).unwrap_or_default());
            let como = (norm_v1(&r.unit), cod);
            let ya = precios.entry((r.id, p.0, p.1)).or_default();
            if que.contains('«') && !ya.contains(&como) {
                mal.push(format!(
                    "semilla {semilla}, {que}: {} quedó en {:?} por {como:?}; ese precio era por {ya:?}",
                    r.code, p
                ));
            }
            ya.insert(como);
        }
    };
    revisa(&o, &mut dice, "inicio", false);
    for _ in 0..pasos {
        n += 1;
        let c = o.c();
        let rs: Vec<_> = c.resources.all().iter().map(|r| r.id).collect();
        let qs: Vec<_> = c.quotes.all().iter().map(|q| q.id).collect();
        let ls: Vec<_> = c.quote_lines.all().iter().map(|l| (l.quote, l.id)).collect();
        let que;
        let mut confirma = false;
        match a.n(25) {
            // Encabezados que cambian de moneda, de proveedor o de fecha con renglones dentro.
            16 | 17 => {
                que = "encabezado";
                let Some(q) = a.de(&qs).and_then(|q| o.c().quotes.get(q).cloned()) else { continue };
                let otra = if q.currency == NAT { EXT } else { NAT };
                let x = match a.n(3) {
                    0 => Quote { currency: otra, ..q },
                    1 => Quote { supplier: p2, ..q },
                    _ => Quote { date: f(28), ..q },
                };
                confirma = o.haz(Command::SetQuote { quote: Box::new(x), keep_amounts: true }).is_ok();
            }
            18 => {
                que = "elimina recurso";
                if let Some(r) = a.de(&rs).filter(|_| rs.len() > 1) {
                    let _ = o.haz(Command::RemoveResource { id: r });
                }
            }
            14 => {
                que = "costo";
                let Some(r) = a.de(&rs) else { continue };
                let campo = [CellField::National, CellField::Foreign][a.n(2)];
                let v = if a.n(4) == 0 { String::new() } else { (100 + a.n(900)).to_string() };
                if let Ok(Some(c)) = set_cell(o.c(), r, campo, &v, ya(), hoy()) {
                    let _ = o.haz(c);
                }
            }
            15 => {
                que = "unidad y costo";
                let Some(r) = a.de(&rs) else { continue };
                let x = Resource {
                    unit: ["m", "pza", "rollo", "kg"][a.n(4)].into(),
                    price: Some(CapturedPrice {
                        national: Some(Money((1000 + a.n(900) as i64).into())),
                        foreign: None,
                        date: f(3),
                    }),
                    ..o.c().resources.get(r).unwrap().clone()
                };
                let _ = o.haz(Command::SetResource { resource: Box::new(x), at: ya(), origin: PriceChange::Captured });
            }
            19.. => {
                que = "copia";
                let sources: Vec<_> = fuentes.iter().map(|x| x.source()).collect();
                let mut picks = Vec::new();
                for (k, f) in fuentes.iter().enumerate() {
                    for r in f.catalog.resources.all() {
                        if a.n(5) == 0 {
                            let missing = Some(if a.n(2) == 0 { MissingPart::Keep } else { MissingPart::Zero });
                            picks.push(Pick { update_price: a.n(2) == 0, missing, ..Pick::new(k, r.id) });
                        }
                    }
                }
                if let Some(c) = transfer::command(o.s.doc(), true, &sources, &picks, true, ya()) {
                    let filas = transfer::preview(o.s.doc(), &sources, &picks);
                    let antes = o.s.doc().clone();
                    let e = o.s.execute(c).unwrap_or_else(|e| panic!("semilla {semilla}: copiar {e}"));
                    COPIAS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    for (id, fila) in e.resources.iter().zip(filas.iter().filter(|f| f.acts())) {
                        let x = o.c().resources.get(*id).unwrap();
                        let own = antes.catalog.resources.get(*id).and_then(|v| v.price);
                        assert_eq!(x.price, fila.price.map(|p| transfer::joined(own, p, fila.pick.missing)));
                        if fila.price.unwrap().foreign.is_some() {
                            let de = &fuentes[fila.pick.source].catalog.currencies.foreign.as_ref().unwrap().code;
                            assert_eq!(
                                de,
                                &o.c().currencies.foreign.as_ref().unwrap().code,
                                "semilla {semilla}: cruzó moneda"
                            );
                        }
                        if let Some(v) = antes.catalog.resources.get(*id) {
                            assert_eq!((&v.unit, &v.description, v.family), (&x.unit, &x.description, x.family));
                        }
                    }
                }
            }
            0 | 1 => {
                que = "unidad";
                let Some(r) = a.de(&rs) else { continue };
                let u = ["m", "pza", "rollo", "kg"][a.n(4)];
                if let Ok(Some(c)) = set_cell(o.c(), r, CellField::Unit, u, ya(), hoy()) {
                    let _ = o.haz(c);
                }
            }
            2 => {
                que = "moneda";
                let x = [None, Some(("USD", "0.05")), Some(("EUR", "0.045"))][a.n(3)];
                let _ = o.moneda(x);
            }
            3..=5 if rs.is_empty() || o.c().suppliers.get(p).is_none_or(|s| !s.active) => continue,
            3..=5 => {
                que = "cotiza";
                let rs: Vec<_> = o
                    .c()
                    .resources
                    .all()
                    .iter()
                    .filter(|r| r.status == ResourceStatus::Active && r.percent_base.is_none())
                    .map(|r| r.id)
                    .collect();
                let Some(r) = a.de(&rs) else { continue };
                let m = if o.c().currencies.foreign.is_some() && a.n(2) == 0 { EXT } else { NAT };
                let u = if a.n(2) == 0 { o.u(r) } else { "caja".into() };
                let trae = if same_unit(&u, &o.u(r)) { "1" } else { "10" };
                o.cotiza(p, f(1 + (n % 28) as u32), m, vec![renglon(r, &(1 + a.n(90)).to_string(), &u, trae, None)]);
            }
            6 | 7 => {
                que = "aplica";
                if let Some((_, l)) = a.de(&ls) {
                    let _ = o.aplica(l, [None, Some(OtherPart::Keep), Some(OtherPart::Clear)][a.n(3)]);
                }
            }
            8 => {
                que = "quita renglón";
                if let Some((q, l)) = a.de(&ls) {
                    let _ = o.haz(Command::RemoveQuoteLines { quote: q, ids: vec![l] });
                }
            }
            9 => {
                que = "elimina cotización";
                if let Some(q) = a.de(&qs) {
                    let _ = o.haz(Command::RemoveQuote { id: q });
                }
            }
            10 => {
                que = "guarda";
                o.guarda().unwrap_or_else(|e| panic!("semilla {semilla}: guardar {e}"));
            }
            11 => {
                que = "abre";
                o.guarda().unwrap();
                o.s = Session::open(&SqliteStore, &o.ruta()).unwrap();
            }
            12 => {
                que = "deshace";
                for _ in 0..a.n(6) {
                    if o.s.history().can_undo() {
                        let (x, _) = match o.s.undo() {
                            Ok(v) => v,
                            Err(e) if e.to_string().contains("otra clave") => break,
                            Err(e) => panic!("semilla {semilla}: deshacer {e}"),
                        };
                        revisa(&o, &mut dice, &format!("deshacer «{x}»"), false);
                    }
                }
            }
            _ => {
                que = "rehace";
                for _ in 0..a.n(6) {
                    if o.s.history().can_redo() {
                        let (x, _) = match o.s.redo() {
                            Ok(v) => v,
                            Err(e) if e.to_string().contains("otra clave") => break,
                            Err(e) => panic!("semilla {semilla}: rehacer {e}"),
                        };
                        revisa(&o, &mut dice, &format!("rehacer «{x}»"), false);
                    }
                }
            }
        }
        revisa(&o, &mut dice, que, confirma);
    }
    o.guarda().unwrap_or_else(|e| panic!("semilla {semilla}: guardar {e}"));
    while o.s.history().can_undo() {
        let (x, _) = match o.s.undo() {
            Ok(v) => v,
            Err(e) if e.to_string().contains("otra clave") => break,
            Err(e) => panic!("semilla {semilla}: deshacer {e}"),
        };
        revisa(&o, &mut dice, &format!("deshacer todo «{x}»"), false);
        if a.n(6) == 0 {
            o.guarda().unwrap_or_else(|e| panic!("semilla {semilla}: guardar {e}"));
        }
    }
    o.guarda().unwrap_or_else(|e| panic!("semilla {semilla}: guardar {e}"));
    while o.s.history().can_redo() {
        let (x, _) = match o.s.redo() {
            Ok(v) => v,
            Err(e) if e.to_string().contains("otra clave") => break,
            Err(e) => panic!("semilla {semilla}: rehacer {e}"),
        };
        revisa(&o, &mut dice, &format!("rehacer todo «{x}»"), false);
    }
    o.guarda().unwrap_or_else(|e| panic!("semilla {semilla}: guardar {e}"));
    drop(revisa);
    mal
}

#[test]
fn renglones_y_precios_se_leen_siempre_en_la_unidad_y_moneda_en_que_se_capturo() {
    // `OBRAS_AL_AZAR=2000` prueba más.
    let n: u64 = std::env::var("OBRAS_AL_AZAR").ok().and_then(|n| n.parse().ok()).unwrap_or(200) / 4;
    let hilos: Vec<_> = (0..4u64)
        .map(|h| {
            std::thread::spawn(move || {
                let d = tempfile::tempdir().unwrap();
                let f = origenes(&d);
                (1 + h * n..1 + (h + 1) * n).map(|s| (s, corre(s, 60, &f))).collect::<Vec<_>>()
            })
        })
        .collect();
    let todo: Vec<_> = hilos.into_iter().flat_map(|h| h.join().unwrap()).collect();
    let malas: BTreeSet<u64> = todo.iter().filter(|(_, m)| !m.is_empty()).map(|(s, _)| *s).collect();
    for m in todo.iter().flat_map(|(_, m)| m).filter(|m| !m.is_empty()).take(24) {
        println!("{m}");
    }
    let copias = COPIAS.load(std::sync::atomic::Ordering::Relaxed);
    assert!(copias > 1000, "{copias} copias");
    assert!(malas.is_empty(), "{} de {} obras", malas.len(), todo.len());
}
