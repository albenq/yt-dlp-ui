mod auto_download;
mod config;
mod discover;
mod download;

use auto_download::ToolDownloadState;
use config::{Config, ConfigManager, NetworkConfig, PathsConfig, Preset};
use download::{DownloadManager, DownloadStatus, DownloadTask};
use discover::ToolInfo;

use std::path::PathBuf;
use tauri::{Manager, State};
use tauri_plugin_shell::ShellExt;

/// Tauri managed state
pub struct AppState {
    pub config: ConfigManager,
    pub downloader: DownloadManager,
    pub app_dir: String,
}

// ─── Configuration Commands ───────────────────────────────────────────

#[tauri::command]
fn get_config(state: State<AppState>) -> Result<Config, String> {
    Ok(state.config.get())
}

#[tauri::command]
fn save_config(state: State<AppState>, config: Config) -> Result<(), String> {
    state.config.set(config)
}

#[tauri::command]
fn update_paths(state: State<AppState>, paths: PathsConfig) -> Result<(), String> {
    state.config.update_paths(paths)
}

#[tauri::command]
fn update_network(state: State<AppState>, network: NetworkConfig) -> Result<(), String> {
    state.config.update_network(network)
}

#[tauri::command]
fn save_preset(state: State<AppState>, preset: Preset) -> Result<(), String> {
    state.config.upsert_preset(preset)
}

#[tauri::command]
fn delete_preset(state: State<AppState>, name: String) -> Result<(), String> {
    state.config.delete_preset(&name)
}

#[tauri::command]
fn detect_tools(state: State<AppState>) -> ToolInfo {
    let check_version = state.config.get().general.auto_detect_tools;
    discover::detect_tools(&state.app_dir, check_version)
}

#[tauri::command]
fn get_config_path(state: State<AppState>) -> String {
    // Return the path to portable-config.json
    PathBuf::from(&state.app_dir)
        .join("portable-config.json")
        .to_string_lossy()
        .to_string()
}

// ─── Download Commands ───────────────────────────────────────────────

#[tauri::command]
fn add_download(
    state: State<AppState>,
    url: String,
    format_name: String,
    output_path: String,
) -> Result<String, String> {
    let id = state.downloader.add_task(url, format_name, output_path);
    Ok(id)
}

#[tauri::command]
fn start_download(
    state: State<AppState>,
    id: String,
) -> Result<(), String> {
    let mut cfg = state.config.get();

    // Auto-detect yt-dlp if not configured (don't save to config to avoid triggering dev reload)
    if cfg.paths.yt_dlp.is_empty() {
        let tools = discover::detect_tools(&state.app_dir, cfg.general.auto_detect_tools);
        if let Some(path) = &tools.yt_dlp {
            cfg.paths.yt_dlp = path.clone();
        } else {
            return Err("未找到 yt-dlp。请前往 设置 → 自动下载 yt-dlp，或手动指定路径。".into());
        }
    }

    let yt_dlp = cfg.paths.yt_dlp.clone();
    let ffmpeg = cfg.paths.ffmpeg.clone();
    let output_dir = cfg.paths.output_dir.clone();

    // Get the preset args for this task
    let args = {
        let tasks = state.downloader.get_tasks();
        let task = tasks.iter().find(|t| t.id == id)
            .ok_or_else(|| format!("Task {} not found", id))?;
        let preset_name = &task.format_name;
        let cfg = state.config.get();
        if let Some(preset) = cfg.presets.iter().find(|p| p.name == *preset_name) {
            preset.args.clone()
        } else {
            // Default args
            "-f \"bestvideo*+bestaudio/best\" --merge-output-format mp4".to_string()
        }
    };

    // Resolve relative paths to absolute (relative to app_dir)
    let resolve_path = |p: &str| -> String {
        let path = PathBuf::from(p);
        if path.is_relative() && !p.is_empty() {
            PathBuf::from(&state.app_dir).join(&path).to_string_lossy().to_string()
        } else {
            p.to_string()
        }
    };

    let yt_dlp_abs = resolve_path(&yt_dlp);
    let ffmpeg_abs = resolve_path(&ffmpeg);
    let output_dir_abs = resolve_path(&output_dir);

    // Add proxy if configured
    let final_args = if cfg.network.proxy.is_empty() {
        args
    } else {
        format!("{} --proxy \"{}\"", args, cfg.network.proxy)
    };

    state.downloader.start_task(
        &id,
        &yt_dlp_abs,
        &ffmpeg_abs,
        &final_args,
        &output_dir_abs,
        &state.app_dir,
    )
}

#[tauri::command]
fn cancel_download(state: State<AppState>, id: String) -> Result<(), String> {
    state.downloader.cancel_task(&id)
}

#[tauri::command]
fn remove_download(state: State<AppState>, id: String) -> Result<(), String> {
    state.downloader.remove_task(&id);
    Ok(())
}

#[tauri::command]
fn get_tasks(state: State<AppState>) -> Vec<DownloadTask> {
    // Poll for progress updates and check for completions
    state.downloader.poll_progress();
    state.downloader.poll_completions();
    state.downloader.get_tasks()
}

#[tauri::command]
fn get_active_tasks(state: State<AppState>) -> Vec<DownloadTask> {
    state.downloader.poll_progress();
    let tasks = state.downloader.get_tasks();
    tasks
        .into_iter()
        .filter(|t| matches!(t.status, DownloadStatus::Running | DownloadStatus::Pending))
        .collect()
}

// ─── Open Directory ─────────────────────────────────────────────────

#[tauri::command]
fn open_output_dir(app_handle: tauri::AppHandle, path: String) -> Result<(), String> {
    // Resolve relative paths from app_dir
    let app_dir = {
        let s = app_handle.state::<AppState>();
        s.app_dir.clone()
    };
    let resolved = if path.starts_with('.') {
        PathBuf::from(&app_dir).join(&path)
    } else {
        PathBuf::from(&path)
    };
    // If path points to a file, open its parent directory
    let dir = if resolved.is_dir() { resolved }
             else { resolved.parent().unwrap_or(&resolved).to_path_buf() };
    app_handle.shell().open(dir.to_string_lossy().as_ref(), None)
        .map_err(|e| format!("无法打开目录: {}", e))?;
    Ok(())
}

// ─── Play Video ────────────────────────────────────────────────────────

#[tauri::command]
fn play_with_ffplay(state: State<AppState>, file_path: String) -> Result<(), String> {
    use std::process::Command;

    // Resolve relative file path to absolute
    let resolved = if !std::path::Path::new(&file_path).is_absolute() {
        PathBuf::from(&state.app_dir).join(&file_path)
    } else {
        PathBuf::from(&file_path)
    };

    if !resolved.exists() {
        return Err(format!("文件不存在: {}", resolved.display()));
    }

    // Search for ffplay.exe in multiple locations
    let cfg = state.config.get();
    let app_dir = &state.app_dir;

    let parent_bin = PathBuf::from(app_dir).parent().map(|p| p.join("bin").join("ffplay.exe"));
    let candidates: Vec<PathBuf> = vec![
        // 1. Alongside configured ffmpeg path
        if !cfg.paths.ffmpeg.is_empty() {
            PathBuf::from(&cfg.paths.ffmpeg).parent().map(|p| p.join("ffplay.exe"))
        } else { None },
        // 2. app_dir/bin/ffplay.exe
        Some(PathBuf::from(app_dir).join("bin").join("ffplay.exe")),
        // 3. parent(app_dir)/bin/ffplay.exe (project root when app_dir is src-tauri/)
        parent_bin,
        // 4. In the same directory as the video file
        resolved.parent().map(|p| p.join("ffplay.exe")),
        // 5. System PATH
        Some(PathBuf::from("ffplay")),
        // 6. app_dir/ffplay.exe
        Some(PathBuf::from(app_dir).join("ffplay.exe")),
    ].into_iter().flatten().collect();

    let ffplay = candidates.iter().find(|p| p.exists() || p.to_string_lossy() == "ffplay")
        .ok_or_else(|| "未找到 ffplay.exe，请将 ffplay.exe 放入 bin/ 目录或安装 ffmpeg".to_string())?;

    Command::new(ffplay)
        .arg(resolved.to_string_lossy().as_ref())
        .spawn()
        .map_err(|e| format!("无法启动 ffplay: {}", e))?;

    Ok(())
}

// ─── History ────────────────────────────────────────────────────────────

#[tauri::command]
fn clear_history(state: State<AppState>) -> Result<(), String> {
    state.downloader.clear_history();
    Ok(())
}

// ─── Format List Command ─────────────────────────────────────────────

#[derive(serde::Serialize)]
pub struct FormatEntry {
    pub id: String,
    pub ext: String,
    pub resolution: String,
    pub filesize: String,
    pub note: String,
}

#[tauri::command]
fn list_formats(url: String) -> Result<Vec<FormatEntry>, String> {
    let output = std::process::Command::new("yt-dlp")
        .arg("-F")
        .arg(&url)
        .output()
        .map_err(|e| format!("Failed to run yt-dlp -F: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("yt-dlp error: {}", stderr));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut formats = Vec::new();
    let mut in_table = false;

    for line in stdout.lines() {
        if line.starts_with("ID") && line.contains("EXT") {
            in_table = true;
            continue;
        }
        if in_table && line.trim().is_empty() {
            break;
        }
        if !in_table {
            continue;
        }

        // Parse format line
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 3 {
            let id = parts[0].to_string();
            let ext = parts[1].to_string();
            let resolution = if parts.len() > 2 { parts[2].to_string() } else { String::new() };
            let filesize = parts.iter().find(|p| p.contains("MiB") || p.contains("KiB") || p.contains("GiB"))
                .map(|s| s.to_string()).unwrap_or_default();
            let note = if parts.len() > 3 {
                parts[3..].join(" ")
            } else { String::new() };

            // Skip non-format lines and audio-only
            if id.parse::<u32>().is_ok() || id.starts_with("sb") {
                formats.push(FormatEntry { id, ext, resolution, filesize, note });
            }
        }
    }

    Ok(formats)
}

// ─── App Entry Point ─────────────────────────────────────────────────

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Determine application directory
    let app_dir = std::env::current_dir()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();

    let config_path = PathBuf::from(&app_dir).join("portable-config.json");
    let config_manager = ConfigManager::new(config_path);
    let mut download_manager = DownloadManager::new();
    let history_path = PathBuf::from(&app_dir).join("download-history.json");
    download_manager.set_history(history_path, config_manager.get().general.keep_history);
    let app_dir_for_setup = app_dir.clone();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init())
        .setup(move |app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            // Register managed state
            app.manage(AppState {
                config: config_manager,
                downloader: download_manager,
                app_dir: app_dir_for_setup,
            });
            app.manage(ToolDownloadState::default());

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_config,
            save_config,
            update_paths,
            update_network,
            save_preset,
            delete_preset,
            detect_tools,
            get_config_path,
            add_download,
            start_download,
            cancel_download,
            remove_download,
            get_tasks,
            get_active_tasks,
            clear_history,
            list_formats,
            open_output_dir,
            play_with_ffplay,
            auto_download::download_tool,
            auto_download::cancel_tool_download,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
