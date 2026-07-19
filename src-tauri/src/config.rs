use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

/// Preset configuration for download arguments
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Preset {
    pub name: String,
    pub description: String,
    pub args: String,
    pub icon: String,
}

/// Path configuration for external tools
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PathsConfig {
    pub yt_dlp: String,
    pub ffmpeg: String,
    pub ffprobe: String,
    pub output_dir: String,
}

impl Default for PathsConfig {
    fn default() -> Self {
        Self {
            yt_dlp: String::new(),
            ffmpeg: String::new(),
            ffprobe: String::new(),
            output_dir: "../downloads".into(),
        }
    }
}

/// Network configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkConfig {
    pub proxy: String,
    pub cookies_file: String,
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            proxy: String::new(),
            cookies_file: String::new(),
        }
    }
}

/// General application settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralConfig {
    pub theme: String,
    pub language: String,
    pub max_concurrent_downloads: u32,
    pub check_updates: bool,
    pub auto_detect_tools: bool,
    pub keep_history: bool,
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            theme: "dark".into(),
            language: "zh-CN".into(),
            max_concurrent_downloads: 3,
            check_updates: true,
            auto_detect_tools: false,
            keep_history: true,
        }
    }
}

/// Root configuration structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub general: GeneralConfig,
    pub paths: PathsConfig,
    pub network: NetworkConfig,
    pub presets: Vec<Preset>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            general: GeneralConfig::default(),
            paths: PathsConfig::default(),
            network: NetworkConfig::default(),
            presets: vec![
                Preset {
                    name: "最佳画质".into(),
                    description: "MP4 最高质量".into(),
                    args: "-f \"bestvideo*+bestaudio/best\" --merge-output-format mp4".into(),
                    icon: "🎬".into(),
                },
                Preset {
                    name: "仅音频 MP3".into(),
                    description: "提取音频 320kbps".into(),
                    args: "-f bestaudio --extract-audio --audio-format mp3 --audio-quality 320k".into(),
                    icon: "🎵".into(),
                },
                Preset {
                    name: "1080p MP4".into(),
                    description: "平衡画质与体积".into(),
                    args: "-f \"bestvideo[height<=1080]+bestaudio/best[height<=1080]\" --merge-output-format mp4".into(),
                    icon: "📺".into(),
                },
                Preset {
                    name: "视频+字幕".into(),
                    description: "内嵌多语言字幕".into(),
                    args: "-f \"bestvideo*+bestaudio/best\" --merge-output-format mp4 --write-subs --sub-langs \"zh-CN,en\" --embed-subs".into(),
                    icon: "📝".into(),
                },
            ],
        }
    }
}

/// Config manager - handles reading/writing the JSON config file
pub struct ConfigManager {
    config_path: PathBuf,
    inner: Mutex<Config>,
}

impl ConfigManager {
    /// Create a new ConfigManager, loading config from the given path
    pub fn new(config_path: PathBuf) -> Self {
        let config = if config_path.exists() {
            match fs::read_to_string(&config_path) {
                Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
                Err(_) => Config::default(),
            }
        } else {
            Config::default()
        };

        Self {
            config_path,
            inner: Mutex::new(config),
        }
    }

    /// Get a clone of the current config
    pub fn get(&self) -> Config {
        self.inner.lock().unwrap().clone()
    }

    /// Update the config and persist to disk
    pub fn set(&self, config: Config) -> Result<(), String> {
        let json = serde_json::to_string_pretty(&config)
            .map_err(|e| format!("Failed to serialize config: {}", e))?;
        fs::write(&self.config_path, &json)
            .map_err(|e| format!("Failed to write config: {}", e))?;
        *self.inner.lock().unwrap() = config;
        Ok(())
    }

    /// Update specific path fields
    pub fn update_paths(&self, paths: PathsConfig) -> Result<(), String> {
        let mut config = self.get();
        config.paths = paths;
        self.set(config)
    }

    /// Update network settings
    pub fn update_network(&self, network: NetworkConfig) -> Result<(), String> {
        let mut config = self.get();
        config.network = network;
        self.set(config)
    }

    /// Add or update a preset
    pub fn upsert_preset(&self, preset: Preset) -> Result<(), String> {
        let mut config = self.get();
        if let Some(pos) = config.presets.iter().position(|p| p.name == preset.name) {
            config.presets[pos] = preset;
        } else {
            config.presets.push(preset);
        }
        self.set(config)
    }

    /// Delete a preset by name
    pub fn delete_preset(&self, name: &str) -> Result<(), String> {
        let mut config = self.get();
        config.presets.retain(|p| p.name != name);
        self.set(config)
    }
}
