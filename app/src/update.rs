//! Atualização dentro do app.
//!
//! Cada versão publicada no GitHub tem um `latest.json` com o instalador (.msi), o .exe portátil
//! e o SHA-256 de cada um. O app compara a versão, baixa o arquivo certo, confere o hash e:
//! - instalado (.msi): roda `msiexec` em modo passivo e reabre o app;
//! - portátil: troca o próprio .exe (renomeia o atual para .old) e reabre.
//! As configurações ficam em %APPDATA%, então nada se perde.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter};

pub const LATEST_URL: &str = "https://github.com/hugomec7/Mec-Encoder/releases/latest/download/latest.json";

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Asset {
    pub url: String,
    pub sha256: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Latest {
    pub version: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub notes_pt: String,
    pub msi: Asset,
    pub portable: Asset,
}

fn parse(v: &str) -> Vec<u64> {
    v.trim().trim_start_matches('v').split(['.', '-', '+']).take(3).map(|p| p.parse().unwrap_or(0)).collect()
}

/// Versão de teste ("0.3.13-teste.1") é anterior à final de mesmo número ("0.3.13"): quem testou recebe a final.
pub fn newer(remote: &str, local: &str) -> bool {
    let (r, l) = (parse(remote), parse(local));
    r > l || (r == l && is_test(local) && !is_test(remote))
}

fn is_test(v: &str) -> bool { v.trim().trim_start_matches('v').contains('-') }

/// Portátil = existe `portable.ini` ao lado do .exe.
pub fn is_portable() -> bool {
    std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join("portable.ini").is_file())).unwrap_or(false)
}

/// Remove o .exe antigo que sobrou de uma atualização portátil.
pub fn cleanup_old() {
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::fs::remove_file(exe.with_extension("old"));
    }
}

pub fn check(current: &str) -> Result<Option<Latest>, String> {
    let resp = ureq::get(LATEST_URL).timeout(Duration::from_secs(12)).call().map_err(|e| e.to_string())?;
    let latest: Latest = serde_json::from_reader(resp.into_reader()).map_err(|e| e.to_string())?;
    Ok(newer(&latest.version, current).then_some(latest))
}

fn download(app: &AppHandle, asset: &Asset, dest: &Path) -> Result<(), String> {
    let resp = ureq::get(&asset.url).timeout(Duration::from_secs(600)).call().map_err(|e| e.to_string())?;
    let total: u64 = resp.header("Content-Length").and_then(|s| s.parse().ok()).unwrap_or(0);
    let mut reader = resp.into_reader();
    let mut file = std::fs::File::create(dest).map_err(|e| e.to_string())?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 256 * 1024];
    let mut done: u64 = 0;
    let mut last = std::time::Instant::now();
    loop {
        let n = reader.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 { break; }
        file.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        hasher.update(&buf[..n]);
        done += n as u64;
        if last.elapsed() > Duration::from_millis(150) {
            last = std::time::Instant::now();
            let _ = app.emit("update-progress", json!({ "done": done, "total": total }));
        }
    }
    file.flush().map_err(|e| e.to_string())?;
    let got = format!("{:x}", hasher.finalize());
    if !asset.sha256.is_empty() && !got.eq_ignore_ascii_case(&asset.sha256) {
        let _ = std::fs::remove_file(dest);
        return Err("checksum mismatch".into());
    }
    let _ = app.emit("update-progress", json!({ "done": done, "total": done }));
    Ok(())
}

fn detached(program: &str, args: &[String]) -> Result<(), String> {
    let mut c = std::process::Command::new(program);
    c.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // Sem DETACHED_PROCESS: com ele o cmd fica sem console e o ping/msiexec abrem uma janela preta nova.
        // CREATE_NO_WINDOW dá um console escondido que os filhos herdam; o processo continua depois que o app fecha.
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        c.creation_flags(CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW);
    }
    c.spawn().map(|_| ()).map_err(|e| e.to_string())
}

/// Atualização em dois passos (como no MecDrive): `download` baixa e confere (barra no botão) e guarda o arquivo;
/// `apply` fecha e instala. Entre os dois o app continua normal, com o botão "Reiniciar e instalar".
static READY: std::sync::Mutex<Option<(PathBuf, String)>> = std::sync::Mutex::new(None);

fn tmp_dir() -> Result<PathBuf, String> {
    let tmp: PathBuf = std::env::temp_dir().join("MecEncoderUpdate");
    std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    Ok(tmp)
}

/// 1º passo: baixa o instalador (MSI) ou o zip portátil e confere o SHA-256.
pub fn download_update(app: &AppHandle, latest: &Latest) -> Result<(), String> {
    let tmp = tmp_dir()?;
    let _ = app.emit("update-progress", json!({ "done": 0, "total": 1 }));
    let (asset, file) = if is_portable() {
        (&latest.portable, tmp.join(format!("MecEncoder_{}_x64_portable.zip", latest.version)))
    } else {
        (&latest.msi, tmp.join(format!("MecEncoder_{}_x64.msi", latest.version)))
    };
    download(app, asset, &file)?;
    *READY.lock().unwrap() = Some((file, latest.version.clone()));
    Ok(())
}

/// Versão já baixada e pronta para instalar (o botão vira "Reiniciar e instalar").
pub fn ready_version() -> Option<String> {
    READY.lock().unwrap().as_ref().filter(|(f, _)| f.is_file()).map(|(_, v)| v.clone())
}

/// 2º passo: instala o que foi baixado. Se der certo, o app precisa fechar logo em seguida.
pub fn apply() -> Result<(), String> {
    let (file, _) = READY.lock().unwrap().clone().filter(|(f, _)| f.is_file()).ok_or("no update downloaded")?;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    if is_portable() {
        // extrai o zip baixado por cima da pasta do app
        let dir = exe.parent().ok_or("no app folder")?.to_path_buf();
        let old = exe.with_extension("old");
        let _ = std::fs::remove_file(&old);
        std::fs::rename(&exe, &old).map_err(|e| e.to_string())?;
        if let Err(e) = extract_portable(&file, &dir, &exe) {
            let _ = std::fs::remove_file(&exe);
            let _ = std::fs::rename(&old, &exe);
            return Err(e);
        }
        detached(&exe.to_string_lossy(), &[])
    } else {
        // Espera o app fechar, instala por cima (as configurações ficam) e abre a versão nova.
        let script = tmp_dir()?.join("update.cmd");
        let body = format!(
            "@echo off\r\nping -n 3 127.0.0.1 >nul\r\nmsiexec /i \"{}\" /passive /norestart\r\nstart \"\" \"{}\"\r\n",
            file.display(), exe.display()
        );
        std::fs::write(&script, body).map_err(|e| e.to_string())?;
        detached("cmd.exe", &["/C".into(), script.to_string_lossy().into_owned()])
    }
}

/// Extrai o zip portátil ("Mec Encoder/...") dentro da pasta do app. O .exe novo vai no lugar do atual.
fn extract_portable(zip_path: &Path, dir: &Path, exe: &Path) -> Result<(), String> {
    let file = std::fs::File::open(zip_path).map_err(|e| e.to_string())?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
    let mut got_exe = false;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
        if entry.is_dir() { continue; }
        let Some(name) = entry.enclosed_name() else { continue };
        // tira a pasta de cima ("Mec Encoder/")
        let rel: PathBuf = name.components().skip(1).collect();
        if rel.as_os_str().is_empty() || rel == Path::new("portable.ini") { continue; }
        let is_exe = rel.extension().map_or(false, |e| e.eq_ignore_ascii_case("exe")) && rel.parent().map_or(true, |p| p.as_os_str().is_empty());
        let dest = if is_exe { got_exe = true; exe.to_path_buf() } else { dir.join(&rel) };
        if let Some(parent) = dest.parent() { std::fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
        let mut out = std::fs::File::create(&dest).map_err(|e| e.to_string())?;
        std::io::copy(&mut entry, &mut out).map_err(|e| e.to_string())?;
    }
    if got_exe { Ok(()) } else { Err("update package has no app".into()) }
}

#[cfg(test)]
mod tests {
    use super::newer;

    #[test]
    fn versao_de_teste() {
        assert!(newer("0.3.13", "0.3.12"));
        assert!(!newer("0.3.12", "0.3.13"));
        assert!(!newer("0.3.13", "0.3.13"));
        assert!(newer("0.3.13", "0.3.13-teste.1"));      // teste -> final de mesmo número
        assert!(!newer("0.3.13-teste.2", "0.3.13"));     // final não volta para teste
        assert!(!newer("0.3.12", "0.3.13-teste.1"));
        assert!(newer("v0.3.14", "0.3.13-teste.1"));
    }
}
