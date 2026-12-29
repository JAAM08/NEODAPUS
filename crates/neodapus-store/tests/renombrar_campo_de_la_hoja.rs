//! Renombrar un campo de la hoja con fórmulas que lo escriben con espacios (decisión 5 de
//! `docs/PLAN_M1.2.9.md`). Hasta M1.2.8, con `[ Peso ]` no se podía.

use neodapus_app::command::Command;
use neodapus_app::fields::{add_field, set_value, update_field};
use neodapus_app::{ProjectDocument, Session, budget_ops};
use neodapus_calc::custom::CellResult;
use neodapus_domain::{CustomFieldKind as Kind, FieldId, NodeId, ProjectInfo};
use neodapus_store::SqliteStore;

const NUMBER: Kind = Kind::Number { decimals: 2 };

struct Sheet {
    s: Session,
    peso: FieldId,
    /// Las que se capturan y las calculadas, en su orden.
    formulas: Vec<FieldId>,
    rows: Vec<NodeId>,
    dir: tempfile::TempDir,
}

/// Tres campos de nombre parecido y una columna por fórmula, con tres renglones.
fn sheet(texts: &[&str]) -> Sheet {
    let dir = tempfile::tempdir().unwrap();
    let info = ProjectInfo { name: "Obra".into(), ..Default::default() };
    let mut s = Session::from_document(ProjectDocument::new(info), None);
    let field = |s: &mut Session, name: &str, kind| {
        let (cmd, id) = add_field(&s.doc().sheet, name, kind).unwrap();
        s.execute(cmd).unwrap();
        id
    };
    let peso = field(&mut s, "Peso", NUMBER);
    let others = ["Peso neto", "Sobrepeso"].map(|n| field(&mut s, n, NUMBER));
    let formulas = texts
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let kind = Kind::Formula { expression: (*t).into(), decimals: 4, sum_in_groups: true };
            field(&mut s, &format!("Fórmula {i}"), kind)
        })
        .collect();
    let mut rows = Vec::new();
    for i in 1..=3 {
        let cmd = budget_ops::insert_concept(&s.doc().budget, None);
        let id = s.execute(cmd).unwrap().created[0];
        for (f, n) in [(peso, 10 * i), (others[0], 7 * i), (others[1], 3 * i)] {
            s.execute(set_value(&s.doc().sheet, id, f, &n.to_string()).unwrap()).unwrap();
        }
        rows.push(id);
    }
    s.save_as(&SqliteStore, &dir.path().join("obra.neodapus")).unwrap();
    Sheet { s, peso, formulas, rows, dir }
}

impl Sheet {
    fn texts(&self) -> Vec<String> {
        let one = |id: &FieldId| match &self.s.doc().sheet.field(*id).unwrap().kind {
            Kind::Formula { expression, .. } => expression.clone(),
            other => panic!("{other:?}"),
        };
        self.formulas.iter().map(one).collect()
    }

    /// Lo que da cada fórmula en cada renglón.
    fn results(&self) -> Vec<Option<CellResult>> {
        let t = self.s.custom_values();
        self.rows.iter().flat_map(|r| self.formulas.iter().map(|f| t.get(*r, *f).cloned())).collect()
    }

    fn rename(&mut self, to: &str) {
        let cmd: Command = update_field(&self.s.doc().sheet, self.peso, to, NUMBER).unwrap();
        self.s.execute(cmd).unwrap_or_else(|e| panic!("{to}: {e}"));
    }
}

#[test]
fn the_name_is_followed_however_it_is_written() {
    for (before, after) in [
        ("[Peso]", "[Peso kg]"),
        ("[ Peso ]", "[Peso kg]"),
        ("[  PESO] * 2", "[Peso kg] * 2"),
        ("[Peso] + [ peso ] + [Peso ]*3", "[Peso kg] + [Peso kg] + [Peso kg]*3"),
        // Los de nombre parecido no se tocan, ni sus espacios.
        ("[Peso neto] + [ Peso neto ] + [Sobrepeso]", "[Peso neto] + [ Peso neto ] + [Sobrepeso]"),
        ("[ Peso ] / [ Peso neto ] - [Sobrepeso]", "[Peso kg] / [ Peso neto ] - [Sobrepeso]"),
        ("redondear([ Peso ] * cantidad, 1)", "redondear([Peso kg] * cantidad, 1)"),
        ("cantidad * 2", "cantidad * 2"),
    ] {
        let mut x = sheet(&[before]);
        let results = x.results();
        assert!(results.iter().all(|r| matches!(r, Some(Ok(_)))), "{before}: {results:?}");
        x.rename("  Peso kg ");
        assert_eq!(x.texts(), [after]);
        assert_eq!(x.s.doc().sheet.field(x.peso).unwrap().name, "Peso kg");
        assert_eq!(x.results(), results, "{before}: cada renglón da lo mismo");
    }
}

#[test]
fn it_saves_opens_undoes_and_redoes() {
    let texts = ["[ Peso ] * 2", "[Peso]+[ peso neto ]", "[ Peso ]+[Peso]-[Sobrepeso]"];
    let mut x = sheet(&texts);
    let (results, start) = (x.results(), x.s.doc().clone());
    x.rename("Masa");
    let end = x.s.doc().clone();
    assert_eq!(x.texts(), ["[Masa] * 2", "[Masa]+[ peso neto ]", "[Masa]+[Masa]-[Sobrepeso]"]);
    x.s.save(&SqliteStore).unwrap();
    // Abierta otra vez: la fórmula y los resultados son los mismos.
    let again = Session::open(&SqliteStore, &x.dir.path().join("obra.neodapus")).unwrap();
    assert_eq!(again.doc(), &end);
    let old = std::mem::replace(&mut x.s, again);
    assert_eq!(x.results(), results);
    x.s = old;
    for _ in 0..2 {
        x.s.undo().unwrap();
        assert_eq!((x.texts(), x.s.doc() == &start), (texts.map(String::from).to_vec(), true), "con sus espacios");
        assert_eq!(x.results(), results);
        x.s.save(&SqliteStore).unwrap();
        x.s.redo().unwrap();
        assert_eq!((x.s.doc() == &end, x.results() == results), (true, true));
        x.s.save(&SqliteStore).unwrap();
    }
}
