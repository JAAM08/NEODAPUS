//! Obra de demostración. Sirve solo para ver la distribución de la interfaz.
//!
//! **Los datos son ficticios**: claves, descripciones, cantidades y precios
//! fueron inventados para esta demostración y no representan precios de
//! mercado ni una obra real. La obra se marca con `is_demo = true` y la
//! interfaz lo advierte en la barra superior y en la barra de estado.

use std::str::FromStr;

use chrono::NaiveDate;
use neodapus_domain::{
    BudgetNode, CapturedPrice, Currency, Money, NodeId, Party, ProjectInfo, Quantity, Resource, ResourceKind,
    Responsible, WorkType,
};
use rust_decimal::Decimal;

use crate::document::ProjectDocument;

fn d(s: &str) -> Decimal {
    Decimal::from_str(s).expect("decimal de demostración válido")
}

/// Construye la obra de demostración.
pub fn demo_document() -> ProjectDocument {
    let info = ProjectInfo {
        code: "DEMO-001".into(),
        name: "Obra de demostración · Local comercial (datos ficticios)".into(),
        description: "Datos inventados para mostrar la interfaz. No son precios reales.".into(),
        location: "Av. Ejemplo 123".into(),
        city: "Irapuato".into(),
        state: "Guanajuato".into(),
        work_type: WorkType::Private,
        cost_date: NaiveDate::from_ymd_opt(2026, 12, 1),
        start_date: NaiveDate::from_ymd_opt(2027, 1, 11),
        end_date: NaiveDate::from_ymd_opt(2027, 3, 26),
        client: Party {
            name: "Cliente de demostración, S.A. de C.V.".into(),
            city: "Irapuato".into(),
            ..Default::default()
        },
        contractor: Party {
            name: "Contratista de demostración".into(),
            city: "Salamanca".into(),
            ..Default::default()
        },
        responsibles: vec![Responsible {
            role: "Elaboró".into(),
            name: "Responsable de demostración".into(),
            position: "Presupuestos".into(),
        }],
        is_demo: true,
        ..Default::default()
    };
    let mut doc = ProjectDocument::new(info);
    // Tipo de cambio inventado: 0.05 dólares por peso (20 pesos por dólar).
    doc.catalog.currencies.foreign = Some(Currency::described("USD", d("0.05")));
    let b = &mut doc.budget;
    let group = |b: &mut neodapus_domain::Budget, parent: Option<NodeId>, code: &str, desc: &str| {
        b.insert(parent, None, BudgetNode::group(code, desc)).expect("árbol de demostración válido")
    };
    let concept =
        |b: &mut neodapus_domain::Budget, parent: NodeId, code: &str, desc: &str, unit: &str, q: &str, pu: &str| {
            b.insert(Some(parent), None, BudgetNode::concept(code, desc, unit, Quantity(d(q)), Money(d(pu))))
                .expect("árbol de demostración válido");
        };

    let prel = group(b, None, "01", "PRELIMINARES");
    concept(
        b,
        prel,
        "01-001",
        "Limpieza y despalme del terreno con medios manuales, incluye retiro del material fuera de la obra.",
        "m2",
        "180.000",
        "18.40",
    );
    concept(
        b,
        prel,
        "01-002",
        "Trazo y nivelación del terreno con equipo topográfico, estableciendo ejes y referencias.",
        "m2",
        "180.000",
        "9.75",
    );

    let cim = group(b, None, "02", "CIMENTACIÓN");
    let exc = group(b, Some(cim), "02.01", "Excavaciones y rellenos");
    concept(
        b,
        exc,
        "02-001",
        "Excavación a mano en material tipo II, de 0.00 a 1.50 m de profundidad.",
        "m3",
        "42.600",
        "245.00",
    );
    concept(
        b,
        exc,
        "02-002",
        "Relleno compactado con material de banco en capas de 20 cm al 90 % Proctor.",
        "m3",
        "18.300",
        "310.50",
    );
    let con = group(b, Some(cim), "02.02", "Concreto en cimentación");
    concept(b, con, "02-003", "Plantilla de concreto f'c=100 kg/cm² de 5 cm de espesor.", "m2", "36.000", "142.30");
    concept(
        b,
        con,
        "02-004",
        "Zapata aislada de concreto f'c=250 kg/cm², incluye cimbra común y acero de refuerzo.",
        "m3",
        "9.800",
        "4870.00",
    );
    concept(
        b,
        con,
        "02-005",
        "Cadena de desplante de 15×20 cm con concreto f'c=200 kg/cm² y armado 4 varillas de 3/8\".",
        "m",
        "64.000",
        "395.60",
    );

    let alb = group(b, None, "03", "ALBAÑILERÍA");
    concept(
        b,
        alb,
        "03-001",
        "Muro de block hueco de concreto 12×20×40 cm, junteado con mortero cemento-arena 1:4.",
        "m2",
        "212.000",
        "438.90",
    );
    concept(
        b,
        alb,
        "03-002",
        "Aplanado fino en muros con mortero cemento-arena 1:5, a plomo y regla.",
        "m2",
        "390.000",
        "186.20",
    );
    concept(
        b,
        alb,
        "03-003",
        "Firme de concreto f'c=150 kg/cm² de 10 cm de espesor, acabado pulido.",
        "m2",
        "160.000",
        "312.00",
    );

    let elec = group(b, None, "04", "INSTALACIÓN ELÉCTRICA");
    let canal = group(b, Some(elec), "04.01", "Canalizaciones");
    concept(
        b,
        canal,
        "04-001",
        "Tubería conduit PVC pesado de 21 mm, incluye conexiones y fijación.",
        "m",
        "320.000",
        "68.40",
    );
    concept(
        b,
        canal,
        "04-002",
        "Tubería conduit metálica pared delgada de 27 mm, incluye coples y conectores.",
        "m",
        "85.000",
        "112.90",
    );
    let cabl = group(b, Some(elec), "04.02", "Cableado y salidas");
    concept(b, cabl, "04-003", "Cable THW-LS calibre 12 AWG, incluye guiado y conexiones.", "m", "960.000", "21.60");
    concept(
        b,
        cabl,
        "04-004",
        "Salida para contacto doble polarizado, incluye caja, placa y accesorios.",
        "sal",
        "38.000",
        "785.00",
    );
    concept(b, cabl, "04-005", "Salida para luminaria en plafón, incluye caja y conexión.", "sal", "46.000", "690.00");
    let tab = group(b, Some(elec), "04.03", "Tableros");
    concept(
        b,
        tab,
        "04-006",
        "Centro de carga de 24 polos con interruptores termomagnéticos, instalado y probado.",
        "pza",
        "1.000",
        "9850.00",
    );

    let acab = group(b, None, "05", "ACABADOS");
    concept(b, acab, "05-001", "Pintura vinílica en muros, dos manos, incluye sellador.", "m2", "390.000", "74.80");
    concept(
        b,
        acab,
        "05-002",
        "Piso cerámico de 45×45 cm asentado con adhesivo, incluye boquilla.",
        "m2",
        "0",
        "455.00",
    );

    // Catálogo de recursos de demostración.
    // Los `uid` y la hora de los registros son fijos: la demostración es siempre igual.
    let registered = chrono::DateTime::from_timestamp(1_796_104_800, 0).expect("fecha válida");
    let costing = neodapus_calc::costing(doc.info.rounding.strategy);
    let catalog = &mut doc.catalog;
    let date = NaiveDate::from_ymd_opt(2026, 12, 1).expect("fecha válida");
    let mut count = 0;
    let mut add = |kind: ResourceKind, code: &str, desc: &str, unit: &str, family: &str, cost: &str| {
        count += 1;
        let known = catalog.families.all().iter().find(|f| f.name == family).map(|f| f.id);
        let family = known.unwrap_or_else(|| catalog.families.add(None, family).expect("familia de demostración"));
        let mut r = Resource {
            family: Some(family),
            date: Some(date),
            // Un porcentual no tiene costo propio (RN‑11), y lo que está por analizar
            // todavía no lo tiene: no es lo mismo que costar cero.
            price: (!cost.is_empty()).then(|| CapturedPrice { national: Some(Money(d(cost))), foreign: None, date }),
            ..Resource::new(format!("00000000-0000-4000-8000-{count:012}"), kind, code, desc, unit)
        };
        r.set_unit(unit);
        r.is_compound = kind == ResourceKind::Auxiliary;
        catalog.create_resource(r, registered, costing).expect("recurso de demostración válido");
    };
    use ResourceKind as K;
    add(K::Material, "MAT-001", "Cemento gris CPC 30R en saco de 50 kg", "ton", "Cementantes", "3950.00");
    add(K::Material, "MAT-002", "Arena de río cribada", "m3", "Agregados", "420.00");
    add(K::Material, "MAT-003", "Grava de 3/4\"", "m3", "Agregados", "465.00");
    add(K::Material, "MAT-004", "Varilla corrugada fy=4200 kg/cm² de 3/8\"", "ton", "Acero", "21800.00");
    add(K::Material, "MAT-005", "Block hueco de concreto 12×20×40 cm", "pza", "Mampostería", "14.20");
    add(K::Material, "MAT-006", "Tubo conduit PVC pesado de 21 mm", "m", "Eléctrico", "18.30");
    add(K::Material, "MAT-007", "Cable THW-LS calibre 12 AWG", "m", "Eléctrico", "9.10");
    add(K::Material, "MAT-008", "Pintura vinílica para interiores", "l", "Acabados", "86.00");
    add(K::Labor, "MO-001", "Peón", "jor", "Obra civil", "420.00");
    add(K::Labor, "MO-002", "Oficial albañil", "jor", "Obra civil", "640.00");
    add(K::Labor, "MO-003", "Oficial electricista", "jor", "Instalaciones", "690.00");
    add(K::Labor, "MO-004", "Cabo de oficios", "jor", "Obra civil", "780.00");
    add(K::Tool, "HER-001", "Herramienta menor", "(%)mo", "Porcentajes", "");
    add(K::Tool, "HER-002", "Equipo de seguridad", "(%)mo", "Porcentajes", "");
    add(K::Equipment, "EQ-001", "Revolvedora de 1 saco", "hr", "Concreto", "");
    add(K::Equipment, "EQ-002", "Vibrador para concreto", "hr", "Concreto", "");
    add(K::Equipment, "EQ-003", "Bailarina compactadora", "hr", "Compactación", "");
    add(K::Auxiliary, "AUX-001", "Mortero cemento-arena 1:4", "m3", "Morteros", "");
    add(K::Auxiliary, "AUX-002", "Concreto hecho en obra f'c=200 kg/cm²", "m3", "Concretos", "");
    add(K::Freight, "FLE-001", "Flete de material pétreo en camión de 7 m³", "viaje", "Fletes", "1450.00");
    add(K::Subcontract, "TRA-001", "Impermeabilización de losa (subcontrato)", "m2", "Subcontratos", "165.00");
    // Uno con parte en cada moneda: 35 pesos + 42 dólares.
    let mixed = Resource {
        family: catalog.families.all().iter().find(|f| f.name == "Eléctrico").map(|f| f.id),
        price: Some(CapturedPrice { national: Some(Money(d("35.00"))), foreign: Some(Money(d("42.00"))), date }),
        date: Some(date),
        ..Resource::new(
            "00000000-0000-4000-8000-000000000900",
            K::Material,
            "MAT-009",
            "Luminaria LED importada de 60×60 cm",
            "pza",
        )
    };
    catalog.create_resource(mixed, registered, costing).expect("recurso de demostración válido");
    doc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_is_marked_and_consistent() {
        let doc = demo_document();
        assert!(doc.info.is_demo);
        assert!(doc.budget.len() > 20);
        assert!(doc.catalog.resources.count_of(ResourceKind::Material) > 0);
        assert!(doc.info.problems().is_empty());
        doc.catalog.check().unwrap();
        assert!(crate::resources::resource_issues(&doc.catalog).is_empty());
        // 35 pesos + 42 dólares entre 0.05 dólares por peso.
        let costs = neodapus_calc::CostTable::compute(&doc.catalog, doc.info.rounding.strategy);
        let id = doc.catalog.resources.find_code(ResourceKind::Material, "MAT-009").unwrap();
        assert_eq!(costs.get(id).unwrap().final_cost, Ok(Money(d("875"))));
    }
}
