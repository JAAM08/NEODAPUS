//! Campos personalizados del catálogo: agregar, cambiar y eliminar su definición (RN‑64 a
//! RN‑67 y `docs/DISEÑO_M1.2.md` §5.12). Lo que se revisa aquí necesita leer fórmulas; lo
//! demás está en `neodapus_domain::fields`.

use neodapus_calc::{check_field_formula, field_use, parse_field_formula, rename_reference};
use neodapus_domain::currency::MAX_FORMULA_CHARS;
use neodapus_domain::fields::{clean_field_name, clean_text};
use neodapus_domain::{
    Catalog, DomainError, FieldFormat, FieldState, ResourceField, ResourceFieldKind, ResourceId, ResourceValue,
};

use crate::error::AppError;

/// Una definición como se guarda: textos sin espacios de más y sin lo que su tipo no lleva.
pub fn tidy(f: ResourceField) -> ResourceField {
    let numeric = f.kind.is_numeric();
    let format = if numeric { f.format } else { FieldFormat::Plain };
    let money = format == FieldFormat::Currency;
    ResourceField {
        name: clean_field_name(&f.name),
        description: clean_text(&f.description),
        comment: clean_text(&f.comment),
        expression: if f.kind == ResourceFieldKind::Formula { f.expression.trim().into() } else { String::new() },
        decimals: if numeric { f.decimals } else { 0 },
        max_length: f.max_length.filter(|_| f.kind == ResourceFieldKind::Text),
        currency: if money { f.currency.trim().to_uppercase() } else { String::new() },
        format,
        ..f
    }
}

fn label(c: &Catalog, id: ResourceId) -> String {
    c.resources.get(id).map(|r| format!("«{}» ({})", r.code, r.kind.label())).unwrap_or_default()
}

fn listed(labels: &[String]) -> String {
    const SHOWN: usize = 5;
    let mut out = labels.iter().take(SHOWN).cloned().collect::<Vec<_>>().join(", ");
    if labels.len() > SHOWN {
        out.push_str(&format!(" y {} más", labels.len() - SHOWN));
    }
    out
}

fn names_of(c: &Catalog, ids: &[u64]) -> String {
    let named = ids.iter().filter_map(|id| c.fields.get(*id));
    named.map(|f| format!("«{}» ({})", f.name, f.scope_label())).collect::<Vec<_>>().join(", ")
}

fn invalid<T>(why: String) -> Result<T, AppError> {
    Err(AppError::Invalid(why))
}

/// Agrega un campo. Devuelve su identificador y cómo deshacerlo.
pub(crate) fn add(c: &mut Catalog, f: ResourceField) -> Result<(u64, FieldState), AppError> {
    let next = c.fields.all().iter().map(|x| x.sort_index).max().map_or(0, |n| n.saturating_add(1));
    let f = ResourceField { id: 0, sort_index: next, ..tidy(f) };
    // La definición va primero: su motivo es más claro que el de la fórmula.
    f.check_new()?;
    c.check_name_free(&f)?;
    check_formula(c.fields.all(), &f)?;
    let id = c.add_field(f)?;
    Ok((id, FieldState { fields: vec![(id, None)], ..FieldState::default() }))
}

fn check_formula(fields: &[ResourceField], f: &ResourceField) -> Result<(), AppError> {
    if f.kind != ResourceFieldKind::Formula {
        return Ok(());
    }
    check_field_formula(fields, f).map(drop).map_err(|e| AppError::Invalid(format!("«{}»: {e}", f.name)))
}

/// Lo que va a pasar al cambiar un campo, para decirlo antes de aceptar.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChangePlan {
    /// Las definiciones que cambian: la suya y las de los calculados que lo citan.
    pub fields: Vec<ResourceField>,
    /// Calculados cuya fórmula se corrige con el nombre nuevo.
    pub rewritten: Vec<u64>,
    /// Calculados que no se entienden y no se tocan.
    pub unreadable: Vec<u64>,
    /// Hay que confirmar qué quieren decir los valores que ya están. Trae la pregunta.
    pub confirm: Option<String>,
}

/// Prepara el cambio de una definición, completo o nada (sección 4.5.2). `new` trae el
/// identificador del campo.
pub fn plan_change(c: &Catalog, new: ResourceField) -> Result<ChangePlan, AppError> {
    let missing = DomainError::NotFound { what: "campos del catálogo", id: new.id };
    let old = c.fields.get(new.id).ok_or(missing)?;
    let mut plan = ChangePlan::default();
    // Acomodar un campo no lo revisa: también se puede con uno mal definido.
    if (ResourceField { sort_index: new.sort_index, ..old.clone() }) == new {
        if new != *old {
            plan.fields.push(new);
        }
        return Ok(plan);
    }
    let new = tidy(new);
    if new == *old {
        return Ok(plan);
    }
    new.check_new()?;
    c.check_name_free(&new)?;
    let values: Vec<_> = c.values_of(old.id).map(|(r, v)| (r.id, v)).collect();
    let usage = field_use(c, old.id);
    let all = || values.iter().map(|(r, _)| label(c, *r)).collect::<Vec<_>>();
    if new.kind != old.kind {
        if !values.is_empty() {
            return invalid(format!(
                "«{}» no cambia de tipo: {} recurso(s) tienen un valor: {}. Un 0 y un No también son valores, y nada \
                 se convierte. Puede crear otro campo",
                old.name,
                values.len(),
                listed(&all())
            ));
        }
        if new.kind != ResourceFieldKind::Number && !usage.used_by.is_empty() {
            let who = names_of(c, &usage.used_by);
            return invalid(format!("«{}» no cambia de tipo: lo usa {who}, y ahí tiene que ser un número", old.name));
        }
    }
    if new.scope != old.scope {
        let out: Vec<String> = values
            .iter()
            .filter(|(r, _)| c.resources.get(*r).is_some_and(|r| !new.applies_to(r.kind)))
            .map(|(r, _)| label(c, *r))
            .collect();
        if !out.is_empty() {
            return invalid(format!(
                "«{}» no puede ser solo de {}: {} recurso(s) de otra naturaleza tienen un valor: {}",
                old.name,
                new.scope_label(),
                out.len(),
                listed(&out)
            ));
        }
    }
    check_length(c, old, &new, &values)?;
    if new.kind == old.kind && !values.is_empty() {
        plan.confirm = check_meaning(old, &new, values.len())?;
    }
    rewrite(c, old, new, usage.unreadable, &mut plan)?;
    Ok(plan)
}

/// Bajar la longitud no deja textos fuera (sección 4.2).
fn check_length(
    c: &Catalog,
    old: &ResourceField,
    new: &ResourceField,
    values: &[(ResourceId, &ResourceValue)],
) -> Result<(), AppError> {
    let Some(max) = new.text_length() else { return Ok(()) };
    if old.text_length().is_some_and(|o| o <= max) {
        return Ok(());
    }
    let out: Vec<String> = values
        .iter()
        .filter_map(|(r, v)| match v {
            ResourceValue::Text(t) => new.text_excess(t).map(|(n, _)| format!("{} mide {n}", label(c, *r))),
            _ => None,
        })
        .collect();
    if out.is_empty() {
        return Ok(());
    }
    invalid(format!(
        "la longitud de «{}» no baja a {max}: {} recurso(s) tienen un texto más largo: {}. No se recorta ninguno",
        old.name,
        out.len(),
        listed(&out)
    ))
}

/// Con valores capturados, qué cambios de formato no se admiten y cuáles se confirman
/// (sección 4.4).
fn check_meaning(old: &ResourceField, new: &ResourceField, count: usize) -> Result<Option<String>, AppError> {
    use FieldFormat as F;
    if (&old.format, &old.currency) == (&new.format, &new.currency) {
        return Ok(None);
    }
    let known = old.format == F::Currency && old.problems().is_empty();
    if known {
        return invalid(format!(
            "«{}» tiene {count} importe(s) en {}: su moneda no se cambia ni se quita, porque nada se convierte. Puede \
             crear otro campo",
            old.name, old.currency
        ));
    }
    Ok(Some(match new.format {
        F::Currency => {
            format!("«{}» ya tiene {count} valor(es). ¿Todos están en {}? No se convierten.", old.name, new.currency)
        }
        F::Percent => format!(
            "«{}» ya tiene {count} valor(es). ¿Todos son porcentajes? No se multiplican: 12.5 se verá 12.5%.",
            old.name
        ),
        _ => format!("«{}» ya tiene {count} valor(es). Se verán como números, sin cambiar.", old.name),
    }))
}

/// Comprueba todas las fórmulas con la definición nueva y corrige las que citan el campo.
fn rewrite(
    c: &Catalog,
    old: &ResourceField,
    new: ResourceField,
    unreadable: Vec<u64>,
    plan: &mut ChangePlan,
) -> Result<(), AppError> {
    let before = c.fields.all();
    let mut after = before.to_vec();
    let mut changed = Vec::new();
    for f in after.iter_mut() {
        if f.id == old.id {
            f.clone_from(&new);
            continue;
        }
        if new.name == old.name || f.kind != ResourceFieldKind::Formula || unreadable.contains(&f.id) {
            continue;
        }
        let text = rename_reference(before, f.scope, &f.expression, old.id, &new.name);
        if let Ok(Some(text)) = text {
            let n = text.chars().count();
            if n > MAX_FORMULA_CHARS {
                return invalid(format!(
                    "«{}» no se renombra: la fórmula de «{}» quedaría de {n} caracteres y se admiten {MAX_FORMULA_CHARS}. \
                     No cambió nada",
                    old.name, f.name
                ));
            }
            f.expression = text;
            changed.push(f.id);
        }
    }
    check_formula(&after, &new)?;
    // Cada fórmula que se entendía hace la misma operación con los mismos campos.
    for (was, now) in before.iter().zip(&after).filter(|(was, _)| was.id != old.id) {
        if was.kind != ResourceFieldKind::Formula || unreadable.contains(&was.id) {
            continue;
        }
        let Ok(a) = parse_field_formula(before, was.scope, &was.expression) else { continue };
        match parse_field_formula(&after, now.scope, &now.expression) {
            Ok(b) if a.same_operation(&b) => {}
            Ok(_) => return invalid(format!("no se cambió nada: «{}» habría dado otro resultado", was.name)),
            Err(e) => return invalid(format!("no se cambió nada: la fórmula de «{}» dejaría de valer: {e}", was.name)),
        }
    }
    plan.fields = after.into_iter().filter(|f| f.id == new.id || changed.contains(&f.id)).collect();
    plan.rewritten = changed;
    plan.unreadable = if new.name == old.name { Vec::new() } else { unreadable };
    Ok(())
}

/// Cambia una definición. `confirmed` dice que ya se contestó [`ChangePlan::confirm`].
pub(crate) fn change(
    c: &mut Catalog,
    new: ResourceField,
    confirmed: bool,
) -> Result<(FieldState, Vec<String>), AppError> {
    let plan = plan_change(c, new)?;
    if let Some(q) = plan.confirm.filter(|_| !confirmed) {
        return invalid(q);
    }
    let mut state = FieldState::default();
    for f in plan.fields {
        let id = f.id;
        state.fields.push((id, Some(c.fields.replace(f)?)));
    }
    let mut notices = Vec::new();
    if !plan.unreadable.is_empty() {
        notices.push(format!("No se tocó la fórmula de {}: tiene un error.", names_of(c, &plan.unreadable)));
    }
    Ok((state, notices))
}

/// Lo que dice el programa antes de eliminar un campo. El error es por qué no se puede.
pub fn removal(c: &Catalog, id: u64) -> Result<usize, AppError> {
    let missing = DomainError::NotFound { what: "campos del catálogo", id };
    let f = c.fields.get(id).ok_or(missing)?;
    let used = field_use(c, id).used_by;
    if !used.is_empty() {
        return invalid(format!(
            "«{}» no se elimina: lo usan estos campos calculados: {}. Cámbielos o elimínelos antes",
            f.name,
            names_of(c, &used)
        ));
    }
    Ok(c.values_of(id).count())
}

pub(crate) fn remove(c: &mut Catalog, id: u64) -> Result<FieldState, AppError> {
    removal(c, id)?;
    Ok(c.remove_field(id)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::Command;
    use crate::document::ProjectDocument;
    use crate::session::Session;
    use ResourceFieldKind as K;
    use neodapus_calc::{FieldOutcome, FieldTable};
    use neodapus_domain::{FieldEntry, ProjectInfo, Resource, ResourceKind, ResourceStatus, ResourceValue as V};
    use rust_decimal::Decimal;
    use rust_decimal_macros::dec;

    const MATERIAL: Option<ResourceKind> = Some(ResourceKind::Material);

    fn now() -> chrono::DateTime<chrono::Utc> {
        chrono::DateTime::from_timestamp(1_798_100_000, 0).unwrap()
    }

    fn session(resources: &[(ResourceKind, &str)]) -> Session {
        let mut doc = ProjectDocument::new(ProjectInfo::default());
        for (kind, code) in resources {
            let r = Resource::new(crate::ids::new_uid(), *kind, *code, "x", "pza");
            doc.catalog.resources.add(r).unwrap();
        }
        Session::from_document(doc, None)
    }

    fn try_add(s: &mut Session, f: ResourceField) -> Result<u64, AppError> {
        s.execute(Command::AddCatalogField(Box::new(f)))?;
        Ok(s.doc().catalog.fields.all().last().unwrap().id)
    }

    fn number(s: &mut Session, name: &str) -> u64 {
        try_add(s, ResourceField::new(None, name, K::Number)).unwrap()
    }

    fn formula(name: &str, scope: Option<ResourceKind>, text: &str) -> ResourceField {
        ResourceField { expression: text.into(), ..ResourceField::new(scope, name, K::Formula) }
    }

    fn put(s: &mut Session, resource: u64, field: u64, value: Option<V>) -> Result<(), AppError> {
        let items = vec![FieldEntry { resource: ResourceId(resource), field, value }];
        s.execute(Command::SetCatalogValues { items, at: now() }).map(drop)
    }

    fn change_field(s: &mut Session, id: u64, f: impl FnOnce(&mut ResourceField)) -> Result<(), AppError> {
        let mut new = s.doc().catalog.fields.get(id).unwrap().clone();
        f(&mut new);
        s.execute(Command::SetCatalogField { field: Box::new(new), confirmed: false }).map(drop)
    }

    fn result(s: &Session, resource: u64, field: u64) -> Option<Decimal> {
        let t = FieldTable::compute(&s.doc().catalog, s.costs(), Default::default());
        match t.get(ResourceId(resource), field) {
            Some(FieldOutcome::Value(v)) => Some(*v),
            _ => None,
        }
    }

    fn texts(s: &Session) -> Vec<(String, String)> {
        s.doc().catalog.fields.all().iter().map(|f| (f.name.clone(), f.expression.clone())).collect()
    }

    /// CF‑01.
    #[test]
    fn reserved_names_are_refused_one_by_one() {
        let mut s = session(&[]);
        for name in ["costo_base", "Costo Final", "Índice 1", "Redondear", "Clave"] {
            assert!(try_add(&mut s, ResourceField::new(None, name, K::Number)).is_err(), "{name}");
        }
        assert!(s.doc().catalog.fields.is_empty() && !s.history().can_undo());
    }

    /// CF‑03 y CF‑04.
    #[test]
    fn a_formula_binds_to_one_field_or_is_refused() {
        let mut s = session(&[(ResourceKind::Material, "A")]);
        let ids = [("Límite", 10), ("Año", 20), ("Ano", 5)].map(|(n, v)| (number(&mut s, n), v));
        for (id, v) in ids {
            put(&mut s, 1, id, Some(V::Number(v.into()))).unwrap();
        }
        let f = try_add(&mut s, formula("Suma", None, "[Límite] + [Año] - [Ano]")).unwrap();
        assert_eq!(result(&s, 1, f), Some(dec!(25)));
        let e = try_add(&mut s, formula("Otra", None, "[Limite]")).unwrap_err().to_string();
        assert!(e.contains("[Límite]"), "{e}");
        assert!(
            try_add(&mut s, ResourceField::new(None, "Limite", K::Number)).unwrap_err().to_string().contains("repite")
        );
        try_add(&mut s, ResourceField::new(MATERIAL, "Calibre", K::Number)).unwrap();
        for (scope, text, hint) in [
            (MATERIAL, "[Calibr] * 2", "[Calibre]"),
            (MATERIAL, "Calibre * 2", "escriba [Calibre]"),
            (MATERIAL, "costo_total", "costo_total"),
            (None, "[Calibre]", "solo existe en Materiales"),
        ] {
            let e = try_add(&mut s, formula("X", scope, text)).unwrap_err().to_string();
            assert!(e.contains(hint) && e.contains("posición"), "{text}: {e}");
        }
        assert_eq!(s.doc().catalog.fields.len(), 5);
    }

    /// CF‑06 y CF‑07.
    #[test]
    fn renaming_fixes_every_formula_and_undoes_in_one_step() {
        let mut s = session(&[(ResourceKind::Material, "A")]);
        let flete = number(&mut s, "Flete");
        let extra = number(&mut s, "Flete extra");
        let fletes = number(&mut s, "Fletes");
        for (id, v) in [(flete, 10), (extra, 3), (fletes, 50)] {
            put(&mut s, 1, id, Some(V::Number(v.into()))).unwrap();
        }
        let calc = ["[Flete]*2", "[ flete ] + [Flete extra]", "[Fletes] - [Flete]"];
        let ids: Vec<u64> = calc
            .iter()
            .enumerate()
            .map(|(i, t)| try_add(&mut s, formula(&format!("C{i}"), None, t)).unwrap())
            .collect();
        let values = |s: &Session| ids.iter().map(|f| result(s, 1, *f).unwrap()).collect::<Vec<_>>();
        let expected = [dec!(20), dec!(13), dec!(40)];
        assert_eq!(values(&s), expected);
        let (before, steps) = (texts(&s), s.history().undo_len());
        change_field(&mut s, flete, |f| f.name = "Acarreo".into()).unwrap();
        let after = texts(&s);
        assert_eq!(after[0].0, "Acarreo");
        let new: Vec<&str> = after[3..].iter().map(|(_, e)| e.as_str()).collect();
        assert_eq!(new, ["[Acarreo]*2", "[Acarreo] + [Flete extra]", "[Fletes] - [Acarreo]"]);
        assert_eq!((values(&s), s.history().undo_len()), (expected.to_vec(), steps + 1));
        s.undo().unwrap();
        assert_eq!((texts(&s), values(&s)), (before.clone(), expected.to_vec()));
        s.redo().unwrap();
        assert_eq!((texts(&s), values(&s)), (after, expected.to_vec()));
        s.undo().unwrap();
        assert_eq!(texts(&s), before);
        // Cambiar solo las mayúsculas también se escribe en las fórmulas.
        change_field(&mut s, flete, |f| f.name = "FLETE".into()).unwrap();
        assert_eq!(texts(&s)[3].1, "[FLETE]*2");
        assert!(change_field(&mut s, flete, |f| f.name = "fletes".into()).is_err());
    }

    /// CF‑08.
    #[test]
    fn a_rename_that_does_not_fit_changes_nothing() {
        let mut s = session(&[]);
        let a = number(&mut s, "A");
        let long = format!("[A]{}", " ".repeat(490) + "* 1.25");
        assert_eq!(long.chars().count(), 499);
        try_add(&mut s, formula("Corta", None, "[A]")).unwrap();
        try_add(&mut s, formula("Larga", None, &long)).unwrap();
        let before = s.doc().clone();
        let e = change_field(&mut s, a, |f| f.name = "B".repeat(40)).unwrap_err().to_string();
        assert!(e.contains("«Larga»") && e.contains("538"), "{e}");
        assert_eq!(*s.doc(), before);
    }

    /// CF‑09, con 5 000 valores.
    #[test]
    fn a_used_field_is_not_removed_and_removing_undoes_whole() {
        let codes: Vec<String> = (0..5000).map(|i| format!("M{i}")).collect();
        let mut s = session(&[]);
        let mut doc = s.doc().clone();
        for c in &codes {
            let r = Resource::new(crate::ids::new_uid(), ResourceKind::Material, c, "x", "pza");
            doc.catalog.resources.add(r).unwrap();
        }
        s = Session::from_document(doc, None);
        let cal = try_add(&mut s, ResourceField::new(MATERIAL, "Calibre", K::Number)).unwrap();
        let items: Vec<FieldEntry> = (1..=5000)
            .map(|i| FieldEntry { resource: ResourceId(i), field: cal, value: Some(V::Number(i.into())) })
            .collect();
        s.execute(Command::SetCatalogValues { items, at: now() }).unwrap();
        let one = try_add(&mut s, formula("Uno", MATERIAL, "[Calibre]*2")).unwrap();
        let two = try_add(&mut s, formula("Dos", MATERIAL, "[calibre]+1")).unwrap();
        let full = s.doc().clone();
        let e = s.execute(Command::RemoveCatalogField { id: cal }).unwrap_err().to_string();
        assert!(e.contains("«Uno»") && e.contains("«Dos»"), "{e}");
        s.execute(Command::RemoveCatalogField { id: one }).unwrap();
        s.execute(Command::RemoveCatalogField { id: two }).unwrap();
        assert_eq!(removal(&s.doc().catalog, cal).unwrap(), 5000);
        s.execute(Command::RemoveCatalogField { id: cal }).unwrap();
        assert!(
            s.doc().catalog.fields.is_empty() && s.doc().catalog.resources.all().iter().all(|r| r.values.is_empty())
        );
        for _ in 0..3 {
            s.undo().unwrap();
        }
        assert_eq!(*s.doc(), full);
        for _ in 0..3 {
            s.redo().unwrap();
        }
        assert!(s.doc().catalog.fields.is_empty());
    }

    /// CF‑10 y CF‑11.
    #[test]
    fn a_kind_changes_only_without_values_and_without_formulas() {
        let mut s = session(&["A", "B", "C", "D", "E"].map(|c| (ResourceKind::Material, c)));
        let text = |s: &mut Session, n: &str| try_add(s, ResourceField::new(None, n, K::Text)).unwrap();
        let a = text(&mut s, "a");
        let b = number(&mut s, "b");
        let c = try_add(&mut s, ResourceField::new(None, "c", K::Flag)).unwrap();
        let money = ResourceField {
            format: FieldFormat::Currency,
            currency: "MXN".into(),
            ..ResourceField::new(None, "d", K::Number)
        };
        let d = try_add(&mut s, money).unwrap();
        let e = text(&mut s, "e");
        for (r, f, v) in [
            (1, a, V::Text("12".into())),
            (2, b, V::Number(dec!(0))),
            (3, c, V::Flag(false)),
            (4, d, V::Number(dec!(0))),
        ] {
            put(&mut s, r, f, Some(v)).unwrap();
        }
        let steps = s.history().undo_len();
        let to = |k: K| {
            move |f: &mut ResourceField| {
                *f = ResourceField { id: f.id, sort_index: f.sort_index, ..ResourceField::new(None, f.name.clone(), k) }
            }
        };
        for (f, k, code) in [(a, K::Number, "«A»"), (b, K::Text, "«B»"), (c, K::Text, "«C»"), (d, K::Text, "«D»")]
        {
            let why = change_field(&mut s, f, to(k)).unwrap_err().to_string();
            assert!(why.contains(code) && why.contains("Material"), "{why}");
        }
        assert_eq!(s.history().undo_len(), steps, "un bloqueo no agrega pasos");
        change_field(&mut s, e, to(K::Number)).unwrap();
        put(&mut s, 1, a, None).unwrap();
        change_field(&mut s, a, to(K::Number)).unwrap();
        let v = |r: u64, f: u64| s.doc().catalog.resources.get(ResourceId(r)).unwrap().values.get(&f).cloned();
        assert_eq!((v(1, a), v(2, b), v(3, c)), (None, Some(V::Number(dec!(0))), Some(V::Flag(false))));
        // CF‑11.
        try_add(&mut s, formula("Calc", None, "[a]*2")).unwrap();
        let why = change_field(&mut s, a, to(K::Text)).unwrap_err().to_string();
        assert!(why.contains("«Calc»"), "{why}");
    }

    /// CT‑04 (longitud) y la moneda con valores.
    #[test]
    fn a_shorter_length_or_another_currency_never_leaves_values_behind() {
        let mut s = session(&[(ResourceKind::Material, "A"), (ResourceKind::Labor, "MO")]);
        let t = try_add(&mut s, ResourceField::new(None, "Norma", K::Text)).unwrap();
        put(&mut s, 1, t, Some(V::Text("ñ".repeat(200)))).unwrap();
        assert!(put(&mut s, 2, t, Some(V::Text("x".repeat(257)))).unwrap_err().to_string().contains("mide 257"));
        let why = change_field(&mut s, t, |f| f.max_length = Some(199)).unwrap_err().to_string();
        assert!(why.contains("«A» (Material) mide 200"), "{why}");
        change_field(&mut s, t, |f| f.max_length = Some(200)).unwrap();
        assert!(
            change_field(&mut s, t, |f| f.scope = Some(ResourceKind::Labor)).unwrap_err().to_string().contains("«A»")
        );
        let n = number(&mut s, "Flete");
        put(&mut s, 1, n, Some(V::Number(dec!(5)))).unwrap();
        let usd = |f: &mut ResourceField| (f.format, f.currency) = (FieldFormat::Currency, "usd".into());
        assert!(change_field(&mut s, n, usd).unwrap_err().to_string().contains("¿Todos están en USD?"));
        let mut new = s.doc().catalog.fields.get(n).unwrap().clone();
        usd(&mut new);
        s.execute(Command::SetCatalogField { field: Box::new(new), confirmed: true }).unwrap();
        for f in
            [|f: &mut ResourceField| f.currency = "MXN".into(), |f: &mut ResourceField| f.format = FieldFormat::Plain]
        {
            assert!(change_field(&mut s, n, f).unwrap_err().to_string().contains("no se cambia ni se quita"));
        }
    }

    /// CA‑11 para los campos: un homologado no cambia y un inactivo sí.
    #[test]
    fn values_follow_the_status_of_the_resource() {
        let mut s = session(&[(ResourceKind::Material, "A"), (ResourceKind::Material, "B")]);
        let n = number(&mut s, "Vida");
        put(&mut s, 1, n, Some(V::Number(dec!(1)))).unwrap();
        s.execute(Command::SetResourceStatus { id: ResourceId(2), status: ResourceStatus::Inactive, at: now() })
            .unwrap();
        put(&mut s, 2, n, Some(V::Number(dec!(2)))).unwrap();
        let mut doc = s.doc().clone();
        let r = doc.catalog.resources.get(ResourceId(1)).unwrap().clone();
        let merged = Resource { status: ResourceStatus::Merged, merged_into: Some(ResourceId(2)), ..r };
        doc.catalog.resources.replace(merged).unwrap();
        let mut s = Session::from_document(doc, None);
        assert!(put(&mut s, 1, n, Some(V::Number(dec!(9)))).unwrap_err().to_string().contains("homologado"));
    }

    /// Un alta guardada que se deshace queda inactiva con su valor; el campo se queda con ella.
    #[test]
    fn undoing_a_field_that_a_saved_resource_uses_keeps_it() {
        let mut s = session(&[]);
        let n = number(&mut s, "Vida");
        let mut doc = s.doc().clone();
        let r = Resource::new(crate::ids::new_uid(), ResourceKind::Material, "A", "x", "pza");
        doc.catalog.resources.add(Resource { values: [(n, V::Number(dec!(1)))].into(), ..r }).unwrap();
        let state = FieldState { fields: vec![(n, None)], ..FieldState::default() };
        let (back, notices) = doc.catalog.return_fields(state).unwrap();
        assert!(notices[0].contains("se queda") && doc.catalog.fields.len() == 1);
        assert_eq!(back, FieldState::default());
        doc.catalog.check().unwrap();
    }
}
