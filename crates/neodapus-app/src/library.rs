//! Obras en carpetas: búsqueda de obras, y respaldo de varias obras y bibliotecas a la vez.

use std::path::{Path, PathBuf};

use neodapus_calc::BudgetTotals;
use neodapus_domain::{FileKind, Money, RoundingStrategy};

use crate::attachments::{Staged, place_file};
use crate::ports::{ArchiveStore, ProjectStore};
use crate::search::matches;
use crate::task::{CANCELED_TEXT, Control, CopyError, copy_watched};
use crate::{LIBRARY_FILE_EXTENSION, PROJECT_FILE_EXTENSION};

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
    kind_by_name(p) == Some(FileKind::Project)
}

/// Lo que dice ser un archivo por su extensión.
fn kind_by_name(p: &Path) -> Option<FileKind> {
    let ext = p.extension()?.to_str()?;
    [FileKind::Project, FileKind::Library].into_iter().find(|k| ext.eq_ignore_ascii_case(extension_of(*k)))
}

fn extension_of(kind: FileKind) -> &'static str {
    match kind {
        FileKind::Project => PROJECT_FILE_EXTENSION,
        FileKind::Library => LIBRARY_FILE_EXTENSION,
    }
}

fn is_a(kind: FileKind) -> &'static str {
    match kind {
        FileKind::Project => "una obra",
        FileKind::Library => "una biblioteca",
    }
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

/// Nombre del respaldo de una obra o biblioteca en `dest`: `<nombre> respaldo <marca>`, con
/// su extensión y sin sobrescribir uno existente.
fn backup_path(source: &Path, kind: FileKind, dest: &Path, stamp: &str) -> PathBuf {
    let stem = source.file_stem().and_then(|s| s.to_str()).unwrap_or("obra");
    let ext = extension_of(kind);
    let mut candidate = dest.join(format!("{stem} respaldo {stamp}.{ext}"));
    let mut n = 2;
    while candidate.exists() {
        candidate = dest.join(format!("{stem} respaldo {stamp} ({n}).{ext}"));
        n += 1;
    }
    candidate
}

/// Resultado del respaldo de una obra o biblioteca.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackupOutcome {
    pub source: PathBuf,
    pub result: Result<PathBuf, String>,
    /// Lo que conviene decir aunque se haya hecho: los documentos alterados.
    pub notices: Vec<String>,
}

impl BackupOutcome {
    fn new(source: &Path, result: Result<PathBuf, String>) -> Self {
        Self { source: source.to_path_buf(), result, notices: Vec::new() }
    }

    fn all(sources: &[PathBuf], why: &str) -> Vec<Self> {
        sources.iter().map(|s| Self::new(s, Err(why.to_string()))).collect()
    }
}

/// El aviso de los documentos que se respaldaron o restauraron con los bytes que tenían.
fn altered_notice(name: &str, altered: &[String]) -> Option<String> {
    (!altered.is_empty()).then(|| {
        format!("«{name}» lleva documentos alterados, con los bytes que tienen; no se abrirán: {}.", altered.join(", "))
    })
}

/// Qué es un archivo que se va a respaldar.
fn kind_of(store: &dyn ArchiveStore, path: &Path) -> Result<FileKind, String> {
    store.kind(path).map_err(|e| e.0)?.ok_or_else(|| "no es una obra ni una biblioteca de NEODAPUS".to_string())
}

/// Copia un archivo completo. Si no se pudo, busca si fue por uno de sus documentos, para
/// decir cuál.
fn copy_whole(
    store: &dyn ArchiveStore,
    source: &Path,
    to: &Path,
    kind: FileKind,
    control: &Control,
) -> Result<(), String> {
    store.copy(source, to, kind, control).map_err(|e| {
        if control.is_canceled() {
            return e.0;
        }
        store.check(source, kind, &Control::new()).err().unwrap_or(e).0
    })
}

/// Copia una obra o biblioteca en `dest`, comprobada con sus documentos: un respaldo o su
/// restauración. Sustituye lo que haya ahí, que el usuario ya confirmó, solo al terminar.
/// Devuelve lo que conviene avisar.
pub fn copy_archive(
    store: &dyn ArchiveStore,
    source: &Path,
    dest: &Path,
    control: &Control,
) -> Result<Vec<String>, String> {
    if crate::libraries::same_file(source, dest) {
        return Err("es el mismo archivo".into());
    }
    // Si es un acceso directo, el archivo es el otro, y ahí se arma el nuevo.
    let link = std::fs::symlink_metadata(dest).is_ok_and(|m| m.is_symlink());
    let real = std::fs::canonicalize(dest).ok().filter(|_| link);
    let target = real.unwrap_or_else(|| dest.to_path_buf());
    let dir = target.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let staged = Staged::new(dir);
    let kind = kind_of(store, source)?;
    copy_whole(store, source, staged.path(), kind, control)?;
    let altered = store.check(staged.path(), kind, control).map_err(|e| e.0)?;
    control.commit().map_err(|_| CANCELED_TEXT.to_string())?;
    store.place(staged.path(), &target, true).map_err(|e| format!("no se pudo escribir {}: {e}", dest.display()))?;
    let name = source.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    Ok(altered_notice(&name, &altered).into_iter().collect())
}

/// Respalda varias obras y bibliotecas en una carpeta. Cada copia se verifica abriéndola,
/// con sus documentos; una falla no detiene las demás.
pub fn backup_many(store: &dyn ArchiveStore, sources: &[PathBuf], dest: &Path, stamp: &str) -> Vec<BackupOutcome> {
    backup_many_watched(store, sources, dest, stamp, &Control::new())
}

/// [`backup_many`] con avance y cancelación. Al cancelar no queda ninguna copia.
pub fn backup_many_watched(
    store: &dyn ArchiveStore,
    sources: &[PathBuf],
    dest: &Path,
    stamp: &str,
    control: &Control,
) -> Vec<BackupOutcome> {
    if !dest.is_dir() {
        return BackupOutcome::all(sources, &format!("«{}» no es una carpeta", dest.display()));
    }
    let mut staged = Vec::new();
    for s in sources {
        let copy = Staged::new(dest);
        let made = kind_of(store, s).and_then(|kind| {
            copy_whole(store, s, copy.path(), kind, control)?;
            Ok((kind, store.check(copy.path(), kind, control).map_err(|e| e.0)?))
        });
        staged.push((s, copy, made));
    }
    if control.commit().is_err() {
        return BackupOutcome::all(sources, CANCELED_TEXT);
    }
    let mut out = Vec::new();
    for (s, copy, made) in staged {
        let (kind, altered) = match made {
            Ok(m) => m,
            Err(e) => {
                out.push(BackupOutcome::new(s, Err(e)));
                continue;
            }
        };
        let target = backup_path(s, kind, dest, stamp);
        let result = store.place(copy.path(), &target, false).map(|()| target).map_err(|e| e.to_string());
        let name = s.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let notices = altered_notice(&name, &altered).into_iter().collect();
        out.push(BackupOutcome { notices, ..BackupOutcome::new(s, result) });
    }
    out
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

/// Nombre de una obra o biblioteca dentro del `.zip` a partir de su archivo: el nombre del
/// archivo sin carpeta, con los caracteres que no valen en Windows cambiados
/// por «_» (así siempre cumple el contrato de [`check_entry_name`]).
fn entry_name_for(source: &Path, kind: FileKind) -> String {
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
    format!("{stem}.{}", extension_of(kind))
}

/// Contrato del respaldo `.zip` (bitácora D-044): cada entrada es una obra o, desde M1.2.8,
/// una biblioteca, con nombre simple. Rechaza carpetas, rutas (`/` o `\`), `..`, unidades de
/// Windows, caracteres no válidos en Windows y lo que no termine en
/// `.neodapus` o `.neodapuslib`.
pub fn check_entry_name(raw: &str) -> Result<(), String> {
    let bad = |why: &str| Err(format!("la entrada «{}» {why}", raw.chars().take(80).collect::<String>()));
    if raw.is_empty() {
        return bad("no tiene nombre");
    }
    if raw.contains('/') || raw.contains('\\') {
        return bad("trae carpeta o ruta; solo se aceptan obras y bibliotecas con nombre simple");
    }
    if raw == "." || raw == ".." {
        return bad("no es un nombre de archivo");
    }
    if raw.chars().any(|c| c.is_control() || matches!(c, ':' | '*' | '?' | '"' | '<' | '>' | '|')) {
        return bad("tiene caracteres que no valen en un nombre de archivo");
    }
    let path = Path::new(raw);
    if kind_by_name(path).is_none() {
        return bad("no es una obra ni una biblioteca de NEODAPUS");
    }
    if path.file_stem().and_then(|s| s.to_str()).is_none_or(|s| s.trim().is_empty() || s.ends_with('.')) {
        return bad("no tiene un nombre válido");
    }
    Ok(())
}

/// Respalda varias obras y bibliotecas en un solo archivo `.zip` (como lo guarda Windows al
/// «enviar a carpeta comprimida»). Cada una se copia con la API de respaldo
/// de SQLite, el `.zip` se arma en una carpeta temporal y se comprueba
/// **leyéndolo** con las mismas reglas de la restauración, con el contenido de cada
/// documento. Solo si todo pasa toma su nombre en el destino (sin sobrescribir); si algo
/// falla, en el destino no queda nada.
pub fn backup_many_zip(store: &dyn ArchiveStore, sources: &[PathBuf], zip_path: &Path) -> ZipBackup {
    backup_many_zip_watched(store, sources, zip_path, &Control::new())
}

/// [`backup_many_zip`] con avance y cancelación.
pub fn backup_many_zip_watched(
    store: &dyn ArchiveStore,
    sources: &[PathBuf],
    zip_path: &Path,
    control: &Control,
) -> ZipBackup {
    let fail_all = |why: String| ZipBackup { zip: None, outcomes: BackupOutcome::all(sources, &why) };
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
    // 1. Copias en la carpeta temporal. Dos obras con el mismo
    //    nombre (de carpetas distintas) se distinguen con «(2)»; la
    //    comparación no distingue mayúsculas, como Windows.
    let mut outcomes = Vec::new();
    let mut names: Vec<(String, usize)> = Vec::new();
    let mut size = 0;
    for s in sources {
        let copied = kind_of(store, s).and_then(|kind| {
            let ext = extension_of(kind);
            let base = entry_name_for(s, kind);
            let stem = base.trim_end_matches(&format!(".{ext}")).to_string();
            let mut name = base;
            let mut n = 2;
            while names.iter().any(|(x, _)| x.to_lowercase() == name.to_lowercase()) {
                name = format!("{stem} ({n}).{ext}");
                n += 1;
            }
            let copy = work.path().join(&name);
            copy_whole(store, s, &copy, kind, control)?;
            // Se abre completa aquí, para que una dañada no detenga a las demás.
            let bytes = std::fs::metadata(&copy).map(|m| m.len()).unwrap_or_default();
            control.expect(bytes);
            open_entry(store, &name, &copy, control)?;
            size += std::fs::metadata(&copy).map(|m| m.len()).unwrap_or_default();
            Ok(name)
        });
        if control.is_canceled() {
            return fail_all(CANCELED_TEXT.into());
        }
        if let Ok(name) = &copied {
            names.push((name.clone(), outcomes.len()));
        }
        outcomes.push(BackupOutcome::new(s, copied.map(PathBuf::from)));
    }
    if names.is_empty() {
        return ZipBackup { zip: None, outcomes };
    }
    // 2. Escribir el .zip en la carpeta temporal. Se escribe, se extrae y se lee.
    control.expect(size);
    let staged = work.path().join("respaldo.zip");
    let only_names = names.iter().map(|(n, _)| n.as_str());
    if let Err(e) = write_zip(&staged, work.path(), only_names, control) {
        return fail_all(e);
    }
    // 3. Comprobar leyendo el .zip, con las reglas de la restauración.
    let check = TempDir::new(parent).map_err(|e| e.to_string()).and_then(|t| {
        let read = read_backup_zip(&staged, t.path(), ZipLimits::default(), control)?;
        if read.len() != names.len() {
            return Err("el .zip no tiene las mismas entradas".into());
        }
        for (name, i) in &names {
            let Some((_, path)) = read.iter().find(|(n, _)| n == name) else {
                return Err(format!("falta «{name}» dentro del .zip"));
            };
            let altered = open_entry(store, name, path, control)?;
            outcomes[*i].notices.extend(altered_notice(name, &altered));
        }
        Ok(())
    });
    if control.is_canceled() {
        return fail_all(CANCELED_TEXT.into());
    }
    if let Err(e) = check {
        return fail_all(format!("el .zip no pasó la comprobación: {e}"));
    }
    // 4. Ponerle su nombre en el destino, sin sobrescribir.
    if control.commit().is_err() {
        return fail_all(CANCELED_TEXT.into());
    }
    if let Err(e) = place_file(&staged, zip_path, false) {
        return fail_all(format!("no se pudo guardar «{}»: {e}", zip_path.display()));
    }
    ZipBackup { zip: Some(zip_path.to_path_buf()), outcomes }
}

/// Abre una entrada ya extraída: que sea lo que dice su extensión y que abra completa.
/// Devuelve sus documentos alterados.
fn open_entry(store: &dyn ArchiveStore, name: &str, path: &Path, control: &Control) -> Result<Vec<String>, String> {
    let no = |why: String| format!("«{name}» no abre: {why}");
    let kind = kind_of(store, path).map_err(no)?;
    if kind_by_name(path) != Some(kind) {
        return Err(no(format!("por su contenido es {}", is_a(kind))));
    }
    store.check(path, kind, control).map_err(|e| no(e.0))
}

/// Un archivo de más bytes que estos se guarda en el `.zip` con compresión rápida.
const FAST_ABOVE: u64 = 20 * 1024 * 1024;

fn write_zip<'a>(
    zip_path: &Path,
    dir: &Path,
    names: impl Iterator<Item = &'a str>,
    control: &Control,
) -> Result<(), String> {
    use std::io::Write;
    let failed = |e: &dyn std::fmt::Display| format!("no se pudo escribir el .zip: {e}");
    let file = std::fs::File::create_new(zip_path).map_err(|e| failed(&e))?;
    let mut zip = zip::ZipWriter::new(std::io::BufWriter::new(file));
    // Con documentos se comprime rápido: un PDF o una foto casi no se hacen más chicos.
    let opts = |bytes: u64| {
        let level = (bytes > FAST_ABOVE).then_some(1);
        let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        opts.compression_level(level).large_file(true)
    };
    for name in names {
        let bytes = std::fs::metadata(dir.join(name)).map_or(0, |m| m.len());
        zip.start_file(name, opts(bytes)).map_err(|e| failed(&e))?;
        copy_file(&dir.join(name), &mut zip, control).map_err(|e| failed(&e))?;
    }
    let mut out = zip.finish().map_err(|e| failed(&e))?;
    out.flush().map_err(|e| failed(&e))?;
    out.get_ref().sync_all().map_err(|e| failed(&e))
}

fn copy_file(from: &Path, out: &mut dyn std::io::Write, control: &Control) -> Result<(), String> {
    let mut file = std::fs::File::open(from).map_err(|e| e.to_string())?;
    copy_watched(control, out, |w| std::io::copy(&mut file, w).map(drop)).map_err(|e| match e {
        CopyError::Read(e) | CopyError::Write(e) => e.to_string(),
        CopyError::Canceled => CANCELED_TEXT.into(),
    })
}

/// Lee un respaldo `.zip` completo hacia `dir` (una carpeta vacía): primero
/// revisa todas las entradas (nombres según el contrato, sin duplicados
/// aunque difieran en mayúsculas, sin cifrar, tamaños declarados) y después
/// extrae contando los bytes reales. Devuelve `(nombre, ruta)` por obra.
/// Cualquier problema hace fallar todo.
fn read_backup_zip(
    zip_path: &Path,
    dir: &Path,
    limits: ZipLimits,
    control: &Control,
) -> Result<Vec<(String, PathBuf)>, String> {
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
            return Err(format!(
                "la entrada «{raw}» es una carpeta; solo se aceptan obras y bibliotecas con nombre simple"
            ));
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
    // Extraer cada una y después leer sus documentos.
    control.expect(declared_total * 2);
    // 2. Extraer contando los bytes reales (un .zip puede mentir en su índice);
    //    el lector comprueba el CRC de cada entrada al terminarla.
    let mut out = Vec::new();
    let mut total: u64 = 0;
    for (i, name) in names.into_iter().enumerate() {
        let mut entry = archive.by_index(i).map_err(|e| format!("el .zip está dañado: {e}"))?;
        let target = dir.join(&name);
        let mut f = std::fs::File::create_new(&target).map_err(|e| format!("no se pudo extraer «{name}»: {e}"))?;
        let mut limited = std::io::Read::take(&mut entry, limits.entry_bytes + 1);
        let mut written = 0;
        let copied = copy_watched(control, &mut f, |w| {
            written = std::io::copy(&mut limited, w)?;
            Ok(())
        });
        copied.map_err(|e| match e {
            CopyError::Read(e) => format!("«{name}» está dañada en el .zip: {e}"),
            CopyError::Write(e) => format!("no se pudo extraer «{name}»: {e}"),
            CopyError::Canceled => CANCELED_TEXT.into(),
        })?;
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

/// Restaura un respaldo `.zip` como una sola operación: revisa el `.zip`,
/// extrae todo a una carpeta temporal, comprueba que **todas** las obras y bibliotecas
/// abran, con sus documentos, y solo entonces las coloca en `dest` (sin sobrescribir; un
/// nombre ocupado recibe «(2)»). Si algo falla, `dest` queda como estaba.
pub fn restore_zip(store: &dyn ArchiveStore, zip_path: &Path, dest: &Path) -> Result<Vec<BackupOutcome>, String> {
    restore_zip_with(store, zip_path, dest, ZipLimits::default(), &Control::new())
}

/// [`restore_zip`] con límites propios (las pruebas usan límites pequeños), avance y
/// cancelación.
pub fn restore_zip_with(
    store: &dyn ArchiveStore,
    zip_path: &Path,
    dest: &Path,
    limits: ZipLimits,
    control: &Control,
) -> Result<Vec<BackupOutcome>, String> {
    if !dest.is_dir() {
        return Err(format!("«{}» no es una carpeta", dest.display()));
    }
    let work = TempDir::new(dest).map_err(|e| format!("no se pudo crear la carpeta temporal: {e}"))?;
    let read = read_backup_zip(zip_path, work.path(), limits, control)?;
    let mut altered = Vec::new();
    for (name, path) in &read {
        altered.push(open_entry(store, name, path, control)?);
    }
    control.commit().map_err(|_| CANCELED_TEXT.to_string())?;
    // Colocar todo; si una falla, se quitan las ya colocadas.
    let mut placed: Vec<BackupOutcome> = Vec::new();
    for ((name, path), altered) in read.iter().zip(altered) {
        let stem = Path::new(name).file_stem().and_then(|s| s.to_str()).unwrap_or("obra");
        let ext = kind_by_name(path).map_or(PROJECT_FILE_EXTENSION, extension_of);
        let mut result = Err(std::io::Error::other("sin intentar"));
        for n in 1..=1000 {
            let target = if n == 1 { dest.join(name) } else { dest.join(format!("{stem} ({n}).{ext}")) };
            result = store.place(path, &target, false).map(|()| target);
            match &result {
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                _ => break,
            }
        }
        match result {
            Ok(target) => {
                let notices = altered_notice(name, &altered).into_iter().collect();
                placed.push(BackupOutcome { notices, ..BackupOutcome::new(zip_path, Ok(target)) });
            }
            Err(e) => {
                for p in placed.iter().filter_map(|o| o.result.as_ref().ok()) {
                    let _ = std::fs::remove_file(p);
                }
                return Err(format!("no se pudo restaurar «{name}»: {e}"));
            }
        }
    }
    Ok(placed)
}

/// Carpeta temporal junto al destino que se borra al terminar.
struct TempDir(Staged);

impl TempDir {
    fn new(parent: &Path) -> std::io::Result<Self> {
        let staged = Staged::new(parent);
        std::fs::create_dir(staged.path())?;
        Ok(Self(staged))
    }
    fn path(&self) -> &Path {
        self.0.path()
    }
}
