//! Punto de entrada de la aplicación de escritorio.
//!
//! Uso: `neodapus [archivo.neodapus] [--demo] [--reset-layout] [--screenshot <carpeta>] [--prueba-de-uso <carpeta>] [--medir-duplicados <carpeta>] [--medir-documentos <carpeta>] [--medir-campos <carpeta>] [--medir-busqueda <carpeta>]`

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod actions;
mod app;
mod books;
mod dialogs;
mod documents;
mod drafts;
mod icons;
mod libraries;
mod measure;
mod measure_documents;
mod measure_fields;
mod measure_search;
mod screenshot;
mod script;
mod shell;
mod state;
mod tasks;
mod theme;
mod usage;
mod views;
mod widgets;

use std::path::PathBuf;

use app::{NeoApp, StartupOptions};
use neodapus_app::{APP_DISPLAY_NAME, APP_TECHNICAL_NAME};

fn parse_args() -> Result<StartupOptions, String> {
    let mut opts = StartupOptions::default();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--demo" => opts.demo = true,
            "--reset-layout" => opts.reset_layout = true,
            "--screenshot" => {
                let dir = args.next().ok_or("--screenshot requiere una carpeta")?;
                opts.screenshot_dir = Some(PathBuf::from(dir));
            }
            "--prueba-de-uso" => {
                let dir = args.next().ok_or("--prueba-de-uso requiere una carpeta")?;
                opts.screenshot_dir = Some(PathBuf::from(dir));
                opts.usage_test = true;
            }
            "--medir-duplicados" => {
                let dir = args.next().ok_or("--medir-duplicados requiere una carpeta")?;
                opts.measure_dir = Some(PathBuf::from(dir));
            }
            "--medir-campos" => {
                let dir = args.next().ok_or("--medir-campos requiere una carpeta")?;
                opts.measure_dir = Some(PathBuf::from(dir));
                opts.measure_fields = true;
            }
            "--medir-busqueda" => {
                let dir = args.next().ok_or("--medir-busqueda requiere una carpeta")?;
                opts.measure_dir = Some(PathBuf::from(dir));
                opts.measure_search = true;
            }
            "--medir-documentos" => {
                let dir = args.next().ok_or("--medir-documentos requiere una carpeta")?;
                opts.measure_dir = Some(PathBuf::from(dir));
                opts.measure_documents = true;
            }
            "-h" | "--help" => {
                println!(
                    "{APP_DISPLAY_NAME} — uso: {APP_TECHNICAL_NAME} [archivo] [--demo] [--reset-layout] [--screenshot <carpeta>] [--prueba-de-uso <carpeta>] [--medir-duplicados <carpeta>] [--medir-documentos <carpeta>] [--medir-campos <carpeta>] [--medir-busqueda <carpeta>]"
                );
                std::process::exit(0);
            }
            other if other.starts_with('-') => return Err(format!("opción desconocida: {other}")),
            path => opts.open = Some(PathBuf::from(path)),
        }
    }
    Ok(opts)
}

fn main() -> eframe::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "warn,neodapus=info".into()),
        )
        .with_target(false)
        .init();

    let opts = match parse_args() {
        Ok(o) => o,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    };
    if let Some(dir) = opts.screenshot_dir.as_ref().or(opts.measure_dir.as_ref())
        && let Err(e) = std::fs::create_dir_all(dir)
    {
        eprintln!("no se pudo crear {}: {e}", dir.display());
        std::process::exit(2);
    }

    let native = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(APP_DISPLAY_NAME)
            .with_inner_size([1440.0, 860.0])
            .with_min_inner_size([960.0, 600.0]),
        persist_window: opts.screenshot_dir.is_none() && opts.measure_dir.is_none(),
        ..Default::default()
    };
    // Lo que haya quedado de otra vez: copias temporales de documentos y archivos a medias.
    neodapus_app::attachments::clean_leftovers();
    let screenshot = opts.screenshot_dir.is_some() || opts.measure_dir.is_some();
    let result =
        eframe::run_native(APP_TECHNICAL_NAME, native, Box::new(move |cc| Ok(Box::new(NeoApp::new(cc, opts)))));
    neodapus_app::attachments::close_workspace();
    // En el recorrido automático, el código de salida dice si pasó (lo usa la CI).
    if screenshot {
        match screenshot::OUTCOME.load(std::sync::atomic::Ordering::SeqCst) {
            1 => {}
            2 => {
                eprintln!("la prueba automática tuvo comprobaciones fallidas");
                std::process::exit(1);
            }
            _ => {
                eprintln!("la prueba automática no terminó");
                std::process::exit(1);
            }
        }
    }
    result
}
