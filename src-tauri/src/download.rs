use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

/// Status of a download task
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum DownloadStatus {
    Pending,
    Running,
    Paused,
    Completed,
    Failed(String),
    Cancelled,
}

/// Download task information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadTask {
    pub id: String,
    pub url: String,
    pub title: String,
    pub status: DownloadStatus,
    pub progress: f64,
    pub speed: String,
    pub eta: String,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub format_name: String,
    pub output_path: String,
    pub file_path: Option<String>,
    pub created_at: String,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
}

impl DownloadTask {
    pub fn new(url: String, format_name: String, output_path: String) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            url,
            title: String::new(),
            status: DownloadStatus::Pending,
            progress: 0.0,
            speed: String::new(),
            eta: String::new(),
            downloaded_bytes: 0,
            total_bytes: 0,
            format_name,
            output_path,
            file_path: None,
            created_at: Utc::now().format("%Y-%m-%d %H:%M:%S").to_string(),
            started_at: None,
            completed_at: None,
        }
    }
}

pub type ProgressSender = tokio::sync::mpsc::UnboundedSender<(String, f64, String, String, u64, u64)>;
pub type CompletionSender = tokio::sync::mpsc::UnboundedSender<String>;
pub type CompletionReceiver = tokio::sync::mpsc::UnboundedReceiver<String>;

/// Download manager - handles concurrent downloads and queue management
pub struct DownloadManager {
    tasks: Arc<Mutex<Vec<DownloadTask>>>,
    cancel_flags: Arc<Mutex<HashMap<String, bool>>>,
    progress_tx: ProgressSender,
    progress_rx: Mutex<tokio::sync::mpsc::UnboundedReceiver<(String, f64, String, String, u64, u64)>>,
    completion_tx: CompletionSender,
    completion_rx: Mutex<CompletionReceiver>,
    history_file: Option<PathBuf>,
}

impl Drop for DownloadManager {
    fn drop(&mut self) {
        self.save_history_inner();
    }
}

impl DownloadManager {
    pub fn new() -> Self {
        let (ptx, prx) = tokio::sync::mpsc::unbounded_channel();
        let (ctx, crx) = tokio::sync::mpsc::unbounded_channel();
        Self {
            tasks: Arc::new(Mutex::new(Vec::new())),
            cancel_flags: Arc::new(Mutex::new(HashMap::new())),
            progress_tx: ptx,
            progress_rx: Mutex::new(prx),
            completion_tx: ctx,
            completion_rx: Mutex::new(crx),
            history_file: None,
        }
    }

    /// Poll for completed tasks and save history
    pub fn poll_completions(&self) {
        let mut has_completion = false;
        while let Ok(_task_id) = self.completion_rx.lock().unwrap().try_recv() {
            has_completion = true;
        }
        if has_completion {
            self.save_history_inner();
        }
    }

    /// Actually write history to disk (used by poll_completions and Drop)
    fn save_history_inner(&self) {
        if let Some(path) = &self.history_file {
            let tasks = self.tasks.lock().unwrap();
            let terminal: Vec<DownloadTask> = tasks.iter()
                .filter(|t| matches!(t.status, DownloadStatus::Completed | DownloadStatus::Failed(_) | DownloadStatus::Cancelled))
                .cloned()
                .collect();
            if let Ok(json) = serde_json::to_string_pretty(&terminal) {
                let _ = std::fs::write(path, &json);
            }
        }
    }

    /// Set history file path and load existing history
    pub fn set_history(&mut self, path: PathBuf, keep_history: bool) {
        self.history_file = if keep_history { Some(path.clone()) } else { None };
        if keep_history && path.exists() {
            if let Ok(content) = std::fs::read_to_string(&path) {
                if let Ok(history) = serde_json::from_str::<Vec<DownloadTask>>(&content) {
                    // Only load completed/failed/cancelled tasks
                    let terminal: Vec<DownloadTask> = history
                        .into_iter()
                        .filter(|t| matches!(t.status, DownloadStatus::Completed | DownloadStatus::Failed(_) | DownloadStatus::Cancelled))
                        .collect();
                    self.tasks.lock().unwrap().extend(terminal);
                }
            }
        }
    }

    /// Get all tasks
    pub fn get_tasks(&self) -> Vec<DownloadTask> {
        self.tasks.lock().unwrap().clone()
    }

    /// Add a new download task, returns task ID
    pub fn add_task(&self, url: String, format_name: String, output_path: String) -> String {
        let task = DownloadTask::new(url, format_name, output_path);
        let id = task.id.clone();
        self.tasks.lock().unwrap().push(task);
        id
    }

    /// Remove a task by ID
    pub fn remove_task(&self, id: &str) {
        self.tasks.lock().unwrap().retain(|t| t.id != id);
        self.save_history_inner();
    }

    /// Clear all completed/failed/cancelled tasks
    pub fn clear_history(&self) {
        let mut tasks = self.tasks.lock().unwrap();
        tasks.retain(|t| matches!(t.status, DownloadStatus::Pending | DownloadStatus::Running));
        drop(tasks);
        // Clear history file
        if let Some(path) = &self.history_file {
            let _ = std::fs::write(path, "[]");
        }
    }

    /// Start a pending download in a background thread
    pub fn start_task(
        &self,
        id: &str,
        yt_dlp_path: &str,
        ffmpeg_path: &str,
        args: &str,
        output_dir: &str,
        app_dir: &str,
    ) -> Result<(), String> {
        let task_id = id.to_string();
        let yt_dlp = yt_dlp_path.to_string();
        let ffmpeg = ffmpeg_path.to_string();
        let extra_args = args.to_string();
        let out_dir = output_dir.to_string();

        // Get task URL
        let task_url = {
            let tasks = self.tasks.lock().unwrap();
            let task = tasks
                .iter()
                .find(|t| t.id == task_id)
                .ok_or_else(|| format!("Task {} not found", task_id))?;
            if task.status != DownloadStatus::Pending {
                return Err("Task is not in pending state".into());
            }
            task.url.clone()
        };

        // Mark as running
        {
            let mut tasks = self.tasks.lock().unwrap();
            if let Some(t) = tasks.iter_mut().find(|t| t.id == task_id) {
                t.status = DownloadStatus::Running;
                t.started_at = Some(Utc::now().format("%Y-%m-%d %H:%M:%S").to_string());
            }
        }

        // Set cancel flag
        self.cancel_flags.lock().unwrap().insert(task_id.clone(), false);

        // Spawn background thread for the download process
        let tasks_clone = self.tasks.clone();
        let cancel_flags = self.cancel_flags.clone();
        let progress_tx = self.progress_tx.clone();
        let completion_tx = self.completion_tx.clone();
        let app_dir = app_dir.to_string();

        std::thread::spawn(move || {
            // Build all args
            let mut all_args: Vec<String> = Vec::new();
            // Split by whitespace, respecting quotes
            let mut current = String::new();
            let mut in_quote = false;
            for ch in extra_args.chars() {
                match ch {
                    '"' => in_quote = !in_quote,
                    ' ' if !in_quote => {
                        if !current.is_empty() {
                            all_args.push(current.clone());
                            current.clear();
                        }
                    }
                    ' ' if in_quote => current.push(ch),
                    _ => current.push(ch),
                }
            }
            if !current.is_empty() {
                all_args.push(current);
            }

            all_args.push("-o".to_string());
            all_args.push(format!("{}/%(title)s.%(ext)s", out_dir));
            all_args.push("--newline".to_string());
            all_args.push(task_url);

            if !ffmpeg.is_empty() {
                all_args.push("--ffmpeg-location".to_string());
                all_args.push(ffmpeg);
            }

            // Spawn process
            let result = std::process::Command::new(&yt_dlp)
                .args(&all_args)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn();

            let mut child = match result {
                Ok(c) => c,
                Err(e) => {
                    let mut tasks = tasks_clone.lock().unwrap();
                    if let Some(t) = tasks.iter_mut().find(|t| t.id == task_id) {
                        t.status = DownloadStatus::Failed(format!("Failed to spawn yt-dlp: {}", e));
                        t.completed_at = Some(Utc::now().format("%Y-%m-%d %H:%M:%S").to_string());
                    }
                    cancel_flags.lock().unwrap().remove(&task_id);
                    return;
                }
            };

            // Parse stdout for progress
            if let Some(stdout) = child.stdout.take() {
                let reader = BufReader::new(stdout);
                for line in reader.lines() {
                    // Check cancel flag
                    if *cancel_flags.lock().unwrap().get(&task_id).unwrap_or(&false) {
                        let _ = child.kill();
                        let mut tasks = tasks_clone.lock().unwrap();
                        if let Some(t) = tasks.iter_mut().find(|t| t.id == task_id) {
                            t.status = DownloadStatus::Cancelled;
                            t.completed_at = Some(
                                Utc::now().format("%Y-%m-%d %H:%M:%S").to_string(),
                            );
                        }
                        cancel_flags.lock().unwrap().remove(&task_id);
                        return;
                    }

                    if let Ok(line) = line {
                        // Capture final output file path from yt-dlp output
                        // Priority: [Merger] > [download] Destination > [VideoCombine]
                        let mut captured_path: Option<String> = None;
                        if line.contains("Merging formats into") {
                            // Final merged file: [Merger] Merging formats into "path"
                            if let Some(start) = line.find('"') {
                                if let Some(end) = line[start+1..].find('"') {
                                    captured_path = Some(line[start+1..start+1+end].to_string());
                                }
                            }
                        } else if line.contains("has already been downloaded") {
                            // File already exists: [download] path has already been downloaded
                            if let Some(start) = line.find("[download] ") {
                                let rest = &line[start+11..];
                                if let Some(end) = rest.find(" has already been downloaded") {
                                    captured_path = Some(rest[..end].to_string());
                                }
                            }
                        } else if line.contains("Destination:") && !line.contains("[download] 100%") {
                            // [download] Destination: path  or [ExtractAudio] Destination: path
                            if let Some(dest) = line.split("Destination: ").nth(1) {
                                captured_path = Some(dest.trim().to_string());
                            }
                        }
                        if let Some(rel) = captured_path {
                            let abs = if !std::path::Path::new(&rel).is_absolute() {
                                std::path::PathBuf::from(&app_dir).join(&rel)
                            } else {
                                std::path::PathBuf::from(&rel)
                            };
                            let mut tasks = tasks_clone.lock().unwrap();
                            if let Some(t) = tasks.iter_mut().find(|t| t.id == task_id) {
                                t.file_path = Some(abs.to_string_lossy().to_string());
                            }
                        }
                        if line.contains("[download]") && line.contains('%') {
                            let p = parse_progress(&line);
                            let s = parse_speed(&line);
                            let e = parse_eta(&line);
                            let (dl, tot) = parse_bytes(&line);
                            let _ = progress_tx.send((task_id.clone(), p, s, e, dl, tot));
                        }
                    }
                }
            }

            // Wait for process
            let status = child.wait();

            // Capture stderr for errors
            let mut error_msg = String::new();
            if let Some(stderr) = child.stderr.take() {
                let reader = BufReader::new(stderr);
                for line in reader.lines() {
                    if let Ok(l) = line {
                        if l.contains("ERROR:") {
                            error_msg.push_str(&l);
                            error_msg.push('\n');
                        }
                    }
                }
            }

            // Update final status
            let mut tasks = tasks_clone.lock().unwrap();
            if let Some(t) = tasks.iter_mut().find(|t| t.id == task_id) {
                let success = status.map(|s| s.success()).unwrap_or(false);
                if success && error_msg.is_empty() {
                    t.status = DownloadStatus::Completed;
                    t.progress = 100.0;
                    // Fallback: if file_path wasn't captured from output, scan output dir for newest video
                    if t.file_path.is_none() {
                        let scan_dir = std::path::Path::new(&out_dir);
                        if scan_dir.exists() {
                            let exts = ["mp4","mkv","webm","mov","avi","flv","m4a","mp3","wav","flac","ogg"];
                            let mut best: Option<(std::path::PathBuf, std::time::SystemTime)> = None;
                            if let Ok(entries) = std::fs::read_dir(scan_dir) {
                                for entry in entries.flatten() {
                                    let path = entry.path();
                                    if path.is_file() {
                                        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                                            if exts.contains(&ext) {
                                                if let Ok(meta) = path.metadata() {
                                                    if let Ok(mtime) = meta.modified() {
                                                        match &best {
                                                            Some((_, t)) if mtime <= *t => {}
                                                            _ => best = Some((path, mtime)),
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            if let Some((path, _)) = best {
                                t.file_path = Some(path.to_string_lossy().to_string());
                            }
                        }
                    }
                } else if t.status != DownloadStatus::Cancelled {
                    let err = if error_msg.is_empty() {
                        "Download failed with unknown error".to_string()
                    } else {
                        error_msg.trim().to_string()
                    };
                    t.status = DownloadStatus::Failed(err);
                }
                t.completed_at = Some(Utc::now().format("%Y-%m-%d %H:%M:%S").to_string());
            }

            cancel_flags.lock().unwrap().remove(&task_id);
            let _ = completion_tx.send(task_id.clone());
        });

        Ok(())
    }

    /// Cancel a running download
    pub fn cancel_task(&self, id: &str) -> Result<(), String> {
        let mut cancel_flags = self.cancel_flags.lock().unwrap();
        if cancel_flags.contains_key(id) {
            cancel_flags.insert(id.to_string(), true);
            Ok(())
        } else {
            let mut tasks = self.tasks.lock().unwrap();
            if let Some(t) = tasks.iter_mut().find(|t| t.id == id) {
                if t.status == DownloadStatus::Pending {
                    t.status = DownloadStatus::Cancelled;
                    t.completed_at = Some(Utc::now().format("%Y-%m-%d %H:%M:%S").to_string());
                    return Ok(());
                }
            }
            Err(format!("Task {} not found or not running", id))
        }
    }

    /// Poll for progress updates
    pub fn poll_progress(&self) -> Vec<DownloadTask> {
        while let Ok((id, progress, speed, eta, downloaded, total)) =
            self.progress_rx.lock().unwrap().try_recv()
        {
            let mut tasks = self.tasks.lock().unwrap();
            if let Some(t) = tasks.iter_mut().find(|t| t.id == id) {
                t.progress = progress;
                t.speed = speed;
                t.eta = eta;
                if downloaded > 0 { t.downloaded_bytes = downloaded; }
                if total > 0 { t.total_bytes = total; }
            }
        }
        self.tasks.lock().unwrap().clone()
    }
}

/// Parse progress percentage: "[download] 45.2% of ..."
fn parse_progress(line: &str) -> f64 {
    if let Some(end) = line.find('%') {
        let before = &line[..end];
        if let Some(start) = before.rfind(' ') {
            return before[start + 1..].trim().parse::<f64>().unwrap_or(0.0);
        }
    }
    0.0
}

fn parse_speed(line: &str) -> String {
    if let Some(at) = line.find(" at ") {
        let rest = &line[at + 4..];
        if let Some(eta) = rest.find(" ETA ") {
            return rest[..eta].trim().to_string();
        }
    }
    String::new()
}

fn parse_eta(line: &str) -> String {
    if let Some(eta) = line.find(" ETA ") {
        return line[eta + 5..].trim().to_string();
    }
    String::new()
}

fn parse_bytes(line: &str) -> (u64, u64) {
    if let Some(of) = line.find(" of ") {
        let before = &line[..of];
        let after = &line[of + 4..];
        let total = if let Some(at) = after.find(" at ") {
            parse_size(&after[..at].trim())
        } else { 0 };
        let dl = if let Some(space) = before.trim().rfind(' ') {
            parse_size(&before[space + 1..].trim())
        } else { 0 };
        return (dl, total);
    }
    (0, 0)
}

fn parse_size(s: &str) -> u64 {
    let s = s.trim().trim_start_matches('~');
    if s.is_empty() { return 0; }
    let (num, unit) = if s.ends_with("KiB") { (&s[..s.len()-3], 1024u64)
    } else if s.ends_with("MiB") { (&s[..s.len()-3], 1024*1024)
    } else if s.ends_with("GiB") { (&s[..s.len()-3], 1024*1024*1024)
    } else if s.ends_with("KB")  { (&s[..s.len()-2], 1000)
    } else if s.ends_with("MB")  { (&s[..s.len()-2], 1000*1000)
    } else if s.ends_with("GB")  { (&s[..s.len()-2], 1000u64*1000*1000)
    } else if s.ends_with('B')   { (&s[..s.len()-1], 1u64)
    } else { return 0; };
    let n: f64 = num.trim().parse().unwrap_or(0.0);
    (n * unit as f64) as u64
}
