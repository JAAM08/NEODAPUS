//! Pasos de M1.2.5 de la prueba de uso: proveedores, cotizaciones, aplicar un precio y
//! comparativo, con ratón y teclado, sobre la obra de demostración.

use std::sync::Mutex;

use egui::{Key, Modifiers};
use neodapus_app::quotes::exact_money;
use neodapus_app::resource_list::ListRow;
use neodapus_app::{Command, ProjectStore, ViewId};
use neodapus_domain::{
    CapturedPrice, CostPart, Money, PriceChange, Quote, Resource, ResourceColumn, ResourceKind, ResourceStatus, TaxMode,
};
use rust_decimal::Decimal;

use super::lists::{fits, note, noted, undo_once};
use super::*;
use crate::state::ListPlace;
use crate::views::purchasing::Dialog;

pub(super) const STEPS: [(&str, Setup, Setup); 33] = [
    ("u192_proveedor_con_el_teclado", supplier_add, supplier_add_check),
    ("u193_proveedor_repetido_y_rfc", supplier_wrong, supplier_wrong_check),
    ("u194_cotizacion_lo_que_falta", quote_missing, quote_missing_check),
    ("u195_cotizacion_tasa_chica", quote_rate, quote_rate_check),
    ("u196_cotizacion_buscar_recursos", quote_search, quote_search_check),
    ("u197_renglones_con_el_teclado", lines_typed, lines_typed_check),
    ("u198_renglones_guardados", lines_saved, lines_saved_check),
    ("u199_aplicar_vista_previa", apply_preview, apply_preview_check),
    ("u200_aplicar_quitando_la_otra_moneda", apply_done, apply_done_check),
    ("u201_lo_aplicado_no_cambia", locked, locked_check),
    ("u202_copiar_a_otro_proveedor", copy, copy_check),
    ("u203_comparativo", compare, compare_check),
    ("u204_comparativo_elegir_y_aplicar", choose, choose_check),
    ("u205_anular_conserva_el_precio", void, void_check),
    ("u206_proveedor_se_desactiva", deactivate, deactivate_check),
    ("u207_proveedor_desde_la_ficha", from_form, from_form_check),
    ("u208_listas_con_el_teclado", keyboard_lists, keyboard_lists_check),
    ("u209_esc_pregunta_antes_de_perder", discard, discard_check),
    ("u210_guardar_y_abrir", saved, saved_check),
    ("u211_historial_nota_desde_el_panel", history_note, history_note_check),
    ("u212_historial_desde_la_ficha", history_form, history_form_check),
    ("u213_panel_cotizaciones_y_aplicar", panel_quotes, panel_quotes_check),
    ("u214_lista_por_proveedor", list_supplier, list_supplier_check),
    ("u215_sin_precio_reciente", old_prices, old_prices_check),
    ("u216_dos_cotizaciones_del_mismo_dia", same_day, same_day_check),
    ("u217_aplicar_un_precio_dudoso", doubtful, doubtful_check),
    ("u217b_el_aviso_completo", whole_warning, whole_warning_check),
    ("u217c_proveedor_inactivo_se_pregunta", inactive_ask, inactive_ask_check),
    ("u217d_proveedor_inactivo_incluido", inactive_in, inactive_in_check),
    ("u217e_proveedor_reactivado", inactive_back, inactive_back_check),
    ("u218_compras_a_1366x768", small, small_check),
    ("u219_diez_mil_renglones", many, many_check),
    ("u220_deshacer_dice_lo_que_se_queda", undo_kept, undo_kept_check),
];

static PRICES: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn path() -> PathBuf {
    paths().0.join(ext("Compras"))
}

fn catalog(app: &NeoApp) -> Option<&neodapus_domain::Catalog> {
    app.session.as_ref().map(|s| &s.doc().catalog)
}

fn enter(app: &mut NeoApp) {
    push(app, key(Key::Enter, Modifiers::NONE));
    idle(app, 5);
}

fn tab(app: &mut NeoApp) {
    push(app, key(Key::Tab, Modifiers::NONE));
    idle(app, 2);
}

/// Escribe en el cuadro que tiene el cursor.
fn type_here(app: &mut NeoApp, text: &str) {
    type_cell(app, text);
    idle(app, 2);
}

fn price(app: &NeoApp, code: &str) -> Option<CapturedPrice> {
    material(app, code)?.price
}

fn quote(app: &NeoApp, folio: &str) -> Option<Quote> {
    catalog(app)?.quotes.all().iter().find(|q| q.folio == folio).cloned()
}

/// Precio comparable del renglón de un recurso en la cotización con ese folio.
fn comparable(app: &NeoApp, folio: &str, code: &str) -> Option<Decimal> {
    let (q, r) = (quote(app, folio)?, material(app, code)?);
    let l = catalog(app)?.lines_of(q.id).into_iter().find(|l| l.resource == r.id)?;
    l.comparable_price.map(|m| m.0)
}

fn supplier_add(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::Save);
    app.dispatch(ctx, Action::CloseProject);
    app.store.save(&path(), &neodapus_app::demo::demo_document()).expect("obra de la prueba");
    app.dispatch(ctx, Action::OpenPath(path()));
    app.prefs.show_context = false;
    app.dispatch(ctx, Action::OpenView(ListPlace::Catalog(ResourceKind::Material).view()));
    idle(app, 5);
    click(app, "cinta.Proveedores");
    push(app, key(Key::Insert, Modifiers::NONE));
    idle(app, 5);
    type_here(app, "Eléctrica del Bajío");
    tab(app);
    type_here(app, "ebj 010203-ab1");
    enter(app);
    push(app, key(Key::Insert, Modifiers::NONE));
    idle(app, 5);
    type_here(app, "Conductores Salamanca");
    enter(app);
}

fn supplier_add_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let found: Vec<_> = catalog(app)
        .map(|c| c.suppliers.all().iter().map(|s| (s.name.clone(), s.rfc.clone())).collect())
        .unwrap_or_default();
    let want = [
        ("Eléctrica del Bajío".to_string(), "EBJ010203AB1".to_string()),
        ("Conductores Salamanca".into(), String::new()),
    ];
    check(c, "Proveedores: Insert, escribir e Intro agregan dos sin usar el ratón", found == want);
    check(c, "Proveedores: el diálogo se cierra y no hay pregunta pendiente", !app.views.purchasing.is_open());
}

fn supplier_wrong(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    push(app, key(Key::Insert, Modifiers::NONE));
    idle(app, 5);
    type_here(app, "ELÉCTRICA  DEL BAJIO");
    tab(app);
    type_here(app, "123");
    enter(app);
}

fn supplier_wrong_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let two = catalog(app).is_some_and(|c| c.suppliers.all().len() == 2);
    check(c, "Proveedores: un nombre repetido y un RFC mal escrito no se guardan", two);
    let list = app.views.purchasing.supplier.as_ref().and_then(|d| Some(d.form.problems(catalog(app)?).len()));
    check(c, "Proveedores: dice los dos motivos y conserva lo escrito", list == Some(2));
}

fn quote_missing(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "proveedor.cancelar");
    click(app, "proveedor.descartar");
    click(app, "cinta.Cotizaciones");
    push(app, key(Key::Insert, Modifiers::NONE));
    idle(app, 5);
    click(app, "cotizacion.aceptar");
}

fn quote_missing_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let Some(Dialog::Quote(d)) = &app.views.purchasing.dialog else {
        return check(c, "Cotización: sigue abierta", false);
    };
    check(
        c,
        "Cotización: proveedor, moneda e IVA empiezan sin marcar",
        d.form.supplier.is_none() && d.form.tax.is_none() && d.form.currency.is_none(),
    );
    let missing = catalog(app).and_then(|c| d.form.read(c).err()).unwrap_or_default();
    check(c, "Cotización: no se guarda y dice los tres datos que faltan", missing.len() == 3);
    check(c, "Cotización: nada entró a la obra", catalog(app).is_some_and(|c| c.quotes.all().is_empty()));
}

fn quote_rate(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "cotizacion.proveedor");
    click(app, "cotizacion.proveedor.Eléctrica del Bajío");
    type_field(app, "cotizacion.folio", "EB-1");
    click(app, "cotizacion.moneda.nacional");
    click(app, "cotizacion.con_iva");
    type_field(app, "cotizacion.tasa", "0.16");
}

fn quote_rate_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let why = match &app.views.purchasing.dialog {
        Some(Dialog::Quote(d)) => catalog(app).and_then(|c| d.form.read(c).err()).unwrap_or_default(),
        _ => Vec::new(),
    };
    let asked = why.len() == 1 && why[0].contains("escriba 16");
    let drawn = crate::script::was_drawn(ctx, "cotizacion.tasa_chica");
    check(c, "Cotización: una tasa de 0.16 se pregunta y propone 16", asked && drawn);
}

fn quote_search(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "cotizacion.tasa_de_la_obra");
    click(app, "cotizacion.aceptar");
    // El buscador se abre solo: se marcan los tres eléctricos.
    enter(app);
    click(app, "buscador.naturaleza");
    click(app, "buscador.naturaleza.material");
    for code in ["MAT-006", "MAT-007", "MAT-009"] {
        click(app, &format!("buscador.marca.{code}"));
    }
}

fn quote_search_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let q = quote(app, "EB-1");
    let ok = q.as_ref().is_some_and(|q| {
        (q.currency, q.default_tax_mode, q.default_tax_rate) == (CostPart::National, TaxMode::Included, Some(dec!(16)))
    });
    check(c, "Cotización: queda guardada con la tasa de la obra, 16 %", ok);
    check(
        c,
        "Cotización: al aceptarla se abre el buscador para sus renglones",
        app.dialogs
            .search
            .as_ref()
            .is_some_and(|d| d.target == crate::dialogs::resource_search::Target::Quote && d.marked.len() == 3),
    );
}

fn lines_typed(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "buscador.ir");
    // MAT-006, tubo por tramo de 3 m; MAT-007, cable por caja de 100 m; MAT-009, igual.
    type_here(app, "69.60");
    tab(app);
    type_here(app, "tramo");
    tab(app);
    type_here(app, "3");
    enter(app);
    type_here(app, "1160");
    tab(app);
    type_here(app, "caja");
    tab(app);
    type_here(app, "100");
    enter(app);
    type_here(app, "1,044.00");
}

fn lines_typed_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let open = matches!(app.views.purchasing.dialog, Some(Dialog::Lines(_)));
    let drawn = crate::script::was_drawn(ctx, "renglones.resumen");
    check(c, "Renglones: se capturan con Tab e Intro y abajo dice cómo se entendió", open && drawn);
}

fn lines_saved(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    push(app, key(Key::Enter, ctrl()));
    idle(app, 5);
}

fn lines_saved_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Renglones: Ctrl+Intro los guarda", app.views.purchasing.dialog.is_none());
    check(
        c,
        "Renglones: tramo de 3 m a $69.60 con IVA = $20.00 por m",
        comparable(app, "EB-1", "MAT-006") == Some(dec!(20)),
    );
    check(
        c,
        "Renglones: caja de 100 m a $1,160 con IVA = $10.00 por m",
        comparable(app, "EB-1", "MAT-007") == Some(dec!(10)),
    );
    check(
        c,
        "Renglones: la misma unidad a $1,044 con IVA = $900.00",
        comparable(app, "EB-1", "MAT-009") == Some(dec!(900)),
    );
    let same = price(app, "MAT-007").and_then(|p| p.national) == Some(Money(dec!(9.10)));
    check(c, "Renglones: capturarlos no cambia ningún precio del catálogo", same);
}

fn apply_preview(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "cotizaciones.aplicar");
}

fn apply_preview_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let drawn = |k: &str| crate::script::was_drawn(ctx, k);
    check(
        c,
        "Aplicar: solo pregunta por la otra moneda en el que ya la tiene",
        drawn("aplicar.queda.MAT-009") && !drawn("aplicar.queda.MAT-007"),
    );
    // Sin contestar no se puede aceptar, ni con el ratón ni con el teclado.
    click(app, "aplicar.aceptar");
    push(app, key(Key::Enter, ctrl()));
    idle(app, 3);
    app.injected.push_back(Injected::Call(|app, _| {
        note(
            matches!(app.views.purchasing.dialog, Some(Dialog::Apply(_)))
                && price(app, "MAT-009").is_some_and(|p| p.foreign.is_some()),
        );
    }));
}

fn apply_done(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "aplicar.quita.MAT-009");
    // 35 MXN contra 900: más de diez veces, hay que aceptarlo.
    click(app, "aplicar.acepta.MAT-009");
    click(app, "aplicar.aceptar");
}

fn apply_done_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Aplicar: mientras no se conteste, no se aplica nada", noted());
    let p = price(app, "MAT-009");
    check(
        c,
        "Aplicar: MAT-009 queda en $900 y sin parte en dólares, no en cero",
        p.is_some_and(|p| p.national == Some(Money(dec!(900))) && p.foreign.is_none()),
    );
    let record = material(app, "MAT-007").and_then(|r| {
        let x = catalog(app)?.prices.of(r.id)?.last()?.clone();
        Some((x.origin, x.quote_line.is_some(), x.note.contains("EB-1") && x.note.contains("sin IVA")))
    });
    check(c, "Aplicar: el historial dice que vino de esa cotización", record == Some((PriceChange::Quote, true, true)));
    undo_once(app);
    app.injected.push_back(Injected::Call(|app, _| {
        let back = |code, m| price(app, code).and_then(|p| p.national) == Some(Money(m));
        note(back("MAT-009", dec!(35)) && back("MAT-007", dec!(9.10)) && back("MAT-006", dec!(18.30)));
    }));
    push(app, key(Key::Y, ctrl()));
    idle(app, 5);
}

fn locked(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Aplicar: un solo Ctrl+Z regresa los tres precios", noted());
    // El encabezado de la aplicada: solo folio, vigencia y notas.
    click(app, "cotizaciones.renglon.Eléctrica del Bajío.EB-1");
    push(app, key(Key::F2, Modifiers::SHIFT));
    idle(app, 5);
    click(app, "cotizacion.sin_iva");
    app.injected.push_back(Injected::Call(|app, _| {
        note(matches!(&app.views.purchasing.dialog, Some(Dialog::Quote(d)) if d.form.tax == Some(TaxMode::Included)));
    }));
    type_field(app, "cotizacion.folio", "EB-1 bis");
    enter(app);
}

fn locked_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Candado: una cotización aplicada no deja cambiar su IVA", noted());
    check(c, "Candado: el folio sí se corrige", quote(app, "EB-1 bis").is_some());
    let unit = material(app, "MAT-007").map(|r| Resource { unit: "km".into(), ..r.clone() });
    let refused = unit.is_some_and(|r| {
        app.execute(Command::SetResource {
            resource: Box::new(r),
            at: chrono::Utc::now(),
            origin: PriceChange::Captured,
        })
        .is_none()
    });
    let unit = material(app, "MAT-007").map(|r| r.unit.clone());
    check(c, "Candado: la unidad de un recurso cotizado no cambia", refused && unit.as_deref() == Some("m"));
}

fn copy(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "cotizaciones.copiar");
    click(app, "cotizacion.proveedor");
    click(app, "cotizacion.proveedor.Conductores Salamanca");
    type_field(app, "cotizacion.folio", "CS-7");
    enter(app);
    type_field(app, "renglones.precio.1", "928");
    push(app, key(Key::Enter, ctrl()));
    idle(app, 5);
}

fn copy_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let n = catalog(app).zip(quote(app, "CS-7")).map(|(c, q)| c.lines_of(q.id).len());
    check(c, "Copiar: la de otro proveedor lleva los tres renglones y el precio corregido", n == Some(3));
    check(c, "Copiar: caja de 100 m a $928 con IVA = $8.00 por m", comparable(app, "CS-7", "MAT-007") == Some(dec!(8)));
    check(c, "Copiar: la original no cambia", comparable(app, "EB-1 bis", "MAT-007") == Some(dec!(10)));
}

fn compare(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "cotizaciones.comparar");
    click(app, "comparativo.renglon.MAT-007");
}

fn compare_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let cells = ["Eléctrica del Bajío", "Conductores Salamanca"]
        .iter()
        .all(|s| crate::script::was_drawn(ctx, &format!("comparativo.precio.MAT-007.{s}")));
    check(c, "Comparativo: un renglón por recurso y una columna por proveedor", cells);
    check(c, "Comparativo: ver no elige nada", app.views.purchasing.comparison.picks.lines().is_empty());
}

fn choose(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    // Elige el más bajo de los tres; dos empatan y se quedan sin elegir.
    click(app, "comparativo.mas_bajos");
    app.injected.push_back(Injected::Call(|app, _| note(app.views.purchasing.comparison.picks.lines().len() == 1)));
    click(app, "comparativo.aplicar");
    click(app, "aplicar.aceptar");
}

fn choose_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Comparativo: «Elegir los más bajos» no decide los empates", noted());
    let p = price(app, "MAT-007").and_then(|p| p.national);
    check(c, "Comparativo: aplica $8.00 a MAT-007", p == Some(Money(dec!(8))));
    let direct = material(app, "MAT-006").and_then(|r| r.price).and_then(|p| p.national);
    check(c, "Comparativo: los demás conservan su precio", direct == Some(Money(dec!(20))));
}

fn void(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(ViewId::Quotes));
    idle(app, 5);
    click(app, "cotizaciones.renglon.Conductores Salamanca.CS-7");
    // Eliminarla no se puede: el historial la cita.
    click(app, "cotizaciones.eliminar");
    click(app, "cotizaciones.terminar.aceptar");
    app.injected.push_back(Injected::Call(|app, _| note(quote(app, "CS-7").is_some_and(|q| !q.voided))));
    click(app, "cotizaciones.terminar.cancelar");
    click(app, "cotizaciones.anular");
    click(app, "cotizaciones.terminar.aceptar");
}

fn void_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Eliminar: una cotización aplicada no se elimina", noted());
    check(c, "Anular: queda anulada", quote(app, "CS-7").is_some_and(|q| q.voided));
    let p = price(app, "MAT-007").and_then(|p| p.national);
    check(c, "Anular: el recurso conserva su precio de $8.00", p == Some(Money(dec!(8))));
}

fn deactivate(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(ViewId::Suppliers));
    idle(app, 5);
    click(app, "proveedores.renglon.Conductores Salamanca");
    click(app, "proveedores.cotizaciones");
    idle(app, 5);
    app.injected.push_back(Injected::Call(|app, ctx| {
        note(crate::script::was_drawn(ctx, "cotizaciones.hay_anuladas"));
        app.views.purchasing.quotes.show_only(None);
        app.dispatch(ctx, Action::OpenView(ViewId::Suppliers));
    }));
    idle(app, 5);
    click(app, "proveedores.renglon.Conductores Salamanca");
    push(app, key(Key::Delete, Modifiers::NONE));
    idle(app, 5);
    click(app, "proveedores.quitar.aceptar");
}

fn deactivate_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Q-28: un proveedor con solo cotizaciones anuladas dice que hay una oculta", noted());
    let s = catalog(app).and_then(|c| c.suppliers.all().iter().find(|s| s.name == "Conductores Salamanca"));
    check(c, "Proveedores: uno con cotizaciones se desactiva, no se elimina", s.is_some_and(|s| !s.active));
    let hidden = !crate::script::was_drawn(ctx, "proveedores.renglon.Conductores Salamanca");
    check(c, "Proveedores: deja de salir en la lista hasta marcar «Ver inactivos»", hidden);
}

fn from_form(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(ListPlace::Catalog(ResourceKind::Material).view()));
    idle(app, 5);
    click(app, "celda.MAT-008.Code");
    push(app, key(Key::F2, Modifiers::SHIFT));
    idle(app, 5);
    click(app, "ficha.pestana.Precio");
    type_field(app, "ficha.nacional", "88.50");
    click(app, "ficha.proveedor.agregar");
    type_here(app, "Pinturas del Centro");
    enter(app);
    app.injected.push_back(Injected::Call(|app, _| {
        let f = app.dialogs.resource.form.as_ref().map(|f| (f.form.national.clone(), f.form.supplier.is_some()));
        note(f == Some(("88.50".into(), true)));
    }));
    click(app, "ficha.aceptar");
}

fn from_form_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    check(c, "Ficha: agregar un proveedor desde ella no pierde lo escrito y lo deja elegido", noted());
    let r = material(app, "MAT-008");
    let name = r.and_then(|r| catalog(app)?.suppliers.get(r.supplier?)).map(|s| s.name.clone());
    check(c, "Ficha: el recurso queda con ese proveedor", name.as_deref() == Some("Pinturas del Centro"));
}

/// El encabezado que se captura: con quién, si pregunta por descartar y si ya se quiso
/// aceptar.
fn heading(app: &NeoApp) -> Option<(bool, bool, bool)> {
    match &app.views.purchasing.dialog {
        Some(Dialog::Quote(d)) => Some((d.form.supplier.is_some(), d.discarding, d.attempted)),
        _ => None,
    }
}

fn keyboard_lists(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(ViewId::Quotes));
    idle(app, 5);
    push(app, key(Key::Insert, Modifiers::NONE));
    idle(app, 5);
    // El cursor empieza en Proveedor: Intro despliega la lista, y otro elige.
    enter(app);
    app.injected.push_back(Injected::Call(|_, ctx| note(egui::Popup::is_any_open(ctx))));
    for _ in 0..2 {
        push(app, key(Key::ArrowDown, Modifiers::NONE));
        idle(app, 2);
    }
    enter(app);
    app.injected.push_back(Injected::Call(|app, ctx| {
        note(noted() && !egui::Popup::is_any_open(ctx) && heading(app) == Some((true, false, false)));
    }));
    // Desplegada otra vez, Esc solo la cierra.
    enter(app);
    push(app, key(Key::Escape, Modifiers::NONE));
    idle(app, 5);
    app.injected.push_back(Injected::Call(|app, ctx| {
        note(noted() && !egui::Popup::is_any_open(ctx) && heading(app) == Some((true, false, false)));
    }));
    // Con el cursor en la lista cerrada, Ctrl+Intro acepta.
    push(app, key(Key::Enter, ctrl()));
    idle(app, 5);
}

fn keyboard_lists_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Cotización: el proveedor se elige con el teclado y Esc solo cierra la lista", noted());
    let tried = heading(app) == Some((true, false, true)) && !egui::Popup::is_any_open(ctx);
    check(c, "Cotización: Ctrl+Intro sobre una lista cerrada acepta en lugar de abrirla", tried);
    app.views.purchasing.dialog = None;
}

fn discard(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(ViewId::Quotes));
    idle(app, 5);
    click(app, "cotizaciones.renglon.Eléctrica del Bajío.EB-1 bis");
    click(app, "cotizaciones.copiar");
    type_field(app, "cotizacion.folio", "SIN GUARDAR");
    push(app, key(Key::Escape, Modifiers::NONE));
    idle(app, 4);
    app.injected.push_back(Injected::CloseWindow);
    idle(app, 8);
}

fn discard_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let kept =
        matches!(&app.views.purchasing.dialog, Some(Dialog::Quote(d)) if d.discarding && d.form.folio == "SIN GUARDAR");
    check(c, "Esc y la X de la ventana preguntan antes de perder una cotización a medias", kept);
}

/// Todo lo de compras y los precios, para comparar antes y después de guardar.
fn picture(app: &NeoApp) -> Vec<String> {
    let Some(c) = catalog(app) else { return Vec::new() };
    let rounding = app.session.as_ref().expect("obra").doc().info.rounding.strategy;
    let mut out: Vec<String> = c.suppliers.all().iter().map(|s| format!("{s:?}")).collect();
    out.extend(c.quotes.all().iter().map(|q| format!("{q:?}")));
    out.extend(c.quote_lines.all().iter().map(|l| format!("{l:?}")));
    out.extend(c.resources.all().iter().map(|r| {
        let cost = r.price.and_then(|p| p.national).map(|m| exact_money(m, rounding));
        let n = c.prices.of(r.id).map_or(0, |h| h.records().len());
        format!("{} {cost:?} {n} {:?}", r.code, r.status == ResourceStatus::Active)
    }));
    out
}

fn saved(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.views.purchasing.dialog = None;
    *PRICES.lock().expect("estado de la prueba") = picture(app);
    app.dispatch(ctx, Action::Save);
    app.dispatch(ctx, Action::CloseProject);
    app.dispatch(ctx, Action::OpenPath(path()));
    idle(app, 5);
}

fn saved_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let now = picture(app);
    let same = !now.is_empty() && now == *PRICES.lock().expect("estado de la prueba");
    check(c, "Guardar y abrir: proveedores, cotizaciones y precios quedan idénticos", same);
}

/// Origen y nota de cada registro de un recurso.
fn records(app: &NeoApp, code: &str) -> Vec<(PriceChange, String)> {
    let h = material(app, code).and_then(|r| catalog(app)?.prices.of(r.id));
    h.map(|h| h.records().iter().map(|r| (r.origin, r.note.clone())).collect()).unwrap_or_default()
}

fn history_note(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.prefs.show_context = true;
    app.dispatch(ctx, Action::OpenView(ListPlace::Catalog(ResourceKind::Material).view()));
    idle(app, 5);
    click(app, "celda.MAT-007.Code");
    click(app, "panel.Precios");
    click(app, "panel.historial.ver.0");
    type_field(app, "registro.nota", "Precio de lista de diciembre");
    // Intro agrega un renglón a la nota; Ctrl+Intro la guarda.
    push(app, key(Key::Enter, ctrl()));
    idle(app, 5);
}

fn history_note_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let r = records(app, "MAT-007");
    let first = r.first().is_some_and(|(_, n)| n == "Precio de lista de diciembre");
    check(c, "Historial: la nota de un registro viejo se cambia desde el panel", first && r.len() >= 3);
    let p = price(app, "MAT-007").and_then(|p| p.national);
    check(c, "Historial: cambiar la nota no mueve el precio", p == Some(Money(dec!(8))));
    check(c, "Historial: el panel enseña cada registro", crate::script::was_drawn(ctx, "panel.historial.2"));
}

fn history_form(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    undo_once(app);
    app.injected.push_back(Injected::Call(|app, _| {
        note(records(app, "MAT-007").first().is_some_and(|(_, n)| n.is_empty()));
    }));
    push(app, key(Key::Y, ctrl()));
    idle(app, 3);
    push(app, key(Key::F2, Modifiers::SHIFT));
    idle(app, 5);
    click(app, "ficha.pestana.Precio");
    type_field(app, "ficha.fecha_precio", "24/12/2026");
    click(app, "ficha.historial.ver.2");
}

fn history_form_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Historial: Ctrl+Z regresa la nota anterior", noted());
    let drawn = |k: &str| crate::script::was_drawn(ctx, k);
    check(
        c,
        "Historial: el registro dice de qué cotización salió, su tipo de cambio, su fórmula y su costo",
        ["registro.cotizacion", "registro.cambio", "registro.formula_nacional", "registro.final"]
            .iter()
            .all(|k| drawn(k)),
    );
    check(c, "Historial: con esos datos la cuenta vuelve a dar lo mismo", drawn("registro.cuadra"));
    let kept = app.dialogs.resource.form.as_ref().is_some_and(|f| f.form.price_date == "24/12/2026");
    check(c, "Historial: verlo desde la ficha no pierde lo escrito en ella", kept);
}

fn panel_quotes(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "registro.cancelar");
    click(app, "ficha.cancelar");
    click(app, "ficha.descartar");
    click(app, "panel.Cotizaciones");
    // La vigente es la de Eléctrica del Bajío, a $10.00; la otra está anulada y no sale.
    click(app, "panel.cotizado.0");
    click(app, "aplicar.aceptar");
}

fn panel_quotes_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let p = price(app, "MAT-007").and_then(|p| p.national);
    check(c, "Panel: desde Cotizaciones se aplica un precio con su vista previa", p == Some(Money(dec!(10))));
    let last = records(app, "MAT-007").last().map(|(o, _)| *o);
    check(c, "Panel: el historial suma el precio aplicado", last == Some(PriceChange::Quote));
    check(c, "Panel: una cotización anulada no sale", !crate::script::was_drawn(ctx, "panel.cotizado.1"));
}

const MATERIALS: ListPlace = ListPlace::Catalog(ResourceKind::Material);

/// Los materiales a la vista, con su título de grupo, y si el proveedor y el precio de cada
/// uno son los que dice ese título.
fn listed(app: &mut NeoApp) -> Vec<(String, neodapus_domain::ResourceId)> {
    let Some(session) = app.session.as_ref() else { return Vec::new() };
    let view = app.views.lists.get_mut(&MATERIALS).expect("lista").view(session, MATERIALS.list());
    let mut title = String::new();
    let mut out = Vec::new();
    for r in &view.rows {
        match r {
            ListRow::Group { label, .. } => title = label.clone(),
            ListRow::Item(id) => out.push((title.clone(), *id)),
        }
    }
    out
}

fn list_supplier(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.dispatch(ctx, Action::OpenView(MATERIALS.view()));
    idle(app, 5);
    // La columna se enciende y se agrupa por ella; el filtro deja un solo proveedor.
    app.injected.push_back(Injected::Call(|app, _| {
        let session = app.session.as_mut().expect("obra");
        let mut columns = session.doc().resource_columns.of(MATERIALS.list());
        for c in columns.iter_mut().filter(|c| c.column == ResourceColumn::Supplier) {
            c.visible = true;
        }
        session.execute(Command::SetResourceColumns { list: MATERIALS.list(), columns }).expect("columnas");
    }));
    idle(app, 5);
    click(app, "agrupar.elegir");
    click(app, "agrupar.proveedor");
    app.injected.push_back(Injected::Call(|app, _| {
        let rows = listed(app);
        let all = catalog(app).expect("obra");
        let own = |id| {
            let r: &Resource = all.resources.get(id).expect("material");
            r.supplier.and_then(|s| all.suppliers.get(s)).map_or("Sin proveedor", |s| s.name.as_str())
        };
        let right = rows.iter().all(|(title, id)| title == own(*id));
        note(right && rows.len() == all.resources.of_kind(ResourceKind::Material).count() && rows.len() > 5);
    }));
    click(app, "lista.proveedor");
    // El segundo de la lista son los que no tienen; el proveedor de MAT-008 va por nombre.
    app.injected.push_back(Injected::Call(|app, _| {
        let mut names: Vec<&str> = catalog(app).expect("obra").suppliers.all().iter().map(|s| &*s.name).collect();
        names.sort_by(|a, b| neodapus_domain::text::natural_cmp(a, b));
        let at = names.iter().position(|n| *n == "Pinturas del Centro").expect("proveedor");
        click(app, &format!("lista.proveedor.{}", at + 2));
        idle(app, 5);
    }));
    idle(app, 8);
}

fn list_supplier_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Materiales: agrupados por proveedor, cada uno bajo el suyo y al final los que no tienen", noted());
    let one = listed(app);
    let id = material(app, "MAT-008").map(|r| r.id);
    check(c, "Materiales: el filtro deja solo los de ese proveedor", one.len() == 1 && Some(one[0].1) == id);
    let head = crate::script::last_rect(ctx, "encabezado.proveedor").is_some();
    check(c, "Materiales: la columna Proveedor se ve al encenderla", head);
}

fn old_prices(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "lista.quitar_filtros");
    click(app, "grupo.proveedor.quitar");
    // Un precio de hace mucho y uno sin precio, para que la lista tenga de los dos.
    app.injected.push_back(Injected::Call(|app, _| {
        let mut r = material(app, "MAT-005").expect("MAT-005").clone();
        let date = chrono::NaiveDate::from_ymd_opt(2020, 1, 15).expect("fecha");
        r.price = Some(CapturedPrice { national: Some(Money(Decimal::from(77))), foreign: None, date });
        let (at, origin) = (chrono::Utc::now(), PriceChange::Captured);
        app.execute(Command::SetResource { resource: Box::new(r), at, origin });
    }));
    click(app, "lista.precio_viejo");
    idle(app, 3);
    type_here(app, "abc");
    app.injected.push_back(Injected::Call(|app, _| {
        note(app.views.lists[&MATERIALS].query.old_prices.is_none());
    }));
    for _ in 0..3 {
        push(app, key(Key::Backspace, Modifiers::NONE));
    }
    type_here(app, "30");
    enter(app);
}

fn old_prices_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Precio reciente: un texto que no es un número no filtra", noted());
    let today = crate::dialogs::resource::today();
    let rows = listed(app);
    let all = catalog(app).expect("obra");
    let mut expected: Vec<(String, neodapus_domain::ResourceId)> = Vec::new();
    for r in all.resources.of_kind(ResourceKind::Material) {
        match r.price {
            None => expected.push(("Sin precio".into(), r.id)),
            Some(p) if p.date + chrono::Days::new(30) < today => {
                expected.push(("Precio de más de 30 días".into(), r.id));
            }
            Some(_) => {}
        }
    }
    let sorted = |mut v: Vec<(String, neodapus_domain::ResourceId)>| {
        v.sort();
        v
    };
    let old = rows.iter().any(|(t, id)| t.starts_with("Precio") && Some(*id) == material(app, "MAT-005").map(|r| r.id));
    check(
        c,
        "Precio reciente: se ven los de más de 30 días y, aparte, los que no tienen",
        sorted(rows) == sorted(expected) && old,
    );
    let closed = !egui::Popup::is_any_open(ctx);
    check(c, "Precio reciente: Intro cierra el cuadro y la barra dice el filtro", closed);
}

/// Una cotización de un renglón, sin IVA y en la unidad del recurso.
fn one_line(
    supplier: u64,
    date: chrono::NaiveDate,
    folio: &str,
    resource: neodapus_domain::ResourceId,
    price: i64,
    unit: &str,
) -> Command {
    let quote = Quote {
        id: 0,
        supplier,
        date,
        valid_until: None,
        folio: folio.into(),
        currency: CostPart::National,
        default_tax_mode: TaxMode::Without,
        default_tax_rate: None,
        voided: false,
        notes: String::new(),
    };
    let line = neodapus_domain::QuoteLine {
        id: 0,
        quote: 0,
        resource,
        sort_index: 0,
        supplier_description: String::new(),
        quoted_unit: unit.into(),
        original_price: Money(Decimal::from(price)),
        tax_mode: TaxMode::Without,
        tax_rate: None,
        unit_factor: Decimal::ONE,
        net_price: None,
        comparable_price: None,
    };
    Command::AddQuote { quote: Box::new(quote), lines: vec![line] }
}

/// El botón elige los tres. Después llega otra cotización del mismo proveedor y del mismo
/// día, con un precio mal capturado: al apretarlo otra vez suelta el que ya no es seguro.
fn same_day(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.views.purchasing.comparison.ids = None;
    app.dispatch(ctx, Action::OpenView(ViewId::QuoteComparison));
    idle(app, 5);
    app.injected.push_back(Injected::Call(|app, _| app.views.purchasing.comparison.picks.clear()));
    click(app, "comparativo.mas_bajos");
    app.injected.push_back(Injected::Call(|app, _| {
        note(app.views.purchasing.comparison.picks.lines().len() == 3);
        let first = quote(app, "EB-1 bis").map(|q| (q.supplier, q.date));
        if let (Some((supplier, date)), Some(id)) = (first, material(app, "MAT-007").map(|r| r.id)) {
            app.execute(one_line(supplier, date, "EB-2", id, 1, "m"));
        }
    }));
    idle(app, 5);
    click(app, "comparativo.mas_bajos");
    app.injected.push_back(Injected::Call(|app, _| {
        let said = app.log.last().is_some_and(|m| m.text.contains("sin elegir"));
        let id = material(app, "MAT-007").map(|r| r.id);
        let picks = app.views.purchasing.comparison.picks.lines();
        // Los otros dos no tienen duda y se quedan.
        note(noted() && said && picks.len() == 2 && id.is_some_and(|id| !picks.contains_key(&id)));
        app.views.purchasing.comparison.picks.clear();
    }));
    click(app, "comparativo.renglon.MAT-007");
    click(app, "comparativo.elegir.0");
}

fn same_day_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let text = "Comparativo: «Elegir los más bajos» suelta el que ahora tiene otra del mismo día, y lo dice";
    check(c, text, noted());
    let picks = app.views.purchasing.comparison.picks.lines();
    let mine = material(app, "MAT-007").is_some_and(|r| picks.contains_key(&r.id));
    check(c, "Comparativo: a mano se elige la que el usuario diga", mine && picks.len() == 1);
}

/// Lo elegido a mano también avisa al aplicar, y no pasa sin aceptarlo.
fn doubtful(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "comparativo.aplicar");
    click(app, "aplicar.aceptar");
}

fn doubtful_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let waits = matches!(app.views.purchasing.dialog, Some(Dialog::Apply(_)));
    let asks = crate::script::was_drawn(ctx, "aplicar.acepta.MAT-007");
    let same = price(app, "MAT-007").and_then(|p| p.national) == Some(Money(dec!(10)));
    check(
        c,
        "Aplicar: un precio con otra cotización del mismo día avisa y espera a que se acepte",
        waits && asks && same,
    );
}

/// Pantallas y escalas en que se revisa la vista previa: ancho, alto y escala. La última
/// es la ventana más chica que permite el programa.
const SCREENS: [(f32, f32, f32); 7] = [
    (1920.0, 1080.0, 1.0),
    (1920.0, 1080.0, 1.5),
    (1440.0, 860.0, 1.0),
    (1366.0, 768.0, 1.25),
    (1366.0, 768.0, 1.5),
    (960.0, 600.0, 1.0),
    (1366.0, 768.0, 1.0),
];

/// La pantalla que sigue y lo que salió mal en las anteriores.
static WHOLE: Mutex<(usize, Vec<String>)> = Mutex::new((0, Vec::new()));

fn next_screen(_app: &mut NeoApp, ctx: &egui::Context) {
    let (w, h, zoom) = SCREENS[WHOLE.lock().unwrap_or_else(|e| e.into_inner()).0];
    ctx.set_zoom_factor(zoom);
    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(w / zoom, h / zoom)));
}

fn look_at_screen(app: &mut NeoApp, ctx: &egui::Context) {
    let mut all = WHOLE.lock().unwrap_or_else(|e| e.into_inner());
    let (w, h, zoom) = SCREENS[all.0];
    let mut faults = preview_faults(ctx, &["MAT-006", "MAT-007"]);
    // Los costos de siete cifras, dentro de su celda. En la ventana más chica no caben en un
    // renglón (Q‑32): si uno mide uno solo, está cortado. MAT-008 no tiene avisos que le
    // presten su alto (Q‑33).
    for code in ["MAT-006", "MAT-008"] {
        let id = material(app, code).map_or(0, |r| r.id.0);
        let at = |k: &str| {
            let key = format!("aplicar.{k}.{id}");
            crate::script::last_rect(ctx, &key).filter(|_| crate::script::was_drawn(ctx, &key))
        };
        match at("celda_costo").zip(at("costo")) {
            Some((cell, r)) if cell.expand(1.0).contains_rect(r) && (w > 960.0 || r.height() >= 20.0) => {}
            None if w > 960.0 && code == "MAT-008" => {} // En las otras puede quedar abajo, con barra.
            x => faults.push(format!("el costo de siete cifras de {code} no se ve completo: {x:?}")),
        }
    }
    let size = ctx.content_rect().size() * zoom;
    if (size - egui::vec2(w, h)).length() > 3.0 {
        faults.push("la ventana no quedó de ese tamaño".into());
    }
    all.1.extend(faults.into_iter().map(|f| format!("{w}×{h} al {zoom} (mide {size:?}): {f}")));
    all.0 += 1;
}

/// Q‑24: lo que está mal en la vista previa en esta pantalla. Cada aviso ocupa los renglones
/// que necesita, dentro de su celda y de la ventana, con su casilla y los botones a la vista.
fn preview_faults(ctx: &egui::Context, codes: &[&str]) -> Vec<String> {
    let screen = ctx.content_rect();
    let at = |k: String| crate::script::last_rect(ctx, &k).filter(|_| crate::script::was_drawn(ctx, &k));
    let mut out = Vec::new();
    for code in codes {
        let Some(cell) = at(format!("aplicar.celda.{code}")) else {
            out.push(format!("{code} sin celda"));
            continue;
        };
        // El primero dice que el precio no cambia; el segundo, el que se cortaba.
        let keys =
            [format!("aplicar.aviso.{code}.0"), format!("aplicar.aviso.{code}.1"), format!("aplicar.acepta.{code}")];
        for k in keys {
            match at(k.clone()) {
                Some(r) if cell.expand(1.0).contains_rect(r) && screen.contains_rect(r) => {}
                r => out.push(format!("{k} {r:?} fuera de {cell:?}")),
            }
        }
        // Con esa letra el aviso no cabe en un renglón: si mide uno solo, está cortado.
        if at(format!("aplicar.aviso.{code}.1")).is_some_and(|r| r.height() < 20.0) {
            out.push(format!("{code} en un solo renglón"));
        }
    }
    for k in ["aplicar.aceptar", "aplicar.cancelar"] {
        if !at(k.into()).is_some_and(|r| screen.contains_rect(r)) {
            out.push(format!("{k} no se ve"));
        }
    }
    out
}

/// El aviso más largo: el proveedor tiene una más nueva que no cuenta, y por qué.
fn whole_warning(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    app.views.purchasing.dialog = None;
    let first = quote(app, "EB-1 bis").map(|q| (q.supplier, q.date));
    let Some((supplier, date)) = first else { return };
    let ids: Vec<_> = ["MAT-006", "MAT-007"].iter().filter_map(|c| material(app, c).map(|r| r.id)).collect();
    let newer = date + chrono::Days::new(1);
    // Dos precios de siete cifras, que no deben cortarse en la columna más angosta (Q‑32).
    // El de MAT-008 se cotiza igual que hoy: su renglón no lleva avisos.
    let plain = material(app, "MAT-008").map(|r| r.id).expect("MAT-008");
    for id in [ids[0], plain] {
        let dear = catalog(app).and_then(|cat| {
            let (at, today) = (chrono::Utc::now(), chrono::Local::now().date_naive());
            let field = neodapus_app::resources::CellField::National;
            neodapus_app::resources::set_cell(cat, id, field, "3209456.55", at, today).ok().flatten()
        });
        app.execute(dear.expect("precio de la prueba"));
    }
    let unit = material(app, "MAT-008").map(|r| r.unit.clone()).unwrap_or_default();
    if let Command::AddQuote { quote, mut lines } = one_line(supplier, date, "EB-4", plain, 1, &unit) {
        lines[0].original_price = neodapus_domain::Money(Decimal::new(320_945_655, 2));
        app.execute(Command::AddQuote { quote, lines });
    }
    for id in ids.clone() {
        if let Command::AddQuote { mut quote, mut lines } = one_line(supplier, newer, "EB-3", id, 1, "caja") {
            quote.valid_until = Some(newer);
            lines[0].tax_mode = TaxMode::Included;
            lines[0].unit_factor = Decimal::from(7);
            app.execute(Command::AddQuote { quote, lines });
        }
    }
    let of = |folio: &str, ids: &[neodapus_domain::ResourceId]| -> Vec<u64> {
        let lines = quote(app, folio).zip(catalog(app)).map(|(q, cat)| cat.lines_of(q.id)).unwrap_or_default();
        lines.into_iter().filter(|l| ids.contains(&l.resource)).map(|l| l.id).collect()
    };
    let lines = [of("EB-1 bis", &ids), of("EB-4", &[plain])].concat();
    crate::views::purchasing::apply::open(app, lines);
    *WHOLE.lock().unwrap_or_else(|e| e.into_inner()) = (0, Vec::new());
    for _ in SCREENS {
        app.injected.push_back(Injected::Call(next_screen));
        idle(app, 15);
        app.injected.push_back(Injected::Call(look_at_screen));
    }
}

fn whole_warning_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let (seen, faults) = WHOLE.lock().unwrap_or_else(|e| e.into_inner()).clone();
    check(
        c,
        format!("Q-24: el aviso se lee completo, con su motivo, en 7 pantallas y escalas {}", faults.join(" | ")),
        seen == SCREENS.len() && faults.is_empty() && matches!(app.views.purchasing.dialog, Some(Dialog::Apply(_))),
    );
}

const OFF: &str = "Eléctrica del Bajío";

fn set_supplier(app: &mut NeoApp, active: bool) {
    let s = catalog(app).and_then(|c| c.suppliers.all().iter().find(|s| s.name == OFF)).cloned();
    app.execute(Command::SetSupplier(Box::new(neodapus_domain::Supplier { active, ..s.expect("proveedor") })));
}

fn picked(app: &NeoApp, code: &str) -> bool {
    let picks = app.views.purchasing.comparison.picks.lines();
    material(app, code).is_some_and(|r| picks.contains_key(&r.id))
}

/// Q‑29: con el precio ya elegido se desactiva a su proveedor. Lo elegido se suelta, el
/// botón no lo toma y un clic en su precio pregunta antes de incluirlo.
fn inactive_ask(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    low_screen(ctx);
    idle(app, 20);
    app.views.purchasing.dialog = None;
    app.views.purchasing.comparison.picks.clear();
    app.dispatch(ctx, Action::OpenView(ViewId::QuoteComparison));
    idle(app, 5);
    click(app, "comparativo.precio.MAT-009.Eléctrica del Bajío");
    app.injected.push_back(Injected::Call(|app, _| {
        note(picked(app, "MAT-009"));
        set_supplier(app, false);
    }));
    idle(app, 5);
    app.injected.push_back(Injected::Call(|app, _| {
        let said = app.log.last().is_some_and(|m| m.text.contains("su proveedor está inactivo"));
        note(noted() && said && !picked(app, "MAT-009"));
    }));
    click(app, "comparativo.mas_bajos");
    app.injected.push_back(Injected::Call(|app, _| note(noted() && !picked(app, "MAT-009"))));
    // Cancelar no incluye nada.
    click(app, "comparativo.precio.MAT-009.Eléctrica del Bajío");
    click(app, "comparativo.incluir.cancelar");
    app.injected.push_back(Injected::Call(|app, _| {
        note(noted() && app.views.purchasing.comparison.included.is_empty() && app.views.purchasing.dialog.is_none());
    }));
    click(app, "comparativo.elegir.0");
    idle(app, 5);
}

fn inactive_ask_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Q-29: al desactivar un proveedor se suelta lo elegido suyo y el botón ya no lo toma", noted());
    let asks = matches!(app.views.purchasing.dialog, Some(Dialog::Include(_)))
        && fits(ctx, &["comparativo.incluir.aviso", "comparativo.incluir.aceptar", "comparativo.incluir.cancelar"]);
    check(c, "Q-29: incluir una cotización suya pregunta antes y dice de quién es", asks);
}

fn inactive_in(app: &mut NeoApp, _ctx: &egui::Context, _c: &mut C) {
    click(app, "comparativo.incluir.aceptar");
    idle(app, 5);
    click(app, "comparativo.elegir.0");
    click(app, "comparativo.aplicar");
    idle(app, 5);
    app.injected.push_back(Injected::Call(|app, ctx| {
        let warned = crate::script::was_drawn(ctx, "aplicar.acepta.MAT-009");
        note(warned && matches!(app.views.purchasing.dialog, Some(Dialog::Apply(_))));
    }));
    click(app, "aplicar.aceptar");
    app.injected.push_back(Injected::Call(|app, _| {
        note(noted() && matches!(app.views.purchasing.dialog, Some(Dialog::Apply(_))));
        app.views.purchasing.dialog = None;
    }));
    idle(app, 5);
}

fn inactive_in_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "Q-29: aplicarla vuelve a avisar y sin aceptarlo no pasa", noted());
    let drawn = |k: &str| crate::script::was_drawn(ctx, k);
    let off = catalog(app).is_some_and(|c| c.suppliers.all().iter().any(|s| s.name == OFF && !s.active));
    let marked = drawn("comparativo.elegir.inactivo.0") && drawn("comparativo.no_incluir.0");
    check(c, "Q-29: incluida cuenta, y el proveedor se sigue viendo inactivo", off && marked && picked(app, "MAT-009"));
}

/// Al reactivarlo, sus precios cuentan otra vez sin incluir nada y la inclusión se olvida.
fn inactive_back(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.views.purchasing.comparison.picks.clear();
    // Solo vale en el comparativo abierto: ni en el panel de otra vista, ni al cerrarlo, ni
    // con más recursos de los que se confirmaron (Q‑35 y Q‑36).
    fn include(app: &mut NeoApp) {
        app.views.purchasing.comparison.active = material(app, "MAT-009").map(|r| r.id);
        idle(app, 5);
        click(app, "comparativo.elegir.0");
        click(app, "comparativo.incluir.aceptar");
        idle(app, 5);
        app.injected.push_back(Injected::Call(|app, _| {
            note(noted() && app.views.purchasing.comparison.included.len() == 1);
        }));
    }
    note(crate::script::was_drawn(ctx, "panel.cotizado.incluida.0"));
    let materials = ViewId::Catalog(ResourceKind::Material);
    let id = material(app, "MAT-009").map(|r| r.id);
    app.views.list(ListPlace::of(materials).expect("lista")).active = id;
    app.dispatch(ctx, Action::OpenView(materials));
    idle(app, 5);
    app.injected.push_back(Injected::Call(|app, ctx| {
        let drawn = |k: &str| crate::script::was_drawn(ctx, k);
        note(noted() && drawn("panel.cotizado.inactivo.0") && !drawn("panel.cotizado.incluida.0"));
        let dock = app.dock.as_mut().expect("pestañas");
        let tab = dock.find_tab(&ViewId::QuoteComparison).expect("comparativo abierto");
        dock.remove_tab(tab);
    }));
    idle(app, 5);
    app.injected.push_back(Injected::Call(|app, ctx| {
        note(noted() && app.views.purchasing.comparison.included.is_empty());
        app.dispatch(ctx, Action::OpenView(ViewId::QuoteComparison));
        app.views.purchasing.comparison.ids = material(app, "MAT-009").map(|r| vec![r.id]);
    }));
    idle(app, 5);
    include(app);
    click(app, "comparativo.todos");
    app.injected.push_back(Injected::Call(|app, _| {
        note(noted() && app.views.purchasing.comparison.included.is_empty());
    }));
    include(app);
    click(app, "comparativo.no_incluir.0");
    app.injected.push_back(Injected::Call(|app, _| {
        note(noted() && app.views.purchasing.comparison.included.is_empty());
        app.views.purchasing.comparison.picks.clear();
        set_supplier(app, true);
    }));
    idle(app, 5);
    click(app, "comparativo.mas_bajos");
    idle(app, 5);
}

fn inactive_back_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let text = "Q-29: la inclusión se olvida al cerrar el comparativo o ver más recursos, y con «No incluir»";
    check(c, text, noted());
    check(c, "Q-29: reactivado, su precio cuenta sin incluir nada", picked(app, "MAT-009"));
    let quote = catalog(app).and_then(|c| {
        let s = c.suppliers.all().iter().find(|s| s.name == OFF)?.id;
        c.quotes.all().iter().find(|q| q.supplier == s).map(|q| q.id)
    });
    let quote = quote.expect("cotización");
    set_supplier(app, false);
    app.views.purchasing.comparison.included.insert(quote);
    set_supplier(app, true);
    set_supplier(app, false);
    let forgotten = app.views.purchasing.comparison.included.is_empty();
    check(c, "Q-29: si se desactiva otra vez, la inclusión de antes ya no vale", forgotten);
    set_supplier(app, true);
}

fn small(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    app.views.purchasing.dialog = None;
    app.views.purchasing.comparison.picks.clear();
    low_screen(ctx);
    app.prefs.show_context = true;
    app.dispatch(ctx, Action::OpenView(ViewId::Suppliers));
    idle(app, 20);
    app.injected.push_back(Injected::Call(|app, ctx| {
        note(fits(ctx, &["proveedores.agregar", "proveedores.inactivos", "proveedores.renglon.Eléctrica del Bajío"]));
        app.dispatch(ctx, Action::OpenView(ViewId::QuoteComparison));
    }));
    idle(app, 8);
    app.injected.push_back(Injected::Call(|app, ctx| {
        note(noted() && fits(ctx, &["comparativo.mas_bajos", "comparativo.renglon.MAT-009", "comparativo.elegir.0"]));
        app.dispatch(ctx, Action::OpenView(ViewId::Quotes));
    }));
    idle(app, 5);
    // La lista de materiales, con sus filtros en la barra.
    app.injected.push_back(Injected::Call(|app, ctx| app.dispatch(ctx, Action::OpenView(MATERIALS.view()))));
    idle(app, 5);
    app.injected.push_back(Injected::Call(|app, ctx| {
        let bar = ["lista.proveedor", "lista.precio_viejo", "lista.por_columna", "lista.quitar_filtros"];
        note(noted() && fits(ctx, &bar) && fits(ctx, &["agrupar.elegir"]));
        app.dispatch(ctx, Action::OpenView(ViewId::Quotes));
    }));
    idle(app, 5);
    click(app, "cotizaciones.renglon.Eléctrica del Bajío.EB-1 bis");
    click(app, "cotizaciones.copiar");
    click(app, "cotizacion.aceptar");
    idle(app, 5);
}

fn small_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    check(c, "A 1366 × 768 los proveedores y el comparativo y la lista enseñan sus botones y sus datos", noted());
    let ok = fits(ctx, &["renglones.agregar", "renglones.precio.0", "renglones.descripcion.2", "renglones.aceptar"]);
    check(c, "A 1366 × 768 la captura de renglones cabe con sus botones", ok);
    app.views.purchasing.dialog = None;
}

static STARTED: Mutex<Option<std::time::Instant>> = Mutex::new(None);

/// Mil recursos, veinte proveedores y cien cotizaciones de cien renglones.
fn many(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    let mut doc = neodapus_app::demo::demo_document();
    let costing = neodapus_calc::costing(doc.info.rounding.strategy);
    let date = chrono::NaiveDate::from_ymd_opt(2026, 12, 1).expect("fecha");
    let cat = &mut doc.catalog;
    let ids: Vec<_> = (0..1000)
        .map(|i| {
            let uid = format!("00000000-0000-4000-9000-{i:012x}");
            let mut r = Resource::new(uid, ResourceKind::Material, format!("Z-{i:04}"), format!("Material {i}"), "pza");
            r.price = Some(CapturedPrice { national: Some(Money(Decimal::from(i + 1))), foreign: None, date });
            cat.create_resource(r, chrono::Utc::now(), costing).expect("material")
        })
        .collect();
    let suppliers: Vec<_> = (0..20)
        .map(|i| cat.add_supplier(neodapus_domain::Supplier::new(format!("Proveedor {i:02}"))).expect("proveedor"))
        .collect();
    for i in 0..100_usize {
        let q = Quote {
            id: 0,
            supplier: suppliers[i % 20],
            date,
            valid_until: None,
            folio: format!("F-{i}"),
            currency: CostPart::National,
            default_tax_mode: TaxMode::Without,
            default_tax_rate: None,
            voided: false,
            notes: String::new(),
        };
        let lines = (0..100)
            .map(|k| {
                let price = Money(Decimal::from((i * 31 + k * 17) % 977 + 1));
                neodapus_domain::QuoteLine {
                    id: 0,
                    quote: 0,
                    resource: ids[(i * 37 + k * 7) % 1000],
                    sort_index: 0,
                    supplier_description: String::new(),
                    quoted_unit: "pza".into(),
                    original_price: price,
                    tax_mode: TaxMode::Without,
                    tax_rate: None,
                    unit_factor: Decimal::ONE,
                    net_price: Some(price),
                    comparable_price: Some(price),
                }
            })
            .collect();
        cat.add_quote(q, lines).expect("cotización");
    }
    app.dispatch(ctx, Action::Save);
    app.dispatch(ctx, Action::CloseProject);
    let file = paths().0.join(ext("Muchas cotizaciones"));
    app.store.save(&file, &doc).expect("obra de la prueba");
    app.dispatch(ctx, Action::OpenPath(file));
    app.dispatch(ctx, Action::OpenView(ViewId::Suppliers));
    idle(app, 5);
    for view in [ViewId::Suppliers, ViewId::Quotes, ViewId::QuoteComparison] {
        app.injected.push_back(Injected::Call(match view {
            ViewId::Suppliers => |app, ctx| app.dispatch(ctx, Action::OpenView(ViewId::Suppliers)),
            ViewId::Quotes => |app, ctx| app.dispatch(ctx, Action::OpenView(ViewId::Quotes)),
            _ => |app, ctx| app.dispatch(ctx, Action::OpenView(ViewId::QuoteComparison)),
        }));
        idle(app, 5);
        app.injected.push_back(Injected::Call(|_, _| {
            *STARTED.lock().expect("estado de la prueba") = Some(std::time::Instant::now());
        }));
        for _ in 0..5 {
            push(app, key(Key::ArrowDown, Modifiers::NONE));
        }
        app.injected.push_back(Injected::Call(|app, _| {
            let took = STARTED.lock().expect("estado de la prueba").expect("empezó").elapsed();
            let view = app.active_view().map(|v| v.title()).unwrap_or_default();
            tracing::info!("diez mil renglones, {view}: 25 cuadros en {} ms", took.as_millis());
        }));
    }
}

fn many_check(app: &mut NeoApp, _ctx: &egui::Context, c: &mut C) {
    let p = &app.views.purchasing;
    let (moved, builds) = (p.suppliers.selected.is_some() && p.quotes.selected.is_some(), p.comparison.builds);
    check(c, "Con 10 000 renglones las flechas recorren las tres listas", moved && p.comparison.active.is_some());
    check(c, "Con 10 000 renglones el comparativo se calcula una vez y no en cada cuadro", builds == 1);
}

/// Un precio aplicado y guardado después de cambiar la unidad ya no se quita con Ctrl+Z:
/// la barra de estado tiene que decirlo, no solo «Deshacer».
fn undo_kept(app: &mut NeoApp, ctx: &egui::Context, _c: &mut C) {
    let today = chrono::Local::now().date_naive();
    let (at, code) = (chrono::Utc::now(), "MAT-001");
    let Some(id) = material(app, code).map(|r| r.id) else { return note(false) };
    let unit = catalog(app).and_then(|c| {
        neodapus_app::resources::set_cell(c, id, neodapus_app::resources::CellField::Unit, "saco", at, today).ok()?
    });
    let supplier = catalog(app).and_then(|c| c.suppliers.all().first().map(|s| s.id));
    let (Some(unit), Some(supplier)) = (unit, supplier) else { return note(false) };
    let done = app.try_execute(unit).and_then(|_| app.try_execute(one_line(supplier, today, "S-1", id, 210, "saco")));
    let Some(line) = done.ok().and_then(|e| Some(catalog(app)?.lines_of(e.quote?).first()?.id)) else {
        return note(false);
    };
    let Some(doc) = app.session.as_ref().map(|s| s.doc()) else { return note(false) };
    let rows = neodapus_app::quotes::preview_apply(doc, &[(line, None)], today);
    let items = rows.iter().filter_map(|r| r.item(true)).collect();
    let applied = app.try_execute(Command::ApplyQuotes { items, today, at }).is_ok();
    note(applied && price(app, code).and_then(|p| p.national) == Some(Money(Decimal::from(210))));
    app.dispatch(ctx, Action::OpenView(ListPlace::Catalog(ResourceKind::Material).view()));
    app.dispatch(ctx, Action::Save);
    idle(app, 5);
    undo_once(app);
}

fn undo_kept_check(app: &mut NeoApp, ctx: &egui::Context, c: &mut C) {
    let kept = price(app, "MAT-001").and_then(|p| p.national) == Some(Money(Decimal::from(210)));
    let said = app.log.last().is_some_and(|m| {
        m.level == neodapus_app::MessageLevel::Warning && m.text.contains("conserva su precio de hoy")
    });
    check(c, "Deshacer: si un precio guardado se queda, la barra de estado lo dice", noted() && kept && said);
    app.dispatch(ctx, Action::Save);
}
