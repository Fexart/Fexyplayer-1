use directories::ProjectDirs;
use lofty::prelude::{Accessor, AudioFile, TaggedFileExt};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub const SUPPORTED_EXTENSIONS: &[&str] = &["mp3", "wav", "flac", "ogg", "m4a", "aac"];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackInfo {
    pub path: PathBuf,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration_secs: f32,
    pub file_size_bytes: u64,
    pub format_label: String,
    pub sample_rate: u32,
    pub bit_depth: Option<u8>,
    pub channels: u8,
    pub favorite: bool,
}

impl TrackInfo {
    pub fn from_path(path: &Path) -> Result<Self, String> {
        if !path.exists() {
            return Err(format!("File not found: {}", path.display()));
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();

        if !SUPPORTED_EXTENSIONS.contains(&ext.as_str()) {
            return Err(format!("Unsupported audio format: .{ext}"));
        }

        let file_size_bytes = fs::metadata(path).map(|m| m.len()).unwrap_or(0);
        let fallback_title = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Unknown Track")
            .to_string();

        let mut title = fallback_title;
        let mut artist = "Unknown Artist".to_string();
        let mut album = "Local Library".to_string();
        let mut duration_secs = 0.0_f32;
        let mut sample_rate = 44_100_u32;
        let mut bit_depth = None;
        let mut channels = 2_u8;

        if let Ok(tagged) = lofty::read_from_path(path) {
            let props = tagged.properties();
            duration_secs = props.duration().as_secs_f32();
            if let Some(sr) = props.sample_rate() {
                sample_rate = sr;
            }
            bit_depth = props.bit_depth();
            if let Some(ch) = props.channels() {
                channels = ch;
            }
            if let Some(tag) = tagged.primary_tag().or_else(|| tagged.first_tag()) {
                if let Some(t) = tag.title() {
                    if !t.trim().is_empty() {
                        title = t.to_string();
                    }
                }
                if let Some(a) = tag.artist() {
                    if !a.trim().is_empty() {
                        artist = a.to_string();
                    }
                }
                if let Some(al) = tag.album() {
                    if !al.trim().is_empty() {
                        album = al.to_string();
                    }
                }
            }
        }

        Ok(Self {
            path: path.to_path_buf(),
            title,
            artist,
            album,
            duration_secs,
            file_size_bytes,
            format_label: ext.to_ascii_uppercase(),
            sample_rate,
            bit_depth,
            channels,
            favorite: false,
        })
    }

    pub fn human_size(&self) -> String {
        let mb = self.file_size_bytes as f64 / (1024.0 * 1024.0);
        if mb >= 1.0 {
            format!("{mb:.1} MB")
        } else {
            let kb = self.file_size_bytes as f64 / 1024.0;
            format!("{kb:.0} KB")
        }
    }

    pub fn tech_summary(&self) -> String {
        let sr = format!("{:.1} kHz", self.sample_rate as f32 / 1000.0);
        match self.bit_depth {
            Some(bits) => format!("{sr} · {bits}-bit · {}", self.format_label),
            None => format!("{sr} · {} ch · {}", self.channels, self.format_label),
        }
    }
}

pub fn load_embedded_artwork(path: &Path) -> Option<Vec<u8>> {
    let tagged = lofty::read_from_path(path).ok()?;
    let tag = tagged.primary_tag().or_else(|| tagged.first_tag())?;
    let pic = tag.pictures().first()?;
    Some(pic.data().to_vec())
}

pub fn is_supported_audio_file(path: &Path) -> bool {
    path.is_file()
        && path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| SUPPORTED_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
            .unwrap_or(false)
}

pub fn scan_folder(dir: &Path, recursive: bool) -> Vec<TrackInfo> {
    let mut results = Vec::new();
    if !dir.exists() {
        return results;
    }

    let walker = if recursive {
        WalkDir::new(dir)
    } else {
        WalkDir::new(dir).max_depth(1)
    };

    for entry in walker.into_iter().filter_map(Result::ok) {
        let path = entry.path();
        if is_supported_audio_file(path) {
            if let Ok(info) = TrackInfo::from_path(path) {
                results.push(info);
            }
        }
    }

    results.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    results
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserPlaylist {
    pub name: String,
    pub track_paths: Vec<PathBuf>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LibraryStore {
    pub playlists: Vec<UserPlaylist>,
    pub favorites: Vec<PathBuf>,
    pub recent: Vec<PathBuf>,
}

impl LibraryStore {
    fn path() -> Option<PathBuf> {
        ProjectDirs::from("dev", "Fex", "FexPlayer")
            .map(|p| p.config_dir().join("library_store.json"))
    }

    pub fn load() -> Self {
        let Some(path) = Self::path() else {
            return Self::default();
        };
        match fs::read_to_string(&path) {
            Ok(s) => serde_json::from_str(&s).unwrap_or_default(),
            Err(_) => Self {
                playlists: vec![UserPlaylist {
                    name: "Quick Queue".to_string(),
                    track_paths: Vec::new(),
                }],
                favorites: Vec::new(),
                recent: Vec::new(),
            },
        }
    }

    pub fn save(&self) {
        if let Some(path) = Self::path() {
            if let Some(parent) = path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            if let Ok(json) = serde_json::to_string_pretty(self) {
                let _ = fs::write(path, json);
            }
        }
    }

    pub fn record_recent(&mut self, path: &Path) {
        self.recent.retain(|p| p != path);
        self.recent.insert(0, path.to_path_buf());
        self.recent.truncate(12);
        self.save();
    }

    pub fn toggle_favorite(&mut self, path: &Path) -> bool {
        if let Some(idx) = self.favorites.iter().position(|p| p == path) {
            self.favorites.remove(idx);
            self.save();
            false
        } else {
            self.favorites.push(path.to_path_buf());
            self.save();
            true
        }
    }
}
