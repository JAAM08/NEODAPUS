//! Prueba de la segunda verificación independiente, sobre 0c3f9af (24/12/2026), llevada al
//! repositorio como regresión. Los casos y los resultados esperados son los que escribió la
//! auditoría.
//!
//! Segunda verificación (0c3f9af): un costo que no dice su moneda detiene el pegado (decisión de
//! Antonio, D-131) en las seis listas y con tres juegos de monedas; al elegirla, queda donde se dijo.
#![allow(clippy::all, unused)]

#[path = "verificacion_base/mod.rs"]
mod base;
use base::*;
#[test]
fn costo_generico_se_detiene() {
    let nombres = [
        "Costo",
        "COSTO",
        " costo ",
        "Costos",
        "Precio",
        "Precios",
        "P.U.",
        "PU",
        "P. U.",
        "P/U",
        "P. Unit.",
        "P.Unitario",
        "Precio Unit.",
        "Precio unitario",
        "Costo Unit.",
        "COSTO UNITARIO",
        "C.U.",
        "Costo $",
        "$",
        "$ Costo",
        "Precio ($)",
        "Importe",
        "Valor",
        "Monto",
        "Tarifa",
        "Total",
        "Neto",
        "Costo directo",
        "Precio de venta",
        "Salario",
        "Salario base",
        "Costo actual",
        "Nuevo costo",
        "Nuevo precio",
        "Precio nuevo",
        "Precio neto",
    ];
    let (mut n, mut mal, mut ignorados) = (0, vec![], std::collections::BTreeSet::new());
    for (nac, ext) in [("MXN", Some("USD")), ("MXN", None), ("USD", Some("MXN"))] {
        for kind in ResourceKind::ALL.into_iter().map(ResourceList::Kind).chain([ResourceList::All]) {
            for h in nombres {
                for clave in [true, false] {
                    let mut d = demo::demo_document();
                    let mut set = d.catalog.currencies.clone();
                    set.national = Currency::described(nac, set.national.factor);
                    set.foreign = ext.map(|e| Currency::described(e, dec(18)));
                    d.catalog.currencies = set;
                    let Some(r) = d
                        .catalog
                        .resources
                        .all()
                        .iter()
                        .find(|r| kind == ResourceList::All || kind == ResourceList::Kind(r.kind))
                        .cloned()
                    else {
                        continue;
                    };
                    let ids: Vec<_> =
                        d.catalog.resources.all().iter().filter(|x| x.kind == r.kind).map(|x| x.id).collect();
                    let nat = if kind == ResourceList::All { "Naturaleza\t" } else { "" };
                    let natv = if kind == ResourceList::All { format!("{}\t", r.kind.label()) } else { String::new() };
                    let t = if clave {
                        format!("Clave\t{nat}{h}\n{}\t{natv}777.77", r.code)
                    } else {
                        format!("{h}\n777.77\n778.77")
                    };
                    let v = vis(kind);
                    let Some(s) = Setup::new(
                        &d.catalog,
                        kind,
                        &t,
                        Place {
                            visible: &v,
                            clicked: (!clave).then_some(C::NationalCost),
                            targets: if clave { vec![] } else { ids },
                            copied: None,
                        },
                    ) else {
                        continue;
                    };
                    n += 1;
                    let p = plan(&d.catalog, &s, Utc::now(), hoy());
                    if p.command.is_some() {
                        mal.push(format!("{h:?} clave {clave} {kind:?} {nac}: {:?}", s.columns))
                    } else if s
                        .columns
                        .iter()
                        .all(|c| *c == Target::Ignore || *c == Target::Kind || c.label() == "Clave")
                    {
                        ignorados.insert(h);
                    }
                }
            }
        }
    }
    println!("{n} casos; se ignora la columna: {ignorados:?}");
    for m in mal.iter().take(20) {
        println!("MAL {m}")
    }
    assert!(mal.is_empty(), "{}", mal.len());
}
fn dec(n: i64) -> rust_decimal::Decimal {
    rust_decimal::Decimal::from(n)
}
