use serde::{Deserialize, Serialize};
use std::path::Path;

/// Result of tool detection
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolInfo {
    pub yt_dlp: Option<String>,
    pub ffmpeg: Option<String>,
    pub ffprobe: Option<String>,
    pub ffplay: Option<String>,
    pub yt_dlp_version: Option<String>,
    pub ffmpeg_version: Option<String>,
}

/// Detect yt-dlp and ffmpeg in the application directory and system PATH
/// `check_version` controls whether to spawn subprocesses to get version strings
/// (set to false on startup to avoid command window flashing)
pub fn detect_tools(app_dir: &str, check_version: bool) -> ToolInfo {
    let mut info = ToolInfo {
        yt_dlp: None,
        ffmpeg: None,
        ffprobe: None,
        ffplay: None,
        yt_dlp_version: None,
        ffmpeg_version: None,
    };

    // Directories to search
    let mut dirs: Vec<std::path::PathBuf> = Vec::new();
    let app_path = Path::new(app_dir);
    dirs.push(app_path.to_path_buf());

    let bin_path = app_path.join("bin");
    if bin_path.exists() { dirs.push(bin_path); }

    // Also check parent/bin/
    if let Some(parent) = app_path.parent() {
        let parent_bin = parent.join("bin");
        if parent_bin.exists() { dirs.push(parent_bin); }
    }

    let yt_names = tool_names(true);
    let ff_names = tool_names(false);

    for dir in &dirs {
        if info.yt_dlp.is_none() {
            for name in &yt_names {
                let path = dir.join(name);
                if path.exists() {
                    let p = path.to_string_lossy().to_string();
                    info.yt_dlp = Some(p.clone());
                    if check_version { info.yt_dlp_version = get_version(&p, "--version"); }
                    break;
                }
            }
        }
        if info.ffmpeg.is_none() {
            for name in &ff_names {
                let path = dir.join(name);
                if path.exists() {
                    let p = path.to_string_lossy().to_string();
                    info.ffmpeg = Some(p.clone());
                    if check_version { info.ffmpeg_version = get_version(&p, "-version"); }
                    break;
                }
            }
        }
        if info.ffplay.is_none() {
            for name in &ffplay_names() {
                let path = dir.join(name);
                if path.exists() {
                    info.ffplay = Some(path.to_string_lossy().to_string());
                    break;
                }
            }
        }
    }

    // Check ffprobe and ffplay alongside ffmpeg
    if let Some(ref ffmpeg_path) = info.ffmpeg {
        if let Some(dir) = Path::new(ffmpeg_path).parent() {
            for name in &ffprobe_names() {
                let path = dir.join(name);
                if path.exists() {
                    info.ffprobe = Some(path.to_string_lossy().to_string());
                    break;
                }
            }
            // Also check for ffplay in the same directory
            for name in &ffplay_names() {
                let path = dir.join(name);
                if path.exists() {
                    info.ffplay = Some(path.to_string_lossy().to_string());
                    break;
                }
            }
        }
    }

    // System PATH fallback
    if info.yt_dlp.is_none() {
        if let Some(path) = which("yt-dlp") {
            let p = path.clone();
            info.yt_dlp = Some(p.clone());
            if check_version { info.yt_dlp_version = get_version(&p, "--version"); }
        }
    }
    if info.ffmpeg.is_none() {
        if let Some(path) = which("ffmpeg") {
            let p = path.clone();
            info.ffmpeg = Some(p.clone());
            if check_version { info.ffmpeg_version = get_version(&p, "-version"); }
        }
    }
    if info.ffprobe.is_none() {
        if let Some(path) = which("ffprobe") {
            info.ffprobe = Some(path);
        }
    }
    if info.ffplay.is_none() {
        if let Some(path) = which("ffplay") {
            info.ffplay = Some(path);
        }
    }

    info
}

fn tool_names(is_ytdlp: bool) -> Vec<String> {
    let base = if is_ytdlp { "yt-dlp" } else { "ffmpeg" };
    if cfg!(target_os = "windows") {
        vec![format!("{}.exe", base), base.to_string()]
    } else {
        vec![base.to_string()]
    }
}

fn ffprobe_names() -> Vec<String> {
    if cfg!(target_os = "windows") {
        vec!["ffprobe.exe".into(), "ffprobe".into()]
    } else {
        vec!["ffprobe".into()]
    }
}

fn ffplay_names() -> Vec<String> {
    if cfg!(target_os = "windows") {
        vec!["ffplay.exe".into(), "ffplay".into()]
    } else {
        vec!["ffplay".into()]
    }
}

/// Get version string from a command
fn get_version(path: &str, arg: &str) -> Option<String> {
    std::process::Command::new(path)
        .arg(arg)
        .output()
        .ok()
        .and_then(|output| {
            let out = String::from_utf8_lossy(&output.stdout);
            let first_line = out.lines().next()?;
            Some(first_line.trim().to_string())
        })
}

/// Simple which() implementation - check PATH for executable
fn which(name: &str) -> Option<String> {
    let exe_name = if cfg!(target_os = "windows") && !name.ends_with(".exe") {
        format!("{}.exe", name)
    } else {
        name.to_string()
    };

    if let Ok(paths) = std::env::var("PATH") {
        for dir in std::env::split_paths(&paths) {
            let full_path = dir.join(&exe_name);
            if full_path.exists() {
                return Some(full_path.to_string_lossy().to_string());
            }
        }
    }
    None
}
