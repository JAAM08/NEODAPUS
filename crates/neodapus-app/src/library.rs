//! Obras en carpetas: búsqueda de obras y respaldo de varias a la vez.

use std::path::{Path, PathBuf};

use neodapus_calc::BudgetTotals;
use neodapus_domain::{Money, RoundingStrategy};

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
    /// Criterio de redondeo de la obra, para mostrar su costo directo.
    pub rounding: RoundingStrategy,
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
        match store.peek(&path) {
            Ok(doc) => {
                let i = doc.info();
                let hay = format!("{} {} {} {} {}", i.code, i.name, i.client.name, i.city, path.display());
                if !query.trim().is_empty() && !matches(query, &hay) {
                    continue;
                }
                let totals = BudgetTotals::compute(doc.budget(), &i.rounding);
                scan.found.push(ProjectSummary {
                    path,
                    code: i.code.clone(),
                    name: i.name.clone(),
                    client: i.client.name.clone(),
                    city: i.city.clone(),
                    direct_cost: totals.direct_cost,
                    rounding: i.rounding.strategy,
                    concepts: totals.concept_count,
                    versions: doc.versions().len(),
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
                .and_then(|()| store.peek(&target).map(|_| ()))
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

/// Límites al leer un respaldo `.zip` (protegen contra archivos manipulados).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZipLimits {
    /// Bytes máximos de una obra, contados al extraer (no solo los que dice el `.zip`).
    pub entry_bytes: u64,
    /// Bytes máximos de todas las obras juntas.
    pub total_bytes: u64,
    /// Obras máximas en un `.zip`.
    pub entries: usize,
}

/// Máximo que se extrae de una obra de un `.zip` de respaldo.
pub const MAX_ZIP_ENTRY_BYTES: u64 = 2 * 1024 * 1024 * 1024;

impl Default for ZipLimits {
    fn default() -> Self {
        Self { entry_bytes: MAX_ZIP_ENTRY_BYTES, total_bytes: 4 * MAX_ZIP_ENTRY_BYTES, entries: MAX_SCAN_FILES }
    }
}

/// Nombre de una obra dentro del `.zip` a partir de su archivo: el nombre del
/// archivo sin carpeta, con los caracteres que no valen en Windows cambiados
/// por «_» (así siempre cumple el contrato de [`check_entry_name`]).
fn entry_name_for(source: &Path) -> String {
    let stem = source.file_stem().and_then(|x| x.to_str()).unwrap_or("obra");
    let clean: String =
        stem.chars()
            .map(|c| {
                if c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
                    '_'
                } else {
                    c
                }
            })
            .collect();
    let clean = clean.trim_matches(|c: char| c == '.' || c.is_whitespace());
    let stem = if clean.is_empty() { "obra" } else { clean };
    format!("{stem}.{PROJECT_FILE_EXTENSION}")
}

/// Contrato del respaldo `.zip` (bitácora D-044): cada entrada es una obra con
/// nombre simple. Rechaza carpetas, rutas (`/` o `\`), `..`, unidades de
/// Windows, caracteres no válidos en Windows y lo que no termine en
/// `.neodapus`.
pub fn check_entry_name(raw: &str) -> Result<(), String> {
    let bad = |why: &str| Err(format!("la entrada «{}» {why}", raw.chars().take(80).collect::<String>()));
    if raw.is_empty() {
        return bad("no tiene nombre");
    }
    if raw.contains('/') || raw.contains('\\') {
        return bad("trae carpeta o ruta; solo se aceptan obras con nombre simple");
    }
    if raw == "." || raw == ".." {
        return bad("no es un nombre de archivo");
    }
    if raw.chars().any(|c| c.is_control() || matches!(c, ':' | '*' | '?' | '"' | '<' | '>' | '|')) {
        return bad("tiene caracteres que no valen en un nombre de archivo");
    }
    let path = Path::new(raw);
    if !is_project_file(path) {
        return bad("no es una obra de NEODAPUS");
    }
    if path.file_stem().and_then(|s| s.to_str()).is_none_or(|s| s.trim().is_empty() || s.ends_with('.')) {
        return bad("no tiene un nombre válido");
    }
    Ok(())
}

/// Respalda varias obras en un solo archivo `.zip` (como lo guarda Windows al
/// «enviar a carpeta comprimida»). Cada obra se copia con la API de respaldo
/// de SQLite, el `.zip` se arma en una carpeta temporal y se comprueba
/// **leyéndolo** con las mismas reglas de la restauración. Solo si todo pasa
/// se coloca en el destino (sin sobrescribir); si algo falla, en el destino
/// no queda nada.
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
    // 1. Copias verificadas en la carpeta temporal. Dos obras con el mismo
    //    nombre (de carpetas distintas) se distinguen con «(2)»; la
    //    comparación no distingue mayúsculas, como Windows.
    let mut outcomes = Vec::new();
    let mut names: Vec<String> = Vec::new();
    for s in sources {
        let base = entry_name_for(s);
        let stem = base.trim_end_matches(&format!(".{PROJECT_FILE_EXTENSION}")).to_string();
        let mut name = base;
        let mut n = 2;
        while names.iter().any(|x| x.to_lowercase() == name.to_lowercase()) {
            name = format!("{stem} ({n}).{PROJECT_FILE_EXTENSION}");
            n += 1;
        }
        let copy = work.path.join(&name);
        let result = store.backup(s, &copy).and_then(|()| store.peek(&copy).map(|_| ())).map_err(|e| e.0);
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
    // 2. Escribir el .zip en la carpeta temporal.
    let staged = work.path.join("respaldo.zip");
    if let Err(e) = write_zip(&staged, &work.path, &names) {
        return fail_all(format!("no se pudo escribir el .zip: {e}"));
    }
    // 3. Comprobar leyendo el .zip, con las reglas de la restauración.
    let check = TempDir::new(parent).map_err(|e| e.to_string()).and_then(|t| {
        let read = read_backup_zip(&staged, &t.path, ZipLimits::default())?;
        for name in &names {
            let Some((_, path)) = read.iter().find(|(n, _)| n == name) else {
                return Err(format!("falta «{name}» dentro del .zip"));
            };
            store.peek(path).map_err(|e| format!("«{name}» no abre desde el .zip: {}", e.0))?;
        }
        if read.len() != names.len() {
            return Err("el .zip tiene entradas de más".into());
        }
        Ok(())
    });
    if let Err(e) = check {
        return fail_all(format!("el .zip no pasó la comprobación: {e}"));
    }
    // 4. Colocarlo en el destino sin sobrescribir.
    if let Err(e) = place_new(&staged, zip_path) {
        return fail_all(format!("no se pudo guardar «{}»: {e}", zip_path.display()));
    }
    ZipBackup { zip: Some(zip_path.to_path_buf()), outcomes }
}

fn write_zip(zip_path: &Path, dir: &Path, names: &[String]) -> Result<(), String> {
    use std::io::Write;
    let file = std::fs::File::create_new(zip_path).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipWriter::new(file);
    let opts =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated).large_file(true);
    for name in names {
        let bytes = std::fs::read(dir.join(name)).map_err(|e| e.to_string())?;
        zip.start_file(name.as_str(), opts).map_err(|e| e.to_string())?;
        zip.write_all(&bytes).map_err(|e| e.to_string())?;
    }
    let mut file = zip.finish().map_err(|e| e.to_string())?;
    file.flush().map_err(|e| e.to_string())?;
    file.sync_all().map_err(|e| e.to_string())
}

/// Copia `from` a `to` solo si `to` no existe (creación exclusiva: nunca
/// sobrescribe, ni siquiera si otro programa lo crea al mismo tiempo).
fn place_new(from: &Path, to: &Path) -> std::io::Result<()> {
    use std::io::Write;
    let mut src = std::fs::File::open(from)?;
    let mut dst = std::fs::File::create_new(to)?;
    let copied = std::io::copy(&mut src, &mut dst).and_then(|_| dst.flush()).and_then(|()| dst.sync_all());
    if let Err(e) = copied {
        drop(dst);
        let _ = std::fs::remove_file(to);
        return Err(e);
    }
    Ok(())
}

/// Lee un respaldo `.zip` completo hacia `dir` (una carpeta vacía): primero
/// revisa todas las entradas (nombres según el contrato, sin duplicados
/// aunque difieran en mayúsculas, sin cifrar, tamaños declarados) y después
/// extrae contando los bytes reales. Devuelve `(nombre, ruta)` por obra.
/// Cualquier problema hace fallar todo.
fn read_backup_zip(zip_path: &Path, dir: &Path, limits: ZipLimits) -> Result<Vec<(String, PathBuf)>, String> {
    let file = std::fs::File::open(zip_path).map_err(|e| format!("no se pudo abrir el .zip: {e}"))?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("el .zip está dañado: {e}"))?;
    if archive.is_empty() {
        return Err("el .zip no contiene obras de NEODAPUS".into());
    }
    if archive.len() > limits.entries {
        return Err(format!("el .zip tiene más de {} obras", limits.entries));
    }
    // 1. Revisar todas las entradas antes de extraer nada.
    let mut names: Vec<String> = Vec::new();
    let mut declared_total: u64 = 0;
    for i in 0..archive.len() {
        let entry = archive.by_index_raw(i).map_err(|e| format!("el .zip está dañado: {e}"))?;
        // El nombre ya decodificado (UTF-8, o CP437 en .zip antiguos de Windows).
        let raw = entry.name().to_string();
        let raw = raw.as_str();
        if entry.is_dir() {
            return Err(format!("la entrada «{raw}» es una carpeta; solo se aceptan obras con nombre simple"));
        }
        check_entry_name(raw)?;
        if entry.encrypted() {
            return Err(format!("«{raw}» está cifrada"));
        }
        if names.iter().any(|n| n.to_lowercase() == raw.to_lowercase()) {
            return Err(format!("«{raw}» está repetida en el .zip"));
        }
        if entry.size() > limits.entry_bytes {
            return Err(format!("«{raw}» es demasiado grande"));
        }
        declared_total = declared_total.saturating_add(entry.size());
        if declared_total > limits.total_bytes {
            return Err("las obras del .zip suman más de lo permitido".into());
        }
        names.push(raw.to_string());
    }
    // 2. Extraer contando los bytes reales (un .zip puede mentir en su índice);
    //    el lector comprueba el CRC de cada entrada al terminarla.
    let mut out = Vec::new();
    let mut total: u64 = 0;
    for (i, name) in names.into_iter().enumerate() {
        let mut entry = archive.by_index(i).map_err(|e| format!("el .zip está dañado: {e}"))?;
        let target = dir.join(&name);
        let mut f = std::fs::File::create_new(&target).map_err(|e| format!("no se pudo extraer «{name}»: {e}"))?;
        let mut limited = std::io::Read::take(&mut entry, limits.entry_bytes + 1);
        let written =
            std::io::copy(&mut limited, &mut f).map_err(|e| format!("«{name}» está dañada en el .zip: {e}"))?;
        if written > limits.entry_bytes {
            return Err(format!("«{name}» es demasiado grande"));
        }
        if written != entry.size() {
            return Err(format!("«{name}» no tiene el tamaño que dice el .zip"));
        }
        total = total.saturating_add(written);
        if total > limits.total_bytes {
            return Err("las obras del .zip suman más de lo permitido".into());
        }
        out.push((name, target));
    }
    Ok(out)
}

/// Extrae las obras de un respaldo `.zip` a `dest` con las reglas del
/// contrato (ver [`restore_zip`], que además comprueba que abran). `dest`
/// debe existir; nada se sobrescribe: si ya hay un archivo con ese nombre se
/// agrega «(2)». Si algo falla no queda ningún archivo nuevo en `dest`.
pub fn extract_zip(zip_path: &Path, dest: &Path) -> Result<Vec<PathBuf>, String> {
    restore_with(None, zip_path, dest, ZipLimits::default())
}

/// Restaura un respaldo `.zip` como una sola operación: revisa el `.zip`,
/// extrae todo a una carpeta temporal, comprueba que **todas** las obras
/// abran y solo entonces las coloca en `dest` (sin sobrescribir; un nombre
/// ocupado recibe «(2)»). Si algo falla, `dest` queda como estaba.
pub fn restore_zip(store: &dyn ProjectStore, zip_path: &Path, dest: &Path) -> Result<Vec<BackupOutcome>, String> {
    restore_zip_with(store, zip_path, dest, ZipLimits::default())
}

/// [`restore_zip`] con límites propios (las pruebas usan límites pequeños).
pub fn restore_zip_with(
    store: &dyn ProjectStore,
    zip_path: &Path,
    dest: &Path,
    limits: ZipLimits,
) -> Result<Vec<BackupOutcome>, String> {
    let placed = restore_with(Some(store), zip_path, dest, limits)?;
    Ok(placed.into_iter().map(|p| BackupOutcome { source: zip_path.to_path_buf(), result: Ok(p) }).collect())
}

fn restore_with(
    store: Option<&dyn ProjectStore>,
    zip_path: &Path,
    dest: &Path,
    limits: ZipLimits,
) -> Result<Vec<PathBuf>, String> {
    if !dest.is_dir() {
        return Err(format!("«{}» no es una carpeta", dest.display()));
    }
    let work = TempDir::new(dest).map_err(|e| format!("no se pudo crear la carpeta temporal: {e}"))?;
    let read = read_backup_zip(zip_path, &work.path, limits)?;
    if let Some(store) = store {
        for (name, path) in &read {
            store.peek(path).map_err(|e| format!("«{name}» no abre: {}", e.0))?;
        }
    }
    // Colocar todo; si una falla, se quitan las ya colocadas.
    let mut placed: Vec<PathBuf> = Vec::new();
    for (name, path) in &read {
        let stem = Path::new(name).file_stem().and_then(|s| s.to_str()).unwrap_or("obra");
        let mut result = Err(std::io::Error::other("sin intentar"));
        for n in 1..=1000 {
            let target =
                if n == 1 { dest.join(name) } else { dest.join(format!("{stem} ({n}).{PROJECT_FILE_EXTENSION}")) };
            result = place_new(path, &target).map(|()| target);
            match &result {
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                _ => break,
            }
        }
        match result {
            Ok(target) => placed.push(target),
            Err(e) => {
                for p in &placed {
                    let _ = std::fs::remove_file(p);
                }
                return Err(format!("no se pudo restaurar «{name}»: {e}"));
            }
        }
    }
    Ok(placed)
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
