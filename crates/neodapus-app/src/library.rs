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

/// Nombre del archivo `.zip` para un respaldo de varias obras.
pub fn zip_backup_path(dest: &Path, stamp: &str) -> PathBuf {
    let mut candidate = dest.join(format!("Respaldo de obras {stamp}.zip"));
    let mut n = 2;
    while candidate.exists() {
        candidate = dest.join(format!("Respaldo de obras {stamp} ({n}).zip"));
        n += 1;
    }
    candidate
}

/// Resultado de un respaldo comprimido.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZipBackup {
    /// Archivo `.zip` creado, si alguna obra quedó dentro.
    pub zip: Option<PathBuf>,
    /// Una entrada por obra pedida; `Ok` lleva el nombre dentro del `.zip`.
    pub outcomes: Vec<BackupOutcome>,
}

/// Respalda varias obras en un solo archivo `.zip` (como lo guarda Windows al
/// «enviar a carpeta comprimida»). Cada obra se copia con la API de respaldo
/// de SQLite, se mete al `.zip` y al final se comprueba **leyendo el `.zip`**:
/// cada obra se extrae a una carpeta temporal y se abre. Si la comprobación
/// falla, el `.zip` se borra y todas las obras se reportan con el motivo.
pub fn backup_many_zip(store: &dyn ProjectStore, sources: &[PathBuf], zip_path: &Path) -> ZipBackup {
    let fail_all = |why: String| ZipBackup {
        zip: None,
        outcomes: sources.iter().map(|s| BackupOutcome { source: s.clone(), result: Err(why.clone()) }).collect(),
    };
    if zip_path.exists() {
        return fail_all(format!("ya existe «{}»", zip_path.display()));
    }
    let Some(parent) = zip_path.parent().filter(|p| p.is_dir()) else {
        return fail_all(format!("«{}» no está en una carpeta existente", zip_path.display()));
    };
    let work = match TempDir::new(parent) {
        Ok(w) => w,
        Err(e) => return fail_all(format!("no se pudo crear la carpeta temporal: {e}")),
    };
    // 1. Copias verificadas en la carpeta temporal.
    let mut outcomes = Vec::new();
    let mut names: Vec<String> = Vec::new();
    for s in sources {
        let stem = s.file_stem().and_then(|x| x.to_str()).unwrap_or("obra").to_string();
        let mut name = format!("{stem}.{PROJECT_FILE_EXTENSION}");
        let mut n = 2;
        while names.contains(&name) {
            name = format!("{stem} ({n}).{PROJECT_FILE_EXTENSION}");
            n += 1;
        }
        let copy = work.path.join(&name);
        let result = store.backup(s, &copy).and_then(|()| store.load(&copy).map(|_| ())).map_err(|e| e.0);
        match result {
            Ok(()) => {
                names.push(name.clone());
                outcomes.push(BackupOutcome { source: s.clone(), result: Ok(PathBuf::from(name)) });
            }
            Err(e) => outcomes.push(BackupOutcome { source: s.clone(), result: Err(e) }),
        }
    }
    if names.is_empty() {
        return ZipBackup { zip: None, outcomes };
    }
    // 2. Escribir el .zip.
    if let Err(e) = write_zip(zip_path, &work.path, &names) {
        let _ = std::fs::remove_file(zip_path);
        return fail_all(format!("no se pudo escribir el .zip: {e}"));
    }
    // 3. Comprobar leyendo el .zip.
    let check = TempDir::new(parent).map_err(|e| e.to_string()).and_then(|t| {
        let extracted = extract_zip(zip_path, &t.path)?;
        for name in &names {
            if !extracted.iter().any(|p| p.file_name().and_then(|f| f.to_str()) == Some(name.as_str())) {
                return Err(format!("falta «{name}» dentro del .zip"));
            }
            store.load(&t.path.join(name)).map_err(|e| format!("«{name}» no abre desde el .zip: {}", e.0))?;
        }
        Ok(())
    });
    if let Err(e) = check {
        let _ = std::fs::remove_file(zip_path);
        return fail_all(format!("el .zip no pasó la comprobación: {e}"));
    }
    ZipBackup { zip: Some(zip_path.to_path_buf()), outcomes }
}

fn write_zip(zip_path: &Path, dir: &Path, names: &[String]) -> Result<(), String> {
    use std::io::Write;
    let file = std::fs::File::create(zip_path).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipWriter::new(file);
    let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for name in names {
        let bytes = std::fs::read(dir.join(name)).map_err(|e| e.to_string())?;
        zip.start_file(name.as_str(), opts).map_err(|e| e.to_string())?;
        zip.write_all(&bytes).map_err(|e| e.to_string())?;
    }
    let mut file = zip.finish().map_err(|e| e.to_string())?;
    file.flush().map_err(|e| e.to_string())?;
    file.sync_all().map_err(|e| e.to_string())
}

/// Máximo que se extrae de un `.zip` de respaldo (por obra): protege contra
/// archivos comprimidos que dicen ser enormes.
pub const MAX_ZIP_ENTRY_BYTES: u64 = 2 * 1024 * 1024 * 1024;

/// Extrae las obras (`.neodapus`) de un `.zip` a `dest`. Solo toma nombres de
/// archivo simples (sin carpetas ni `..`), para que un `.zip` ajeno no pueda
/// escribir fuera de `dest`. No sobrescribe: si ya existe, agrega «(2)».
pub fn extract_zip(zip_path: &Path, dest: &Path) -> Result<Vec<PathBuf>, String> {
    let file = std::fs::File::open(zip_path).map_err(|e| format!("no se pudo abrir el .zip: {e}"))?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("el .zip está dañado: {e}"))?;
    let mut out = Vec::new();
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| format!("el .zip está dañado: {e}"))?;
        if entry.is_dir() {
            continue;
        }
        let raw = entry.name().replace('\\', "/");
        let Some(name) = raw.rsplit('/').next().filter(|n| !n.is_empty() && *n != "." && *n != "..") else {
            continue;
        };
        if !is_project_file(Path::new(name)) {
            continue;
        }
        if entry.size() > MAX_ZIP_ENTRY_BYTES {
            return Err(format!("«{name}» es demasiado grande"));
        }
        let path = Path::new(name);
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("obra");
        let mut target = dest.join(name);
        let mut n = 2;
        while target.exists() {
            target = dest.join(format!("{stem} ({n}).{PROJECT_FILE_EXTENSION}"));
            n += 1;
        }
        let mut f = std::fs::File::create(&target).map_err(|e| format!("no se pudo escribir «{name}»: {e}"))?;
        let mut limited = std::io::Read::take(&mut entry, MAX_ZIP_ENTRY_BYTES);
        std::io::copy(&mut limited, &mut f).map_err(|e| format!("no se pudo extraer «{name}»: {e}"))?;
        out.push(target);
    }
    if out.is_empty() {
        return Err("el .zip no contiene obras de NEODAPUS".into());
    }
    Ok(out)
}

/// Restaura un respaldo `.zip`: extrae sus obras a `dest` y comprueba que
/// cada una abra. Las que no abren se borran y se reportan.
pub fn restore_zip(store: &dyn ProjectStore, zip_path: &Path, dest: &Path) -> Result<Vec<BackupOutcome>, String> {
    if !dest.is_dir() {
        return Err(format!("«{}» no es una carpeta", dest.display()));
    }
    let files = extract_zip(zip_path, dest)?;
    Ok(files
        .into_iter()
        .map(|p| {
            let result = store.load(&p).map(|_| p.clone()).map_err(|e| {
                let _ = std::fs::remove_file(&p);
                e.0
            });
            BackupOutcome { source: zip_path.to_path_buf(), result }
        })
        .collect())
}

/// Carpeta temporal junto al destino que se borra al terminar.
struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(parent: &Path) -> std::io::Result<Self> {
        let nanos =
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        let path = parent.join(format!(".neodapus-tmp-{}-{nanos}", std::process::id()));
        std::fs::create_dir(&path)?;
        Ok(Self { path })
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}
