use crate::settings::{
    AccentPreset, AppSettings, BorderStyle, RepeatMode, SurfaceStyle, ThemeMode, TimeFormat,
    WaveformStyle,
};
use crate::theme::AppPalette;
use crate::ui::components::{
    shortcut_keycap, smooth_pill_slider, smooth_segmented, smooth_setting_card, smooth_toggle,
};
use egui::{Color32, Rounding, Sense, Stroke, Ui, Vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    General,
    Appearance,
    Playback,
    Library,
    Shortcuts,
    About,
}

impl SettingsTab {
    pub const ALL: [SettingsTab; 6] = [
        SettingsTab::General,
        SettingsTab::Appearance,
        SettingsTab::Playback,
        SettingsTab::Library,
        SettingsTab::Shortcuts,
        SettingsTab::About,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SettingsTab::General => "General",
            SettingsTab::Appearance => "Appearance",
            SettingsTab::Playback => "Playback & Audio",
            SettingsTab::Library => "Library & Folders",
            SettingsTab::Shortcuts => "Shortcuts",
            SettingsTab::About => "About",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            SettingsTab::General => "⚙",
            SettingsTab::Appearance => "✦",
            SettingsTab::Playback => "♪",
            SettingsTab::Library => "▣",
            SettingsTab::Shortcuts => "⌨",
            SettingsTab::About => "ⓘ",
        }
    }
}

pub enum SettingsAction {
    None,
    Close,
    AddFolder,
    RescanFolders,
}

/// Renders the Reference A (Smooth-inspired) Settings window overlay/view
pub fn show_settings_view(
    ui: &mut Ui,
    settings: &mut AppSettings,
    active_tab: &mut SettingsTab,
    search_query: &mut String,
    pal: &AppPalette,
) -> (bool, SettingsAction) {
    let mut changed = false;
    let mut action = SettingsAction::None;

    let outer = egui::Frame::none()
        .fill(pal.bg_settings_window)
        .stroke(Stroke::new(1.0, pal.border))
        .rounding(Rounding::same(pal.radius_card + 4.0))
        .inner_margin(egui::Margin::same(0.0));

    outer.show(ui, |ui| {
        ui.set_min_size(ui.available_size());
        ui.horizontal(|ui| {
            // Left Navigation Rail (~235px, matching Smooth reference)
            egui::Frame::none()
                .inner_margin(egui::Margin::symmetric(14.0, 18.0))
                .show(ui, |ui| {
                    ui.set_width(210.0);
                    ui.set_min_height(ui.available_height());

                    // Smooth-style brand header with 4-dot emerald icon
                    ui.horizontal(|ui| {
                        let (icon_rect, _) =
                            ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
                        let r = 4.2;
                        let c = icon_rect.center();
                        let offsets = [(-5.0, -5.0), (5.0, -5.0), (-5.0, 5.0), (5.0, 5.0)];
                        for (i, (ox, oy)) in offsets.iter().enumerate() {
                            let col = if i == 0 {
                                pal.accent
                            } else {
                                Color32::from_rgba_unmultiplied(
                                    pal.accent.r(),
                                    pal.accent.g(),
                                    pal.accent.b(),
                                    185,
                                )
                            };
                            ui.painter().circle_filled(
                                egui::Pos2::new(c.x + ox, c.y + oy),
                                r,
                                col,
                            );
                        }
                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new("Settings")
                                .size(16.5)
                                .strong()
                                .color(pal.text_primary),
                        );
                    });

                    ui.add_space(14.0);

                    // "Find a setting" rounded pill search box
                    egui::Frame::none()
                        .fill(pal.bg_card)
                        .stroke(Stroke::new(1.0, pal.border))
                        .rounding(Rounding::same(18.0))
                        .inner_margin(egui::Margin::symmetric(12.0, 7.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new("🔍").size(12.5).color(pal.text_muted));
                                ui.add(
                                    egui::TextEdit::singleline(search_query)
                                        .hint_text("Find a setting")
                                        .frame(false)
                                        .desired_width(155.0),
                                );
                            });
                        });

                    ui.add_space(14.0);

                    // Navigation Items (green bordered active card just like Smooth)
                    for tab in SettingsTab::ALL {
                        let is_selected = *active_tab == tab && search_query.trim().is_empty();
                        let fill = if is_selected {
                            pal.accent_soft
                        } else {
                            Color32::TRANSPARENT
                        };
                        let stroke = if is_selected {
                            Stroke::new(1.4, pal.accent)
                        } else {
                            Stroke::NONE
                        };

                        let resp = egui::Frame::none()
                            .fill(fill)
                            .stroke(stroke)
                            .rounding(Rounding::same(pal.radius_control))
                            .inner_margin(egui::Margin::symmetric(12.0, 9.0))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(tab.icon()).size(14.0).color(
                                            if is_selected {
                                                pal.accent
                                            } else {
                                                pal.text_secondary
                                            },
                                        ),
                                    );
                                    ui.add_space(6.0);
                                    ui.label(
                                        egui::RichText::new(tab.label())
                                            .size(13.5)
                                            .color(if is_selected {
                                                pal.text_primary
                                            } else {
                                                pal.text_secondary
                                            }),
                                    );
                                });
                            })
                            .response
                            .interact(Sense::click());

                        if resp.clicked() {
                            *active_tab = tab;
                            search_query.clear();
                        }
                        ui.add_space(4.0);
                    }
                });

            // Subtle 1px vertical divider
            let div_rect = egui::Rect::from_min_size(
                ui.cursor().min,
                Vec2::new(1.0, ui.available_height()),
            );
            ui.painter().rect_filled(div_rect, Rounding::ZERO, pal.divider);
            ui.add_space(1.0);

            // Right Content Area
            egui::Frame::none()
                .inner_margin(egui::Margin::symmetric(28.0, 22.0))
                .show(ui, |ui| {
                    ui.set_min_size(ui.available_size());

                    // Header row: Bold Section Title + Close '✕' button
                    ui.horizontal(|ui| {
                        let heading = if search_query.trim().is_empty() {
                            active_tab.label().to_string()
                        } else {
                            format!("Results for \"{}\"", search_query.trim())
                        };
                        ui.label(
                            egui::RichText::new(heading)
                                .size(22.0)
                                .strong()
                                .color(pal.text_primary),
                        );

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let close_btn = egui::Button::new(
                                egui::RichText::new("✕").size(16.0).color(pal.text_secondary),
                            )
                            .fill(Color32::TRANSPARENT)
                            .stroke(Stroke::NONE)
                            .min_size(Vec2::splat(30.0));
                            if ui.add(close_btn).clicked() {
                                action = SettingsAction::Close;
                            }
                        });
                    });

                    ui.add_space(14.0);

                    let q = search_query.trim().to_lowercase();
                    let matches = |text: &str| q.is_empty() || text.to_lowercase().contains(&q);

                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let show_all = !q.is_empty();

                            if show_all || *active_tab == SettingsTab::General {
                                if !show_all {
                                    section_label(ui, "Basics", pal);
                                }
                                if matches("language") {
                                    smooth_setting_card(ui, "Language", Some("Interface display language"), true, pal, |ui| {
                                        egui::ComboBox::from_id_salt("settings_lang")
                                            .selected_text(&settings.language)
                                            .width(150.0)
                                            .show_ui(ui, |ui| {
                                                ui.selectable_value(&mut settings.language, "English".into(), "English");
                                            });
                                    });
                                }
                                if matches("what to call you name profile") {
                                    smooth_setting_card(ui, "What to call you", None, false, pal, |ui| {
                                        let resp = ui.add(
                                            egui::TextEdit::singleline(&mut settings.user_name)
                                                .desired_width(165.0)
                                                .margin(egui::Margin::symmetric(10.0, 6.0)),
                                        );
                                        if resp.changed() {
                                            changed = true;
                                        }
                                    });
                                }
                                if matches("size scale ui zoom") {
                                    let pct = format!("{}%", (settings.ui_scale * 100.0).round() as i32);
                                    smooth_setting_card(ui, "Size", Some("Scales typography and spacing across Windows DPI"), false, pal, |ui| {
                                        if smooth_pill_slider(ui, &mut settings.ui_scale, 0.85..=1.25, &pct, pal).changed() {
                                            changed = true;
                                        }
                                    });
                                }
                                if matches("time format clock duration") {
                                    smooth_setting_card(ui, "Time display", None, false, pal, |ui| {
                                        if smooth_segmented(
                                            ui,
                                            &mut settings.time_format,
                                            &[
                                                ("MM:SS", TimeFormat::Standard),
                                                ("Precise", TimeFormat::PreciseMs),
                                                ("Remaining", TimeFormat::Remaining),
                                            ],
                                            pal,
                                        ) {
                                            changed = true;
                                        }
                                    });
                                }

                                if !show_all {
                                    ui.add_space(10.0);
                                    section_label(ui, "Windows", pal);
                                }
                                if matches("auto play drop open") {
                                    smooth_setting_card(ui, "Auto-play on file open", Some("Immediately starts playback when opening or dropping files"), false, pal, |ui| {
                                        if smooth_toggle(ui, &mut settings.auto_play_on_open, pal).changed() {
                                            changed = true;
                                        }
                                    });
                                }
                                if matches("remember session volume") {
                                    smooth_setting_card(ui, "Remember session preferences", Some("Saves volume, theme, and watched folders locally"), false, pal, |ui| {
                                        if smooth_toggle(ui, &mut settings.remember_session, pal).changed() {
                                            changed = true;
                                        }
                                    });
                                }
                                if matches("start with windows startup") {
                                    smooth_setting_card(ui, "Start with Windows", Some("Registry auto-launch disabled in prototype test build"), true, pal, |ui| {
                                        if smooth_toggle(ui, &mut settings.start_with_windows_proto, pal).changed() {
                                            changed = true;
                                        }
                                    });
                                }
                            }

                            if show_all || *active_tab == SettingsTab::Appearance {
                                if !show_all {
                                    section_label(ui, "Surface & Glass", pal);
                                }
                                if matches("theme dark light obsidian") {
                                    smooth_setting_card(ui, "Theme", None, false, pal, |ui| {
                                        if smooth_segmented(
                                            ui,
                                            &mut settings.theme_mode,
                                            &[
                                                ("Dark", ThemeMode::Dark),
                                                ("Obsidian", ThemeMode::Obsidian),
                                                ("Light", ThemeMode::Light),
                                            ],
                                            pal,
                                        ) {
                                            changed = true;
                                        }
                                    });
                                }
                                if matches("background surface tinted matte solid") {
                                    smooth_setting_card(ui, "Background", Some("Tinted subtly colors cards; Solid uses lowest contrast"), false, pal, |ui| {
                                        if smooth_segmented(
                                            ui,
                                            &mut settings.surface_style,
                                            &[
                                                ("Tinted", SurfaceStyle::Tinted),
                                                ("Matte", SurfaceStyle::Matte),
                                                ("Solid", SurfaceStyle::Solid),
                                            ],
                                            pal,
                                        ) {
                                            changed = true;
                                        }
                                    });
                                }
                                if matches("tint color glass") {
                                    let pct = format!("{}%", (settings.tint_strength * 100.0).round() as i32);
                                    smooth_setting_card(ui, "Tint", Some("How strongly panels and cards pick up the accent tint"), false, pal, |ui| {
                                        if smooth_pill_slider(ui, &mut settings.tint_strength, 0.0..=1.0, &pct, pal).changed() {
                                            changed = true;
                                        }
                                    });
                                }
                                if matches("round corners radius") {
                                    let pct = format!("{}%", (settings.corner_roundness * 100.0).round() as i32);
                                    smooth_setting_card(ui, "Round corners", None, false, pal, |ui| {
                                        if smooth_pill_slider(ui, &mut settings.corner_roundness, 0.0..=1.0, &pct, pal).changed() {
                                            changed = true;
                                        }
                                    });
                                }
                                if matches("border contrast off normal clearer") {
                                    smooth_setting_card(ui, "Border", None, false, pal, |ui| {
                                        if smooth_segmented(
                                            ui,
                                            &mut settings.border_style,
                                            &[
                                                ("Off", BorderStyle::Off),
                                                ("Normal", BorderStyle::Normal),
                                                ("Clearer", BorderStyle::Clearer),
                                            ],
                                            pal,
                                        ) {
                                            changed = true;
                                        }
                                    });
                                }
                                if matches("accent color swatch palette") {
                                    smooth_setting_card(ui, "Accent", Some("Choose your primary interface highlight color"), false, pal, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 7.0;
                                            for preset in AccentPreset::ALL {
                                                let rgb = preset.rgb();
                                                let col = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                                                let selected = settings.accent_preset == preset;
                                                let (rect, resp) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
                                                if selected {
                                                    ui.painter().circle_stroke(rect.center(), 11.0, Stroke::new(2.0, Color32::WHITE));
                                                }
                                                ui.painter().circle_filled(rect.center(), if selected { 8.5 } else { 9.5 }, col);
                                                if resp.clicked() {
                                                    settings.accent_preset = preset;
                                                    changed = true;
                                                }
                                            }
                                        });
                                    });
                                }
                                if matches("colour color from album cover artwork") {
                                    smooth_setting_card(ui, "Colour from the album cover", Some("Adapts interface accent automatically when embedded cover art is present"), false, pal, |ui| {
                                        if smooth_toggle(ui, &mut settings.color_from_album_cover, pal).changed() {
                                            changed = true;
                                        }
                                    });
                                }
                            }

                            if show_all || *active_tab == SettingsTab::Playback {
                                if !show_all {
                                    section_label(ui, "Audio Engine & Waveform", pal);
                                }
                                if matches("volume gain output") {
                                    let pct = format!("{}%", (settings.volume * 100.0).round() as i32);
                                    smooth_setting_card(ui, "Output gain", Some("Master playback gain level"), false, pal, |ui| {
                                        if smooth_pill_slider(ui, &mut settings.volume, 0.0..=1.0, &pct, pal).changed() {
                                            changed = true;
                                        }
                                    });
                                }
                                if matches("waveform stereo mono bars") {
                                    smooth_setting_card(ui, "Waveform display", Some("Choose between dual-channel stereo trace, mono, or bars"), false, pal, |ui| {
                                        if smooth_segmented(
                                            ui,
                                            &mut settings.waveform_style,
                                            &[
                                                ("Stereo", WaveformStyle::Stereo),
                                                ("Mono", WaveformStyle::Mono),
                                                ("Bars", WaveformStyle::Bars),
                                            ],
                                            pal,
                                        ) {
                                            changed = true;
                                        }
                                    });
                                }
                                if matches("repeat loop mode") {
                                    smooth_setting_card(ui, "Repeat mode", None, false, pal, |ui| {
                                        if smooth_segmented(
                                            ui,
                                            &mut settings.repeat_mode,
                                            &[
                                                ("Off", RepeatMode::Off),
                                                ("Track", RepeatMode::Track),
                                                ("Playlist", RepeatMode::Playlist),
                                            ],
                                            pal,
                                        ) {
                                            changed = true;
                                        }
                                    });
                                }
                                if matches("speed playback rate") {
                                    let mut speed_idx = if (settings.playback_speed - 0.75).abs() < 0.05 {
                                        0
                                    } else if (settings.playback_speed - 1.25).abs() < 0.05 {
                                        2
                                    } else if (settings.playback_speed - 1.5).abs() < 0.05 {
                                        3
                                    } else {
                                        1
                                    };
                                    smooth_setting_card(ui, "Playback speed", None, false, pal, |ui| {
                                        if smooth_segmented(
                                            ui,
                                            &mut speed_idx,
                                            &[("0.75×", 0), ("1.0×", 1), ("1.25×", 2), ("1.5×", 3)],
                                            pal,
                                        ) {
                                            settings.playback_speed = match speed_idx {
                                                0 => 0.75,
                                                2 => 1.25,
                                                3 => 1.5,
                                                _ => 1.0,
                                            };
                                            changed = true;
                                        }
                                    });
                                }
                                if matches("peak meter vu stereo") {
                                    smooth_setting_card(ui, "Live stereo peak meter", Some("Displays real-time L/R output amplitude bars on the player deck"), false, pal, |ui| {
                                        if smooth_toggle(ui, &mut settings.show_peak_meter, pal).changed() {
                                            changed = true;
                                        }
                                    });
                                }
                                if matches("gapless crossfade") {
                                    smooth_setting_card(ui, "Gapless & crossfade", Some("Scheduled for full production audio pipeline"), true, pal, |ui| {
                                        if smooth_toggle(ui, &mut settings.gapless_proto, pal).changed() {
                                            changed = true;
                                        }
                                    });
                                }
                            }

                            if show_all || *active_tab == SettingsTab::Library {
                                if !show_all {
                                    section_label(ui, "Folders & Indexing", pal);
                                }
                                if matches("auto scan startup folder") {
                                    smooth_setting_card(ui, "Scan folders on launch", Some("Automatically indexes tracks from your watched Windows folders"), false, pal, |ui| {
                                        if smooth_toggle(ui, &mut settings.auto_scan_on_startup, pal).changed() {
                                            changed = true;
                                        }
                                    });
                                }
                                if matches("recursive subfolder") {
                                    smooth_setting_card(ui, "Include subfolders", Some("Scan nested directories inside each watched folder"), false, pal, |ui| {
                                        if smooth_toggle(ui, &mut settings.recursive_folder_scan, pal).changed() {
                                            changed = true;
                                        }
                                    });
                                }
                                if matches("watched folders add rescan") {
                                    smooth_setting_card(ui, "Watched folders", Some("Manage local paths indexed in Folders Explorer"), false, pal, |ui| {
                                        ui.horizontal(|ui| {
                                            if ui.button("↻ Rescan").clicked() {
                                                action = SettingsAction::RescanFolders;
                                            }
                                            let add = egui::Button::new(
                                                egui::RichText::new("+ Add Folder").color(Color32::from_rgb(12, 16, 13)),
                                            )
                                            .fill(pal.accent);
                                            if ui.add(add).clicked() {
                                                action = SettingsAction::AddFolder;
                                            }
                                        });
                                    });
                                }
                            }

                            if show_all || *active_tab == SettingsTab::Shortcuts {
                                if !show_all {
                                    section_label(ui, "Playback Controls", pal);
                                }
                                if matches("keyboard shortcuts enable") {
                                    smooth_setting_card(ui, "Enable keyboard shortcuts", Some("Master toggle for in-app keyboard navigation"), false, pal, |ui| {
                                        if smooth_toggle(ui, &mut settings.shortcuts_enabled, pal).changed() {
                                            changed = true;
                                        }
                                    });
                                }
                                if matches("spacebar play pause") {
                                    smooth_setting_card(ui, "Spacebar Play / Pause", Some("Toggle active audio playback immediately"), false, pal, |ui| {
                                        if smooth_toggle(ui, &mut settings.shortcut_space_play_pause, pal).changed() {
                                            changed = true;
                                        }
                                    });
                                }
                                if matches("arrows seek skip") {
                                    smooth_setting_card(ui, "Left / Right seek (±5s)", Some("Scrub forward or backward along the waveform"), false, pal, |ui| {
                                        if smooth_toggle(ui, &mut settings.shortcut_arrows_seek, pal).changed() {
                                            changed = true;
                                        }
                                    });
                                }

                                if !show_all {
                                    ui.add_space(10.0);
                                    section_label(ui, "All shortcuts", pal);
                                }
                                let pairs = [
                                    ("Play / Pause", "Space"),
                                    ("Seek ±5 seconds", "← / →"),
                                    ("Volume Up / Down", "↑ / ↓"),
                                    ("Mute / Unmute", "M"),
                                    ("Next / Previous Track", "N / P"),
                                    ("Open Audio Files", "Ctrl + O"),
                                    ("Open Settings", "Ctrl + ,"),
                                ];
                                for (desc, keys) in pairs {
                                    if matches(desc) || matches(keys) {
                                        smooth_setting_card(ui, desc, None, false, pal, |ui| {
                                            shortcut_keycap(ui, keys, pal);
                                        });
                                    }
                                }
                            }

                            if show_all || *active_tab == SettingsTab::About {
                                if !show_all {
                                    section_label(ui, "Application", pal);
                                }
                                if matches("about rust version engine") {
                                    smooth_setting_card(
                                        ui,
                                        "Fex Music Player v0.1.0",
                                        Some("Native Windows Rust desktop player · egui/eframe + rodio + symphonia + lofty"),
                                        false,
                                        pal,
                                        |ui| {
                                            shortcut_keycap(ui, "Rust Native", pal);
                                        },
                                    );
                                    smooth_setting_card(
                                        ui,
                                        "Supported audio formats",
                                        Some("Pure Rust decoding via Symphonia with zero external codecs"),
                                        false,
                                        pal,
                                        |ui| {
                                            shortcut_keycap(ui, "MP3 · WAV · FLAC · OGG · AAC", pal);
                                        },
                                    );
                                }
                            }
                        });
                });
        });
    });

    (changed, action)
}

fn section_label(ui: &mut Ui, text: &str, pal: &AppPalette) {
    ui.label(
        egui::RichText::new(text)
            .size(12.5)
            .strong()
            .color(pal.text_secondary),
    );
    ui.add_space(6.0);
}
