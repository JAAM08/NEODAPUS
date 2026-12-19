//! Obras en carpetas: búsqueda de obras y respaldo de varias a la vez.

use std::path::{Path, PathBuf};

use neodapus_calc::BudgetTotals;
use neodapus_domain::Money;

use crate::PROJECT_FILE_EXTENSION;
use crate::ports::ProjectStore;
use crate::search::matches;

/// Datos de una obra encontrada en una carpeta.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProjectSummary {
    pub path: PathBuf,
    pub code: String,
    pub name: String,
    pub client: String,
    pub city: String,
    pub direct_cost: Money,
    pub concepts: usize,
    pub versions: usize,
    pub is_demo: bool,
}

/// Archivo que no se pudo leer, con el motivo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unreadable {
    pub path: PathBuf,
    pub reason: String,
}

/// Resultado de buscar obras.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FolderScan {
    pub found: Vec<ProjectSummary>,
    pub unreadable: Vec<Unreadable>,
    /// Se detuvo al llegar al máximo de archivos.
    pub truncated: bool,
}

/// Máximo de archivos que se revisan en una búsqueda.
pub const MAX_SCAN_FILES: usize = 500;
/// Profundidad máxima de subcarpetas.
pub const MAX_SCAN_DEPTH: usize = 6;

fn is_project_file(p: &Path) -> bool {
    p.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case(PROJECT_FILE_EXTENSION))
}

/// Archivos de obra en una carpeta (y sus subcarpetas si `recursive`),
/// ordenados por ruta.
pub fn project_files(dir: &Path, recursive: bool) -> Result<(Vec<PathBuf>, bool), String> {
    if !dir.is_dir() {
        return Err(format!("«{}» no es una carpeta", dir.display()));
    }
    let mut out = Vec::new();
    let mut stack = vec![(dir.to_path_buf(), 0usize)];
    let mut truncated = false;
    while let Some((d, depth)) = stack.pop() {
        let entries = match std::fs::read_dir(&d) {
            Ok(e) => e,
            Err(e) if d == dir => return Err(format!("no se pudo leer la carpeta: {e}")),
            Err(_) => continue,
        };
        let mut sub = Vec::new();
        for e in entries.flatten() {
            let p = e.path();
            let Ok(ft) = e.file_type() else { continue };
            if ft.is_dir() {
                if recursive && depth < MAX_SCAN_DEPTH {
                    sub.push((p, depth + 1));
                }
            } else if ft.is_file() && is_project_file(&p) {
                if out.len() >= MAX_SCAN_FILES {
                    truncated = true;
                    break;
                }
                out.push(p);
            }
        }
        if truncated {
            break;
        }
        stack.extend(sub);
    }
    out.sort();
    Ok((out, truncated))
}

/// Busca obras en una carpeta. Con `query`, solo las que coinciden por nombre,
/// clave, cliente o ciudad.
pub fn scan_folder(store: &dyn ProjectStore, dir: &Path, recursive: bool, query: &str) -> Result<FolderScan, String> {
    let (files, truncated) = project_files(dir, recursive)?;
    let mut scan = FolderScan { truncated, ..Default::default() };
    for path in files {
        match store.load(&path) {
            Ok(doc) => {
                let i = &doc.info;
                let hay = format!("{} {} {} {} {}", i.code, i.name, i.client.name, i.city, path.display());
                if !query.trim().is_empty() && !matches(query, &hay) {
                    continue;
                }
                let totals = BudgetTotals::compute(&doc.budget, &i.rounding);
                scan.found.push(ProjectSummary {
                    path,
                    code: i.code.clone(),
                    name: i.name.clone(),
                    client: i.client.name.clone(),
                    city: i.city.clone(),
                    direct_cost: totals.direct_cost,
                    concepts: totals.concept_count,
                    versions: doc.versions.len(),
                    is_demo: i.is_demo,
                });
            }
            Err(e) => scan.unreadable.push(Unreadable { path, reason: e.0 }),
        }
    }
    Ok(scan)
}

/// Nombre del respaldo de una obra en `dest`: `<nombre> respaldo <marca>.neodapus`,
/// sin sobrescribir uno existente.
pub fn backup_path(source: &Path, dest: &Path, stamp: &str) -> PathBuf {
    let stem = source.file_stem().and_then(|s| s.to_str()).unwrap_or("obra");
    let mut candidate = dest.join(format!("{stem} respaldo {stamp}.{PROJECT_FILE_EXTENSION}"));
    let mut n = 2;
    while candidate.exists() {
        candidate = dest.join(format!("{stem} respaldo {stamp} ({n}).{PROJECT_FILE_EXTENSION}"));
        n += 1;
    }
    candidate
}

/// Resultado del respaldo de una obra.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackupOutcome {
    pub source: PathBuf,
    pub result: Result<PathBuf, String>,
}

/// Respalda varias obras en una carpeta. Cada copia se verifica abriéndola;
/// una falla no detiene las demás.
pub fn backup_many(store: &dyn ProjectStore, sources: &[PathBuf], dest: &Path, stamp: &str) -> Vec<BackupOutcome> {
    if !dest.is_dir() {
        return sources
            .iter()
            .map(|s| BackupOutcome {
                source: s.clone(),
                result: Err(format!("«{}» no es una carpeta", dest.display())),
            })
            .collect();
    }
    sources
        .iter()
        .map(|s| {
            let target = backup_path(s, dest, stamp);
            let result = store
                .backup(s, &target)
                .and_then(|()| store.load(&target).map(|_| ()))
                .map(|()| target.clone())
                .map_err(|e| {
                    let _ = std::fs::remove_file(&target);
                    e.0
                });
            BackupOutcome { source: s.clone(), result }
        })
        .collect()
}
