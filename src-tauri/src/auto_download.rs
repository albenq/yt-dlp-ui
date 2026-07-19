use std::fs;
use std::io::{BufReader, Read, Write};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

/// Progress payload sent to frontend via Tauri events
#[derive(Clone, serde::Serialize)]
pub struct DownloadProgress {
    pub tool: String,
    pub progress: f64,
    pub status: String,
    pub message: String,
}

/// Shared cancel flags for tool downloads (managed in Tauri state)
pub struct ToolDownloadState {
    pub cancel_yt_dlp: Arc<AtomicBool>,
    pub cancel_ffmpeg: Arc<AtomicBool>,
}

impl Default for ToolDownloadState {
    fn default() -> Self {
        Self {
            cancel_yt_dlp: Arc::new(AtomicBool::new(false)),
            cancel_ffmpeg: Arc::new(AtomicBool::new(false)),
        }
    }
}

// ─── Internal Helpers ───────────────────────────────────────────────────

fn emit_progress(app_handle: &AppHandle, tool: &str, progress: f64, status: &str, message: &str) {
    let _ = app_handle.emit("tool-download-progress", DownloadProgress {
        tool: tool.to_string(),
        progress,
        status: status.to_string(),
        message: message.to_string(),
    });
}

fn download_file(
    url: &str,
    dest: &std::path::Path,
    tool: &str,
    app_handle: &AppHandle,
    cancel: &Arc<AtomicBool>,
) -> Result<(), String> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(30))
        .timeout_read(Duration::from_secs(120))
        .build();
    let response = agent
        .get(url)
        .call()
        .map_err(|e| format!("连接失败: {}", e))?;

    let total: u64 = response
        .header("content-length")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);

    let mut file = fs::File::create(dest).map_err(|e| format!("创建文件失败: {}", e))?;
    let mut reader = BufReader::new(response.into_reader());
    let mut buf = [0u8; 8192];
    let mut downloaded = 0u64;
    let mut last_pct = 0i32;

    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err("下载已取消".into());
        }
        let n = reader.read(&mut buf).map_err(|e| format!("读取数据失败: {}", e))?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n]).map_err(|e| format!("写入文件失败: {}", e))?;
        downloaded += n as u64;

        if total > 0 {
            let pct = (downloaded as f64 / total as f64) * 100.0;
            let pct_i = pct as i32;
            if pct_i > last_pct {
                last_pct = pct_i;
                emit_progress(app_handle, tool, pct, "downloading",
                    &format!("正在下载 {}... {:.1}%", tool, pct));
            }
        }
    }
    Ok(())
}

// ─── Public API ─────────────────────────────────────────────────────────

/// Download yt-dlp.exe to app_dir/bin/ and return path
/// Prefers parent/bin/ if app_dir is a subdirectory (e.g. src-tauri/)
pub fn download_yt_dlp(app_handle: &AppHandle, app_dir: &str) -> Result<String, String> {
    let app_path = PathBuf::from(app_dir);
    let bin_dir = if let Some(parent) = app_path.parent() {
        let pb = parent.join("bin");
        if pb.exists() || !app_path.join("bin").exists() { pb } else { app_path.join("bin") }
    } else {
        app_path.join("bin")
    };
    fs::create_dir_all(&bin_dir).map_err(|e| format!("创建目录失败: {}", e))?;
    let dest = bin_dir.join("yt-dlp.exe");

    // Skip if already exists and working
    if dest.exists() {
        if let Ok(output) = std::process::Command::new(&dest).arg("--version").output() {
            if let Ok(ver) = String::from_utf8(output.stdout) {
                if !ver.trim().is_empty() {
                    emit_progress(app_handle, "yt-dlp", 100.0, "completed",
                        &format!("yt-dlp {} 已存在", ver.trim()));
                    return Ok(dest.to_string_lossy().to_string());
                }
            }
        }
    }

    emit_progress(app_handle, "yt-dlp", 0.0, "downloading", "正在连接下载服务器...");
    let state = app_handle.state::<ToolDownloadState>();
    download_file(
        "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe",
        &dest, "yt-dlp", app_handle, &state.cancel_yt_dlp,
    )?;

    emit_progress(app_handle, "yt-dlp", 100.0, "completed", "yt-dlp 下载完成");
    Ok(dest.to_string_lossy().to_string())
}

/// Download ffmpeg.zip, extract ffmpeg.exe + ffprobe.exe to bin/
pub fn download_ffmpeg(app_handle: &AppHandle, app_dir: &str) -> Result<(String, String), String> {
    let app_path = PathBuf::from(app_dir);
    let bin_dir = if let Some(parent) = app_path.parent() {
        let pb = parent.join("bin");
        if pb.exists() || !app_path.join("bin").exists() { pb } else { app_path.join("bin") }
    } else {
        app_path.join("bin")
    };
    fs::create_dir_all(&bin_dir).map_err(|e| format!("创建目录失败: {}", e))?;
    let zip_path = bin_dir.join("ffmpeg-temp.zip");
    let ffmpeg_dest = bin_dir.join("ffmpeg.exe");
    let ffprobe_dest = bin_dir.join("ffprobe.exe");

    // Skip if ffmpeg already exists
    if ffmpeg_dest.exists() {
        if let Ok(output) = std::process::Command::new(&ffmpeg_dest).arg("-version").output() {
            if let Ok(ver) = String::from_utf8(output.stdout) {
                let first = ver.lines().next().unwrap_or("").to_string();
                emit_progress(app_handle, "ffmpeg", 100.0, "completed", &first);
                let fp = if ffprobe_dest.exists() {
                    ffprobe_dest.to_string_lossy().to_string()
                } else { String::new() };
                return Ok((ffmpeg_dest.to_string_lossy().to_string(), fp));
            }
        }
    }

    emit_progress(app_handle, "ffmpeg", 0.0, "downloading", "正在连接下载服务器...");
    let state = app_handle.state::<ToolDownloadState>();
    download_file(
        "https://github.com/BtbN/FFmpeg-Builds/releases/latest/download/ffmpeg-master-latest-win64-gpl.zip",
        &zip_path, "ffmpeg", app_handle, &state.cancel_ffmpeg,
    )?;

    emit_progress(app_handle, "ffmpeg", 90.0, "extracting", "正在解压 ffmpeg...");

    let zip_file = fs::File::open(&zip_path).map_err(|e| format!("打开压缩包失败: {}", e))?;
    let mut archive = zip::ZipArchive::new(zip_file).map_err(|e| format!("读取压缩包失败: {}", e))?;

    let mut found_ffmpeg = false;
    let mut found_ffprobe = false;

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| format!("读取条目失败: {}", e))?;
        let name = entry.name().to_string();
        let target = if name.ends_with("/ffmpeg.exe") { Some(&ffmpeg_dest) }
                     else if name.ends_with("/ffprobe.exe") { Some(&ffprobe_dest) }
                     else { None };

        if let Some(dest) = target {
            let mut out = fs::File::create(dest).map_err(|e| format!("创建文件失败: {}", e))?;
            std::io::copy(&mut entry, &mut out).map_err(|e| format!("解压失败: {}", e))?;
            if name.ends_with("/ffmpeg.exe") { found_ffmpeg = true; }
            else { found_ffprobe = true; }
        }
    }

    let _ = fs::remove_file(&zip_path);
    if !found_ffmpeg { return Err("压缩包中未找到 ffmpeg.exe".into()); }

    let ffmpeg_path = ffmpeg_dest.to_string_lossy().to_string();
    let ffprobe_path = if found_ffprobe { ffprobe_dest.to_string_lossy().to_string() } else { String::new() };

    emit_progress(app_handle, "ffmpeg", 100.0, "completed", "ffmpeg 下载完成");
    Ok((ffmpeg_path, ffprobe_path))
}

// ─── IPC Commands ───────────────────────────────────────────────────────

#[tauri::command]
pub fn download_tool(app_handle: tauri::AppHandle, tool: String) -> Result<(), String> {
    // Get app_dir from AppState
    let app_dir = {
        let state = app_handle.state::<crate::AppState>();
        state.app_dir.clone()
    };
    std::thread::spawn(move || {
        let result: Result<(), String> = match tool.as_str() {
            "yt-dlp" => match download_yt_dlp(&app_handle, &app_dir) {
                Ok(path) => { update_path_in_config(&app_dir, "yt_dlp", &path); Ok(()) }
                Err(e) => Err(e),
            },
            "ffmpeg" => match download_ffmpeg(&app_handle, &app_dir) {
                Ok((ffmpeg_path, ffprobe_path)) => {
                    update_path_in_config(&app_dir, "ffmpeg", &ffmpeg_path);
                    if !ffprobe_path.is_empty() {
                        update_path_in_config(&app_dir, "ffprobe", &ffprobe_path);
                    }
                    Ok(())
                }
                Err(e) => Err(e),
            },
            _ => Err(format!("未知工具: {}", tool)),
        };
        if let Err(e) = result {
            let _ = app_handle.emit("tool-download-progress", DownloadProgress {
                tool,
                progress: 0.0,
                status: "error".into(),
                message: e,
            });
        }
    });
    Ok(())
}

#[tauri::command]
pub fn cancel_tool_download(app_handle: tauri::AppHandle, tool: String) -> Result<(), String> {
    let state = app_handle.state::<ToolDownloadState>();
    match tool.as_str() {
        "yt-dlp" => state.cancel_yt_dlp.store(true, Ordering::Relaxed),
        "ffmpeg" => state.cancel_ffmpeg.store(true, Ordering::Relaxed),
        _ => return Err(format!("未知工具: {}", tool)),
    }
    Ok(())
}

fn update_path_in_config(app_dir: &str, key: &str, value: &str) {
    let config_path = PathBuf::from(app_dir).join("portable-config.json");
    if let Ok(content) = fs::read_to_string(&config_path) {
        if let Ok(mut v) = serde_json::from_str::<serde_json::Value>(&content) {
            v["paths"][key] = serde_json::Value::String(value.to_string());
            if let Ok(json) = serde_json::to_string_pretty(&v) {
                let _ = fs::write(&config_path, &json);
            }
        }
    }
}
