use crate::audio::AudioEngine;
use crate::library::{
    is_supported_audio_file, load_embedded_artwork, scan_folder, LibraryStore, TrackInfo,
    UserPlaylist,
};
use crate::settings::{AppSettings, RepeatMode};
use crate::theme::{configure_fonts, extract_dominant_accent, AppPalette};
use crate::ui::components::circular_play_button;
use crate::ui::player_deck::{show_player_deck, PlayerAction};
use crate::ui::settings_view::{show_settings_view, SettingsAction, SettingsTab};
use eframe::egui;
use egui::{Align2, Color32, FontId, Rounding, Sense, Stroke, TextureHandle, Ui, Vec2, ViewportCommand};
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NavPage {
    Home,
    Music,
    Folders,
    Playlists,
    Favorites,
    Settings,
}

pub struct FexPlayerApp {
    settings: AppSettings,
    store: LibraryStore,
    audio: AudioEngine,
    tracks: Vec<TrackInfo>,
    queue: Vec<usize>,
    current_track_idx: Option<usize>,

    nav_page: NavPage,
    sidebar_collapsed: bool,
    search_query: String,
    selected_folder_idx: usize,
    selected_playlist_idx: usize,
    new_playlist_name: String,

    settings_tab: SettingsTab,
    settings_search: String,

    artwork_tex: Option<TextureHandle>,
    album_accent: Option<Color32>,
    status_toast: Option<String>,
    is_maximized: bool,
}

impl FexPlayerApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        configure_fonts(&cc.egui_ctx);

        let settings = AppSettings::load();
        let store = LibraryStore::load();
        let mut audio = AudioEngine::new();
        audio.set_volume(settings.volume);
        audio.set_muted(settings.muted);
        audio.set_speed(settings.playback_speed);
        audio.sync_channel_flags(
            settings.mono_output,
            settings.channel_1_enabled,
            settings.channel_2_enabled,
        );

        let mut app = Self {
            settings,
            store,
            audio,
            tracks: Vec::new(),
            queue: Vec::new(),
            current_track_idx: None,
            nav_page: NavPage::Home,
            sidebar_collapsed: false,
            search_query: String::new(),
            selected_folder_idx: 0,
            selected_playlist_idx: 0,
            new_playlist_name: String::new(),
            settings_tab: SettingsTab::General,
            settings_search: String::new(),
            artwork_tex: None,
            album_accent: None,
            status_toast: None,
            is_maximized: false,
        };

        if app.settings.auto_scan_on_startup {
            app.rescan_watched_folders();
        }
        app
    }

    fn rescan_watched_folders(&mut self) {
        let mut all = Vec::new();
        for folder in &self.settings.watched_folders {
            let mut found = scan_folder(folder, self.settings.recursive_folder_scan);
            for t in &mut found {
                t.favorite = self.store.favorites.contains(&t.path);
            }
            all.extend(found);
        }
        // Deduplicate by path
        let mut unique = Vec::new();
        for t in all {
            if !unique.iter().any(|u: &TrackInfo| u.path == t.path) {
                unique.push(t);
            }
        }
        self.tracks = unique;
        self.queue = (0..self.tracks.len()).collect();
    }

    fn add_audio_paths(&mut self, ctx: &egui::Context, paths: Vec<PathBuf>) {
        let mut first_added_idx = None;
        let mut errors = 0usize;

        for path in paths {
            if path.is_dir() {
                if !self.settings.watched_folders.contains(&path) {
                    self.settings.watched_folders.push(path.clone());
                    self.settings.save();
                }
                let scanned = scan_folder(&path, self.settings.recursive_folder_scan);
                for mut t in scanned {
                    t.favorite = self.store.favorites.contains(&t.path);
                    if !self.tracks.iter().any(|e| e.path == t.path) {
                        let idx = self.tracks.len();
                        self.tracks.push(t);
                        self.queue.push(idx);
                        if first_added_idx.is_none() {
                            first_added_idx = Some(idx);
                        }
                    }
                }
            } else if is_supported_audio_file(&path) {
                if let Some(existing) = self.tracks.iter().position(|t| t.path == path) {
                    if first_added_idx.is_none() {
                        first_added_idx = Some(existing);
                    }
                } else {
                    match TrackInfo::from_path(&path) {
                        Ok(mut info) => {
                            info.favorite = self.store.favorites.contains(&info.path);
                            let idx = self.tracks.len();
                            self.tracks.push(info);
                            self.queue.push(idx);
                            if first_added_idx.is_none() {
                                first_added_idx = Some(idx);
                            }
                        }
                        Err(_) => errors += 1,
                    }
                }
            } else {
                errors += 1;
            }
        }

        if errors > 0 {
            self.status_toast = Some(format!(
                "Skipped {errors} unsupported or unreadable file(s)."
            ));
        }

        if let Some(idx) = first_added_idx {
            if self.settings.auto_play_on_open {
                self.play_track_index(ctx, idx);
            }
        }
    }

    fn open_files_dialog(&mut self, ctx: &egui::Context) {
        if let Some(files) = rfd::FileDialog::new()
            .set_title("Open Audio Files")
            .add_filter("Audio Files", &["mp3", "wav", "flac", "ogg", "m4a", "aac"])
            .pick_files()
        {
            self.add_audio_paths(ctx, files);
        }
    }

    fn add_folder_dialog(&mut self) {
        if let Some(folder) = rfd::FileDialog::new()
            .set_title("Add Music Folder")
            .pick_folder()
        {
            if !self.settings.watched_folders.contains(&folder) {
                self.settings.watched_folders.push(folder);
                self.settings.save();
            }
            self.rescan_watched_folders();
            self.status_toast = Some(format!("Indexed {} tracks.", self.tracks.len()));
        }
    }

    fn play_track_index(&mut self, ctx: &egui::Context, idx: usize) {
        let Some(track) = self.tracks.get(idx).cloned() else {
            return;
        };

        match self
            .audio
            .load_and_play(&track.path, track.duration_secs, true)
        {
            Ok(()) => {
                self.current_track_idx = Some(idx);
                self.store.record_recent(&track.path);
                self.load_track_artwork(ctx, &track.path);
                self.status_toast = None;
            }
            Err(err) => {
                self.status_toast = Some(err);
            }
        }
    }

    fn load_track_artwork(&mut self, ctx: &egui::Context, path: &Path) {
        self.artwork_tex = None;
        self.album_accent = None;
        if let Some(bytes) = load_embedded_artwork(path) {
            if let Ok(img) = image::load_from_memory(&bytes) {
                let rgba = img.to_rgba8();
                let (w, h) = rgba.dimensions();
                self.album_accent = extract_dominant_accent(rgba.as_raw());
                let color_img = egui::ColorImage::from_rgba_unmultiplied(
                    [w as usize, h as usize],
                    rgba.as_raw(),
                );
                self.artwork_tex = Some(ctx.load_texture(
                    "active_album_art",
                    color_img,
                    egui::TextureOptions::LINEAR,
                ));
            }
        }
    }

    fn play_next(&mut self, ctx: &egui::Context) {
        if self.queue.is_empty() {
            return;
        }
        let next_q_pos = match self
            .current_track_idx
            .and_then(|cur| self.queue.iter().position(|&i| i == cur))
        {
            Some(pos) => (pos + 1) % self.queue.len(),
            None => 0,
        };
        let next_idx = self.queue[next_q_pos];
        self.play_track_index(ctx, next_idx);
    }

    fn play_prev(&mut self, ctx: &egui::Context) {
        if self.queue.is_empty() {
            return;
        }
        if self.audio.position() > Duration::from_secs(3) {
            self.audio.seek(Duration::ZERO);
            return;
        }
        let prev_q_pos = match self
            .current_track_idx
            .and_then(|cur| self.queue.iter().position(|&i| i == cur))
        {
            Some(pos) => {
                if pos == 0 {
                    self.queue.len() - 1
                } else {
                    pos - 1
                }
            }
            None => 0,
        };
        let prev_idx = self.queue[prev_q_pos];
        self.play_track_index(ctx, prev_idx);
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if !self.settings.shortcuts_enabled || ctx.wants_keyboard_input() {
            return;
        }

        let mut toggle_play = false;
        let mut seek_delta: Option<i64> = None;
        let mut vol_delta: f32 = 0.0;
        let mut toggle_mute = false;
        let mut next = false;
        let mut prev = false;
        let mut open_files = false;
        let mut open_settings = false;

        ctx.input(|i| {
            if self.settings.shortcut_space_play_pause && i.key_pressed(egui::Key::Space) {
                toggle_play = true;
            }
            if self.settings.shortcut_arrows_seek {
                if i.key_pressed(egui::Key::ArrowRight) {
                    seek_delta = Some(5);
                }
                if i.key_pressed(egui::Key::ArrowLeft) {
                    seek_delta = Some(-5);
                }
            }
            if self.settings.shortcut_volume_keys {
                if i.key_pressed(egui::Key::ArrowUp) {
                    vol_delta = 0.05;
                }
                if i.key_pressed(egui::Key::ArrowDown) {
                    vol_delta = -0.05;
                }
            }
            if i.key_pressed(egui::Key::M) {
                toggle_mute = true;
            }
            if i.key_pressed(egui::Key::N) {
                next = true;
            }
            if i.key_pressed(egui::Key::P) {
                prev = true;
            }
            if i.modifiers.ctrl && i.key_pressed(egui::Key::O) {
                open_files = true;
            }
            if i.modifiers.ctrl && i.key_pressed(egui::Key::Comma) {
                open_settings = true;
            }
        });

        if toggle_play {
            self.audio.toggle_play_pause();
        }
        if let Some(delta) = seek_delta {
            let cur = self.audio.position().as_secs_f32();
            let target = (cur + delta as f32).max(0.0);
            self.audio.seek(Duration::from_secs_f32(target));
        }
        if vol_delta.abs() > 0.0 {
            self.settings.volume = (self.settings.volume + vol_delta).clamp(0.0, 1.0);
            self.audio.set_volume(self.settings.volume);
        }
        if toggle_mute {
            self.settings.muted = !self.settings.muted;
            self.audio.set_muted(self.settings.muted);
        }
        if next {
            self.play_next(ctx);
        }
        if prev {
            self.play_prev(ctx);
        }
        if open_files {
            self.open_files_dialog(ctx);
        }
        if open_settings {
            self.nav_page = NavPage::Settings;
        }
    }

    fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        if !dropped.is_empty() {
            self.add_audio_paths(ctx, dropped);
        }
    }

    fn handle_auto_advance(&mut self, ctx: &egui::Context) {
        if self.audio.is_finished() {
            match self.settings.repeat_mode {
                RepeatMode::Track => {
                    if let Some(idx) = self.current_track_idx {
                        self.play_track_index(ctx, idx);
                    }
                }
                RepeatMode::Playlist => self.play_next(ctx),
                RepeatMode::Off => {}
            }
        }
    }
}

impl eframe::App for FexPlayerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.set_zoom_factor(self.settings.ui_scale.clamp(0.85, 1.25));

        let pal = AppPalette::from_settings(&self.settings, self.album_accent);
        pal.apply_to_ctx(ctx, &self.settings);

        self.handle_dropped_files(ctx);
        self.handle_shortcuts(ctx);
        self.handle_auto_advance(ctx);

        // Smooth 30fps refresh only during active playback so idle CPU stays near 0%
        if self.audio.is_playing() {
            ctx.request_repaint_after(Duration::from_millis(33));
        }

        // --- BOTTOM REFERENCE-C PRECISION PLAYER DECK ---
        if self.nav_page != NavPage::Settings {
            egui::TopBottomPanel::bottom("player_deck_panel")
                .frame(egui::Frame::none().fill(pal.bg_player_deck))
                .show(ctx, |ui| {
                    let current = self.current_track_idx.and_then(|i| self.tracks.get(i));
                    let action = show_player_deck(
                        ui,
                        &mut self.audio,
                        current,
                        self.artwork_tex.as_ref(),
                        &mut self.settings,
                        &pal,
                    );
                    match action {
                        PlayerAction::TogglePlay => {
                            if self.current_track_idx.is_none() && !self.tracks.is_empty() {
                                self.play_track_index(ctx, 0);
                            } else {
                                self.audio.toggle_play_pause();
                            }
                        }
                        PlayerAction::Prev => self.play_prev(ctx),
                        PlayerAction::Next => self.play_next(ctx),
                        PlayerAction::Seek(pos) => self.audio.seek(pos),
                        PlayerAction::SettingsChanged => {
                            if self.settings.remember_session {
                                self.settings.save();
                            }
                        }
                        PlayerAction::None => {}
                    }
                });
        }

        // --- LEFT REFERENCE-B (KINOPLAY) SIDEBAR ---
        let sidebar_w = if self.sidebar_collapsed { 68.0 } else { 212.0 };
        egui::SidePanel::left("kinoplay_sidebar")
            .exact_width(sidebar_w)
            .resizable(false)
            .frame(
                egui::Frame::none()
                    .fill(pal.bg_sidebar)
                    .stroke(Stroke::new(1.0, pal.divider))
                    .inner_margin(egui::Margin::symmetric(12.0, 14.0)),
            )
            .show(ctx, |ui| {
                self.render_sidebar(ui, &pal);
            });

        // --- TOP REFERENCE-B HEADER BAR + CUSTOM WINDOWS CONTROLS ---
        egui::TopBottomPanel::top("kinoplay_topbar")
            .exact_height(58.0)
            .frame(
                egui::Frame::none()
                    .fill(pal.bg_app)
                    .inner_margin(egui::Margin::symmetric(18.0, 10.0)),
            )
            .show(ctx, |ui| {
                self.render_topbar(ui, ctx, &pal);
            });

        // --- MAIN CONTENT VIEWPORT ---
        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(pal.bg_app)
                    .inner_margin(egui::Margin::symmetric(20.0, 8.0)),
            )
            .show(ctx, |ui| {
                if let Some(toast) = &self.status_toast {
                    egui::Frame::none()
                        .fill(pal.bg_card)
                        .stroke(Stroke::new(1.0, pal.accent))
                        .rounding(Rounding::same(10.0))
                        .inner_margin(egui::Margin::symmetric(14.0, 8.0))
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new(toast).size(12.5).color(pal.text_primary));
                        });
                    ui.add_space(10.0);
                }

                match self.nav_page {
                    NavPage::Home => self.render_home_view(ui, ctx, &pal),
                    NavPage::Music => self.render_music_list_view(ui, ctx, &pal, false),
                    NavPage::Folders => self.render_folders_view(ui, ctx, &pal),
                    NavPage::Playlists => self.render_playlists_view(ui, ctx, &pal),
                    NavPage::Favorites => self.render_music_list_view(ui, ctx, &pal, true),
                    NavPage::Settings => {
                        let (changed, action) = show_settings_view(
                            ui,
                            &mut self.settings,
                            &mut self.settings_tab,
                            &mut self.settings_search,
                            &pal,
                        );
                        if changed {
                            self.audio.set_volume(self.settings.volume);
                            self.audio.set_speed(self.settings.playback_speed);
                            if self.settings.remember_session {
                                self.settings.save();
                            }
                        }
                        match action {
                            SettingsAction::Close => self.nav_page = NavPage::Home,
                            SettingsAction::AddFolder => self.add_folder_dialog(),
                            SettingsAction::RescanFolders => self.rescan_watched_folders(),
                            SettingsAction::None => {}
                        }
                    }
                }
            });
    }
}

impl FexPlayerApp {
    fn render_sidebar(&mut self, ui: &mut Ui, pal: &AppPalette) {
        // Brand Header (KinoPlay-style green square icon + app name + collapse circle)
        ui.horizontal(|ui| {
            let (logo_rect, _) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::hover());
            ui.painter()
                .rect_filled(logo_rect, Rounding::same(8.0), pal.accent);
            ui.painter().text(
                logo_rect.center(),
                Align2::CENTER_CENTER,
                "♫",
                FontId::proportional(15.0),
                Color32::from_rgb(10, 14, 11),
            );

            if !self.sidebar_collapsed {
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new("FexPlayer")
                        .size(15.5)
                        .strong()
                        .color(pal.text_primary),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new("‹").size(14.0).color(pal.text_secondary),
                            )
                            .fill(pal.bg_card)
                            .rounding(Rounding::same(12.0))
                            .min_size(Vec2::splat(24.0)),
                        )
                        .clicked()
                    {
                        self.sidebar_collapsed = true;
                    }
                });
            } else if ui
                .add(
                    egui::Button::new(egui::RichText::new("›").size(14.0))
                        .fill(pal.bg_card)
                        .rounding(Rounding::same(12.0))
                        .min_size(Vec2::splat(24.0)),
                )
                .clicked()
            {
                self.sidebar_collapsed = false;
            }
        });

        ui.add_space(18.0);

        let nav_items = [
            (NavPage::Home, "⌂", "Home"),
            (NavPage::Music, "♫", "Music"),
            (NavPage::Folders, "▣", "Folders"),
            (NavPage::Playlists, "☰", "Playlists"),
            (NavPage::Favorites, "♡", "Favorites"),
        ];

        for (page, icon, label) in nav_items {
            let active = self.nav_page == page;
            let fill = if active { pal.accent_soft } else { Color32::TRANSPARENT };
            let fg = if active { pal.accent } else { pal.text_secondary };

            let resp = egui::Frame::none()
                .fill(fill)
                .rounding(Rounding::same(pal.radius_pill))
                .inner_margin(egui::Margin::symmetric(12.0, 9.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(icon).size(15.0).color(fg));
                        if !self.sidebar_collapsed {
                            ui.add_space(8.0);
                            ui.label(
                                egui::RichText::new(label)
                                    .size(13.5)
                                    .color(if active { pal.accent } else { pal.text_primary }),
                            );
                        }
                    });
                })
                .response
                .interact(Sense::click());

            if resp.clicked() {
                self.nav_page = page;
            }
            ui.add_space(4.0);
        }

        // Bottom library stats + Settings trigger (KinoPlay-style footer)
        ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
            let settings_active = self.nav_page == NavPage::Settings;
            let resp = egui::Frame::none()
                .fill(if settings_active {
                    pal.accent_soft
                } else {
                    Color32::TRANSPARENT
                })
                .rounding(Rounding::same(pal.radius_pill))
                .inner_margin(egui::Margin::symmetric(12.0, 9.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("⚙").size(15.0).color(if settings_active {
                                pal.accent
                            } else {
                                pal.text_secondary
                            }),
                        );
                        if !self.sidebar_collapsed {
                            ui.add_space(8.0);
                            ui.label(
                                egui::RichText::new("Settings")
                                    .size(13.5)
                                    .color(if settings_active {
                                        pal.accent
                                    } else {
                                        pal.text_primary
                                    }),
                            );
                        }
                    });
                })
                .response
                .interact(Sense::click());
            if resp.clicked() {
                self.nav_page = NavPage::Settings;
            }

            if !self.sidebar_collapsed {
                ui.add_space(10.0);
                ui.label(
                    egui::RichText::new(format!("{} audio files", self.tracks.len()))
                        .size(12.5)
                        .strong()
                        .color(pal.text_primary),
                );
                ui.label(
                    egui::RichText::new("Local Library")
                        .size(11.5)
                        .color(pal.text_muted),
                );
                ui.add_space(6.0);
                ui.separator();
            }
        });
    }

    fn render_topbar(&mut self, ui: &mut Ui, ctx: &egui::Context, pal: &AppPalette) {
        // Allow dragging borderless Windows window from empty titlebar area
        let drag_resp = ui.interact(
            ui.max_rect(),
            ui.id().with("titlebar_drag"),
            Sense::drag(),
        );
        if drag_resp.drag_started() {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }

        ui.horizontal_centered(|ui| {
            // Pill Search Input (Reference B)
            egui::Frame::none()
                .fill(pal.bg_card)
                .stroke(Stroke::new(1.0, pal.border))
                .rounding(Rounding::same(18.0))
                .inner_margin(egui::Margin::symmetric(14.0, 7.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("🔍").size(13.0).color(pal.text_muted));
                        ui.add(
                            egui::TextEdit::singleline(&mut self.search_query)
                                .hint_text("Search tracks, artists, folders, or playlists...")
                                .frame(false)
                                .desired_width(270.0),
                        );
                    });
                });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Custom minimal Windows window buttons (✕, □, —)
                if window_ctrl_btn(ui, "✕", true, pal).clicked() {
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
                if window_ctrl_btn(ui, "□", false, pal).clicked() {
                    self.is_maximized = !self.is_maximized;
                    ctx.send_viewport_cmd(ViewportCommand::Maximized(self.is_maximized));
                }
                if window_ctrl_btn(ui, "—", false, pal).clicked() {
                    ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
                }

                ui.add_space(12.0);

                // Bright Emerald Primary CTA Button ("▶ Play")
                let play_btn = egui::Button::new(
                    egui::RichText::new("▶  Open Files")
                        .size(13.0)
                        .strong()
                        .color(Color32::from_rgb(12, 16, 13)),
                )
                .fill(pal.accent)
                .stroke(Stroke::NONE)
                .rounding(Rounding::same(18.0))
                .min_size(Vec2::new(112.0, 34.0));
                if ui.add(play_btn).clicked() {
                    self.open_files_dialog(ctx);
                }

                ui.add_space(6.0);

                // Secondary Outlined Pill Button ("Add Folder")
                let folder_btn = egui::Button::new(
                    egui::RichText::new("📁  Add Folder")
                        .size(13.0)
                        .color(pal.text_primary),
                )
                .fill(pal.bg_card)
                .stroke(Stroke::new(1.0, pal.border))
                .rounding(Rounding::same(18.0))
                .min_size(Vec2::new(116.0, 34.0));
                if ui.add(folder_btn).clicked() {
                    self.add_folder_dialog();
                }
            });
        });
    }

    fn render_home_view(&mut self, ui: &mut Ui, ctx: &egui::Context, pal: &AppPalette) {
        let mut to_play: Option<usize> = None;

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // Section 1: Continue Playing (Reference B horizontal cards)
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!("Continue playing, {}", self.settings.user_name))
                            .size(19.0)
                            .strong()
                            .color(pal.text_primary),
                    );
                });
                ui.add_space(10.0);

                let recent_indices: Vec<usize> = self
                    .store
                    .recent
                    .iter()
                    .filter_map(|p| self.tracks.iter().position(|t| &t.path == p))
                    .take(2)
                    .collect();

                let continue_list: Vec<usize> = if recent_indices.is_empty() {
                    (0..self.tracks.len().min(2)).collect()
                } else {
                    recent_indices
                };

                if continue_list.is_empty() {
                    self.render_empty_library_card(ui, ctx, pal);
                } else {
                    ui.columns(2, |cols| {
                        for (col_idx, &track_idx) in continue_list.iter().enumerate() {
                            let track = &self.tracks[track_idx];
                            let is_current = self.current_track_idx == Some(track_idx);
                            egui::Frame::none()
                                .fill(pal.bg_card)
                                .stroke(Stroke::new(
                                    1.0,
                                    if is_current { pal.accent } else { pal.border },
                                ))
                                .rounding(Rounding::same(pal.radius_card))
                                .inner_margin(egui::Margin::same(14.0))
                                .show(&mut cols[col_idx], |ui| {
                                    ui.horizontal(|ui| {
                                        let (art, _) = ui.allocate_exact_size(Vec2::splat(52.0), Sense::hover());
                                        ui.painter().rect_filled(art, Rounding::same(10.0), pal.bg_control);
                                        ui.painter().text(art.center(), Align2::CENTER_CENTER, "♫", FontId::proportional(20.0), pal.accent);

                                        ui.add_space(8.0);
                                        ui.vertical(|ui| {
                                            ui.label(egui::RichText::new(format!("Music · {}", track.format_label)).size(11.0).color(pal.accent));
                                            ui.add(egui::Label::new(egui::RichText::new(&track.title).size(14.0).strong().color(pal.text_primary)).truncate());
                                            ui.label(egui::RichText::new(format!("{} · {}", track.artist, track.human_size())).size(11.5).color(pal.text_muted));
                                        });

                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if circular_play_button(ui, is_current, self.audio.is_playing(), 36.0, pal).clicked() {
                                                to_play = Some(track_idx);
                                            }
                                        });
                                    });
                                });
                        }
                    });
                }

                ui.add_space(22.0);

                // Section 2: Music & Playlists Grid (Reference B square cards)
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("Music & Playlists")
                            .size(17.5)
                            .strong()
                            .color(pal.text_primary),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add(egui::Button::new(egui::RichText::new("View all").size(12.5).color(pal.accent)).frame(false))
                            .clicked()
                        {
                            self.nav_page = NavPage::Music;
                        }
                    });
                });
                ui.add_space(10.0);

                let q = self.search_query.trim().to_lowercase();
                let filtered: Vec<usize> = self
                    .tracks
                    .iter()
                    .enumerate()
                    .filter(|(_, t)| {
                        q.is_empty()
                            || t.title.to_lowercase().contains(&q)
                            || t.artist.to_lowercase().contains(&q)
                    })
                    .map(|(i, _)| i)
                    .take(8)
                    .collect();

                if !filtered.is_empty() {
                    let cols_count = 4;
                    for chunk in filtered.chunks(cols_count) {
                        ui.columns(cols_count, |cols| {
                            for (c, &idx) in chunk.iter().enumerate() {
                                let track = &self.tracks[idx];
                                let is_cur = self.current_track_idx == Some(idx);
                                let resp = egui::Frame::none()
                                    .fill(pal.bg_card)
                                    .stroke(Stroke::new(1.0, if is_cur { pal.accent } else { pal.border }))
                                    .rounding(Rounding::same(pal.radius_card))
                                    .inner_margin(egui::Margin::same(12.0))
                                    .show(&mut cols[c], |ui| {
                                        let art_w = ui.available_width();
                                        let (art_rect, _) = ui.allocate_exact_size(Vec2::new(art_w, 118.0), Sense::hover());
                                        ui.painter().rect_filled(art_rect, Rounding::same(pal.radius_control), pal.bg_control);
                                        ui.painter().text(art_rect.center(), Align2::CENTER_CENTER, "♫", FontId::proportional(30.0), pal.accent);
                                        ui.add_space(8.0);
                                        ui.add(egui::Label::new(egui::RichText::new(&track.title).size(13.0).strong().color(pal.text_primary)).truncate());
                                        ui.label(egui::RichText::new(format!("{} · {}", track.human_size(), track.format_label)).size(11.5).color(pal.text_muted));
                                    })
                                    .response
                                    .interact(Sense::click());
                                if resp.clicked() {
                                    to_play = Some(idx);
                                }
                            }
                        });
                        ui.add_space(10.0);
                    }
                }
            });

        if let Some(idx) = to_play {
            if self.current_track_idx == Some(idx) {
                self.audio.toggle_play_pause();
            } else {
                self.play_track_index(ctx, idx);
            }
        }
    }

    fn render_folders_view(&mut self, ui: &mut Ui, ctx: &egui::Context, pal: &AppPalette) {
        let mut to_play: Option<usize> = None;

        // Header matching Reference B Folder Explorer
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(egui::RichText::new("Folder Explorer").size(20.0).strong().color(pal.text_primary));
                ui.label(egui::RichText::new("Browse local paths, subfolders, and indexed audio files").size(12.5).color(pal.text_muted));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let add = egui::Button::new(egui::RichText::new("+ Add Folder").color(Color32::from_rgb(12, 16, 13)).strong())
                    .fill(pal.accent)
                    .rounding(Rounding::same(16.0))
                    .min_size(Vec2::new(112.0, 32.0));
                if ui.add(add).clicked() {
                    self.add_folder_dialog();
                }

                let rescan = egui::Button::new(egui::RichText::new("↻ Rescan").color(pal.text_primary))
                    .fill(pal.bg_card)
                    .stroke(Stroke::new(1.0, pal.border))
                    .rounding(Rounding::same(16.0))
                    .min_size(Vec2::new(96.0, 32.0));
                if ui.add(rescan).clicked() {
                    self.rescan_watched_folders();
                }
            });
        });

        ui.add_space(14.0);

        ui.columns(2, |cols| {
            // Left: Root Paths Panel (Reference B)
            cols[0].set_max_width(300.0);
            egui::Frame::none()
                .fill(pal.bg_card)
                .stroke(Stroke::new(1.0, pal.border))
                .rounding(Rounding::same(pal.radius_card))
                .inner_margin(egui::Margin::same(14.0))
                .show(&mut cols[0], |ui| {
                    ui.label(egui::RichText::new("Root Paths").size(13.0).strong().color(pal.text_secondary));
                    ui.add_space(8.0);
                    if self.settings.watched_folders.is_empty() {
                        ui.label(egui::RichText::new("No folders added yet.").size(12.5).color(pal.text_muted));
                    } else {
                        for (idx, folder) in self.settings.watched_folders.iter().enumerate() {
                            let active = self.selected_folder_idx == idx;
                            let count = self.tracks.iter().filter(|t| t.path.starts_with(folder)).count();
                            let name = folder.file_name().and_then(|s| s.to_str()).unwrap_or("Folder");
                            let resp = egui::Frame::none()
                                .fill(if active { pal.accent_soft } else { pal.bg_app })
                                .stroke(Stroke::new(1.0, if active { pal.accent } else { pal.border }))
                                .rounding(Rounding::same(pal.radius_control))
                                .inner_margin(egui::Margin::same(12.0))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.vertical(|ui| {
                                            ui.label(egui::RichText::new(name).size(13.5).strong().color(pal.text_primary));
                                            ui.add(egui::Label::new(egui::RichText::new(folder.display().to_string()).size(11.0).color(pal.text_muted)).truncate());
                                        });
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            ui.label(egui::RichText::new(format!("{count}")).size(12.5).strong().color(if active { pal.accent } else { pal.text_secondary }));
                                        });
                                    });
                                })
                                .response
                                .interact(Sense::click());
                            if resp.clicked() {
                                self.selected_folder_idx = idx;
                            }
                            ui.add_space(6.0);
                        }
                    }
                });

            // Right: Folder Track List (Reference B)
            let selected_folder = self.settings.watched_folders.get(self.selected_folder_idx).cloned();
            egui::Frame::none()
                .fill(pal.bg_card)
                .stroke(Stroke::new(1.0, pal.border))
                .rounding(Rounding::same(pal.radius_card))
                .inner_margin(egui::Margin::same(14.0))
                .show(&mut cols[1], |ui| {
                    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                        let q = self.search_query.trim().to_lowercase();
                        for (idx, track) in self.tracks.iter().enumerate() {
                            if let Some(ref f) = selected_folder {
                                if !track.path.starts_with(f) {
                                    continue;
                                }
                            }
                            if !q.is_empty() && !track.title.to_lowercase().contains(&q) {
                                continue;
                            }
                            if self.render_track_row(ui, idx, pal) {
                                to_play = Some(idx);
                            }
                        }
                    });
                });
        });

        if let Some(idx) = to_play {
            if self.current_track_idx == Some(idx) {
                self.audio.toggle_play_pause();
            } else {
                self.play_track_index(ctx, idx);
            }
        }
    }

    fn render_music_list_view(&mut self, ui: &mut Ui, ctx: &egui::Context, pal: &AppPalette, favorites_only: bool) {
        let mut to_play: Option<usize> = None;
        let mut toggle_fav: Option<usize> = None;

        ui.label(
            egui::RichText::new(if favorites_only { "Favorites" } else { "All Music" })
                .size(20.0)
                .strong()
                .color(pal.text_primary),
        );
        ui.add_space(10.0);

        if self.tracks.is_empty() {
            self.render_empty_library_card(ui, ctx, pal);
            return;
        }

        egui::Frame::none()
            .fill(pal.bg_card)
            .stroke(Stroke::new(1.0, pal.border))
            .rounding(Rounding::same(pal.radius_card))
            .inner_margin(egui::Margin::same(12.0))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let q = self.search_query.trim().to_lowercase();
                        for idx in 0..self.tracks.len() {
                            let track = &self.tracks[idx];
                            if favorites_only && !track.favorite {
                                continue;
                            }
                            if !q.is_empty()
                                && !track.title.to_lowercase().contains(&q)
                                && !track.artist.to_lowercase().contains(&q)
                            {
                                continue;
                            }
                            ui.horizontal(|ui| {
                                let fav_glyph = if track.favorite { "♥" } else { "♡" };
                                if ui
                                    .add(
                                        egui::Button::new(
                                            egui::RichText::new(fav_glyph).color(if track.favorite {
                                                pal.accent
                                            } else {
                                                pal.text_muted
                                            }),
                                        )
                                        .frame(false),
                                    )
                                    .clicked()
                                {
                                    toggle_fav = Some(idx);
                                }
                                if self.render_track_row(ui, idx, pal) {
                                    to_play = Some(idx);
                                }
                            });
                        }
                    });
            });

        if let Some(idx) = toggle_fav {
            let path = self.tracks[idx].path.clone();
            let is_fav = self.store.toggle_favorite(&path);
            self.tracks[idx].favorite = is_fav;
        }
        if let Some(idx) = to_play {
            if self.current_track_idx == Some(idx) {
                self.audio.toggle_play_pause();
            } else {
                self.play_track_index(ctx, idx);
            }
        }
    }

    fn render_playlists_view(&mut self, ui: &mut Ui, ctx: &egui::Context, pal: &AppPalette) {
        let mut to_play: Option<usize> = None;

        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Playlists").size(20.0).strong().color(pal.text_primary));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("+ Create").clicked() && !self.new_playlist_name.trim().is_empty() {
                    self.store.playlists.push(UserPlaylist {
                        name: self.new_playlist_name.trim().to_string(),
                        track_paths: Vec::new(),
                    });
                    self.new_playlist_name.clear();
                    self.store.save();
                }
                ui.add(
                    egui::TextEdit::singleline(&mut self.new_playlist_name)
                        .hint_text("New playlist name...")
                        .desired_width(180.0),
                );
            });
        });

        ui.add_space(12.0);

        ui.columns(2, |cols| {
            egui::Frame::none()
                .fill(pal.bg_card)
                .stroke(Stroke::new(1.0, pal.border))
                .rounding(Rounding::same(pal.radius_card))
                .inner_margin(egui::Margin::same(12.0))
                .show(&mut cols[0], |ui| {
                    for (idx, pl) in self.store.playlists.iter().enumerate() {
                        let active = self.selected_playlist_idx == idx;
                        let resp = egui::Frame::none()
                            .fill(if active { pal.accent_soft } else { pal.bg_app })
                            .stroke(Stroke::new(1.0, if active { pal.accent } else { pal.border }))
                            .rounding(Rounding::same(pal.radius_control))
                            .inner_margin(egui::Margin::same(12.0))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(&pl.name).size(13.5).strong().color(pal.text_primary));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        ui.label(egui::RichText::new(format!("{} tracks", pl.track_paths.len())).size(12.0).color(pal.text_muted));
                                    });
                                });
                            })
                            .response
                            .interact(Sense::click());
                        if resp.clicked() {
                            self.selected_playlist_idx = idx;
                        }
                        ui.add_space(6.0);
                    }
                });

            let mut add_current_track_path: Option<PathBuf> = None;
            let selected_pl = self.store.playlists.get(self.selected_playlist_idx).cloned();

            egui::Frame::none()
                .fill(pal.bg_card)
                .stroke(Stroke::new(1.0, pal.border))
                .rounding(Rounding::same(pal.radius_card))
                .inner_margin(egui::Margin::same(12.0))
                .show(&mut cols[1], |ui| {
                    if let Some(pl) = selected_pl {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(&pl.name).size(15.0).strong().color(pal.text_primary));
                            if let Some(cur_idx) = self.current_track_idx {
                                let cur_path = self.tracks[cur_idx].path.clone();
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.button("+ Add Playing Track").clicked()
                                        && !pl.track_paths.contains(&cur_path)
                                    {
                                        add_current_track_path = Some(cur_path);
                                    }
                                });
                            }
                        });
                        ui.add_space(8.0);
                        for p in &pl.track_paths {
                            if let Some(idx) = self.tracks.iter().position(|t| &t.path == p) {
                                if self.render_track_row(ui, idx, pal) {
                                    to_play = Some(idx);
                                }
                            }
                        }
                    }
                });

            if let Some(path) = add_current_track_path {
                if let Some(pl) = self.store.playlists.get_mut(self.selected_playlist_idx) {
                    pl.track_paths.push(path);
                    self.store.save();
                }
            }
        });

        if let Some(idx) = to_play {
            self.play_track_index(ctx, idx);
        }
    }

    fn render_track_row(&self, ui: &mut Ui, idx: usize, pal: &AppPalette) -> bool {
        let track = &self.tracks[idx];
        let is_cur = self.current_track_idx == Some(idx);
        let mut clicked = false;

        egui::Frame::none()
            .fill(if is_cur { pal.accent_soft } else { Color32::TRANSPARENT })
            .rounding(Rounding::same(pal.radius_control))
            .inner_margin(egui::Margin::symmetric(10.0, 7.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let info_width = (ui.available_width() - 38.0).max(120.0);
                    let info_resp = ui
                        .allocate_ui_with_layout(
                            Vec2::new(info_width, 34.0),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                ui.label(egui::RichText::new("♫").size(14.0).color(pal.accent));
                                ui.add_space(6.0);
                                ui.vertical(|ui| {
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(&track.title)
                                                .size(13.0)
                                                .strong()
                                                .color(if is_cur {
                                                    pal.accent
                                                } else {
                                                    pal.text_primary
                                                }),
                                        )
                                        .truncate(),
                                    );
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{} · {} · {}",
                                            track.artist,
                                            track.human_size(),
                                            track.format_label
                                        ))
                                        .size(11.0)
                                        .color(pal.text_muted),
                                    );
                                });
                            },
                        )
                        .response
                        .interact(Sense::click());

                    if info_resp.double_clicked() {
                        clicked = true;
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if circular_play_button(ui, is_cur, self.audio.is_playing(), 28.0, pal)
                            .clicked()
                        {
                            clicked = true;
                        }
                    });
                });
            });

        clicked
    }

    fn render_empty_library_card(&mut self, ui: &mut Ui, ctx: &egui::Context, pal: &AppPalette) {
        egui::Frame::none()
            .fill(pal.bg_card)
            .stroke(Stroke::new(1.0, pal.border))
            .rounding(Rounding::same(pal.radius_card))
            .inner_margin(egui::Margin::same(28.0))
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new("♫").size(34.0).color(pal.accent));
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new("Drag & drop audio files anywhere, or add a music folder")
                            .size(15.0)
                            .strong()
                            .color(pal.text_primary),
                    );
                    ui.label(
                        egui::RichText::new("Supports MP3, WAV, FLAC, OGG, and M4A/AAC · Full Unicode & Persian filename support")
                            .size(12.5)
                            .color(pal.text_muted),
                    );
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if ui.button("📁 Add Music Folder").clicked() {
                            self.add_folder_dialog();
                        }
                        if ui.button("▶ Open Audio Files").clicked() {
                            self.open_files_dialog(ctx);
                        }
                    });
                });
            });
    }
}

fn window_ctrl_btn(ui: &mut Ui, glyph: &str, is_close: bool, pal: &AppPalette) -> egui::Response {
    let btn = egui::Button::new(
        egui::RichText::new(glyph)
            .size(13.0)
            .color(if is_close { pal.text_primary } else { pal.text_secondary }),
    )
    .fill(Color32::TRANSPARENT)
    .stroke(Stroke::NONE)
    .rounding(Rounding::same(6.0))
    .min_size(Vec2::splat(28.0));
    ui.add(btn)
}
