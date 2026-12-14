// Sem janela de console no Windows (versão final)
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod downloader;
mod store;
mod update;
mod viewer;

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::{Child, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use mec_core::play::{self, LiveEnc, LiveOpts};
use mec_core::{command, enc, probe, render, scan, tools, Encoder, MediaInfo, Preset};
use serde::Serialize;
use serde_json::{json, Value};
use tauri::{AppHandle, DragDropEvent, Emitter, Manager, State, WindowEvent};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_notification::NotificationExt;

// ======================================================================
// Estado
// ======================================================================

pub struct Engine {
    ffmpeg: Option<PathBuf>,
    ffprobe: Option<PathBuf>,
    encoder: Mutex<Encoder>,
    /// "checking", "nvenc" ou "cpu"
    status: Mutex<String>,
    gpu: Mutex<Option<String>>,
    /// Encoder H.264 da prévia ao vivo (o que a máquina tiver); testado depois do NVENC.
    live: Mutex<Option<LiveEnc>>,
}

impl Engine {
    fn ffmpeg(&self) -> Result<PathBuf, String> { self.ffmpeg.clone().ok_or_else(|| "ffmpeg-missing".to_string()) }
    fn ffprobe(&self) -> Result<PathBuf, String> { self.ffprobe.clone().ok_or_else(|| "ffmpeg-missing".to_string()) }
}

pub struct AppState {
    engine: Arc<Engine>,
    items: Mutex<HashMap<u64, Arc<MediaInfo>>>,
    next_id: AtomicU64,
    /// ffmpeg rodando, por vídeo (pode ter mais de um ao mesmo tempo).
    children: Arc<Mutex<HashMap<u64, Child>>>,
    cancel: Arc<AtomicBool>,
    latest: Mutex<Option<update::Latest>>,
    /// Arquivos sendo gravados agora (por vídeo). Se o app fechar no meio, são apagados.
    partial: Mutex<HashMap<u64, PathBuf>>,
    /// Pastas vigiadas (vêm das configurações).
    watch: Mutex<Vec<WatchDir>>,
    /// O que as pastas vigiadas já viram (não converte de novo) e os arquivos que o app gravou.
    seen: Mutex<Seen>,
    /// Arquivo novo esperando o tamanho parar de mudar: (tamanho, data, vezes igual).
    pending: Mutex<HashMap<PathBuf, (u64, u64, u8)>>,
    /// Servidor do botão de play (sobe no primeiro play).
    player: Mutex<Option<Arc<play::Server>>>,
    /// Prévia leve sendo gerada agora (cancelar = marcar e matar o processo).
    proxy_job: Mutex<Option<Arc<AtomicBool>>>,
    proxy_children: Children,
    /// Aba Baixar: downloads rodando.
    downloads: Arc<downloader::Downloads>,
    /// A tela já carregou (avisou por `ready`): antes disso, tarefas e pastas vigiadas esperam (os itens não se perdem).
    ui_ready: AtomicBool,
    /// Arquivos/pastas da linha de comando que chegaram antes da tela carregar.
    cli_paths: Mutex<Vec<PathBuf>>,
    /// Links da extensão do navegador (mec-link.exe) que chegaram antes da tela carregar.
    ext_links: Mutex<Vec<Value>>,
    /// A tela já pegou os links pendentes (`ext_take`): os próximos vão direto por evento.
    ext_ready: AtomicBool,
    /// Aberto pela extensão do navegador: começa minimizado, sem tirar o foco do navegador.
    quiet: AtomicBool,
    /// Motor de quadros do player (mecview), aberto no primeiro quadro pedido.
    viewer: Arc<viewer::Viewer>,
}

#[derive(Clone, Debug, serde::Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
struct WatchDir { path: PathBuf, preset: String, on: bool }
impl Default for WatchDir { fn default() -> Self { Self { path: PathBuf::new(), preset: String::new(), on: true } } }

#[derive(Default, serde::Deserialize, Serialize)]
#[serde(default)]
struct Seen {
    /// pastas que já foram "fotografadas" (os arquivos que existiam quando a pasta foi adicionada não são convertidos)
    folders: Vec<PathBuf>,
    files: std::collections::HashSet<PathBuf>,
}

fn save_seen(app: &AppHandle, seen: &mut Seen) {
    seen.files.retain(|f| f.exists());
    let _ = std::fs::write(store::dir(app).join("watch-seen.json"), serde_json::to_string(&*seen).unwrap_or_default());
}

fn file_sig(p: &std::path::Path) -> Option<(u64, u64)> {
    let m = std::fs::metadata(p).ok()?;
    let t = m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
    Some((m.len(), t))
}

/// Pastas vigiadas: arquivo novo (que não estava lá antes) entra na fila quando o tamanho para de mudar
/// (terminou de copiar). Só a pasta de cima, sem subpastas, para não pegar o que o próprio app grava em "proxy\".
fn watch_tick(app: &AppHandle) {
    let state = app.state::<AppState>();
    // antes da tela carregar, os itens se perderiam (ninguém ouvindo): espera
    if !state.ui_ready.load(Ordering::SeqCst) { return; }
    let dirs: Vec<WatchDir> = state.watch.lock().unwrap().iter().filter(|w| w.on && w.path.is_dir()).cloned().collect();
    for w in dirs {
        let Ok(rd) = std::fs::read_dir(&w.path) else { continue };
        let mut ready = Vec::new();
        for entry in rd.flatten() {
            let p = entry.path();
            let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            if !p.is_file() || !scan::is_media(&p) || name.starts_with('.') || name.starts_with('~') { continue; }
            if state.seen.lock().unwrap().files.contains(&p) { continue; }
            let Some(sig) = file_sig(&p) else { continue };
            let mut pend = state.pending.lock().unwrap();
            let e = pend.entry(p.clone()).or_insert((sig.0, sig.1, 0));
            if (e.0, e.1) == sig && sig.0 > 0 { e.2 += 1; } else { *e = (sig.0, sig.1, 0); }
            // igual em 2 voltas seguidas (≈4 s) e dá para abrir: terminou de copiar
            if e.2 >= 2 && std::fs::File::open(&p).is_ok() { pend.remove(&p); ready.push(p); }
        }
        if !ready.is_empty() {
            {
                let mut seen = state.seen.lock().unwrap();
                for p in &ready { seen.files.insert(p.clone()); }
                save_seen(app, &mut seen);
            }
            let tag = format!("watch-{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis()));
            log(app, &format!("watch | {} | {} file(s)", w.path.display(), ready.len()));
            add_paths(app.clone(), ready, Some(json!({ "tag": tag, "preset": w.preset, "auto": true, "watch": w.path })));
        }
    }
    jobs_tick(app);
}

/// Pasta de tarefas (automação): um .json com a lista de arquivos e o preset entra na fila e renderiza sozinho.
/// O andamento vai para <nome>.status.json; o pedido vai para running\ e, no fim, para done\.
fn jobs_dir(app: &AppHandle) -> PathBuf { store::dir(app).join("jobs") }

const JOBS_README: &str = "Mec Encoder - pasta de tarefas (automação)\r\n\r\n\
Coloque aqui um arquivo .json e ele entra na fila e renderiza sozinho (com o app fechado, entra quando ele abrir):\r\n\r\n\
{\r\n  \"files\": [\"D:\\\\Brutos\\\\IMG_4821.MOV\", \"D:\\\\Brutos\\\\Cartao B\"],\r\n  \"preset\": \"RAW\"\r\n}\r\n\r\n\
Opcional: \"outputFolder\": \"D:\\\\Renders\", \"keepTree\": true, \"suffix\": \"_{data}\" (ou false), \"subfolder\": \"proxy\" (ou false),\r\n\
\"trim\": [12.5, 40] (ou varios trechos: [[0, 5], [12, 20]]), \"join\": true (junta os trechos num arquivo; sem isso sai um arquivo por trecho),\r\n\
\"deleteSource\": false.\r\n\r\n\
O andamento fica em <nome>.status.json (state: queued, running, done ou failed; items com status, progress, output e error).\r\n\
O pedido vai para running\\ enquanto renderiza e para done\\ no fim. Pedido com erro vai para failed\\.\r\n\r\n\
SÓ ENFILEIRAR (sem converter): \"start\": false\r\n\
{\r\n  \"files\": [\"D:\\\\Brutos\\\\IMG_4821.MOV\", \"D:\\\\Brutos\\\\C1165.MP4\"],\r\n  \"preset\": \"RAW\",\r\n  \"start\": false\r\n}\r\n\
- Os arquivos entram na fila com a predefinição pedida e ficam parados até você clicar em Converter. Nada renderiza sozinho.\r\n\
- As opções (outputFolder, keepTree, suffix, subfolder, trim, join, deleteSource) ficam guardadas em cada item e valem quando converter.\r\n\
- Os itens ficam salvos na fila (queue.json): fechar e abrir o app não perde nada.\r\n\
- O pedido termina ao entrar na fila: o .json vai para queued\\ e o <nome>.status.json fica com state \"queued\" (não muda sozinho\r\n\
  para running; depois disso, converter é com você, no app). Cada item aparece em items com status \"queued\" e o id na fila.\r\n\
- Predefinicao que nao existe, ou nenhum arquivo encontrado: o .json vai para failed\\ e o status.json fica com state \"failed\"\r\n\
  e error \"preset-not-found\" ou \"source-missing\" (nada entra na fila).\r\n\
- Sem \"start\" (ou \"start\": true): igual a antes, renderiza sozinho.\r\n\r\n\
Abrir arquivos pelo app: mec-encoder.exe \"arquivo\" \"pasta\" ... entra na fila com a predefinição padrao, sem converter\r\n\
(com o app já aberto, os caminhos vao para a janela aberta).\r\n\r\n\
Linha de comando (sem abrir o app): bin\\mec.exe convert <arquivos ou pastas> --preset RAW   (mec.exe help)\r\n";

fn write_status(app: &AppHandle, name: &str, status: &Value) {
    let path = jobs_dir(app).join(format!("{name}.status.json"));
    let tmp = path.with_extension("tmp");
    if std::fs::write(&tmp, serde_json::to_string_pretty(status).unwrap_or_default()).is_ok() { let _ = std::fs::rename(&tmp, &path); }
}

fn jobs_tick(app: &AppHandle) {
    let dir = jobs_dir(app);
    let Ok(rd) = std::fs::read_dir(&dir) else { return };
    for entry in rd.flatten() {
        let p = entry.path();
        let fname = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        if !p.is_file() || !fname.to_ascii_lowercase().ends_with(".json") || fname.ends_with(".status.json") { continue; }
        let name = fname[..fname.len() - 5].to_string();
        // espera o arquivo ficar quieto (quem escreveu terminou)
        let Some(sig) = file_sig(&p) else { continue };
        {
            let state = app.state::<AppState>();
            let mut pend = state.pending.lock().unwrap();
            let e = pend.entry(p.clone()).or_insert((sig.0, sig.1, 0));
            if (e.0, e.1) == sig { e.2 += 1; } else { *e = (sig.0, sig.1, 0); }
            if e.2 < 1 { continue; }
            pend.remove(&p);
        }
        let text = std::fs::read_to_string(&p).unwrap_or_default();
        let job: Value = match serde_json::from_str(text.trim_start_matches('\u{feff}')) {
            Ok(v @ Value::Object(_)) => v,
            other => {
                let msg = match other { Err(e) => e.to_string(), _ => "the job must be a JSON object".into() };
                let _ = std::fs::create_dir_all(dir.join("failed"));
                let _ = std::fs::rename(&p, dir.join("failed").join(&fname));
                write_status(app, &name, &json!({ "job": name, "state": "failed", "error": "bad-json", "message": msg, "items": [] }));
                continue;
            }
        };
        let files: Vec<PathBuf> = match job.get("files") {
            Some(Value::Array(a)) => a.iter().filter_map(|x| x.as_str()).map(PathBuf::from).collect(),
            Some(Value::String(s)) => vec![PathBuf::from(s)],
            _ => vec![],
        };
        let missing: Vec<&PathBuf> = files.iter().filter(|f| !f.exists()).collect();
        // "start": false = só enfileirar: os itens entram na fila parados e o pedido termina aí (vai para queued\)
        if job.get("start").and_then(|v| v.as_bool()) == Some(false) {
            let fail = |error: &str, message: String| {
                let _ = std::fs::create_dir_all(dir.join("failed"));
                let _ = std::fs::rename(&p, dir.join("failed").join(&fname));
                write_status(app, &name, &json!({ "job": name, "state": "failed", "start": false, "error": error, "message": message,
                    "items": missing.iter().map(|f| json!({ "file": f, "status": "error", "error": "source-missing" })).collect::<Vec<_>>() }));
                log(app, &format!("job | {name} | queue only | failed: {error}"));
            };
            let asked = job.get("preset").and_then(|v| v.as_str()).map(|s| s.trim().to_lowercase()).filter(|s| !s.is_empty());
            if let Some(a) = &asked {
                let presets = store::load_presets(app).presets;
                if !presets.iter().any(|x| x.id.to_lowercase() == *a || x.name.trim().to_lowercase() == *a) {
                    fail("preset-not-found", format!("preset \"{}\" does not exist", job["preset"].as_str().unwrap_or_default()));
                    continue;
                }
            }
            if files.len() == missing.len() { fail("source-missing", "none of the files exist".into()); continue; }
            let _ = std::fs::create_dir_all(dir.join("queued"));
            let _ = std::fs::rename(&p, dir.join("queued").join(&fname));
            write_status(app, &name, &json!({ "job": name, "state": "queued", "start": false,
                "items": missing.iter().map(|f| json!({ "file": f, "status": "error", "error": "source-missing" })).collect::<Vec<_>>() }));
            log(app, &format!("job | {name} | queue only | {} file(s)", files.len()));
            let origin = json!({ "tag": format!("job-{name}"), "job": name, "start": false, "auto": false,
                                 "preset": job.get("preset").cloned().unwrap_or(Value::Null), "options": job, "missing": missing });
            add_paths(app.clone(), files.iter().filter(|f| f.exists()).cloned().collect(), Some(origin));
            continue;
        }
        let _ = std::fs::create_dir_all(dir.join("running"));
        let _ = std::fs::rename(&p, dir.join("running").join(&fname));
        write_status(app, &name, &json!({ "job": name, "state": "queued", "items": missing.iter().map(|f| json!({ "file": f, "status": "error", "error": "source-missing" })).collect::<Vec<_>>() }));
        log(app, &format!("job | {name} | {} file(s)", files.len()));
        let origin = json!({ "tag": format!("job-{name}"), "job": name, "auto": true, "preset": job.get("preset").cloned().unwrap_or(Value::Null),
                             "options": job, "missing": missing });
        let existing: Vec<PathBuf> = files.iter().filter(|f| f.exists()).cloned().collect();
        add_paths(app.clone(), existing, Some(origin));
    }
}

/// A interface manda o andamento de uma tarefa; no fim o pedido vai para done\ (ou failed\).
#[tauri::command]
fn job_status(app: AppHandle, name: String, status: Value, finished: bool) {
    if name.is_empty() || name.contains(['/', '\\']) { return; }
    write_status(&app, &name, &status);
    if finished {
        let dir = jobs_dir(&app);
        let ok = status.get("state").and_then(|s| s.as_str()) == Some("done");
        let to = dir.join(if ok { "done" } else { "failed" });
        let _ = std::fs::create_dir_all(&to);
        // sai de running\ (renderizou) ou de queued\ ("start": false sem nenhum arquivo legível)
        for from in ["running", "queued"] {
            if std::fs::rename(dir.join(from).join(format!("{name}.json")), to.join(format!("{name}.json"))).is_ok() { break; }
        }
    }
}

/// As pastas vigiadas mudaram nas configurações. Pasta nova: o que já está lá fica como visto (só converte o que chegar).
#[tauri::command]
fn set_watch(app: AppHandle, state: State<'_, AppState>, list: Vec<WatchDir>) {
    {
        let mut seen = state.seen.lock().unwrap();
        let mut changed = false;
        for w in &list {
            if seen.folders.contains(&w.path) { continue; }
            if let Ok(rd) = std::fs::read_dir(&w.path) {
                for e in rd.flatten() { let p = e.path(); if p.is_file() { seen.files.insert(p); } }
            }
            seen.folders.push(w.path.clone());
            changed = true;
        }
        if changed { save_seen(&app, &mut seen); }
    }
    *state.watch.lock().unwrap() = list;
}

/// Abre a pasta de tarefas no Explorador.
#[tauri::command]
fn open_jobs_dir(app: AppHandle) -> Result<String, String> {
    let d = jobs_dir(&app);
    let _ = std::fs::create_dir_all(&d);
    #[cfg(windows)]
    { std::process::Command::new("explorer.exe").arg(&d).spawn().map_err(|e| e.to_string())?; }
    Ok(d.to_string_lossy().into_owned())
}

/// Caminhos para a tela de Automação: pasta de tarefas e o mec.exe.
#[tauri::command]
fn automation_info(app: AppHandle) -> Value {
    let cli = tool_dirs(&app).into_iter().map(|d| d.join(if cfg!(windows) { "mec.exe" } else { "mec" })).find(|p| p.is_file());
    json!({ "jobsDir": jobs_dir(&app), "cli": cli })
}

/// Anota (ou tira) o arquivo que está sendo gravado, em rendering.json, para apagar o que ficar pela metade.
fn track(app: &AppHandle, id: u64, out: Option<PathBuf>) {
    let state = app.state::<AppState>();
    let mut m = state.partial.lock().unwrap();
    match out {
        Some(p) => { state.seen.lock().unwrap().files.insert(p.clone()); m.insert(id, p); }
        None => { m.remove(&id); }
    }
    let list: Vec<&PathBuf> = m.values().collect();
    let _ = std::fs::write(store::dir(app).join("rendering.json"), serde_json::to_string(&list).unwrap_or_default());
}

/// Apaga o que ficou pela metade da última vez (app fechado, travado ou PC desligado no meio do render).
fn clean_partial(app: &AppHandle) {
    let path = store::dir(app).join("rendering.json");
    if let Some(list) = std::fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str::<Vec<PathBuf>>(&t).ok()) {
        for f in list { if f.is_file() { let _ = std::fs::remove_file(&f); } }
    }
    let _ = std::fs::remove_file(path);
}

fn tool_dirs(app: &AppHandle) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() { dirs.push(d.join("bin")); dirs.push(d.to_path_buf()); }
    }
    if let Ok(r) = app.path().resource_dir() { dirs.push(r.join("bin")); dirs.push(r); }
    dirs
}

// ======================================================================
// Utilidades
// ======================================================================

fn b64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        s.push(T[(n >> 18) as usize & 63] as char);
        s.push(T[(n >> 12) as usize & 63] as char);
        s.push(if c.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        s.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    s
}

fn jpeg(ffmpeg: &PathBuf, args: Vec<String>) -> Result<String, String> {
    let out = tools::command(ffmpeg).args(args).stdin(Stdio::null()).output().map_err(|e| e.to_string())?;
    if !out.status.success() || out.stdout.len() < 4 {
        return Err(String::from_utf8_lossy(&out.stderr).lines().last().unwrap_or("preview failed").to_string());
    }
    Ok(format!("data:image/jpeg;base64,{}", b64(&out.stdout)))
}

fn item(state: &AppState, id: u64) -> Result<Arc<MediaInfo>, String> {
    state.items.lock().unwrap().get(&id).cloned().ok_or_else(|| "unknown item".to_string())
}

// ======================================================================
// Arquivos e pastas
// ======================================================================

/// Lê os arquivos/pastas (subpastas incluídas), avisa a interface vídeo a vídeo e depois gera as miniaturas.
/// `origin`: de onde veio (pasta vigiada ou tarefa), repassado para a interface com o preset e se renderiza sozinho.
fn add_paths(app: AppHandle, paths: Vec<PathBuf>, origin: Option<Value>) {
    std::thread::spawn(move || {
        let state = app.state::<AppState>();
        let Ok(ffprobe) = state.engine.ffprobe() else { let _ = app.emit("scan-done", json!({ "added": 0, "error": "ffmpeg-missing", "origin": origin })); return };
        let found = scan::expand(&paths);
        let root = paths.iter().find(|p| p.is_dir()).and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned());
        let _ = app.emit("scan-start", json!({ "count": found.len() }));
        let mut added = Vec::new();
        let mut errors = Vec::new();
        for f in found {
            let file = f.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            match probe::probe(&ffprobe, &f.path) {
                Ok(info) => {
                    let id = state.next_id.fetch_add(1, Ordering::SeqCst);
                    let info = Arc::new(info);
                    state.items.lock().unwrap().insert(id, info.clone());
                    let _ = app.emit("item-added", json!({ "id": id, "path": f.path, "file": file, "dir": f.dir, "info": &*info, "origin": origin }));
                    added.push((id, info));
                }
                Err(e) => errors.push(json!({ "file": file, "path": f.path, "error": e })),
            }
        }
        let _ = app.emit("scan-done", json!({ "added": added.len(), "errors": errors, "root": root, "origin": origin }));
        if let Ok(ffmpeg) = state.engine.ffmpeg() {
            for (id, info) in added {
                let t = (info.duration / 3.0).min(1.0);
                if let Ok(thumb) = jpeg(&ffmpeg, command::preview_args(&info, &Preset::default(), t, false, 160)) {
                    let _ = app.emit("item-thumb", json!({ "id": id, "thumb": thumb }));
                }
            }
        }
    });
}

#[tauri::command]
async fn pick(app: AppHandle, folder: bool) -> Result<usize, String> {
    let app2 = app.clone();
    let paths: Vec<PathBuf> = tauri::async_runtime::spawn_blocking(move || {
        let d = app2.dialog().file();
        if folder {
            d.blocking_pick_folder().and_then(|p| p.into_path().ok()).map(|p| vec![p]).unwrap_or_default()
        } else {
            let all: Vec<&str> = scan::VIDEO_EXT.iter().chain(scan::AUDIO_EXT.iter()).chain(scan::IMAGE_EXT.iter()).copied().collect();
            d.add_filter("Video / Audio / Image", &all)
                .blocking_pick_files()
                .map(|v| v.into_iter().filter_map(|p| p.into_path().ok()).collect())
                .unwrap_or_default()
        }
    })
    .await
    .map_err(|e| e.to_string())?;
    let n = paths.len();
    if n > 0 { add_paths(app, paths, None); }
    Ok(n)
}

#[tauri::command]
fn add(app: AppHandle, paths: Vec<PathBuf>) { add_paths(app, paths, None); }

/// Escolher a pasta de saída fixa.
#[tauri::command]
async fn pick_dir(app: AppHandle, start: Option<PathBuf>) -> Result<Option<PathBuf>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut d = app.dialog().file();
        if let Some(s) = start.filter(|s| s.is_dir()) { d = d.set_directory(s); }
        d.blocking_pick_folder().and_then(|p| p.into_path().ok())
    }).await.map_err(|e| e.to_string())
}

/// Fila salva (queue.json): o app grava sozinho a cada mudança.
#[tauri::command]
fn save_queue(app: AppHandle, queue: Value) -> Result<(), String> { store::save_queue(&app, &queue) }

/// Fila da última vez: lê cada arquivo de novo. Devolve, na mesma ordem, o id novo e os dados do arquivo,
/// ou null se o arquivo sumiu. As miniaturas chegam depois (item-thumb).
#[tauri::command]
async fn restore_queue(app: AppHandle, paths: Vec<PathBuf>) -> Result<Vec<Value>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let ffprobe = state.engine.ffprobe()?;
        let mut out = Vec::new();
        let mut thumbs = Vec::new();
        for p in paths {
            match probe::probe(&ffprobe, &p) {
                Ok(info) if p.is_file() => {
                    let id = state.next_id.fetch_add(1, Ordering::SeqCst);
                    let info = Arc::new(info);
                    state.items.lock().unwrap().insert(id, info.clone());
                    out.push(json!({ "id": id, "info": &*info }));
                    thumbs.push((id, info));
                }
                _ => out.push(Value::Null),
            }
        }
        if let Ok(ffmpeg) = state.engine.ffmpeg() {
            let app2 = app.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(300));
                for (id, info) in thumbs {
                    let t = (info.duration / 3.0).min(1.0);
                    if let Ok(thumb) = jpeg(&ffmpeg, command::preview_args(&info, &Preset::default(), t, false, 160)) {
                        let _ = app2.emit("item-thumb", json!({ "id": id, "thumb": thumb }));
                    }
                }
            });
        }
        Ok(out)
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
fn forget(state: State<'_, AppState>, id: u64) { state.items.lock().unwrap().remove(&id); }

/// Mais uma cópia do mesmo arquivo na fila (para renderizar com outro preset). Devolve o id novo.
#[tauri::command]
fn duplicate(state: State<'_, AppState>, id: u64) -> Result<u64, String> {
    let info = item(&state, id)?;
    let new_id = state.next_id.fetch_add(1, Ordering::SeqCst);
    state.items.lock().unwrap().insert(new_id, info);
    Ok(new_id)
}

// ======================================================================
// Prévia
// ======================================================================

#[tauri::command]
async fn preview(state: State<'_, AppState>, id: u64, cfg: Preset, t: f64, output: bool, max: u32) -> Result<String, String> {
    let info = item(&state, id)?;
    let ffmpeg = state.engine.ffmpeg()?;
    tauri::async_runtime::spawn_blocking(move || {
        let t = t.clamp(0.0, (info.duration - 0.05).max(0.0));
        jpeg(&ffmpeg, command::preview_args(&info, &cfg, t, output, max.clamp(120, 1600)))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Quadro pelo motor do player: sem abrir um FFmpeg novo, lendo na placa quando dá. Resposta binária
/// (cabeçalho de 48 bytes + RGBA; ver viewer::Frame). "no-viewer" = motor ausente (usa a prévia por imagem).
#[tauri::command]
async fn view_frame(app: AppHandle, state: State<'_, AppState>, id: u64, cfg: Preset, t: f64, output: bool, max: u32) -> Result<tauri::ipc::Response, String> {
    let info = item(&state, id)?;
    let exe = viewer::exe_next_to(&state.engine.ffmpeg()?).ok_or("no-viewer")?;
    let blackwell = state.engine.gpu.lock().unwrap().as_deref().map_or(false, command::gpu_reads_422);
    let hw = info.video.as_ref().map_or(false, |v| command::nvdec_supported(v, blackwell));
    let v = state.viewer.clone();
    let f = tauri::async_runtime::spawn_blocking(move || {
        let r = v.frame(&exe, id, &info, &cfg, t, output, max.clamp(120, 3840), hw);
        match &r {
            Ok(f) => view_log(&app, &format!("{} | t={t:.3} {}x{} {} | ler {:.0} copiar {:.0} filtro {:.0} motor {:.0} total {:.0} ms",
                info.path.file_name().map(|n| n.to_string_lossy()).unwrap_or_default(), f.width, f.height,
                if f.cached { "da memória".to_string() } else { format!("{} quadros {}", f.decoded, if f.hw { "placa" } else { "CPU" }) },
                f.ms_decode, f.ms_copy, f.ms_filter, f.ms_engine, f.ms_total)),
            Err(e) => view_log(&app, &format!("{} | t={t:.3} erro: {e}", info.path.display())),
        }
        r
    }).await.map_err(|e| e.to_string())??;
    Ok(tauri::ipc::Response::new(f.into_bytes()))
}

/// Endereço do play pelo motor (a tela lê a transmissão direto do motor). "no-viewer" = sem motor.
#[tauri::command]
async fn view_play(state: State<'_, AppState>, id: u64, cfg: Preset, parts: Vec<(f64, f64)>, max: u32, rate: f64, dir: i32) -> Result<String, String> {
    let info = item(&state, id)?;
    let exe = viewer::exe_next_to(&state.engine.ffmpeg()?).ok_or("no-viewer")?;
    let blackwell = state.engine.gpu.lock().unwrap().as_deref().map_or(false, command::gpu_reads_422);
    let hw = info.video.as_ref().map_or(false, |v| command::nvdec_supported(v, blackwell));
    let v = state.viewer.clone();
    tauri::async_runtime::spawn_blocking(move || v.play_url(&exe, &info, &cfg, &parts, max.clamp(240, 3840), rate.clamp(0.1, 16.0), if dir < 0 { -1 } else { 1 }, hw))
        .await.map_err(|e| e.to_string())?
}

/// RAM da memória de quadros do motor, em MB (Configurações → Memória de quadros).
#[tauri::command]
async fn view_cache(state: State<'_, AppState>, mb: u32) -> Result<(), String> {
    let v = state.viewer.clone();
    tauri::async_runtime::spawn_blocking(move || v.set_cache(mb.clamp(256, 16384))).await.map_err(|e| e.to_string())
}

/// Linha no player.log (tempos do motor e da tela, para comparar com a prévia por imagem).
#[tauri::command]
fn view_note(app: AppHandle, line: String) { view_log(&app, &line); }

fn view_log(app: &AppHandle, text: &str) {
    use std::io::Write;
    let path = store::dir(app).join("player.log");
    if std::fs::metadata(&path).map_or(false, |m| m.len() > 2_000_000) { let _ = std::fs::rename(&path, path.with_extension("old.log")); }
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) { let _ = writeln!(f, "[{now}] {text}"); }
}

/// Forma de onda da primeira faixa de áudio: `bars` valores de 0 a 255.
#[tauri::command]
async fn waveform(state: State<'_, AppState>, id: u64, bars: usize) -> Result<Vec<u8>, String> {
    let info = item(&state, id)?;
    let ffmpeg = state.engine.ffmpeg()?;
    if info.audio.is_empty() { return Ok(vec![]); }
    tauri::async_runtime::spawn_blocking(move || {
        let out = tools::command(&ffmpeg)
            .args(["-nostdin", "-v", "error", "-i"]).arg(&info.path)
            .args(["-map", "0:a:0", "-ac", "1", "-ar", "400", "-f", "s16le", "-"])
            .stdin(Stdio::null()).output().map_err(|e| e.to_string())?;
        let samples: Vec<i16> = out.stdout.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect();
        let bars = bars.clamp(16, 8000);
        if samples.is_empty() { return Ok(vec![]); }
        let per = (samples.len() as f64 / bars as f64).max(1.0);
        let mut peaks: Vec<f64> = (0..bars).map(|i| {
            let a = (i as f64 * per) as usize;
            let b = (((i + 1) as f64 * per) as usize).min(samples.len()).max(a + 1).min(samples.len());
            samples.get(a..b).map_or(0.0, |s| s.iter().map(|x| (*x as f64).abs()).fold(0.0, f64::max))
        }).collect();
        let max = peaks.iter().cloned().fold(1.0, f64::max);
        for p in peaks.iter_mut() { *p = (*p / max).sqrt(); }
        Ok(peaks.into_iter().map(|p| (p * 255.0).round() as u8).collect())
    })
    .await
    .map_err(|e| e.to_string())?
}

// ======================================================================
// Botão de play
// ======================================================================

/// Servidor de reprodução: sobe no primeiro play e avisa a interface do andamento da conversão ao vivo.
fn player(app: &AppHandle, state: &AppState) -> Result<Arc<play::Server>, String> {
    let mut g = state.player.lock().unwrap();
    if let Some(s) = g.as_ref() { return Ok(s.clone()); }
    let h = app.clone();
    let srv = play::Server::start(state.engine.ffmpeg()?, move |key, ev| {
        let v = match ev {
            play::Event::Speed { speed, time } => json!({ "key": key, "speed": speed, "time": time }),
            play::Event::Ended => json!({ "key": key, "ended": true }),
            play::Event::Failed(e) => json!({ "key": key, "error": e }),
        };
        let _ = h.emit("play-live", v);
    }).map_err(|e| e.to_string())?;
    let srv = Arc::new(srv);
    *g = Some(srv.clone());
    Ok(srv)
}

/// Encoder da prévia: testado uma vez (NVENC → Intel → AMD → CPU).
fn live_enc(engine: &Engine) -> Result<LiveEnc, String> {
    if let Some(e) = *engine.live.lock().unwrap() { return Ok(e); }
    let ff = engine.ffmpeg()?;
    let st = engine.status.lock().unwrap().clone();
    let nv = if st == "checking" { tools::nvenc_available(&ff) } else { st == "nvenc" };
    let e = play::pick_encoder(&ff, nv);
    *engine.live.lock().unwrap() = Some(e);
    Ok(e)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PlayFile {
    url: String,
    /// Tipo com codecs para perguntar ao player se toca direto; None = não toca.
    hint: Option<String>,
}

/// O arquivo original, para tocar direto quando o player do app consegue.
#[tauri::command]
fn play_file(app: AppHandle, state: State<'_, AppState>, id: u64) -> Result<PlayFile, String> {
    let info = item(&state, id)?;
    let srv = player(&app, &state)?;
    Ok(PlayFile { url: srv.file(&format!("f{id}"), &info.path), hint: play::direct_hint(&info) })
}

/// Conversão ao vivo dos trechos `parts` (do ponto da agulha até o fim, ou só os trechos).
#[tauri::command]
async fn play_live(app: AppHandle, state: State<'_, AppState>, id: u64, cfg: Preset, parts: Vec<(f64, f64)>, output: bool, height: u32, fps: String, hw: Option<bool>) -> Result<Value, String> {
    let info = item(&state, id)?;
    let srv = player(&app, &state)?;
    let engine = state.engine.clone();
    let enc = tauri::async_runtime::spawn_blocking(move || live_enc(&engine)).await.map_err(|e| e.to_string())??;
    let o = LiveOpts { parts, output, height: height.clamp(240, 2160), fps: mec_core::preset::fps_rational(&fps), enc, hw: hw.unwrap_or(true) };
    Ok(json!({ "url": srv.live("live", play::live_args(&info, &cfg, &o)), "enc": enc.name() }))
}

/// Para a conversão ao vivo (pausou, trocou de vídeo).
#[tauri::command]
fn play_stop(state: State<'_, AppState>) {
    if let Some(s) = state.player.lock().unwrap().as_ref() { s.stop("live"); }
}

fn previews_dir(app: &AppHandle) -> PathBuf {
    let d = app.path().app_cache_dir().unwrap_or_else(|_| std::env::temp_dir().join("MecEncoder")).join("previews");
    let _ = std::fs::create_dir_all(&d);
    d
}

/// Prévias guardadas (sem as que estão pela metade), da mais antiga para a mais nova.
fn preview_files(dir: &std::path::Path) -> Vec<(PathBuf, u64, std::time::SystemTime)> {
    let mut v: Vec<_> = std::fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| {
        let p = e.path(); let m = e.metadata().ok()?;
        let name = p.file_name()?.to_string_lossy().to_string();
        (m.is_file() && name.ends_with(".mp4") && !name.ends_with(".part.mp4")).then(|| (p, m.len(), m.modified().unwrap_or(std::time::UNIX_EPOCH)))
    }).collect();
    v.sort_by_key(|x| x.2);
    v
}

/// Apaga as prévias mais antigas até caber no limite.
fn prune_previews(dir: &std::path::Path, limit: u64) {
    let files = preview_files(dir);
    let mut total: u64 = files.iter().map(|f| f.1).sum();
    for (p, len, _) in files {
        if total <= limit { break; }
        if std::fs::remove_file(&p).is_ok() { total = total.saturating_sub(len); }
    }
}

/// Prévia leve guardada (para máquinas que não convertem ao vivo): gera uma vez e reaproveita.
/// Avisa o andamento em "play-proxy" ({ id, p }).
#[tauri::command]
async fn play_proxy(app: AppHandle, state: State<'_, AppState>, id: u64, cfg: Preset, output: bool, height: u32, fps: String, limit_mb: u64) -> Result<String, String> {
    use sha2::{Digest, Sha256};
    let info = item(&state, id)?;
    let srv = player(&app, &state)?;
    let ff = state.engine.ffmpeg()?;
    let engine = state.engine.clone();
    let enc = tauri::async_runtime::spawn_blocking(move || live_enc(&engine)).await.map_err(|e| e.to_string())??;
    let meta = std::fs::metadata(&info.path).map_err(|e| e.to_string())?;
    let mtime = meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
    let sig = format!("{}|{}|{}|{}|{}|{}|{}|{}|{}|{}", info.path.display(), meta.len(), mtime, cfg.rotate, cfg.aspect, cfg.aspect_mode, cfg.hdr_to_sdr, output, height, fps);
    let key: String = Sha256::digest(sig.as_bytes()).iter().take(12).map(|b| format!("{b:02x}")).collect();
    let dir = previews_dir(&app);
    let out = dir.join(format!("{key}.mp4"));
    if out.is_file() {
        // usada agora: fica por último na fila de limpeza
        if let Ok(f) = std::fs::File::options().write(true).open(&out) { let _ = f.set_modified(std::time::SystemTime::now()); }
        return Ok(srv.file(&format!("p{id}"), &out));
    }
    // uma por vez: a anterior é cancelada
    let cancel = Arc::new(AtomicBool::new(false));
    if let Some(old) = state.proxy_job.lock().unwrap().replace(cancel.clone()) { old.store(true, Ordering::SeqCst); }
    kill_all(&state.proxy_children);
    let tmp = dir.join(format!("{key}.part.mp4"));
    let o = LiveOpts { parts: vec![], output, height: height.clamp(240, 2160), fps: mec_core::preset::fps_rational(&fps), enc, hw: true };
    let plan = command::Plan { args: play::proxy_args(&info, &cfg, &o, &tmp), output: tmp.clone(), ..Default::default() };
    let children = state.proxy_children.clone();
    let h = app.clone();
    let res = tauri::async_runtime::spawn_blocking(move || {
        let progress = |t: &render::Tick| { let _ = h.emit("play-proxy", json!({ "id": id, "p": t.p })); };
        let logf = |_: &str| {};
        let started = |_: &std::path::Path| {};
        let hooks = render::Hooks { id: 1, children: &*children, cancel: &*cancel, progress: &progress, log: &logf, started: &started };
        let r = render::run_ffmpeg(&ff, &plan, info.duration, "preview", &hooks);
        if r.is_err() { let _ = std::fs::remove_file(&tmp); }
        r?;
        std::fs::rename(&tmp, &out).map_err(|e| e.to_string())?;
        prune_previews(&dir, limit_mb.max(200) * 1_000_000);
        Ok::<PathBuf, String>(out)
    }).await.map_err(|e| e.to_string())??;
    Ok(srv.file(&format!("p{id}"), &res))
}

/// Espaço usado pelas prévias guardadas (bytes).
#[tauri::command]
fn previews_size(app: AppHandle) -> u64 { preview_files(&previews_dir(&app)).iter().map(|f| f.1).sum() }

/// Apaga as prévias guardadas que não foram usadas nos últimos `days` dias (0 = nunca apaga por idade).
#[tauri::command]
fn previews_prune(app: AppHandle, days: u32) -> u64 {
    if days == 0 { return 0; }
    let limit = std::time::Duration::from_secs(days as u64 * 86_400);
    let now = std::time::SystemTime::now();
    let mut freed = 0;
    for (p, len, t) in preview_files(&previews_dir(&app)) {
        if now.duration_since(t).map_or(false, |age| age > limit) && std::fs::remove_file(&p).is_ok() { freed += len; }
    }
    freed
}

/// Apaga todas as prévias guardadas.
#[tauri::command]
fn previews_clear(app: AppHandle, state: State<'_, AppState>) {
    if let Some(old) = state.proxy_job.lock().unwrap().take() { old.store(true, Ordering::SeqCst); }
    kill_all(&state.proxy_children);
    for e in std::fs::read_dir(previews_dir(&app)).into_iter().flatten().flatten() { let _ = std::fs::remove_file(e.path()); }
}

// ======================================================================
// Render
// ======================================================================

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RenderResult {
    output: PathBuf,
    size: u64,
    deleted: bool,
    warnings: Vec<String>,
    /// Todos os arquivos gravados (vários quando os trechos saem separados).
    parts: Vec<PathBuf>,
}

type Children = Arc<Mutex<HashMap<u64, Child>>>;

fn kill_all(children: &Children) { render::kill_all(children); }

/// Registro simples de cada render (comando, modo, velocidade, erro), em render.log na pasta de dados.
fn log(app: &AppHandle, text: &str) {
    use std::io::Write;
    let path = store::dir(app).join("render.log");
    if std::fs::metadata(&path).map_or(false, |m| m.len() > 2_000_000) {
        let _ = std::fs::rename(&path, path.with_extension("old.log"));
    }
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(f, "[{now}] {text}");
    }
}

/// Renderiza com o motor (mec_core::render) e, se o preset pedir, manda o original para a Lixeira.
fn do_render(app: &AppHandle, engine: &Engine, info: &MediaInfo, cfg: &Preset, nm: &command::Naming, cuts: &[(f64, f64)], join: bool, id: u64,
             children: &Children, cancel: &Arc<AtomicBool>) -> Result<RenderResult, String> {
    let e = render::Engine {
        ffmpeg: engine.ffmpeg()?, ffprobe: engine.ffprobe()?,
        encoder: engine.encoder.lock().unwrap().clone(), gpu: engine.gpu.lock().unwrap().clone(),
    };
    let progress = |t: &render::Tick| {
        let _ = app.emit("render-progress", json!({ "id": id, "p": t.p, "fps": t.fps, "speed": t.speed, "eta": t.eta, "mode": t.mode }));
    };
    let logf = |s: &str| log(app, s);
    let started = |p: &std::path::Path| track(app, id, Some(p.to_path_buf()));
    let h = render::Hooks { id, children: &**children, cancel: &**cancel, progress: &progress, log: &logf, started: &started };
    // um trecho (ou nenhum): render normal; vários: separados (_01, _02...) ou juntos num arquivo
    let d = render::render_cuts(&e, info, cfg, nm, cuts, join, &h)?;
    let mut warnings = d.warnings;
    let mut deleted = false;
    if d.delete_source {
        // Vai para a Lixeira, não some de vez. Antes, a prévia solta o arquivo (o motor do player e o play ao vivo
        // deixam o vídeo aberto, e o Windows não move arquivo aberto); tenta de novo por alguns segundos
        // (antivírus e a busca do Windows também seguram o arquivo por um instante).
        let st = app.state::<AppState>();
        let mut last = String::new();
        for attempt in 0..8 {
            st.viewer.release(&info.path);
            if let Some(s) = st.player.lock().unwrap().as_ref() { s.stop("live"); }
            match trash::delete(&info.path) {
                Ok(()) => { deleted = true; break; }
                Err(e) => { last = e.to_string(); if !info.path.exists() { break; } }
            }
            std::thread::sleep(std::time::Duration::from_millis(if attempt < 3 { 250 } else { 600 }));
        }
        if !deleted {
            log(app, &format!("{} | delete source failed: {last}", info.path.display()));
            warnings.push("delete-failed".into());
        }
    }
    Ok(RenderResult { output: d.output, size: d.size, deleted, warnings, parts: d.parts })
}

/// Renderiza um vídeo e só volta quando termina. A fila (ordem, um vídeo só, parar) é controlada pela interface.
#[tauri::command]
/// `cuts`: trechos [[início, fim], ...] em segundos (vazio = arquivo inteiro); `join`: juntar num arquivo só.
async fn render(app: AppHandle, state: State<'_, AppState>, id: u64, cfg: Preset, naming: Option<command::Naming>,
                trim: Option<Vec<f64>>, cuts: Option<Vec<Vec<f64>>>, join: Option<bool>) -> Result<RenderResult, String> {
    let info = item(&state, id)?;
    let engine = state.engine.clone();
    let children = state.children.clone();
    let cancel = state.cancel.clone();
    // Só zera o "parar" quando nada está rodando (com vários vídeos ao mesmo tempo).
    if children.lock().unwrap().is_empty() { cancel.store(false, Ordering::SeqCst); }
    let nm = naming.unwrap_or_default();
    let mut cuts: Vec<(f64, f64)> = cuts.unwrap_or_default().into_iter().filter(|t| t.len() == 2).map(|t| (t[0], t[1])).collect();
    if cuts.is_empty() { if let Some(t) = trim.filter(|t| t.len() == 2) { cuts.push((t[0], t[1])); } }
    let join = join.unwrap_or(false);
    let res = tauri::async_runtime::spawn_blocking(move || {
        let r = do_render(&app, &engine, &info, &cfg, &nm, &cuts, join, id, &children, &cancel);
        track(&app, id, None);
        if let Err(e) = &r { if e != "cancelled" { log(&app, &format!("{} | error: {}", info.path.display(), command::explain(e))); } }
        r
    })
    .await
    .map_err(|e| e.to_string())?;
    // "código|detalhes": a interface mostra uma frase clara e guarda o texto técnico para "Copiar detalhes".
    res.map_err(|e| match command::explain(&e) { "unknown" => e, c if c == e => e, c => format!("{c}|{e}") })
}

/// Para só o render de um vídeo (Exportar do Cortador), sem mexer na fila.
#[tauri::command]
fn render_cancel(state: State<'_, AppState>, id: u64) {
    if let Some(mut c) = state.children.lock().unwrap().remove(&id) { let _ = c.kill(); let _ = c.wait(); }
}

#[tauri::command]
fn stop(state: State<'_, AppState>) {
    state.cancel.store(true, Ordering::SeqCst);
    kill_all(&state.children);
}

// ======================================================================
// Presets, configurações, sistema
// ======================================================================

#[tauri::command]
fn get_state(app: AppHandle, state: State<'_, AppState>) -> Value {
    let e = &state.engine;
    let loaded = store::load_presets(&app);
    json!({
        "presets": loaded.presets,
        "firstRun": loaded.first_run,
        "presetsRecovered": loaded.recovered,
        "audioDefaults": Preset::audio_defaults(),
        "imageDefaults": Preset::image_defaults(),
        "gifDefaults": Preset::gif_defaults(),
        "cameraPreset": Preset::camera_422(),
        "settings": store::load_settings(&app),
        "queue": store::load_queue(&app),
        "engine": {
            "ffmpeg": e.ffmpeg.is_some(),
            "status": *e.status.lock().unwrap(),
            "gpu": *e.gpu.lock().unwrap(),
        },
        "version": app.package_info().version.to_string(),
        "portable": update::is_portable(),
        "dataDir": store::dir(&app),
    })
}

#[tauri::command]
fn save_presets(app: AppHandle, presets: Vec<Preset>) -> Result<(), String> { store::save_presets(&app, &presets) }

#[tauri::command]
fn save_settings(app: AppHandle, settings: Value) -> Result<(), String> { store::save_settings(&app, &settings) }

#[tauri::command]
fn default_presets() -> Vec<Preset> { Preset::defaults() }

#[tauri::command]
async fn import_enc(app: AppHandle) -> Result<Vec<Preset>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let files = app.dialog().file().add_filter("Shutter Encoder preset", &["enc"]).blocking_pick_files().unwrap_or_default();
        let mut out = Vec::new();
        for f in files.into_iter().filter_map(|p| p.into_path().ok()) {
            if let Ok(text) = std::fs::read_to_string(&f) {
                let name = f.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                out.push(enc::import(&text, &name));
            }
        }
        Ok(out)
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn export_presets(app: AppHandle, presets: Vec<Preset>) -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let Some(path) = app.dialog().file().add_filter("Mec Encoder presets", &["json"]).set_file_name("Mec Encoder presets.json")
            .blocking_save_file().and_then(|p| p.into_path().ok()) else { return Ok(false) };
        let text = serde_json::to_string_pretty(&presets).map_err(|e| e.to_string())?;
        std::fs::write(path, text).map_err(|e| e.to_string())?;
        Ok(true)
    }).await.map_err(|e| e.to_string())?
}

#[tauri::command]
async fn import_presets(app: AppHandle) -> Result<Vec<Preset>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let Some(path) = app.dialog().file().add_filter("Mec Encoder presets", &["json"]).blocking_pick_file()
            .and_then(|p| p.into_path().ok()) else { return Ok(vec![]) };
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        if let Ok(list) = serde_json::from_str::<Vec<Preset>>(&text) { return Ok(list); }
        serde_json::from_str::<Preset>(&text).map(|p| vec![p]).map_err(|e| e.to_string())
    }).await.map_err(|e| e.to_string())?
}

/// Abre o Explorador de Arquivos com o arquivo selecionado.
#[tauri::command]
fn reveal(path: PathBuf) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let target = if path.exists() { path } else { path.parent().map(PathBuf::from).unwrap_or(path) };
        std::process::Command::new("explorer.exe").raw_arg(format!("/select,\"{}\"", target.display())).spawn().map_err(|e| e.to_string())?;
    }
    #[cfg(not(windows))]
    { let _ = path; }
    Ok(())
}

/// Abre o registro de renders (render.log) no Bloco de Notas.
#[tauri::command]
fn open_log(app: AppHandle) -> Result<(), String> {
    let path = store::dir(&app).join("render.log");
    if !path.exists() { log(&app, "log created"); }
    std::process::Command::new("notepad.exe").arg(path).spawn().map(|_| ()).map_err(|e| e.to_string())
}

/// Abre a pasta onde ficam presets.json e settings.json.
#[tauri::command]
fn open_data_dir(app: AppHandle) -> Result<(), String> {
    let dir = store::dir(&app);
    std::process::Command::new("explorer.exe").arg(dir).spawn().map(|_| ()).map_err(|e| e.to_string())
}

/// Abre a página do app no navegador (só endereços do GitHub do projeto).
#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
    if !url.starts_with("https://github.com/hugomec7/Mec-Encoder") { return Err("blocked".into()); }
    std::process::Command::new("explorer.exe").arg(url).spawn().map(|_| ()).map_err(|e| e.to_string())
}

/// Ao terminar a fila: "sleep" (suspender) ou "shutdown" (desligar). A interface já mostrou 60 s para cancelar.
#[tauri::command]
fn power(action: String) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const NO_WINDOW: u32 = 0x0800_0000;
        let mut c = match action.as_str() {
            // sem /f: se algum programa tiver arquivo sem salvar, o Windows pergunta antes
            "shutdown" => { let mut c = std::process::Command::new("shutdown.exe"); c.args(["/s", "/t", "0"]); c }
            "sleep" => {
                let mut c = std::process::Command::new("powershell.exe");
                c.args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command",
                        "Add-Type -AssemblyName System.Windows.Forms; [void][System.Windows.Forms.Application]::SetSuspendState('Suspend', $false, $false)"]);
                c
            }
            _ => return Err("unknown action".into()),
        };
        c.creation_flags(NO_WINDOW).spawn().map(|_| ()).map_err(|e| e.to_string())
    }
    #[cfg(not(windows))]
    { let _ = action; Err("not supported".into()) }
}

#[tauri::command]
fn notify(app: AppHandle, title: String, body: String) {
    let _ = app.notification().builder().title(title).body(body).show();
}

#[tauri::command]
fn ready(app: AppHandle, state: State<'_, AppState>) {
    show_main(&app, state.quiet.load(Ordering::SeqCst));
    if !state.ui_ready.swap(true, Ordering::SeqCst) {
        // a tela abriu: entra o que veio pela linha de comando antes dela
        let paths = std::mem::take(&mut *state.cli_paths.lock().unwrap());
        if !paths.is_empty() { add_cli(&app, paths); }
    }
}

/// A tela já escuta "ext-link": entrega o que chegou antes e daqui em diante manda direto.
#[tauri::command]
fn ext_take(state: State<'_, AppState>) -> Vec<Value> {
    let mut l = state.ext_links.lock().unwrap();
    state.ext_ready.store(true, Ordering::SeqCst);
    std::mem::take(&mut *l)
}

/// Mostra a janela. Aberta pela extensão do navegador: minimizada, sem tirar o foco de quem está no navegador.
fn show_main(app: &AppHandle, quiet: bool) {
    let Some(w) = app.get_webview_window("main") else { return };
    if w.is_visible().unwrap_or(false) { return; }
    if quiet { let _ = w.minimize(); let _ = w.show(); let _ = w.minimize(); } else { let _ = w.show(); let _ = w.set_focus(); }
}

/// `--mec-link {"urls":[...],"kind":"video"}`: pedido da extensão do navegador, entregue pelo mec-link.exe.
fn ext_arg<S: AsRef<std::ffi::OsStr>>(args: &[S]) -> Option<Value> {
    let i = args.iter().position(|a| a.as_ref() == "--mec-link")?;
    let v: Value = serde_json::from_str(&args.get(i + 1)?.as_ref().to_string_lossy()).ok()?;
    let urls: Vec<String> = v["urls"].as_array()?.iter().filter_map(|u| u.as_str())
        .filter(|u| u.starts_with("http://") || u.starts_with("https://")).take(20).map(String::from).collect();
    if urls.is_empty() { return None; }
    // "pick" = Escolher qualidade: a única que traz a janela para a frente (precisa escolher na tela)
    let kind = match v["kind"].as_str() { Some("audio") => "audio", Some("gif") => "gif", Some("pick") => "pick", _ => "video" };
    Some(json!({ "urls": urls, "kind": kind }))
}

fn ext_wants_window(v: &Value) -> bool { v["kind"] == "pick" }

/// Pedido da extensão: vai para a aba Baixar (ou espera a tela carregar). A janela não vem para a frente.
fn add_ext(app: &AppHandle, v: Value) {
    log(app, &format!("browser | {} link(s)", v["urls"].as_array().map_or(0, |a| a.len())));
    if ext_wants_window(&v) {
        if let Some(w) = app.get_webview_window("main") { let _ = w.unminimize(); let _ = w.show(); let _ = w.set_focus(); }
    }
    let state = app.state::<AppState>();
    let mut l = state.ext_links.lock().unwrap();
    if state.ext_ready.load(Ordering::SeqCst) { let _ = app.emit("ext-link", v); } else { l.push(v); }
}

/// Cartão "Baixe direto do Firefox" (aba Baixar, Opções e Novidades): o Firefox está instalado?
/// A extensão está instalada e ativa em algum perfil? (lista do próprio Firefox: Profiles\*\extensions.json)
#[tauri::command]
fn firefox_info() -> Value {
    json!({ "installed": firefox_exe().is_some(), "connected": firefox_has_extension() })
}

fn firefox_has_extension() -> bool {
    let Some(appdata) = std::env::var_os("APPDATA") else { return false };
    let profiles = PathBuf::from(appdata).join("Mozilla").join("Firefox").join("Profiles");
    std::fs::read_dir(profiles).into_iter().flatten().flatten().any(|p| {
        std::fs::read_to_string(p.path().join("extensions.json")).ok()
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .and_then(|v| v["addons"].as_array().map(|a| a.iter().any(|x| x["id"] == FIREFOX_EXT_ID && x["active"] == true)))
            .unwrap_or(false)
    })
}

/// firefox.exe pelo registro (App Paths) ou pelas pastas padrão.
fn firefox_exe() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const NO_WINDOW: u32 = 0x0800_0000;
        for root in ["HKCU", "HKLM"] {
            let key = format!(r"{root}\SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\firefox.exe");
            let out = std::process::Command::new("reg").args(["query", &key, "/ve"]).creation_flags(NO_WINDOW).output();
            if let Ok(o) = out {
                let text = String::from_utf8_lossy(&o.stdout).to_string();
                if let Some(p) = text.lines().find_map(|l| l.split("REG_SZ").nth(1)).map(|s| PathBuf::from(s.trim().trim_matches('"'))) {
                    if p.is_file() { return Some(p); }
                }
            }
        }
        for base in [std::env::var_os("ProgramFiles"), std::env::var_os("ProgramFiles(x86)"), std::env::var_os("LOCALAPPDATA")].into_iter().flatten() {
            let p = PathBuf::from(base).join("Mozilla Firefox").join("firefox.exe");
            if p.is_file() { return Some(p); }
        }
    }
    None
}

/// Link do .xpi assinado mais novo: o mesmo arquivo que o Firefox usa para atualizar a extensão.
const FIREFOX_UPDATES: &str = "https://raw.githubusercontent.com/hugomec7/Mec-Encoder/main/browser/firefox-updates.json";
const FIREFOX_XPI_FALLBACK: &str = "https://github.com/hugomec7/Mec-Encoder/releases/latest/download/MecEncoder-Firefox.xpi";
fn firefox_xpi_url() -> String {
    ureq::get(FIREFOX_UPDATES).timeout(Duration::from_secs(10)).call().ok()
        .and_then(|r| r.into_string().ok())
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v["addons"][FIREFOX_EXT_ID]["updates"].as_array()
            .and_then(|a| a.iter().filter_map(|u| u["update_link"].as_str()).last().map(String::from)))
        .unwrap_or_else(|| FIREFOX_XPI_FALLBACK.to_string())
}

/// "Instalar extensão": abre o .xpi no Firefox (mesmo que o navegador padrão seja outro). O Firefox pergunta se pode instalar.
#[tauri::command]
async fn firefox_install() -> Result<(), String> {
    let exe = firefox_exe().ok_or("firefox-missing")?;
    let url = tauri::async_runtime::spawn_blocking(firefox_xpi_url).await.map_err(|e| e.to_string())?;
    std::process::Command::new(exe).arg(url).spawn().map(|_| ()).map_err(|e| e.to_string())
}

/// Extensão do navegador: grava o manifesto do mec-link.exe e as chaves do registro (HKCU) que dizem a cada navegador
/// onde ele está. Toda vez que o app abre (vale para MSI e portátil; se a pasta mudar, corrige sozinho).
/// Firefox: https://developer.mozilla.org/en-US/docs/Mozilla/Add-ons/WebExtensions/Native_manifests
/// Chrome:  https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging
/// Edge:    https://learn.microsoft.com/en-us/microsoft-edge/extensions/developer-guide/native-messaging
const BROWSER_HOST: &str = "com.hugomec.mecencoder";
const FIREFOX_EXT_ID: &str = "mec-encoder@hugomec";
/// ID fixo da extensão no Chrome/Edge carregada sem compactação (campo "key" do manifest).
/// Os IDs dados pelas lojas (Edge Add-ons) o app descobre sozinho: chromium_store_ids().
const CHROMIUM_EXT_IDS: &[&str] = &["hkgjmkcabdbihmggfambgeacdhaemkpk"];

/// IDs da extensão do Mec Encoder instalada pela loja no Edge, Chrome ou Brave: procura em
/// <User Data>\<perfil>\Extensions\<ID>\<versão>\manifest.json a que aponta para o GitHub do Mec Encoder
/// e pede native messaging. Assim o app conhece o ID da loja sem precisar de versão nova.
fn chromium_store_ids() -> Vec<String> {
    let Some(local) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) else { return Vec::new() };
    let roots = [r"Microsoft\Edge\User Data", r"Google\Chrome\User Data", r"BraveSoftware\Brave-Browser\User Data"];
    let mut ids: Vec<String> = Vec::new();
    for root in roots {
        let rd = |p: PathBuf| std::fs::read_dir(p).into_iter().flatten().flatten();
        for profile in rd(local.join(root)) {
            for ext in rd(profile.path().join("Extensions")) {
                let id = ext.file_name().to_string_lossy().to_string();
                if id.len() != 32 || !id.bytes().all(|b| (b'a'..=b'p').contains(&b)) || ids.contains(&id) { continue; }
                let ours = rd(ext.path()).any(|ver| {
                    std::fs::read_to_string(ver.path().join("manifest.json")).ok()
                        .and_then(|t| serde_json::from_str::<Value>(t.trim_start_matches('\u{feff}')).ok())
                        .map_or(false, |m| m["homepage_url"].as_str().map_or(false, |u| u.contains("github.com/hugomec7/Mec-Encoder"))
                            && m["permissions"].as_array().map_or(false, |a| a.iter().any(|x| x == "nativeMessaging")))
                });
                if ours { ids.push(id); }
            }
        }
    }
    ids
}
fn register_browser(app: &AppHandle) {
    let dir = store::dir(app).join("browser");
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(exe) = std::env::current_exe() { let _ = std::fs::write(dir.join("app.txt"), exe.to_string_lossy().as_bytes()); }
    let Some(link) = tool_dirs(app).into_iter().map(|d| d.join("mec-link.exe")).find(|p| p.is_file()) else {
        log(app, "browser | mec-link.exe not found");
        return;
    };
    let base = |extra: (&str, Value)| {
        let mut m = json!({ "name": BROWSER_HOST, "description": "Mec Encoder", "path": link.to_string_lossy(), "type": "stdio" });
        m[extra.0] = extra.1;
        m
    };
    let mut ids: Vec<String> = CHROMIUM_EXT_IDS.iter().map(|s| s.to_string()).collect();
    for id in chromium_store_ids() { if !ids.contains(&id) { ids.push(id); } }
    let origins: Vec<String> = ids.iter().map(|id| format!("chrome-extension://{id}/")).collect();
    let hosts = [
        ("firefox.json", base(("allowed_extensions", json!([FIREFOX_EXT_ID]))), vec![r"Software\Mozilla"]),
        // Edge lê a dele primeiro; Brave, Opera e Vivaldi costumam ler a do Chrome
        ("chromium.json", base(("allowed_origins", json!(origins))), vec![r"Software\Google\Chrome", r"Software\Microsoft\Edge", r"Software\Chromium"]),
    ];
    for (name, manifest, keys) in hosts {
        let file = dir.join(name);
        let text = serde_json::to_string_pretty(&manifest).unwrap_or_default();
        if std::fs::read_to_string(&file).ok().as_deref() != Some(text.as_str()) { let _ = std::fs::write(&file, &text); }
        #[cfg(windows)]
        for k in keys {
            use std::os::windows::process::CommandExt;
            const NO_WINDOW: u32 = 0x0800_0000;
            let key = format!(r"HKCU\{k}\NativeMessagingHosts\{BROWSER_HOST}");
            let val = file.to_string_lossy().to_string();
            let now = std::process::Command::new("reg").args(["query", &key, "/ve"]).creation_flags(NO_WINDOW).output();
            if now.map_or(false, |o| String::from_utf8_lossy(&o.stdout).contains(&val)) { continue; }
            let ok = std::process::Command::new("reg").args(["add", &key, "/ve", "/t", "REG_SZ", "/d", &val, "/f"])
                .creation_flags(NO_WINDOW).stdout(Stdio::null()).stderr(Stdio::null()).status().map_or(false, |s| s.success());
            log(app, &format!("browser | {k} host {}", if ok { "registered" } else { "NOT registered" }));
        }
        #[cfg(not(windows))]
        let _ = keys;
    }
}

/// mec-encoder.exe "arquivo" "pasta" ...: só os caminhos que existem (o resto da linha, como opções do sistema, fica de fora).
fn cli_args(args: Vec<std::ffi::OsString>) -> Vec<PathBuf> {
    args.into_iter().map(PathBuf::from).filter(|p| !p.as_os_str().to_string_lossy().starts_with('-') && p.exists()).collect()
}

/// Caminhos da linha de comando: entram na fila com a predefinição padrão, sem converter.
fn add_cli(app: &AppHandle, paths: Vec<PathBuf>) {
    log(app, &format!("cli | {} path(s)", paths.len()));
    let tag = format!("cli-{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis()));
    add_paths(app.clone(), paths, Some(json!({ "tag": tag, "cli": true })));
}

// ======================================================================
// Atualização
// ======================================================================

#[tauri::command]
async fn check_update(app: AppHandle, state: State<'_, AppState>) -> Result<Option<update::Latest>, String> {
    let current = app.package_info().version.to_string();
    let res = tauri::async_runtime::spawn_blocking(move || update::check(&current)).await.map_err(|e| e.to_string())?;
    // Sem internet ou sem release publicada: não é erro para o usuário.
    let latest = res.unwrap_or(None);
    *state.latest.lock().unwrap() = latest.clone();
    Ok(latest)
}

#[tauri::command]
async fn download_update(app: AppHandle, state: State<'_, AppState>) -> Result<String, String> {
    let latest = state.latest.lock().unwrap().clone().ok_or("no update")?;
    let app2 = app.clone();
    let l2 = latest.clone();
    tauri::async_runtime::spawn_blocking(move || update::download_update(&app2, &l2)).await.map_err(|e| e.to_string())??;
    Ok(latest.version)
}

/// "Reiniciar e instalar": instala o que já foi baixado e fecha o app (o instalador abre a versão nova).
#[tauri::command]
fn apply_update(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    update::apply()?;
    kill_all(&state.children);
    kill_all(&state.proxy_children);
    state.downloads.stop_all();
    app.exit(0);
    Ok(())
}

/// Versão já baixada (o app reabriu a tela sem reiniciar): o botão já mostra "Reiniciar e instalar".
#[tauri::command]
fn update_ready() -> Option<String> { update::ready_version() }

// ======================================================================

fn main() {
    update::cleanup_old();
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, cwd| {
            // link da extensão do navegador: entra no Baixar sem trazer a janela para a frente
            if let Some(v) = ext_arg(&args) { add_ext(app, v); return; }
            if let Some(w) = app.get_webview_window("main") { let _ = w.unminimize(); let _ = w.show(); let _ = w.set_focus(); }
            // segunda chamada (mec-encoder.exe "arquivo"): os caminhos vão para a janela que já está aberta
            let base = PathBuf::from(&cwd);
            let paths = cli_args(args.into_iter().skip(1).map(|a| { let p = PathBuf::from(&a); if p.is_relative() { base.join(p) } else { p }.into_os_string() }).collect());
            if paths.is_empty() { return; }
            let state = app.state::<AppState>();
            if state.ui_ready.load(Ordering::SeqCst) { add_cli(app, paths); } else { state.cli_paths.lock().unwrap().extend(paths); }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let handle = app.handle().clone();
            let dirs = tool_dirs(&handle);
            let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
            let ext = ext_arg(&args);
            let engine = Arc::new(Engine {
                ffmpeg: tools::find("ffmpeg", &dirs),
                ffprobe: tools::find("ffprobe", &dirs),
                encoder: Mutex::new(Encoder::Nvenc),
                status: Mutex::new("checking".into()),
                gpu: Mutex::new(None),
                live: Mutex::new(None),
            });
            app.manage(AppState {
                engine: engine.clone(),
                items: Mutex::new(HashMap::new()),
                next_id: AtomicU64::new(1),
                children: Arc::new(Mutex::new(HashMap::new())),
                cancel: Arc::new(AtomicBool::new(false)),
                latest: Mutex::new(None),
                partial: Mutex::new(HashMap::new()),
                watch: Mutex::new(Vec::new()),
                seen: Mutex::new(std::fs::read_to_string(store::dir(&handle).join("watch-seen.json")).ok()
                    .and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()),
                pending: Mutex::new(HashMap::new()),
                player: Mutex::new(None),
                proxy_job: Mutex::new(None),
                proxy_children: Arc::new(Mutex::new(HashMap::new())),
                downloads: Arc::new(downloader::Downloads::default()),
                viewer: Arc::new(viewer::Viewer::default()),
                ui_ready: AtomicBool::new(false),
                cli_paths: Mutex::new(if ext.is_some() { Vec::new() } else { cli_args(args) }),
                quiet: AtomicBool::new(ext.as_ref().map_or(false, |v| !ext_wants_window(v))),
                ext_links: Mutex::new(ext.into_iter().collect()),
                ext_ready: AtomicBool::new(false),
            });
            register_browser(&handle);
            // extensão instalada pela loja do Edge/Chrome com o app aberto: o ID novo entra sozinho (confere a cada 30 s)
            let h5 = handle.clone();
            std::thread::spawn(move || {
                let mut last = chromium_store_ids();
                loop {
                    std::thread::sleep(Duration::from_secs(30));
                    let now = chromium_store_ids();
                    if now != last { register_browser(&h5); last = now; }
                }
            });
            downloader::clean_work(&handle);
            clean_partial(&handle);
            // prévias que ficaram pela metade
            for e in std::fs::read_dir(previews_dir(&handle)).into_iter().flatten().flatten() {
                if e.file_name().to_string_lossy().ends_with(".part.mp4") { let _ = std::fs::remove_file(e.path()); }
            }
            // pasta de tarefas com um LEIA-ME, e a vigia (pastas vigiadas + tarefas) a cada 2 s
            let jd = jobs_dir(&handle);
            let _ = std::fs::create_dir_all(&jd);
            let _ = std::fs::write(jd.join("README.txt"), JOBS_README);
            let h4 = handle.clone();
            std::thread::spawn(move || loop {
                std::thread::sleep(Duration::from_secs(2));
                watch_tick(&h4);
            });
            // Testa o NVENC sem travar a abertura. Sem placa NVIDIA, usa a CPU (mais lento) e avisa.
            let h2 = handle.clone();
            std::thread::spawn(move || {
                let ok = engine.ffmpeg.as_ref().map_or(false, |f| tools::nvenc_available(f));
                if !ok { *engine.encoder.lock().unwrap() = Encoder::Cpu { preset: "medium".into() }; }
                *engine.status.lock().unwrap() = if engine.ffmpeg.is_none() { "missing" } else if ok { "nvenc" } else { "cpu" }.into();
                *engine.gpu.lock().unwrap() = tools::gpu_name();
                let _ = h2.emit("engine", json!({ "status": *engine.status.lock().unwrap(), "gpu": *engine.gpu.lock().unwrap() }));
                // encoder da prévia ao vivo (testa Intel/AMD quando não há NVIDIA)
                let _ = live_enc(&engine);
            });
            // Garantia: mostra a janela mesmo se a página não avisar que carregou.
            let h3 = handle.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(2500));
                show_main(&h3, h3.state::<AppState>().quiet.load(Ordering::SeqCst));
            });
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::DragDrop(e) = event {
                let app = window.app_handle().clone();
                match e {
                    DragDropEvent::Enter { .. } | DragDropEvent::Over { .. } => { let _ = app.emit("drag", json!({ "over": true })); }
                    DragDropEvent::Leave => { let _ = app.emit("drag", json!({ "over": false })); }
                    DragDropEvent::Drop { paths, .. } => {
                        let _ = app.emit("drag", json!({ "over": false }));
                        add_paths(app, paths.clone(), None);
                    }
                    _ => {}
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            render_cancel, pick, add, pick_dir, save_queue, restore_queue, power, set_watch, job_status, open_jobs_dir, automation_info, forget, duplicate, preview, waveform, render, stop, get_state, save_presets, save_settings,
            default_presets, view_frame, view_play, view_cache, view_note, play_file, play_live, play_stop, play_proxy, previews_size, previews_clear, previews_prune, import_enc, export_presets, import_presets, reveal, open_data_dir, open_log, open_url, notify, ready, ext_take, firefox_info, firefox_install, check_update, download_update, apply_update, update_ready,
            downloader::dl_status, downloader::dl_install, downloader::dl_update, downloader::dl_start, downloader::dl_cancel, downloader::dl_open_dir, downloader::dl_clipboard, downloader::dl_play, downloader::dl_rename, downloader::dl_accounts, downloader::dl_login, downloader::dl_logout, downloader::dl_info
        ])
        .build(tauri::generate_context!())
        .expect("error while building Mec Encoder")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                if let Some(state) = app.try_state::<AppState>() {
                    state.cancel.store(true, Ordering::SeqCst);
                    kill_all(&state.children);
                    kill_all(&state.proxy_children);
                    state.downloads.stop_all();
                    state.viewer.stop();
                    if let Some(s) = state.player.lock().unwrap().take() { s.stop_all(); }
                    // espera o ffmpeg soltar o arquivo e apaga o que ficou pela metade
                    for c in state.children.lock().unwrap().values_mut() { let _ = c.wait(); }
                    for f in state.partial.lock().unwrap().values() { let _ = std::fs::remove_file(f); }
                    let _ = std::fs::remove_file(store::dir(app).join("rendering.json"));
                }
            }
        });
}

#[cfg(test)]
mod browser_tests {
    use super::chromium_store_ids;

    #[test]
    fn acha_o_id_da_loja() {
        let root = std::env::temp_dir().join("mec-store-test");
        let _ = std::fs::remove_dir_all(&root);
        let ext = |id: &str, manifest: &str| {
            let d = root.join(r"Microsoft\Edge\User Data\Default\Extensions").join(id).join("1.4.0_0");
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(d.join("manifest.json"), manifest).unwrap();
        };
        ext("abcdefghijklmnopabcdefghijklmnop", r#"{"homepage_url":"https://github.com/hugomec7/Mec-Encoder","permissions":["nativeMessaging"]}"#);
        ext("pppppppppppppppppppppppppppppppp", r#"{"homepage_url":"https://example.com","permissions":["nativeMessaging"]}"#);
        ext("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", r#"{"homepage_url":"https://github.com/hugomec7/Mec-Encoder","permissions":["storage"]}"#);
        std::env::set_var("LOCALAPPDATA", &root);
        assert_eq!(chromium_store_ids(), vec!["abcdefghijklmnopabcdefghijklmnop".to_string()]);
        let _ = std::fs::remove_dir_all(&root);
    }
}
