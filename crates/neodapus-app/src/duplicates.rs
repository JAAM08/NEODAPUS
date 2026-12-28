//! «Duplicados posibles»: junta los recursos que parecen el mismo y dice por qué
//! (RN‑50, `docs/DISEÑO_M1.2.md` §6.7; `docs/PLAN_M1.2.7.md`, decisión 1 y precisiones 1 y
//! 5). No cambia nada. Los homologados no entran: ya tienen quien los sustituya.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ops::Range;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use neodapus_calc::similarity::{Corpus, Reading, Unclear, read, shared};
use neodapus_domain::norm::norm_v1;
use neodapus_domain::text::{fold, natural_key};
use neodapus_domain::{Catalog, KindData, Resource, ResourceId, ResourceKind};

use crate::resource_list::family_names;

/// El parecido con que siempre se abre; no se guarda.
pub const PERCENT: u8 = 80;
/// Entre cuánto y cuánto se ajusta.
pub const PERCENTS: std::ops::RangeInclusive<u8> = 70..=100;

/// Lee el porcentaje que se escribe.
pub fn read_percent(text: &str) -> Result<u8, String> {
    let text = text.trim().trim_end_matches('%').trim_end();
    text.parse().ok().filter(|p| PERCENTS.contains(p)).ok_or_else(|| {
        format!("Escriba el parecido con un número entero, de {} a {}", PERCENTS.start(), PERCENTS.end())
    })
}

/// Por qué se juntan (§6.7), del más seguro al menos.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Reason {
    Code,
    Origin,
    Description,
    UserCode,
    Similar,
}

impl Reason {
    pub const ALL: [Self; 5] = [Self::Code, Self::Origin, Self::Description, Self::UserCode, Self::Similar];

    pub fn label(self) -> &'static str {
        match self {
            Self::Code => "Misma clave",
            Self::Origin => "Mismo recurso de la biblioteca",
            Self::Description => "Misma descripción",
            Self::UserCode => "Misma clave de usuario",
            Self::Similar => "Descripciones parecidas",
        }
    }
}

/// Lo que se compara de un recurso, tomado del catálogo antes de buscar.
#[derive(Clone, Debug)]
pub struct Item {
    id: ResourceId,
    kind: ResourceKind,
    code: String,
    unit: String,
    description: String,
    user_code: String,
    origin: Option<(String, String)>,
}

/// Copia del catálogo lo que hace falta para buscar en segundo plano.
pub fn items(catalog: &Catalog) -> Vec<Item> {
    let item = |r: &Resource| Item {
        id: r.id,
        kind: r.kind,
        code: r.code.clone(),
        unit: r.unit.clone(),
        description: r.description.clone(),
        user_code: r.user_code.clone(),
        origin: r.origin.as_ref().map(|o| (o.library_file_uid.clone(), o.origin_uid.clone())),
    };
    catalog.resources.current().map(item).collect()
}

/// Recursos que parecen el mismo: misma naturaleza y misma unidad.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub kind: ResourceKind,
    pub reasons: BTreeSet<Reason>,
    /// Con el primero se comparan los demás.
    pub members: Vec<ResourceId>,
}

/// Coinciden por su clave o su origen, pero no tienen todos la misma unidad: no se pueden
/// homologar (RN‑51).
pub type Apart = Group;

/// Cómo va la búsqueda, y cómo detenerla desde fuera.
#[derive(Debug, Default)]
pub struct Progress {
    stop: AtomicBool,
    done: AtomicUsize,
    total: AtomicUsize,
}

impl Progress {
    pub fn cancel(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    /// De 0 a 1.
    pub fn fraction(&self) -> f32 {
        let total = self.total.load(Ordering::Relaxed);
        if total == 0 { 0.0 } else { self.done.load(Ordering::Relaxed) as f32 / total as f32 }
    }

    fn at(&self, done: usize) -> Option<()> {
        self.done.store(done, Ordering::Relaxed);
        (!self.is_cancelled()).then_some(())
    }
}

/// Los de la misma naturaleza y unidad, listos para buscar los parecidos a uno.
struct Shelf {
    ids: Vec<ResourceId>,
    corpus: Corpus,
}

/// Lo que se encontró con un parecido.
pub struct Found {
    pub percent: u8,
    pub groups: Vec<Group>,
    pub apart: Vec<Apart>,
    shelves: Vec<Shelf>,
}

impl Found {
    /// Todos los que se parecen a uno, salgan o no en su mismo grupo.
    pub fn near(&self, id: ResourceId) -> Vec<ResourceId> {
        let place = |s: &Shelf| s.ids.iter().position(|i| *i == id);
        let Some((shelf, i)) = self.shelves.iter().find_map(|s| Some((s, place(s)?))) else { return Vec::new() };
        shelf.corpus.near(i, self.percent).into_iter().map(|j| shelf.ids[j]).collect()
    }
}

/// Cuántos se revisan entre dos vistas a [`Progress`].
const STEP: usize = 64;

/// Busca los duplicados posibles con los cinco criterios. `None` si se canceló: no queda
/// ningún resultado a medias.
pub fn find(mut items: Vec<Item>, percent: u8, progress: &Progress) -> Option<Found> {
    let n = items.len();
    // Preparar, leer y comparar, que cuenta doble.
    progress.total.store(4 * n, Ordering::Relaxed);
    progress.at(0)?;
    for (i, item) in items.iter_mut().enumerate() {
        if i % STEP == 0 {
            progress.at(i)?;
        }
        (item.code, item.unit, item.user_code) = (norm_v1(&item.code), norm_v1(&item.unit), norm_v1(&item.user_code));
    }
    items.sort_by_cached_key(|x| (x.kind, natural_key(&x.code), x.id));
    let mut readings = Vec::with_capacity(n);
    for (i, item) in items.iter_mut().enumerate() {
        if i % STEP == 0 {
            progress.at(n + i)?;
        }
        readings.push(read(&item.description));
        item.description = norm_v1(&item.description);
    }
    let mut sets: HashMap<Vec<usize>, BTreeSet<Reason>> = HashMap::new();
    let mut apart: HashMap<Vec<usize>, BTreeSet<Reason>> = HashMap::new();
    for reason in [Reason::Code, Reason::Origin, Reason::Description, Reason::UserCode] {
        let mut same: HashMap<(ResourceKind, &str, &str), Vec<usize>> = HashMap::new();
        for (i, x) in items.iter().enumerate() {
            let key = match reason {
                Reason::Code => (x.code.as_str(), ""),
                Reason::Origin => match &x.origin {
                    Some((library, uid)) => (library.as_str(), uid.as_str()),
                    None => continue,
                },
                Reason::Description => (x.description.as_str(), x.unit.as_str()),
                Reason::UserCode if x.user_code.is_empty() => continue,
                Reason::UserCode | Reason::Similar => (x.user_code.as_str(), x.unit.as_str()),
            };
            same.entry((x.kind, key.0, key.1)).or_default().push(i);
        }
        progress.at(2 * n)?;
        for all in same.into_values().filter(|all| all.len() > 1) {
            let mut units: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
            for i in &all {
                units.entry(&items[*i].unit).or_default().push(*i);
            }
            if units.len() > 1 {
                apart.entry(all).or_default().insert(reason);
            }
            for group in units.into_values().filter(|g| g.len() > 1) {
                sets.entry(group).or_default().insert(reason);
            }
        }
    }
    // Parecidos, dentro de la misma naturaleza y unidad.
    let mut alike: BTreeMap<(ResourceKind, &str), Vec<usize>> = BTreeMap::new();
    for (i, x) in items.iter().enumerate() {
        alike.entry((x.kind, &x.unit)).or_default().push(i);
    }
    let (mut shelves, mut done) = (Vec::with_capacity(alike.len()), 0);
    for places in alike.into_values() {
        progress.at(2 * n + 2 * done)?;
        let corpus = Corpus::new(places.iter().map(|i| &readings[*i]));
        let mut last = 0;
        let groups = corpus.groups(percent, |i| {
            if i == 0 || i >= last + STEP {
                last = i;
                return progress.at(2 * n + 2 * (done + i)).is_some();
            }
            true
        })?;
        for g in groups {
            sets.entry(g.into_iter().map(|j| places[j]).collect()).or_default().insert(Reason::Similar);
        }
        done += places.len();
        shelves.push(Shelf { ids: places.iter().map(|i| items[*i].id).collect(), corpus });
    }
    let list = |sets: HashMap<Vec<usize>, BTreeSet<Reason>>| {
        let mut all: Vec<(BTreeSet<Reason>, Vec<usize>)> = sets.into_iter().map(|(g, r)| (r, g)).collect();
        for (reasons, _) in &mut all {
            // Decir que son parecidas no agrega nada si son la misma.
            if reasons.contains(&Reason::Description) {
                reasons.remove(&Reason::Similar);
            }
        }
        // Por catálogo; en cada uno, primero lo más seguro.
        all.sort_by(|(r, g), (s, h)| (items[g[0]].kind, r, g).cmp(&(items[h[0]].kind, s, h)));
        let group = |(reasons, g): (BTreeSet<Reason>, Vec<usize>)| Group {
            kind: items[g[0]].kind,
            reasons,
            members: g.iter().map(|i| items[*i].id).collect(),
        };
        all.into_iter().map(group).collect::<Vec<_>>()
    };
    let (groups, apart) = (list(sets), list(apart));
    progress.at(4 * n)?;
    Some(Found { percent, groups, apart, shelves })
}

/// En qué se distinguen dos recursos. Nada de esto impide homologarlos.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Difference {
    pub label: &'static str,
    /// `None` = no lo dice.
    pub a: Option<String>,
    pub b: Option<String>,
}

/// Dos recursos frente a frente.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Comparison {
    /// Qué tanto se parecen sus descripciones, en por ciento.
    pub percent: u8,
    pub differences: Vec<Difference>,
    /// Lo que se resalta en cada descripción, en bytes y en orden.
    pub marks: [Vec<Range<usize>>; 2],
}

/// Compara dos recursos para enseñar sus diferencias.
pub fn compare(catalog: &Catalog, a: &Resource, b: &Resource) -> Comparison {
    compare_with(catalog, a, &read(&a.description), b)
}

/// Como [`compare`], con la descripción del primero ya leída: al comparar miles contra uno.
pub(crate) fn compare_with(catalog: &Catalog, a: &Resource, ra: &Reading, b: &Resource) -> Comparison {
    let rb = read(&b.description);
    let mut out = Comparison { percent: percent(ra, &rb), ..Comparison::default() };
    let list = |all: &mut dyn Iterator<Item = &str>| all.collect::<Vec<_>>().join(", ");
    let insulation = |r: &Reading| list(&mut r.insulation.iter().map(|i| i.label()));
    tell(&mut out.differences, "Aislamiento", insulation(ra), insulation(&rb));
    // Aunque los dos digan «THWN 2», hay que avisarlo: no se sabe cuál es.
    let unclear = |r: &Reading, ambiguous| {
        list(&mut r.unclear.iter().filter(|u| u.ambiguous == ambiguous).map(|u| u.text.as_str()))
    };
    for (label, ambiguous) in [("Aislamiento por confirmar", true), ("Aislamiento que no se reconoce", false)] {
        let (x, y) = (unclear(ra, ambiguous), unclear(&rb, ambiguous));
        if !x.is_empty() && x == y {
            out.differences.push(Difference { label, a: Some(x), b: Some(y) });
        } else {
            tell(&mut out.differences, label, x, y);
        }
    }
    let mut say = |label, a: String, b: String| tell(&mut out.differences, label, a, b);
    let wall = |r: &Reading| list(&mut r.wall.iter().map(|w| w.label()));
    say("Pared", wall(ra), wall(&rb));
    let only =
        |r: &Reading, o: &Reading| list(&mut missing(&r.measures, &o.measures, |m| &m.text).map(|m| m.text.as_str()));
    say("Medidas", only(ra, &rb), only(&rb, ra));
    let colors =
        |r: &Reading, o: &Reading| list(&mut missing(&r.colors, &o.colors, |c| &c.text).map(|c| c.text.as_str()));
    say("Color", colors(ra, &rb), colors(&rb, ra));
    let (da, db) = (data(a), data(b));
    for ((label, x), (_, y)) in da.into_iter().zip(db) {
        say(label, x, y);
    }
    let (fa, fb) = (family_names(catalog, a.family), family_names(catalog, b.family));
    say("Familia", fa.0.to_string(), fb.0.to_string());
    say("Subfamilia", fa.1.to_string(), fb.1.to_string());
    let supplier =
        |r: &Resource| r.supplier.and_then(|s| catalog.suppliers.get(s)).map(|s| s.name.clone()).unwrap_or_default();
    say("Proveedor", supplier(a), supplier(b));
    let subkind = |r: &Resource| r.subkind.map(|s| s.label().to_string()).unwrap_or_default();
    say("Subtipo", subkind(a), subkind(b));
    let compound = |r: &Resource| if r.is_compound { "Sí" } else { "No" }.to_string();
    say("Compuesto", compound(a), compound(b));
    let words = |r: &Reading, o: &Reading| {
        let theirs = o.counting();
        let mine = r.counting();
        list(&mut mine.difference(&theirs).copied())
    };
    say("Otras palabras", words(ra, &rb), words(&rb, ra));
    out.marks = [marks(ra, &rb), marks(&rb, ra)];
    out
}

fn tell(out: &mut Vec<Difference>, label: &'static str, a: String, b: String) {
    let some = |t: String| (!t.trim().is_empty()).then_some(t);
    if fold(a.trim()) != fold(b.trim()) {
        out.push(Difference { label, a: some(a), b: some(b) });
    }
}

/// El parecido en por ciento, redondeado. 100 solo si son las mismas palabras.
fn percent(a: &Reading, b: &Reading) -> u8 {
    let Some((common, union)) = shared(a, b) else { return 0 };
    let round = ((200 * common + union) / (2 * union)) as u8;
    if common < union { round.min(99) } else { 100 }
}

/// Los de `a` que no tienen pareja en `b`, contando los repetidos.
fn missing<'a, T>(a: &'a [T], b: &[T], text: impl Fn(&T) -> &str + 'a) -> impl Iterator<Item = &'a T> {
    let mut left: Vec<String> = b.iter().map(|x| text(x).to_string()).collect();
    a.iter().filter(move |x| match left.iter().position(|l| l == text(x)) {
        Some(i) => {
            left.swap_remove(i);
            false
        }
        None => true,
    })
}

/// Marca, modelo y país de la ficha, y el proveedor escrito en un equipo.
fn data(r: &Resource) -> [(&'static str, String); 4] {
    let (brand, model, country, owner) = match &r.data {
        KindData::Material(m) => (m.brand.as_str(), "", m.country.as_str(), ""),
        KindData::Equipment(e) => (e.brand.as_str(), e.model.as_str(), e.country.as_str(), e.owner.as_str()),
        _ => ("", "", "", ""),
    };
    [("Marca", brand), ("Modelo", model), ("País", country), ("Proveedor del equipo", owner)]
        .map(|(l, t)| (l, t.to_string()))
}

/// Qué se resalta en la primera descripción frente a la segunda.
fn marks(a: &Reading, b: &Reading) -> Vec<Range<usize>> {
    let theirs = b.counting();
    let mine = a.counting();
    let words = a.words.iter().filter(|w| {
        // Solo las que cuentan; un aislamiento escrito junto cuenta por sus partes.
        let own = Reading { words: vec![(*w).clone()], ..Reading::default() };
        let parts = own.counting();
        parts.iter().any(|p| mine.contains(p) && !theirs.contains(p))
    });
    let mut out: Vec<Range<usize>> = words.map(|w| w.at.clone()).collect();
    out.extend(missing(&a.measures, &b.measures, |m| &m.text).map(|m| m.at.clone()));
    out.extend(a.unclear.iter().map(|u: &Unclear| u.at.clone()));
    out.sort_by_key(|r| (r.start, r.end));
    let mut joined: Vec<Range<usize>> = Vec::new();
    for r in out {
        match joined.last_mut() {
            Some(last) if r.start <= last.end => last.end = last.end.max(r.end),
            _ => joined.push(r),
        }
    }
    joined
}

#[cfg(test)]
mod tests {
    use neodapus_domain::{Family, MaterialData, ResourceOrigin, ResourceStatus, Supplier};

    use super::*;
    use Reason as R;

    const M: ResourceKind = ResourceKind::Material;

    /// Un catálogo de lo que se escribe, sin las reglas que impiden repetir una clave: las
    /// obras de M1.1 ya la traen repetida.
    fn list(all: &[Resource]) -> Vec<Item> {
        let mut out = Vec::new();
        for (i, r) in all.iter().enumerate() {
            let mut c = Catalog::default();
            let mut r = r.clone();
            r.id = ResourceId(i as u64 + 1);
            c.resources = neodapus_domain::ResourceCatalog::from_stored(vec![r], BTreeSet::new()).expect("recurso");
            out.extend(items(&c));
        }
        out
    }

    fn mat(code: &str, text: &str, unit: &str) -> Resource {
        Resource::new(crate::ids::new_uid(), M, code, text, unit)
    }

    fn from(mut r: Resource, library: &str, uid: &str) -> Resource {
        r.origin = Some(ResourceOrigin {
            library_file_uid: library.into(),
            origin_uid: uid.into(),
            library_name: "Biblioteca".into(),
            copied_at: chrono::DateTime::UNIX_EPOCH,
            copied_national: None,
            copied_foreign: None,
            copied_price_date: None,
        });
        r
    }

    fn user(mut r: Resource, code: &str) -> Resource {
        r.user_code = code.into();
        r
    }

    fn search(all: &[Resource], percent: u8) -> Found {
        find(list(all), percent, &Progress::default()).expect("sin cancelar")
    }

    /// Los grupos con el lugar de cada recurso en la lista.
    fn plain(groups: &[Group]) -> Vec<(Vec<Reason>, Vec<u64>)> {
        let one = |g: &Group| (g.reasons.iter().copied().collect(), g.members.iter().map(|i| i.0 - 1).collect());
        groups.iter().map(one).collect()
    }

    #[test]
    fn each_criterion_and_its_unit() {
        let (l1, l2, u) = (crate::ids::new_uid(), crate::ids::new_uid(), crate::ids::new_uid());
        let f = search(
            &[
                // 0 y 1: la misma clave; 2, con otra unidad.
                mat("A-1", "uno", "pza"),
                mat("a-1 ", "dos", "PZA"),
                mat("A-1", "tres", "m"),
                // 3 y 4: la misma descripción; 5, con otra unidad.
                mat("B-1", "Cable  de cobre", "m"),
                mat("B-2", "CABLE DE COBRE", "M"),
                mat("B-3", "Cable de cobre", "rollo"),
                // 6 y 7: la misma clave de usuario; 8, con otra unidad.
                user(mat("C-1", "cuatro", "kg"), "X 9"),
                user(mat("C-2", "cinco", "kg"), "x 9"),
                user(mat("C-3", "seis", "m"), "X 9"),
                // 9 y 10: del mismo recurso de la misma biblioteca; 11, de otra; 12, otra unidad.
                from(mat("D-1", "siete", "l"), &l1, &u),
                from(mat("D-2", "ocho", "l"), &l1, &u),
                from(mat("D-3", "nueve", "l"), &l2, &u),
                from(mat("D-4", "diez", "kg"), &l1, &u),
                // 13: la misma clave, en otra naturaleza.
                Resource::new(crate::ids::new_uid(), ResourceKind::Labor, "A-1", "uno", "pza"),
            ],
            PERCENT,
        );
        assert_eq!(
            plain(&f.groups),
            [
                (vec![R::Code], vec![0, 1]),
                (vec![R::Origin], vec![9, 10]),
                (vec![R::Description], vec![3, 4]),
                (vec![R::UserCode], vec![6, 7]),
            ]
        );
        assert_eq!(plain(&f.apart), [(vec![R::Code], vec![0, 1, 2]), (vec![R::Origin], vec![9, 10, 12])]);
    }

    #[test]
    fn a_group_says_every_criterion_it_meets() {
        let same = |c: &str| user(mat(c, "Cable de cobre", "m"), "7");
        assert_eq!(
            plain(&search(&[same("A"), same("B")], 80).groups),
            [(vec![R::Description, R::UserCode], vec![0, 1])]
        );
        let f = search(
            &[
                user(mat("A", "Cable de cobre calibre 10 rojo", "m"), "7"),
                user(mat("B", "Cable de cobre calibre 10", "m"), "7"),
            ],
            80,
        );
        assert_eq!(plain(&f.groups), [(vec![R::UserCode, R::Similar], vec![0, 1])]);
    }

    /// El aislamiento y la pared solo descartan en las descripciones parecidas.
    #[test]
    fn another_insulation_only_discards_what_looks_alike() {
        let cable = |code: &str, i: &str| mat(code, &format!("Cable de cobre suave 600 V calibre 10 AWG {i}"), "m");
        assert_eq!(plain(&search(&[cable("A", "THHN"), cable("B", "THWN")], 70).groups), []);
        let f = search(&[user(cable("A", "THHN"), "7"), user(cable("B", "THWN"), "7")], 70);
        assert_eq!(plain(&f.groups), [(vec![R::UserCode], vec![0, 1])]);
        // El que no lo dice sale con cada uno por separado, y ambiguo no descarta.
        let f = search(&[cable("A", ""), cable("B", "THHN"), cable("C", "THWN"), cable("D", "THWN 2")], 70);
        assert_eq!(plain(&f.groups), [(vec![R::Similar], vec![0, 1, 3]), (vec![R::Similar], vec![0, 2])]);
        assert_eq!(f.near(ResourceId(4)), [ResourceId(1), ResourceId(2), ResourceId(3)]);
        assert_eq!(f.near(ResourceId(3)), [ResourceId(1), ResourceId(4)]);
        assert_eq!(f.near(ResourceId(99)), []);
    }

    #[test]
    fn the_percent_changes_what_is_found() {
        // 4 de 5 palabras, 80 %; 3 de 4, 75 %.
        let all = [
            mat("A", "alfa beta gama delta", "m"),
            mat("B", "alfa beta gama delta épsilon", "m"),
            mat("C", "uno dos tres", "m"),
            mat("D", "uno dos tres cuatro", "m"),
            mat("E", "norte sur este", "m"),
            mat("F", "este, sur y norte", "m"),
        ];
        let at = |p| plain(&search(&all, p).groups).into_iter().map(|(_, g)| g).collect::<Vec<_>>();
        assert_eq!(at(70), [vec![0, 1], vec![2, 3], vec![4, 5]]);
        assert_eq!(at(75), [vec![0, 1], vec![2, 3], vec![4, 5]]);
        assert_eq!(at(76), [vec![0, 1], vec![4, 5]]);
        assert_eq!(at(80), [vec![0, 1], vec![4, 5]]);
        assert_eq!(at(81), [vec![4, 5]]);
        assert_eq!(at(100), [vec![4, 5]]);
        for (text, p) in [("80", Some(80)), (" 70 % ", Some(70)), ("100%", Some(100)), ("69", None), ("101", None)] {
            assert_eq!(read_percent(text).ok(), p, "{text}");
        }
        for text in ["", "80.5", "ochenta", "-80", "356", "%"] {
            assert!(read_percent(text).is_err(), "{text}");
        }
    }

    /// Diseño, §10: con 500 recursos y 40 repetidos sembrados, encuentra los 40, y nada más.
    #[test]
    fn forty_seeded_among_five_hundred() {
        let library = crate::ids::new_uid();
        let mut all: Vec<Resource> = Vec::new();
        for i in 0..460 {
            // Cada uno con palabras que nadie más tiene.
            let kind = ResourceKind::ALL[i % 8];
            let text = format!("p{i}a p{i}b p{i}c p{i}d p{i}e p{i}f p{i}g p{i}h de color p{i}z");
            let mut r =
                Resource::new(crate::ids::new_uid(), kind, format!("K-{i:03}"), text, ["m", "pza", "kg"][i % 3]);
            r.user_code = format!("U{i}");
            all.push(from(r, &library, &crate::ids::new_uid()));
        }
        let mut wanted = BTreeSet::new();
        for i in 0..40 {
            let at = i * 11;
            let base = all[at].clone();
            let (kind, unit) = (base.kind, base.unit.to_uppercase());
            let mut r =
                Resource::new(crate::ids::new_uid(), kind, format!("Z-{i}"), format!("q{i}a q{i}b q{i}c"), unit);
            let reason = Reason::ALL[i % 5];
            match reason {
                R::Code => r.code = base.code.to_lowercase(),
                R::Origin => r.origin = base.origin,
                R::Description => r.description = base.description.to_uppercase(),
                R::UserCode => r.user_code = base.user_code.to_lowercase(),
                R::Similar => r.description = base.description.replace(&format!("p{at}z"), "q"),
            }
            wanted.insert((reason, at as u64, all.len() as u64));
            all.push(r);
        }
        // Lo mismo que otro, pero con otra unidad o en otra naturaleza: no se junta.
        for i in 0..40 {
            let mut r = all[i * 11 + 5].clone();
            (r.uid, r.code, r.origin) = (crate::ids::new_uid(), format!("W-{i}"), None);
            if i % 2 == 0 {
                r.unit = "caja".into();
            } else {
                r = Resource { kind: ResourceKind::ALL[(i * 11 + 6) % 8], subkind: None, ..r };
            }
            all.push(r);
        }
        let f = search(&all, PERCENT);
        let found: BTreeSet<(Reason, u64, u64)> = plain(&f.groups)
            .into_iter()
            .map(|(r, g)| {
                assert_eq!((r.len(), g.len()), (1, 2));
                (r[0], g[0].min(g[1]), g[0].max(g[1]))
            })
            .collect();
        assert_eq!(found, wanted);
        assert_eq!(f.apart, []);
    }

    #[test]
    fn cancelled_leaves_nothing() {
        let all: Vec<Resource> = (0..300).map(|i| mat(&format!("A-{i}"), "Cable de cobre calibre 10", "m")).collect();
        let p = Progress::default();
        p.cancel();
        assert!(find(list(&all), 80, &p).is_none());
        // En cualquier momento de la búsqueda.
        let p = Progress::default();
        let copy = list(&all);
        std::thread::scope(|s| {
            let work = s.spawn(|| (0..).find_map(|_| find(copy.clone(), 80, &p).is_none().then_some(true)));
            std::thread::sleep(std::time::Duration::from_millis(30));
            p.cancel();
            assert_eq!(work.join().expect("búsqueda"), Some(true));
        });
        let p = Progress::default();
        assert_eq!(p.fraction(), 0.0);
        assert!(find(list(&all), 80, &p).is_some());
        assert_eq!(p.fraction(), 1.0);
        assert!(find(Vec::new(), 80, &Progress::default()).unwrap().groups.is_empty());
    }

    #[test]
    fn a_replaced_one_is_not_looked_at() {
        let mut c = Catalog::default();
        let mut stored = vec![mat("A", "Cable", "m"), mat("B", "Cable", "m"), mat("C", "Cable", "m")];
        stored.iter_mut().zip(1..).for_each(|(r, i)| r.id = ResourceId(i));
        (stored[1].status, stored[1].merged_into) = (ResourceStatus::Merged, Some(ResourceId(1)));
        stored[2].status = ResourceStatus::Inactive;
        c.resources = neodapus_domain::ResourceCatalog::from_stored(stored, BTreeSet::new()).expect("catálogo");
        let f = find(items(&c), 80, &Progress::default()).unwrap();
        assert_eq!(plain(&f.groups), [(vec![R::Description], vec![0, 2])]);
    }

    fn seen(c: &Comparison) -> Vec<(&str, &str, &str)> {
        let or = |t: &'_ Option<String>| t.clone().unwrap_or_else(|| "—".into()).leak() as &str;
        c.differences.iter().map(|d| (d.label, or(&d.a), or(&d.b))).collect()
    }

    fn marked(text: &str, marks: &[Range<usize>]) -> Vec<String> {
        marks.iter().map(|r| text[r.clone()].to_string()).collect()
    }

    #[test]
    fn what_is_different_is_pointed_out() {
        let c = Catalog::default();
        let say = |a: &str, b: &str| {
            let (a, b) = (mat("A", a, "m"), mat("B", b, "m"));
            let v = compare(&c, &a, &b);
            let shown = seen(&v).into_iter().map(|(l, a, b)| format!("{l}: {a} | {b}")).collect::<Vec<_>>();
            (v.percent, shown, marked(&a.description, &v.marks[0]), marked(&b.description, &v.marks[1]))
        };
        let thw = "Cable de cobre suave con aislamiento THW-LS 75 grados 600 V calibre 10 AWG";
        let (p, shown, a, b) = say(thw, &thw.replace("calibre 10", "calibre 12"));
        assert_eq!((p, a, b), (86, vec!["calibre 10".to_string()], vec!["calibre 12".to_string()]));
        assert_eq!(shown, ["Medidas: calibre 10 | calibre 12", "Otras palabras: 10 | 12"]);
        // Las mismas palabras, con las medidas al revés.
        let (p, shown, a, b) = say("Extensión eléctrica de 10 A y 5 m", "Extensión eléctrica de 5 A y 10 m");
        assert_eq!((p, shown), (100, vec!["Medidas: 10 A, 5 m | 5 A, 10 m".to_string()]));
        assert_eq!((a.join("|"), b.join("|")), ("10 A|5 m".into(), "5 A|10 m".into()));
        // El dato que falta.
        let (p, shown, a, b) = say("Tubo conduit galvanizado pared delgada 25 mm", "Tubo conduit galvanizado 25 mm");
        assert_eq!((p, b), (71, vec![]));
        assert_eq!(shown, ["Pared: pared delgada | —", "Otras palabras: delgada, pared | —"]);
        assert_eq!(a, ["pared", "delgada"]);
        // Una medida repetida cuenta cada vez que está escrita.
        assert_eq!(say("Fusible 10 A, base 10 A", "Fusible base 10 A").1, ["Medidas: 10 A | —"]);
        assert_eq!(say("Cable THHN rojo", "Cable negro").1[..2], ["Aislamiento: THHN | —", "Color: rojo | negro"]);
        // Lo ambiguo se avisa aunque los dos lo digan igual.
        let (_, shown, a, b) = say("Cable THWN 2 AWG", "Cable THWN 2 AWG");
        assert_eq!(shown, ["Aislamiento por confirmar: THWN 2 | THWN 2"]);
        assert_eq!((a, b), (vec!["THWN 2".to_string()], vec!["THWN 2".to_string()]));
        assert_eq!(say("Cable RHW-2", "Cable RHW").1[0], "Aislamiento: — | RHW");
        assert_eq!(say("Cable RHW-2", "Cable RHW").1[1], "Aislamiento que no se reconoce: RHW-2 | —");
        assert_eq!(
            say("Cable THWN/2 AWG", "Cable THWN AWG").1[..2],
            ["Aislamiento: — | THWN", "Aislamiento que no se reconoce: THWN/2 | —"]
        );
        // La misma descripción con acentos y mayúsculas distintas no tiene nada que resaltar.
        let same = say("Interruptor TERMOMAGNÉTICO, 20 A", "interruptor termomagnetico 20 A");
        assert_eq!(same, (100, vec![], vec![], vec![]));
        // 199 de 200 palabras no es 100 %.
        let long: String = (0..200).map(|i| format!("w{i} ")).collect();
        assert_eq!(say(&format!("{long} x"), &long).0, 99);
    }

    #[test]
    fn the_data_of_the_form_too() {
        let families = vec![
            Family { id: 1, parent: None, name: "Cables".into(), sort_index: 0 },
            Family { id: 2, parent: Some(1), name: "Cobre".into(), sort_index: 0 },
        ];
        let suppliers = vec![Supplier { id: 1, ..Supplier::new("Eléctrica") }];
        let c = Catalog {
            families: neodapus_domain::FamilyTree::from_stored(families).expect("familias"),
            suppliers: neodapus_domain::Table::from_stored(suppliers).expect("proveedores"),
            ..Catalog::default()
        };
        let mut a = mat("A", "Cable", "m");
        let b = mat("B", "Cable", "m");
        a.data = KindData::Material(MaterialData { brand: "Condumex".into(), country: "México".into(), origin: None });
        (a.family, a.supplier, a.is_compound) = (Some(2), Some(1), true);
        a.subkind = Some(neodapus_domain::ResourceSubkind::MaterialConsumable);
        let v = compare(&c, &a, &b);
        assert_eq!(
            seen(&v),
            [
                ("Marca", "Condumex", "—"),
                ("País", "México", "—"),
                ("Familia", "Cables", "—"),
                ("Subfamilia", "Cobre", "—"),
                ("Proveedor", "Eléctrica", "—"),
                ("Subtipo", "De consumo", "—"),
                ("Compuesto", "Sí", "No"),
            ]
        );
        assert_eq!(compare(&c, &a, &a.clone()).differences, []);
    }
}
