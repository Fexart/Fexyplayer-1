use crate::audio::AudioEngine;
use crate::library::TrackInfo;
use crate::settings::{AppSettings, RepeatMode, TimeFormat, WaveformStyle};
use crate::theme::AppPalette;
use egui::{Align2, Color32, FontId, Pos2, Rect, Rounding, Sense, Stroke, TextureHandle, Ui, Vec2};
use std::time::Duration;

pub enum PlayerAction {
    None,
    TogglePlay,
    Prev,
    Next,
    Seek(Duration),
    SettingsChanged,
}

/// Reference C (Precision Waveform Music Player Deck):
/// - Top transport strip: Play/Pause, Prev, Next, Repeat, Gain slider + dB readout, Mute, Speed
/// - Center interactive stereo/mono waveform canvas with mint-green vertical playhead & time ruler
/// - Right vertical live L/R peak meter
/// - Bottom technical channel strip: Channel 1 / 2 chips, Mono toggle, Sample rate / Bit depth
pub fn show_player_deck(
    ui: &mut Ui,
    audio: &mut AudioEngine,
    current_track: Option<&TrackInfo>,
    artwork: Option<&TextureHandle>,
    settings: &mut AppSettings,
    pal: &AppPalette,
) -> PlayerAction {
    let mut action = PlayerAction::None;

    let deck_frame = egui::Frame::none()
        .fill(pal.bg_player_deck)
        .stroke(Stroke::new(1.0, pal.border))
        .inner_margin(egui::Margin::symmetric(16.0, 10.0));

    deck_frame.show(ui, |ui| {
        ui.set_width(ui.available_width());

        // --- TOP TRANSPORT BAR ---
        ui.horizontal(|ui| {
            // Compact Artwork + Track Title / Artist
            if let Some(tex) = artwork {
                ui.image((tex.id(), Vec2::splat(36.0)));
            } else {
                let (art_rect, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
                ui.painter().rect_filled(art_rect, Rounding::same(7.0), pal.bg_card);
                ui.painter().text(
                    art_rect.center(),
                    Align2::CENTER_CENTER,
                    "♫",
                    FontId::proportional(16.0),
                    pal.accent,
                );
            }

            ui.vertical(|ui| {
                ui.set_max_width(210.0);
                let title = current_track
                    .map(|t| t.title.as_str())
                    .unwrap_or("No track loaded");
                let artist = current_track
                    .map(|t| t.artist.as_str())
                    .unwrap_or("Drop audio files or click + Add Folder");
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(title)
                            .size(13.0)
                            .strong()
                            .color(pal.text_primary),
                    )
                    .truncate(),
                );
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(artist)
                            .size(11.5)
                            .color(pal.text_secondary),
                    )
                    .truncate(),
                );
            });

            ui.add_space(12.0);

            // Transport buttons matching Reference C
            let is_playing = audio.is_playing();
            let (play_rect, play_resp) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::click());
            let play_fill = if is_playing || play_resp.hovered() {
                pal.accent
            } else {
                Color32::from_rgb(45, 54, 60)
            };
            let play_fg = if is_playing || play_resp.hovered() {
                Color32::from_rgb(12, 16, 14)
            } else {
                pal.text_primary
            };
            ui.painter().circle_filled(play_rect.center(), 17.0, play_fill);
            ui.painter().text(
                play_rect.center() + Vec2::new(if is_playing { 0.0 } else { 1.0 }, 0.0),
                Align2::CENTER_CENTER,
                if is_playing { "❚❚" } else { "▶" },
                FontId::proportional(13.0),
                play_fg,
            );
            if play_resp.clicked() {
                action = PlayerAction::TogglePlay;
            }

            if transport_icon_btn(ui, "⏮", false, pal).clicked() {
                action = PlayerAction::Prev;
            }
            if transport_icon_btn(ui, "⏭", false, pal).clicked() {
                action = PlayerAction::Next;
            }

            let repeat_active = settings.repeat_mode != RepeatMode::Off;
            let repeat_glyph = match settings.repeat_mode {
                RepeatMode::Track => "🔂",
                _ => "↻",
            };
            if transport_icon_btn(ui, repeat_glyph, repeat_active, pal).clicked() {
                settings.repeat_mode = match settings.repeat_mode {
                    RepeatMode::Off => RepeatMode::Playlist,
                    RepeatMode::Playlist => RepeatMode::Track,
                    RepeatMode::Track => RepeatMode::Off,
                };
                action = PlayerAction::SettingsChanged;
            }

            ui.add_space(16.0);

            // Reference C Gain / Volume Precision Slider + dB Readout
            if transport_icon_btn(ui, if settings.muted { "🔇" } else { "🔊" }, settings.muted, pal).clicked() {
                settings.muted = !settings.muted;
                audio.set_muted(settings.muted);
                action = PlayerAction::SettingsChanged;
            }

            ui.label(egui::RichText::new("Gain").size(12.0).color(pal.text_secondary));
            let (vol_rect, vol_resp) = ui.allocate_exact_size(Vec2::new(150.0, 20.0), Sense::click_and_drag());
            if (vol_resp.clicked() || vol_resp.dragged()) && vol_resp.interact_pointer_pos().is_some() {
                if let Some(p) = vol_resp.interact_pointer_pos() {
                    let v = ((p.x - vol_rect.left()) / vol_rect.width()).clamp(0.0, 1.0);
                    settings.volume = v;
                    settings.muted = false;
                    audio.set_muted(false);
                    audio.set_volume(v);
                    action = PlayerAction::SettingsChanged;
                }
            }
            let track_y = vol_rect.center().y;
            ui.painter().line_segment(
                [Pos2::new(vol_rect.left(), track_y), Pos2::new(vol_rect.right(), track_y)],
                Stroke::new(3.0, Color32::from_rgb(56, 65, 70)),
            );
            let eff_v = if settings.muted { 0.0 } else { settings.volume };
            let thumb_x = vol_rect.left() + vol_rect.width() * eff_v;
            ui.painter().line_segment(
                [Pos2::new(vol_rect.left(), track_y), Pos2::new(thumb_x, track_y)],
                Stroke::new(3.0, pal.accent_playhead),
            );
            ui.painter()
                .circle_filled(Pos2::new(thumb_x, track_y), 6.5, pal.accent_playhead);

            ui.add_sized(
                Vec2::new(62.0, 20.0),
                egui::Label::new(
                    egui::RichText::new(audio.volume_db())
                        .size(12.0)
                        .monospace()
                        .color(pal.text_secondary),
                ),
            );

            // Right-aligned Playback Timecode
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let pos = audio.position();
                let dur = audio.duration;
                let time_str = format_timecode(pos, dur, settings.time_format);
                ui.label(
                    egui::RichText::new(time_str)
                        .size(12.5)
                        .monospace()
                        .color(pal.text_primary),
                );
            });
        });

        ui.add_space(8.0);

        // --- INTERACTIVE WAVEFORM + LIVE STEREO PEAK METER ---
        ui.horizontal(|ui| {
            let meter_reserve = if settings.show_peak_meter { 28.0 } else { 0.0 };
            let wave_width = (ui.available_width() - meter_reserve).max(200.0);
            let wave_height = 84.0;

            let (wave_rect, wave_resp) =
                ui.allocate_exact_size(Vec2::new(wave_width, wave_height), Sense::click_and_drag());

            // Dark waveform canvas
            ui.painter()
                .rect_filled(wave_rect, Rounding::same(6.0), pal.bg_waveform);
            ui.painter()
                .rect_stroke(wave_rect, Rounding::same(6.0), Stroke::new(1.0, pal.border));

            let ruler_h = 18.0;
            let plot_rect = Rect::from_min_max(
                wave_rect.min + Vec2::new(22.0, 4.0),
                Pos2::new(wave_rect.right() - 4.0, wave_rect.bottom() - ruler_h),
            );

            let dur_secs = audio.duration.as_secs_f32().max(0.001);
            let pos_secs = audio.position().as_secs_f32().clamp(0.0, dur_secs);
            let progress = if audio.duration.is_zero() {
                0.0
            } else {
                (pos_secs / dur_secs).clamp(0.0, 1.0)
            };

            // Click or drag to seek anywhere on waveform
            if (wave_resp.clicked() || wave_resp.dragged()) && !audio.duration.is_zero() {
                if let Some(pointer) = wave_resp.interact_pointer_pos() {
                    let t = ((pointer.x - plot_rect.left()) / plot_rect.width()).clamp(0.0, 1.0);
                    action = PlayerAction::Seek(Duration::from_secs_f32(t * dur_secs));
                }
            }

            // Channel numbers '1' and '2' on left margin (Reference C)
            if settings.waveform_style == WaveformStyle::Stereo {
                let y1 = plot_rect.top() + plot_rect.height() * 0.25;
                let y2 = plot_rect.top() + plot_rect.height() * 0.75;
                ui.painter().text(
                    Pos2::new(wave_rect.left() + 11.0, y1),
                    Align2::CENTER_CENTER,
                    "1",
                    FontId::monospace(10.5),
                    pal.text_muted,
                );
                ui.painter().text(
                    Pos2::new(wave_rect.left() + 11.0, y2),
                    Align2::CENTER_CENTER,
                    "2",
                    FontId::monospace(10.5),
                    pal.text_muted,
                );
                // Centerlines
                ui.painter().line_segment(
                    [Pos2::new(plot_rect.left(), y1), Pos2::new(plot_rect.right(), y1)],
                    Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 20)),
                );
                ui.painter().line_segment(
                    [Pos2::new(plot_rect.left(), y2), Pos2::new(plot_rect.right(), y2)],
                    Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 20)),
                );
            } else {
                let ym = plot_rect.center().y;
                ui.painter().line_segment(
                    [Pos2::new(plot_rect.left(), ym), Pos2::new(plot_rect.right(), ym)],
                    Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 22)),
                );
            }

            // Subtle played-region tint strip
            let playhead_x = plot_rect.left() + plot_rect.width() * progress;
            let played_rect = Rect::from_min_max(
                plot_rect.min,
                Pos2::new(playhead_x, plot_rect.bottom()),
            );
            ui.painter().rect_filled(
                played_rect,
                Rounding::ZERO,
                Color32::from_rgba_unmultiplied(
                    pal.accent_playhead.r(),
                    pal.accent_playhead.g(),
                    pal.accent_playhead.b(),
                    22,
                ),
            );

            // Render actual decoded waveform peaks
            if let Ok(wf) = audio.waveform.lock() {
                if wf.ready && !wf.left.is_empty() {
                    let count = wf.left.len();
                    let wave_col = Color32::from_rgb(196, 206, 212);
                    let played_col = pal.accent_playhead;

                    match settings.waveform_style {
                        WaveformStyle::Stereo => {
                            let h_ch = plot_rect.height() * 0.23;
                            let y1 = plot_rect.top() + plot_rect.height() * 0.25;
                            let y2 = plot_rect.top() + plot_rect.height() * 0.75;
                            for i in 0..count {
                                let t = i as f32 / count as f32;
                                let x = plot_rect.left() + t * plot_rect.width();
                                let col = if x <= playhead_x { played_col } else { wave_col };
                                let (lmin, lmax) = wf.left[i];
                                let (rmin, rmax) = wf.right.get(i).copied().unwrap_or((lmin, lmax));
                                ui.painter().line_segment(
                                    [Pos2::new(x, y1 - lmax * h_ch), Pos2::new(x, y1 - lmin * h_ch)],
                                    Stroke::new(1.1, col),
                                );
                                ui.painter().line_segment(
                                    [Pos2::new(x, y2 - rmax * h_ch), Pos2::new(x, y2 - rmin * h_ch)],
                                    Stroke::new(1.1, col),
                                );
                            }
                        }
                        WaveformStyle::Mono => {
                            let h_ch = plot_rect.height() * 0.45;
                            let ym = plot_rect.center().y;
                            for i in 0..count {
                                let t = i as f32 / count as f32;
                                let x = plot_rect.left() + t * plot_rect.width();
                                let col = if x <= playhead_x { played_col } else { wave_col };
                                let (lmin, lmax) = wf.left[i];
                                ui.painter().line_segment(
                                    [Pos2::new(x, ym - lmax * h_ch), Pos2::new(x, ym - lmin * h_ch)],
                                    Stroke::new(1.2, col),
                                );
                            }
                        }
                        WaveformStyle::Bars => {
                            let bars = 96;
                            let step = (count / bars).max(1);
                            let bar_w = (plot_rect.width() / bars as f32) - 2.0;
                            let ym = plot_rect.center().y;
                            for b in 0..bars {
                                let idx = (b * step).min(count - 1);
                                let amp = wf.left[idx].1.max(wf.left[idx].0.abs()).max(0.05);
                                let bh = amp * plot_rect.height() * 0.85;
                                let x = plot_rect.left() + b as f32 * (plot_rect.width() / bars as f32);
                                let col = if x <= playhead_x { played_col } else { wave_col };
                                ui.painter().rect_filled(
                                    Rect::from_center_size(Pos2::new(x + bar_w * 0.5, ym), Vec2::new(bar_w.max(2.0), bh)),
                                    Rounding::same(2.0),
                                    col,
                                );
                            }
                        }
                    }
                } else if audio.current_path.is_some() {
                    ui.painter().text(
                        plot_rect.center(),
                        Align2::CENTER_CENTER,
                        "Analyzing stereo waveform...",
                        FontId::proportional(11.5),
                        pal.text_muted,
                    );
                }
            }

            // Time Ruler along bottom of waveform (Reference C)
            let ruler_y = plot_rect.bottom() + 2.0;
            let ticks = 8;
            for i in 0..=ticks {
                let t = i as f32 / ticks as f32;
                let x = plot_rect.left() + t * plot_rect.width();
                ui.painter().line_segment(
                    [Pos2::new(x, ruler_y), Pos2::new(x, ruler_y + 5.0)],
                    Stroke::new(1.0, pal.text_muted),
                );
                if i < ticks {
                    let secs = if audio.duration.is_zero() {
                        i as f32 * 15.0
                    } else {
                        t * dur_secs
                    };
                    let lbl = format!("{}:{:02}", (secs as u64) / 60, (secs as u64) % 60);
                    ui.painter().text(
                        Pos2::new(x + 4.0, ruler_y + 7.0),
                        Align2::LEFT_CENTER,
                        lbl,
                        FontId::monospace(9.5),
                        pal.text_muted,
                    );
                }
            }

            // Mint-green vertical playhead with top capsule handle (Reference C)
            ui.painter().line_segment(
                [Pos2::new(playhead_x, wave_rect.top() + 2.0), Pos2::new(playhead_x, plot_rect.bottom())],
                Stroke::new(2.0, pal.accent_playhead),
            );
            let handle = Rect::from_center_size(Pos2::new(playhead_x, wave_rect.top() + 6.0), Vec2::new(8.0, 12.0));
            ui.painter()
                .rect_filled(handle, Rounding::same(3.0), pal.accent_playhead);

            // Optional Live L/R Stereo Peak Meter (Reference C right dock)
            if settings.show_peak_meter {
                let (pl, pr) = audio.monitor.peaks();
                audio.monitor.decay_peaks();
                let (m_rect, _) = ui.allocate_exact_size(Vec2::new(20.0, wave_height), Sense::hover());
                ui.painter()
                    .rect_filled(m_rect, Rounding::same(4.0), pal.bg_waveform);
                let col_w = 6.0;
                for (idx, level) in [pl, pr].iter().enumerate() {
                    let x = m_rect.left() + 3.0 + idx as f32 * 8.0;
                    let h = (level.clamp(0.0, 1.0) * (m_rect.height() - 8.0)).max(2.0);
                    let bar = Rect::from_min_max(
                        Pos2::new(x, m_rect.bottom() - 4.0 - h),
                        Pos2::new(x + col_w, m_rect.bottom() - 4.0),
                    );
                    let bar_col = if *level > 0.92 {
                        Color32::from_rgb(248, 113, 113)
                    } else if *level > 0.72 {
                        Color32::from_rgb(250, 204, 21)
                    } else {
                        pal.accent_playhead
                    };
                    ui.painter().rect_filled(bar, Rounding::same(2.0), bar_col);
                }
            }
        });

        ui.add_space(6.0);

        // --- BOTTOM CHANNEL / FORMAT STRIP (Reference C) ---
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Channel").size(11.5).color(pal.text_muted));

            if channel_chip(ui, "1", settings.channel_1_enabled, pal).clicked() {
                settings.channel_1_enabled = !settings.channel_1_enabled;
                audio.sync_channel_flags(settings.mono_output, settings.channel_1_enabled, settings.channel_2_enabled);
                action = PlayerAction::SettingsChanged;
            }
            if channel_chip(ui, "2", settings.channel_2_enabled, pal).clicked() {
                settings.channel_2_enabled = !settings.channel_2_enabled;
                audio.sync_channel_flags(settings.mono_output, settings.channel_1_enabled, settings.channel_2_enabled);
                action = PlayerAction::SettingsChanged;
            }
            if channel_chip(ui, "Mono", settings.mono_output, pal).clicked() {
                settings.mono_output = !settings.mono_output;
                audio.sync_channel_flags(settings.mono_output, settings.channel_1_enabled, settings.channel_2_enabled);
                action = PlayerAction::SettingsChanged;
            }

            if let Some(err) = &audio.last_error {
                ui.add_space(10.0);
                ui.label(
                    egui::RichText::new(format!("⚠ {err}"))
                        .size(11.5)
                        .color(Color32::from_rgb(248, 113, 113)),
                );
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let tech = current_track
                    .map(|t| t.tech_summary())
                    .unwrap_or_else(|| "Ready · Drag & drop MP3 / WAV / FLAC / OGG / AAC".to_string());
                ui.label(
                    egui::RichText::new(tech)
                        .size(11.5)
                        .monospace()
                        .color(pal.text_muted),
                );
            });
        });
    });

    action
}

fn transport_icon_btn(ui: &mut Ui, glyph: &str, active: bool, pal: &AppPalette) -> egui::Response {
    let fg = if active {
        pal.accent_playhead
    } else {
        pal.text_secondary
    };
    let btn = egui::Button::new(egui::RichText::new(glyph).size(14.5).color(fg))
        .fill(if active { pal.accent_soft } else { Color32::TRANSPARENT })
        .stroke(Stroke::NONE)
        .rounding(Rounding::same(8.0))
        .min_size(Vec2::splat(28.0));
    ui.add(btn)
}

fn channel_chip(ui: &mut Ui, label: &str, active: bool, pal: &AppPalette) -> egui::Response {
    let fill = if active { pal.accent_playhead } else { pal.bg_control };
    let fg = if active {
        Color32::from_rgb(12, 16, 14)
    } else {
        pal.text_secondary
    };
    let btn = egui::Button::new(egui::RichText::new(label).size(11.0).strong().color(fg))
        .fill(fill)
        .stroke(Stroke::NONE)
        .rounding(Rounding::same(4.0))
        .min_size(Vec2::new(22.0, 20.0));
    ui.add(btn)
}

fn format_timecode(pos: Duration, dur: Duration, fmt: TimeFormat) -> String {
    let p = pos.as_secs_f32();
    let d = dur.as_secs_f32();
    match fmt {
        TimeFormat::Standard => format!(
            "{:02}:{:02} / {:02}:{:02}",
            (p as u64) / 60,
            (p as u64) % 60,
            (d as u64) / 60,
            (d as u64) % 60
        ),
        TimeFormat::PreciseMs => format!(
            "{:02}:{:02}.{:03} / {:02}:{:02}.{:03}",
            (p as u64) / 60,
            (p as u64) % 60,
            pos.subsec_millis(),
            (d as u64) / 60,
            (d as u64) % 60,
            dur.subsec_millis()
        ),
        TimeFormat::Remaining => {
            let rem = (d - p).max(0.0);
            format!(
                "-{:02}:{:02} / {:02}:{:02}",
                (rem as u64) / 60,
                (rem as u64) % 60,
                (d as u64) / 60,
                (d as u64) % 60
            )
        }
    }
}
