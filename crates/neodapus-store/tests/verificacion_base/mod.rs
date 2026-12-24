//! Lo común de las pruebas de la verificación independiente de 6356476.
#![allow(dead_code, unused_imports)]
pub use chrono::*;
pub use neodapus_app::document::ProjectDocument;
pub use neodapus_app::resource_paste::*;
pub use neodapus_app::*;
pub use neodapus_calc::CostTable;
pub use neodapus_domain::ResourceColumn as C;
pub use neodapus_domain::*;
pub const MAT: ResourceList = ResourceList::Kind(ResourceKind::Material);
pub fn hoy() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 24).unwrap()
}
pub fn vis(l: ResourceList) -> Vec<C> {
    ResourceColumns::initial(l).into_iter().filter(|c| c.visible).map(|c| c.column).collect()
}
pub fn mats(d: &ProjectDocument) -> Vec<ResourceId> {
    let mut v: Vec<_> = d.catalog.resources.of_kind(ResourceKind::Material).map(|r| r.id).collect();
    v.sort_by_key(|i| d.catalog.resources.get(*i).unwrap().code.clone());
    v
}
pub fn id(d: &ProjectDocument, c: &str) -> Option<ResourceId> {
    d.catalog.resources.find_code(ResourceKind::Material, c)
}
pub fn costo(d: &ProjectDocument, c: &str) -> String {
    match id(d, c).and_then(|i| d.catalog.resources.get(i)) {
        None => "no existe".into(),
        Some(r) => r.price.map_or("sin costo".into(), |p| {
            format!(
                "{} / {}",
                p.national.map_or("-".into(), |m| m.0.normalize().to_string()),
                p.foreign.map_or("-".into(), |m| m.0.normalize().to_string())
            )
        }),
    }
}
pub fn arma(d: &ProjectDocument, t: &str, desde: Option<&str>, en: Option<C>, copied: Option<&Copied>) -> Setup {
    arma_si(d, t, desde, en, copied).unwrap()
}
pub fn arma_si(
    d: &ProjectDocument,
    t: &str,
    desde: Option<&str>,
    en: Option<C>,
    copied: Option<&Copied>,
) -> Option<Setup> {
    let ids = mats(d);
    let targets = desde
        .map(|c| {
            let i = ids.iter().position(|x| Some(*x) == id(d, c)).unwrap();
            ids[i..].to_vec()
        })
        .unwrap_or_default();
    Setup::new(&d.catalog, MAT, t, Place { visible: &vis(MAT), clicked: en, targets, copied })
}
/// Pega sin contestar nada, como quien solo pulsa «Pegar». Devuelve si se dejó pegar.
pub fn pega(d: &mut ProjectDocument, s: &Setup) -> bool {
    println!(
        "   columnas {:?}\n   duda {:?} · impide {:?}\n   notas {:?}",
        s.columns.iter().map(|c| c.label()).collect::<Vec<_>>(),
        s.doubt(),
        s.check().err(),
        s.notes()
    );
    let p = plan(&d.catalog, s, Utc::now(), hoy());
    for r in &p.rows {
        println!("   {} → {} {:?} {:?} {:?}", r.line, r.target, r.outcome, r.detail, r.notes);
    }
    match p.command {
        Some(c) => {
            c.apply(d).unwrap();
            true
        }
        None => false,
    }
}
