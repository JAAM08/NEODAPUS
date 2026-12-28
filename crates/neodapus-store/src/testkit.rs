//! Utilidades de las pruebas de persistencia.

use std::collections::BTreeMap;
use std::path::Path;

use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use neodapus_app::ProjectDocument;
use neodapus_domain::*;
use rusqlite::Connection;
use rusqlite::types::ValueRef;

/// Conexión como la del programa: con la función y los dos pragmas.
pub(crate) fn conn(path: &Path) -> Connection {
    crate::connection::open_rw(path).unwrap()
}

/// Conexión como la de una herramienta externa: sin `neodapus_norm`.
pub(crate) fn external(path: &Path) -> Connection {
    Connection::open(path).unwrap()
}

/// Cambia datos como lo haría alguien que primero quita los triggers y luego
/// los vuelve a poner idénticos. Sin llaves foráneas, para simular daños.
pub(crate) fn tamper(path: &Path, sql: &str) {
    let c = conn(path);
    c.pragma_update(None, "foreign_keys", false).unwrap();
    let triggers: Vec<String> = c
        .prepare("SELECT sql FROM sqlite_master WHERE type = 'trigger'")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    // Todo en una transacción: el archivo queda igual y el disco confirma una vez, no una
    // por cada trigger. Era casi todo el tiempo de estas pruebas en Windows.
    c.execute_batch("BEGIN").unwrap();
    crate::catalog_schema::drop_triggers(&c).unwrap();
    c.execute_batch(sql).unwrap_or_else(|e| panic!("{sql}: {e}"));
    for t in triggers {
        c.execute_batch(&t).unwrap();
    }
    c.execute_batch("COMMIT").unwrap();
}

/// Contenido completo de una base de datos: tabla → renglones como texto.
pub(crate) type Dump = BTreeMap<String, Vec<String>>;

/// Todas las tablas con todos sus valores (los bytes, como su longitud y suma).
pub(crate) fn dump(c: &Connection) -> Dump {
    let tables: Vec<String> = c
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    let mut out = Dump::new();
    for t in tables {
        let mut stmt = c.prepare(&format!("SELECT * FROM {t}")).unwrap();
        let names: Vec<String> = stmt.column_names().map(String::from).collect();
        let mut rows = stmt.query([]).unwrap();
        let mut list = Vec::new();
        while let Some(r) = rows.next().unwrap() {
            let cells = names.iter().enumerate().map(|(i, n)| {
                let v = match r.get_ref(i).unwrap() {
                    ValueRef::Null => "NULL".to_string(),
                    ValueRef::Integer(v) => v.to_string(),
                    ValueRef::Real(v) => format!("real {v}"),
                    ValueRef::Text(v) => format!("«{}»", String::from_utf8_lossy(v)),
                    ValueRef::Blob(b) => {
                        format!("{} bytes, suma {}", b.len(), b.iter().map(|x| u64::from(*x)).sum::<u64>())
                    }
                };
                format!("{n}={v}")
            });
            list.push(cells.collect::<Vec<_>>().join(" "));
        }
        list.sort();
        out.insert(t, list);
    }
    out
}

pub(crate) fn dump_file(path: &Path) -> Dump {
    dump(&conn(path))
}

/// Quita del contenido las columnas que agregó el catálogo v4, para compararlo con el de un
/// archivo anterior. Comprueba que traigan su valor inicial.
pub(crate) fn without_v4(d: &mut Dump) {
    for row in d.get_mut("resource_field").unwrap() {
        let Some(i) = row.rfind(" description=") else { continue };
        let length = if row.contains(" kind=«texto» ") { "2000" } else { "NULL" };
        assert_eq!(&row[i..], format!(" description=«» comment=«» max_length={length} format=«» currency=«»"));
        row.truncate(i);
    }
}

/// Escribe en `old` la obra de `new` con el esquema de una versión anterior:
/// aplica las migraciones publicadas hasta esa versión y copia las columnas que
/// ya existían.
pub(crate) fn write_as_schema(new: &Path, old: &Path, version: i32) {
    let c = external(old);
    for m in crate::migrations::MIGRATIONS.iter().filter(|m| m.version <= version) {
        c.execute_batch(m.sql).unwrap();
    }
    c.pragma_update(None, "user_version", version).unwrap();
    c.pragma_update(None, "application_id", crate::APPLICATION_ID).unwrap();
    c.execute("ATTACH DATABASE ?1 AS n", [new.to_str().unwrap()]).unwrap();
    let columns = |schema: &str, t: &str| -> Vec<String> {
        c.prepare(&format!("SELECT name FROM {schema}.pragma_table_info('{t}')"))
            .or_else(|_| c.prepare(&format!("SELECT name FROM pragma_table_info('{t}', '{schema}')")))
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    let tables: Vec<String> = c
        .prepare("SELECT name FROM main.sqlite_master WHERE type = 'table'")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    c.pragma_update(None, "foreign_keys", false).unwrap();
    for t in tables {
        let theirs = columns("n", &t);
        let common: Vec<String> = columns("main", &t).into_iter().filter(|x| theirs.contains(x)).collect();
        if t == "resource" {
            c.execute_batch(
                "INSERT INTO main.resource (id, kind, code, description, unit, family, cost, cost_date)
                 SELECT id, kind, code, description, unit,
                        IFNULL((SELECT name FROM n.family f WHERE f.id = r.family_id), ''),
                        IFNULL(cost_national, '0'), cost_date FROM n.resource r",
            )
            .unwrap();
        } else {
            let list = common.join(", ");
            c.execute_batch(&format!("INSERT INTO main.{t} ({list}) SELECT {list} FROM n.{t}")).unwrap();
        }
    }
    c.execute_batch("DELETE FROM main.app_meta WHERE key NOT IN ('created_with','format','save_token','next_node_id','next_field_id','next_version_id')").unwrap();
}

// ---------------------------------------------------------------- catálogos

/// UUID v4 determinista.
pub(crate) fn uid(n: u64) -> String {
    format!("{n:08x}-0000-4000-8000-{n:012x}")
}

pub(crate) fn money(s: &str) -> Money {
    Money(s.parse().unwrap())
}

pub(crate) fn day(d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, d).unwrap()
}

pub(crate) fn at(minute: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 12, 22, 10 + minute / 60, minute % 60, 7).unwrap()
}

pub(crate) fn price(national: &str) -> CapturedPrice {
    CapturedPrice { national: Some(money(national)), foreign: None, date: day(1) }
}

/// La regla de cálculo del programa, con el redondeo por omisión.
pub(crate) fn rule() -> Costing {
    neodapus_calc::costing(RoundingStrategy::default())
}

/// Recurso sencillo con precio.
pub(crate) fn res(n: u64, kind: ResourceKind, code: &str) -> Resource {
    Resource { price: Some(price("100")), ..Resource::new(uid(n), kind, code, format!("Recurso {n}"), "pza") }
}

pub(crate) fn add(c: &mut Catalog, r: Resource) -> ResourceId {
    c.add_resource(r, at(0), rule()).unwrap()
}

pub(crate) fn reprice(c: &mut Catalog, id: ResourceId, p: CapturedPrice, origin: PriceChange, line: Option<u64>) {
    let meta = PriceMeta { quote_line: line, note: "Cambio de precio", ..PriceMeta::new(origin, at(5), rule()) };
    c.set_price(id, p, meta).unwrap().unwrap();
}

/// Identificador por clave (el ancla, si hay repetidos).
pub(crate) fn id_of(c: &Catalog, kind: ResourceKind, code: &str) -> ResourceId {
    c.resources.find_code(kind, code).unwrap_or_else(|| panic!("falta {code}"))
}

/// El precio de un registro que lo tiene.
pub(crate) fn cost(r: &PriceRecord) -> &RecordedPrice {
    r.price.as_ref().expect("el registro tiene precio")
}

/// Obra vacía con ese catálogo.
pub(crate) fn project(catalog: Catalog) -> ProjectDocument {
    ProjectDocument { catalog, ..ProjectDocument::new(ProjectInfo::default()) }
}

/// Grupos heredados: `sizes[i]` recursos con la clave `D{i}`, el primero ancla.
/// Todos con su registro inicial de migración, como los deja la migración 5.
pub(crate) fn with_legacy(c: &Catalog, kind: ResourceKind, sizes: &[usize]) -> Catalog {
    let mut items = c.resources.all().to_vec();
    let mut legacy = c.resources.legacy_duplicates().clone();
    let mut records: Vec<PriceRecord> = c.prices.all().cloned().collect();
    let (mut next, mut rec) = (c.resources.next_id(), c.prices.next_id());
    for (g, size) in sizes.iter().enumerate() {
        for k in 0..*size {
            // Escritas de formas distintas, con la misma forma normalizada.
            let code = [format!("Dúo-{g}"), format!(" DUO-{g} "), format!("dúo-{g}")][k % 3].clone();
            let r = Resource { id: ResourceId(next), ..res(10_000 + next, kind, &code) };
            if k > 0 {
                legacy.insert(r.id);
            }
            records.push(PriceRecord {
                id: rec,
                resource: r.id,
                price: Some(RecordedPrice {
                    captured: r.price.unwrap(),
                    base_cost: money("100"),
                    final_cost: Ok(money("100")),
                }),
                previous: None,
                snapshot: c.price_snapshot(&r, RoundingStrategy::default()),
                recorded_at: at(1),
                origin: PriceChange::Migration,
                quote_line: None,
                note: String::new(),
            });
            items.push(r);
            (next, rec) = (next + 1, rec + 1);
        }
    }
    records.sort_by_key(|r| r.id);
    Catalog {
        resources: ResourceCatalog::from_stored(items, legacy).unwrap(),
        prices: PriceBook::from_stored(records).unwrap(),
        ..c.clone()
    }
}

pub(crate) fn attachment(owner: AttachmentOwner, name: &str, data: Vec<u8>) -> Attachment {
    Attachment {
        id: 0,
        owner,
        file_name: name.into(),
        media_type: "application/pdf".into(),
        hash_algorithm: HASH_ALGORITHM.into(),
        hash: neodapus_app::attachments::sha256_hex(&data),
        added: at(9),
        description: "Ficha técnica".into(),
        data: AttachmentBlob::new(data),
    }
}

/// La misma obra con sus documentos en memoria: guardarla no le cambia a la original de
/// dónde los lee.
pub(crate) fn apart(doc: &ProjectDocument) -> ProjectDocument {
    let mut out = doc.clone();
    for a in doc.catalog.attachments.all() {
        let data = AttachmentBlob::new(a.data.read_all().unwrap());
        out.catalog.attachments.replace(Attachment { data, ..a.clone() }).unwrap();
    }
    out
}

/// Catálogo con filas en todas las tablas y valores límite. `R-*` son recursos
/// con información relacionada; `L-*`, sin ella.
pub(crate) fn rich_catalog(kind: FileKind) -> Catalog {
    use ResourceKind as K;
    const MAX: &str = "999999999999.999999999999";
    let mut c = Catalog::default();
    c.currencies.project.name = "Peso mexicano".into();
    c.currencies.foreign = Some(Currency {
        name: "Dólar «estadounidense» — 'US'".into(),
        symbol: "US$".into(),
        abbreviation: "DLLS".into(),
        fraction: "centavos".into(),
        ..Currency::new("USD", "0.000000000001".parse().unwrap())
    });
    c.formulas.set(K::Freight, CostPart::National, "costo * (1 + indice1)").unwrap();
    c.formulas.set(K::Freight, CostPart::Foreign, "costo").unwrap();
    let acero = c.families.add(None, "Acero").unwrap();
    let obra = c.families.add(None, "Obra civil").unwrap();
    c.families.add(Some(acero), "Varilla").unwrap();
    let varilla = c.families.add(Some(obra), "Varilla").unwrap();
    let s1 = c
        .suppliers
        .add(Supplier {
            rfc: "ABC010203AB9".into(),
            contact: "Ñandú Pérez 😀".into(),
            phone: "+52 464 000 0000".into(),
            email: "ventas@ejemplo.mx".into(),
            city: "Salamanca".into(),
            notes: "línea 1\nlínea 2; DROP TABLE supplier; --".into(),
            ..Supplier::new("Ferretería Ficticia")
        })
        .unwrap();
    let s2 = c.suppliers.add(Supplier { active: false, ..Supplier::new("Otro proveedor") }).unwrap();
    let field = |name: &str, kind, scope, expression: &str| ResourceField {
        id: 0,
        sort_index: 3,
        scope,
        name: name.into(),
        kind,
        decimals: 12,
        expression: expression.into(),
        description: "Descripción «ñ» 😀".into(),
        comment: "línea 1\nlínea 2".into(),
        max_length: (kind == ResourceFieldKind::Text).then_some(2000),
        format: FieldFormat::Plain,
        currency: String::new(),
    };
    let f_text = c.fields.add(field("Nota", ResourceFieldKind::Text, None, "")).unwrap();
    let percent = ResourceField { format: FieldFormat::Percent, ..field("Merma", ResourceFieldKind::Number, None, "") };
    let f_num = c.fields.add(percent).unwrap();
    let f_date = c.fields.add(field("Alta", ResourceFieldKind::Date, None, "")).unwrap();
    let f_flag = c.fields.add(field("Local", ResourceFieldKind::Flag, Some(K::Material), "")).unwrap();
    let total = field("Total", ResourceFieldKind::Formula, None, "[Merma] * 2");
    c.fields.add(ResourceField { format: FieldFormat::Currency, currency: "USD".into(), ..total }).unwrap();

    let long: String = "ñ😀\"'\\\t\n".chars().cycle().take(2000).collect();
    let origin = (kind == FileKind::Project).then(|| ResourceOrigin {
        library_file_uid: uid(900),
        origin_uid: uid(901),
        library_name: "Biblioteca de prueba".into(),
        copied_at: at(2),
        copied_national: Some(money(MAX)),
        copied_foreign: None,
        copied_price_date: Some(day(3)),
    });
    let mat = add(
        &mut c,
        Resource {
            user_code: "ALT-1".into(),
            description: format!("Límites {}", long.chars().take(1900).collect::<String>()),
            subkind: Some(ResourceSubkind::MaterialPermanent),
            family: Some(varilla),
            supplier: Some(s1),
            price: Some(CapturedPrice {
                national: Some(money(MAX)),
                foreign: None,
                date: NaiveDate::from_ymd_opt(1900, 1, 1).unwrap(),
            }),
            formula_national: String::new(),
            indices: [Some("0.000000000001".parse().unwrap()), None, Some(money(MAX).0), None, None, Some(1.into())],
            date: Some(NaiveDate::from_ymd_opt(1899, 12, 31).unwrap()),
            weight_kg: Some("7850.5".parse().unwrap()),
            inegi_index: "331111".into(),
            specs: long.repeat(20),
            data: KindData::Material(MaterialData {
                brand: "Márca".into(),
                country: "México".into(),
                origin: Some(Provenance::Foreign),
            }),
            values: BTreeMap::from([
                (f_text, ResourceValue::Text(long.clone())),
                (f_num, ResourceValue::Number("-999999999999.999999999999".parse().unwrap())),
                (f_date, ResourceValue::Date(day(31))),
                (f_flag, ResourceValue::Flag(false)),
            ]),
            origin,
            ..res(1, K::Material, "R-Ácero 3/8\" (ñ)")
        },
    );
    let quoted = add(&mut c, res(2, K::Material, "R-COTIZADO"));
    let target = add(&mut c, res(3, K::Material, "R-DESTINO"));
    let merged = add(&mut c, res(4, K::Material, "R-HOMOLOGADO"));
    let reverted = add(&mut c, Resource { status: ResourceStatus::Inactive, ..res(5, K::Material, "R-REVERTIDO") });
    let with_file = add(&mut c, res(6, K::Equipment, "R-ADJUNTO"));
    // Libres de información relacionada, uno por naturaleza.
    add(&mut c, res(10, K::Material, "L-MAT"));
    add(&mut c, Resource { data: KindData::Labor(LaborData { imss_class: "V".into() }), ..res(11, K::Labor, "L-MO") });
    add(
        &mut c,
        Resource {
            price: None,
            percent_base: Some(PercentBase::Labor),
            unit: "%mo".into(),
            ..res(12, K::Tool, "L-HER")
        },
    );
    add(
        &mut c,
        Resource {
            data: KindData::Equipment(Box::new(EquipmentData {
                ownership: Some(Ownership::RentToOwn),
                origin: Some(Provenance::National),
                owner: "Rentas del Bajío".into(),
                brand: "CAT".into(),
                model: "320".into(),
                plates: "GTO-123".into(),
                serial: "0001".into(),
                country: "Japón".into(),
                capacity: "1.2 m³".into(),
                useful_life_hours: Some("10000.5".parse().unwrap()),
                hours_used: Some(0.into()),
            })),
            values: BTreeMap::from([(f_num, ResourceValue::Number(0.into()))]),
            ..res(13, K::Equipment, "L-EQ")
        },
    );
    add(&mut c, Resource { is_compound: true, cost_origin: CostOrigin::Composition, ..res(14, K::Auxiliary, "L-AUX") });
    add(&mut c, res(15, K::Matrix, "L-MATRIZ"));
    add(&mut c, Resource { price: None, formula_national: "costo + 1".into(), ..res(16, K::Freight, "L-FLETE") });
    add(
        &mut c,
        Resource {
            subkind: Some(ResourceSubkind::WorkHaulage),
            data: KindData::Work(WorkData { scope: "Incluye carga".into() }),
            ..res(17, K::Subcontract, "L-TRABAJO")
        },
    );
    // La misma clave en tres naturalezas.
    for (n, k) in [(20, K::Material), (21, K::Labor), (22, K::Equipment)] {
        add(&mut c, res(n, k, "001"));
    }

    let quote = Quote {
        id: 0,
        supplier: s1,
        date: day(2),
        valid_until: Some(day(30)),
        folio: "F-1".into(),
        currency: CostPart::National,
        default_tax_mode: TaxMode::Included,
        default_tax_rate: Some(16.into()),
        voided: false,
        notes: "Entrega en obra".into(),
    };
    let q1 = c.quotes.add(quote.clone()).unwrap();
    let q2 = c
        .quotes
        .add(Quote {
            supplier: s2,
            currency: CostPart::Foreign,
            default_tax_mode: TaxMode::Without,
            default_tax_rate: None,
            valid_until: None,
            voided: true,
            ..quote
        })
        .unwrap();
    let line = QuoteLine {
        id: 0,
        quote: q1,
        resource: quoted,
        sort_index: 0,
        supplier_description: "Descripción del proveedor".into(),
        quoted_unit: "caja".into(),
        original_price: money("0.000000001160"),
        tax_mode: TaxMode::Included,
        tax_rate: Some(16.into()),
        unit_factor: "0.000000000001".parse().unwrap(),
        net_price: Some(money("0.000000001000")),
        comparable_price: Some(money("1000")),
    };
    let l1 = c.quote_lines.add(line.clone()).unwrap();
    c.quote_lines
        .add(QuoteLine { quote: q2, sort_index: 1, tax_rate: None, net_price: None, comparable_price: None, ..line })
        .unwrap();
    reprice(&mut c, quoted, price("101.00"), PriceChange::Quote, Some(l1));
    reprice(&mut c, mat, price("0"), PriceChange::Captured, None);
    let source = |r, s| MergeSource { resource: r, previous_status: s, moved_uses: "[{\"uso\": 1}]".into() };
    let merge = |sources, reverted_at| MergeRecord {
        id: 0,
        target,
        merged_at: at(6),
        reverted_at,
        note: "Misma cosa".into(),
        sources,
    };
    c.merges.add(merge(vec![source(merged, ResourceStatus::Active)], None)).unwrap();
    c.merges.add(merge(vec![source(reverted, ResourceStatus::Inactive)], Some(at(7)))).unwrap();
    let m = c.resources.get(merged).unwrap().clone();
    c.replace_resource(Resource { status: ResourceStatus::Merged, merged_into: Some(target), ..m }).unwrap();
    let bytes: Vec<u8> = (0..=255u8).cycle().take(70_000).collect();
    c.attachments.add(attachment(AttachmentOwner::Resource(with_file), "ficha.pdf", bytes)).unwrap();
    c.attachments.add(attachment(AttachmentOwner::Supplier(s2), "vacío.pdf", Vec::new())).unwrap();
    c.attachments.add(attachment(AttachmentOwner::Quote(q1), "cotización ñ.pdf", vec![0; 3])).unwrap();

    // Un registro que falló al calcular su fórmula, con todos sus parámetros.
    let mut records: Vec<PriceRecord> = c.prices.all().cloned().collect();
    let last = records.iter().map(|r| r.id).max().unwrap();
    let base = records.iter().find(|r| r.resource == with_file).unwrap().clone();
    let failed = Err("División entre cero en indice2".into());
    records.push(PriceRecord {
        id: last + 1,
        previous: base.captured(),
        price: base.price.clone().map(|p| RecordedPrice { final_cost: failed, ..p }),
        snapshot: PriceSnapshot {
            formula_national: "costo / indice2".into(),
            formula_national_source: FormulaSource::Particular,
            formula_foreign: "costo".into(),
            formula_foreign_source: FormulaSource::General,
            indices: [Some(1.into()), Some(0.into()), None, None, None, Some(money(MAX).0)],
            rounding: RoundingStrategy::Truncate,
            ..base.snapshot.clone()
        },
        origin: PriceChange::Bulk,
        ..base
    });
    records.sort_by_key(|r| r.id);
    c.prices = PriceBook::from_stored(records).unwrap();

    // Los contadores no reutilizan lo eliminado, y llegan hasta su límite.
    c.quotes.set_next_id(MAX_ID + 1).unwrap();
    c.resources.set_next_id(500).unwrap();
    c.check().unwrap();
    if kind == FileKind::Project { with_legacy(&c, K::Material, &[3, 4]) } else { c }
}
