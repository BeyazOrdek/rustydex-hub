use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::PathBuf;
use std::process::Command;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug)]
pub struct AppDef {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub glyph: &'static str,
    pub rgb: (u8, u8, u8),
    pub repo: &'static str,
    pub exe_name: &'static str,
    pub dev_path: &'static str,
    pub default_version: &'static str,
}

pub const APPS: &[AppDef] = &[
    AppDef {
        id: "rusty-photos",
        name: "Rusty Photos",
        description: "53 ms açılışlı ultra hızlı fotoğraf ve sesli video görüntüleyici (44 format).",
        glyph: "P",
        rgb: (96, 205, 255),
        repo: "BeyazOrdek/rust-photos",
        exe_name: "rusty-photos.exe",
        dev_path: r"C:\Users\PC\Desktop\AI-Project\rusty-photos\target\release\rusty-photos.exe",
        default_version: "v0.2.0",
    },
    AppDef {
        id: "rusty-convert",
        name: "Rusty Convert",
        description: "Sürükle-bırak ve sağ tık destekli toplu fotoğraf, video ve ses dönüştürücü.",
        glyph: "C",
        rgb: (74, 222, 128),
        repo: "BeyazOrdek/rusty-convert",
        exe_name: "rusty-convert.exe",
        dev_path: r"C:\Users\PC\Desktop\AI-Project\rusty-convert\target\release\rusty-convert.exe",
        default_version: "v0.1.0",
    },
    AppDef {
        id: "rusty-downloader",
        name: "Rusty Downloader",
        description: "YouTube, TikTok, Instagram, X ve daha fazlasından video / MP3 indirici.",
        glyph: "D",
        rgb: (192, 132, 252),
        repo: "BeyazOrdek/rusty-downloader",
        exe_name: "rusty-downloader.exe",
        dev_path: r"C:\Users\PC\Desktop\AI-Project\rusty-downloader\target\release\rusty-downloader.exe",
        default_version: "v0.1.0",
    },
    AppDef {
        id: "rusty-drop",
        name: "Rusty Drop",
        description: "Aynı Wi-Fi'de QR kodla PC ↔ Telefon kablosuz, sıfır kurulum dosya paylaşımı.",
        glyph: "⇄",
        rgb: (45, 212, 191),
        repo: "BeyazOrdek/rusty-drop",
        exe_name: "rusty-drop.exe",
        dev_path: r"C:\Users\PC\Desktop\AI-Project\rusty-drop\target\release\rusty-drop.exe",
        default_version: "v0.1.0",
    },
];

pub fn install_dir() -> PathBuf {
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        PathBuf::from(local).join("Rustydex").join("bin")
    } else if let Some(home) = std::env::var_os("USERPROFILE") {
        PathBuf::from(home).join(".rustydex").join("bin")
    } else {
        PathBuf::from("rustydex-bin")
    }
}

fn state_file() -> PathBuf {
    install_dir().join("versions.json")
}

#[derive(Default, Serialize, Deserialize)]
pub struct LocalVersions {
    pub versions: HashMap<String, String>,
}

impl LocalVersions {
    pub fn load() -> Self {
        let path = state_file();
        fs::read_to_string(path)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let dir = install_dir();
        let _ = fs::create_dir_all(&dir);
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(state_file(), json);
        }
    }
}

pub fn installed_exe(app: &AppDef) -> Option<PathBuf> {
    let installed = install_dir().join(app.exe_name);
    if installed.is_file() {
        return Some(installed);
    }
    let dev = PathBuf::from(app.dev_path);
    if dev.is_file() {
        return Some(dev);
    }
    None
}

pub fn launch_app(app: &AppDef) -> Result<(), String> {
    let exe = installed_exe(app).ok_or_else(|| format!("{} henüz kurulu değil.", app.name))?;
    Command::new(exe)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Başlatılamadı: {e}"))
}

pub fn open_url(url: &str) {
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("rundll32.exe")
            .args(["url.dll,FileProtocolHandler", url])
            .spawn();
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = Command::new("xdg-open").arg(url).spawn();
    }
}

pub fn open_folder(path: &PathBuf) {
    let _ = fs::create_dir_all(path);
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("explorer").arg(path).spawn();
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = Command::new("xdg-open").arg(path).spawn();
    }
}

#[derive(Clone, Debug)]
pub struct ReleaseInfo {
    pub tag: String,
    pub download_url: String,
}

pub fn fetch_latest_release(repo: &str, exe_name: &str) -> Result<ReleaseInfo, String> {
    let url = format!("https://api.github.com/repos/{repo}/releases/latest");
    let resp = ureq::get(&url)
        .set("User-Agent", "rustydex-hub/0.1")
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("Sürüm kontrol edilemedi: {e}"))?;

    let json: serde_json::Value = resp
        .into_json()
        .map_err(|e| format!("Yanıt okunamadı: {e}"))?;

    let tag = json["tag_name"]
        .as_str()
        .ok_or_else(|| "Release etiketi bulunamadı.".to_string())?
        .to_string();

    let assets = json["assets"]
        .as_array()
        .ok_or_else(|| "Release dosyası bulunamadı.".to_string())?;

    let download_url = assets
        .iter()
        .find(|a| {
            a["name"]
                .as_str()
                .is_some_and(|n| n.eq_ignore_ascii_case(exe_name))
        })
        .and_then(|a| a["browser_download_url"].as_str())
        .ok_or_else(|| format!("{exe_name} asset'i bulunamadı."))?
        .to_string();

    Ok(ReleaseInfo { tag, download_url })
}

pub fn download_and_install(app: &AppDef, release: &ReleaseInfo) -> Result<PathBuf, String> {
    let dir = install_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("Klasör oluşturulamadı: {e}"))?;

    let resp = ureq::get(&release.download_url)
        .set("User-Agent", "rustydex-hub/0.1")
        .call()
        .map_err(|e| format!("İndirilemedi: {e}"))?;

    let mut bytes = Vec::new();
    resp.into_reader()
        .take(100 * 1024 * 1024)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("Okuma hatası: {e}"))?;

    let tmp_path = dir.join(format!("{}.tmp", app.exe_name));
    let final_path = dir.join(app.exe_name);
    fs::write(&tmp_path, &bytes).map_err(|e| format!("Yazma hatası: {e}"))?;
    fs::rename(&tmp_path, &final_path).map_err(|e| {
        let _ = fs::remove_file(&tmp_path);
        format!("Dosya değiştirilemedi (uygulama açıksa kapatın): {e}")
    })?;

    let mut local = LocalVersions::load();
    local
        .versions
        .insert(app.id.to_string(), release.tag.clone());
    local.save();

    Ok(final_path)
}
