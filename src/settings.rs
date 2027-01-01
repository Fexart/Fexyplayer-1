use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    Dark,
    Obsidian,
    Light,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SurfaceStyle {
    Tinted,
    Matte,
    Solid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BorderStyle {
    Off,
    Normal,
    Clearer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimeFormat {
    Standard,
    PreciseMs,
    Remaining,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WaveformStyle {
    Stereo,
    Mono,
    Bars,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RepeatMode {
    Off,
    Track,
    Playlist,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AccentPreset {
    Emerald,
    Mint,
    SkyBlue,
    Lavender,
    Pink,
    Coral,
    Orange,
    Gold,
    Teal,
    White,
}

impl AccentPreset {
    pub const ALL: [AccentPreset; 10] = [
        AccentPreset::Emerald,
        AccentPreset::Mint,
        AccentPreset::SkyBlue,
        AccentPreset::Lavender,
        AccentPreset::Pink,
        AccentPreset::Coral,
        AccentPreset::Orange,
        AccentPreset::Gold,
        AccentPreset::Teal,
        AccentPreset::White,
    ];

    pub fn rgb(self) -> [u8; 3] {
        match self {
            AccentPreset::Emerald => [46, 204, 113],
            AccentPreset::Mint => [63, 242, 155],
            AccentPreset::SkyBlue => [110, 168, 254],
            AccentPreset::Lavender => [175, 139, 250],
            AccentPreset::Pink => [244, 114, 182],
            AccentPreset::Coral => [251, 113, 133],
            AccentPreset::Orange => [251, 146, 60],
            AccentPreset::Gold => [250, 204, 21],
            AccentPreset::Teal => [45, 212, 191],
            AccentPreset::White => [240, 244, 241],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    // General
    pub user_name: String,
    pub language: String,
    pub ui_scale: f32,
    pub time_format: TimeFormat,
    pub auto_play_on_open: bool,
    pub remember_session: bool,
    pub start_with_windows_proto: bool,

    // Appearance (Smooth-inspired)
    pub theme_mode: ThemeMode,
    pub surface_style: SurfaceStyle,
    pub tint_strength: f32,
    pub corner_roundness: f32,
    pub border_style: BorderStyle,
    pub accent_preset: AccentPreset,
    pub color_from_album_cover: bool,

    // Playback & Audio
    pub volume: f32,
    pub muted: bool,
    pub playback_speed: f32,
    pub waveform_style: WaveformStyle,
    pub show_peak_meter: bool,
    pub repeat_mode: RepeatMode,
    pub mono_output: bool,
    pub channel_1_enabled: bool,
    pub channel_2_enabled: bool,
    pub gapless_proto: bool,

    // Library
    pub watched_folders: Vec<PathBuf>,
    pub auto_scan_on_startup: bool,
    pub recursive_folder_scan: bool,

    // Shortcuts
    pub shortcuts_enabled: bool,
    pub shortcut_space_play_pause: bool,
    pub shortcut_arrows_seek: bool,
    pub shortcut_volume_keys: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        let mut watched_folders = Vec::new();
        if let Some(dirs) = directories::UserDirs::new() {
            if let Some(audio_dir) = dirs.audio_dir() {
                if audio_dir.exists() {
                    watched_folders.push(audio_dir.to_path_buf());
                }
            }
        }

        Self {
            user_name: "Fex".to_string(),
            language: "English".to_string(),
            ui_scale: 1.0,
            time_format: TimeFormat::Standard,
            auto_play_on_open: true,
            remember_session: true,
            start_with_windows_proto: false,

            theme_mode: ThemeMode::Dark,
            surface_style: SurfaceStyle::Tinted,
            tint_strength: 0.45,
            corner_roundness: 0.70,
            border_style: BorderStyle::Normal,
            accent_preset: AccentPreset::Emerald,
            color_from_album_cover: true,

            volume: 0.85,
            muted: false,
            playback_speed: 1.0,
            waveform_style: WaveformStyle::Stereo,
            show_peak_meter: true,
            repeat_mode: RepeatMode::Playlist,
            mono_output: false,
            channel_1_enabled: true,
            channel_2_enabled: true,
            gapless_proto: false,

            watched_folders,
            auto_scan_on_startup: true,
            recursive_folder_scan: true,

            shortcuts_enabled: true,
            shortcut_space_play_pause: true,
            shortcut_arrows_seek: true,
            shortcut_volume_keys: true,
        }
    }
}

impl AppSettings {
    pub fn config_dir() -> Option<PathBuf> {
        ProjectDirs::from("dev", "Fex", "FexPlayer").map(|p| p.config_dir().to_path_buf())
    }

    pub fn config_path() -> Option<PathBuf> {
        Self::config_dir().map(|d| d.join("settings.json"))
    }

    pub fn load() -> Self {
        let Some(path) = Self::config_path() else {
            return Self::default();
        };
        match fs::read_to_string(&path) {
            Ok(data) => serde_json::from_str(&data).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) {
        if let Some(dir) = Self::config_dir() {
            let _ = fs::create_dir_all(&dir);
            let path = dir.join("settings.json");
            if let Ok(json) = serde_json::to_string_pretty(self) {
                let _ = fs::write(path, json);
            }
        }
    }
}
