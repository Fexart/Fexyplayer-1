use crate::settings::{AppSettings, BorderStyle, SurfaceStyle, ThemeMode};
use egui::{Color32, FontData, FontDefinitions, FontFamily, Rounding, Stroke, Visuals};
use std::path::Path;

#[derive(Debug, Clone, Copy)]
pub struct AppPalette {
    pub bg_app: Color32,
    pub bg_sidebar: Color32,
    pub bg_card: Color32,
    pub bg_card_hover: Color32,
    pub bg_control: Color32,
    pub bg_player_deck: Color32,
    pub bg_waveform: Color32,
    pub bg_settings_window: Color32,
    pub border: Color32,
    pub divider: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub accent_playhead: Color32,
    pub radius_card: f32,
    pub radius_control: f32,
    pub radius_pill: f32,
}

impl AppPalette {
    pub fn from_settings(settings: &AppSettings, album_accent: Option<Color32>) -> Self {
        let base_rgb = settings.accent_preset.rgb();
        let accent = if settings.color_from_album_cover {
            album_accent.unwrap_or_else(|| Color32::from_rgb(base_rgb[0], base_rgb[1], base_rgb[2]))
        } else {
            Color32::from_rgb(base_rgb[0], base_rgb[1], base_rgb[2])
        };

        let tint = match settings.surface_style {
            SurfaceStyle::Tinted => settings.tint_strength * 0.08,
            SurfaceStyle::Matte => settings.tint_strength * 0.02,
            SurfaceStyle::Solid => 0.0,
        };

        let radius_scale = settings.corner_roundness.clamp(0.0, 1.0);
        let radius_card = 4.0 + radius_scale * 12.0; // 4..16px
        let radius_control = 4.0 + radius_scale * 10.0; // 4..14px
        let radius_pill = 6.0 + radius_scale * 16.0;

        let border_alpha = match settings.border_style {
            BorderStyle::Off => 0,
            BorderStyle::Normal => 36,
            BorderStyle::Clearer => 78,
        };

        match settings.theme_mode {
            ThemeMode::Dark => {
                let bg_app = blend(Color32::from_rgb(13, 16, 14), accent, tint * 0.5);
                let bg_sidebar = blend(Color32::from_rgb(16, 19, 17), accent, tint * 0.4);
                let bg_card = blend(Color32::from_rgb(23, 27, 24), accent, tint * 0.7);
                let bg_card_hover = blend(Color32::from_rgb(31, 36, 33), accent, tint * 0.9);
                let bg_control = Color32::from_rgb(41, 47, 43);
                let bg_player_deck = blend(Color32::from_rgb(19, 24, 27), accent, tint * 0.35);
                let bg_waveform = Color32::from_rgb(12, 16, 19);
                let bg_settings_window = blend(Color32::from_rgb(15, 20, 17), accent, tint);
                let accent_soft = Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 36);
                let accent_playhead = blend(accent, Color32::from_rgb(63, 242, 155), 0.35);

                Self {
                    bg_app,
                    bg_sidebar,
                    bg_card,
                    bg_card_hover,
                    bg_control,
                    bg_player_deck,
                    bg_waveform,
                    bg_settings_window,
                    border: Color32::from_rgba_unmultiplied(210, 235, 218, border_alpha),
                    divider: Color32::from_rgba_unmultiplied(255, 255, 255, 18),
                    text_primary: Color32::from_rgb(242, 245, 243),
                    text_secondary: Color32::from_rgb(165, 175, 168),
                    text_muted: Color32::from_rgb(112, 122, 115),
                    accent,
                    accent_soft,
                    accent_playhead,
                    radius_card,
                    radius_control,
                    radius_pill,
                }
            }
            ThemeMode::Obsidian => {
                let bg_app = Color32::from_rgb(8, 10, 9);
                let bg_sidebar = Color32::from_rgb(11, 13, 12);
                let bg_card = blend(Color32::from_rgb(17, 20, 18), accent, tint * 0.5);
                let bg_card_hover = blend(Color32::from_rgb(24, 28, 25), accent, tint * 0.8);
                let bg_control = Color32::from_rgb(33, 38, 35);
                let bg_player_deck = Color32::from_rgb(12, 15, 17);
                let bg_waveform = Color32::from_rgb(7, 10, 12);
                let bg_settings_window = blend(Color32::from_rgb(10, 13, 11), accent, tint * 0.7);
                let accent_soft = Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 32);

                Self {
                    bg_app,
                    bg_sidebar,
                    bg_card,
                    bg_card_hover,
                    bg_control,
                    bg_player_deck,
                    bg_waveform,
                    bg_settings_window,
                    border: Color32::from_rgba_unmultiplied(200, 225, 210, border_alpha),
                    divider: Color32::from_rgba_unmultiplied(255, 255, 255, 16),
                    text_primary: Color32::from_rgb(245, 248, 246),
                    text_secondary: Color32::from_rgb(156, 165, 159),
                    text_muted: Color32::from_rgb(102, 110, 105),
                    accent,
                    accent_soft,
                    accent_playhead: accent,
                    radius_card,
                    radius_control,
                    radius_pill,
                }
            }
            ThemeMode::Light => {
                let bg_app = blend(Color32::from_rgb(243, 246, 244), accent, tint * 0.35);
                let bg_sidebar = blend(Color32::from_rgb(235, 240, 237), accent, tint * 0.3);
                let bg_card = Color32::from_rgb(252, 253, 252);
                let bg_card_hover = Color32::from_rgb(239, 244, 241);
                let bg_control = Color32::from_rgb(225, 231, 227);
                let bg_player_deck = Color32::from_rgb(236, 241, 239);
                let bg_waveform = Color32::from_rgb(226, 233, 230);
                let bg_settings_window = Color32::from_rgb(244, 247, 245);
                let accent_soft = Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 40);

                Self {
                    bg_app,
                    bg_sidebar,
                    bg_card,
                    bg_card_hover,
                    bg_control,
                    bg_player_deck,
                    bg_waveform,
                    bg_settings_window,
                    border: Color32::from_rgba_unmultiplied(25, 45, 35, border_alpha),
                    divider: Color32::from_rgba_unmultiplied(0, 0, 0, 22),
                    text_primary: Color32::from_rgb(20, 26, 22),
                    text_secondary: Color32::from_rgb(76, 88, 80),
                    text_muted: Color32::from_rgb(120, 132, 124),
                    accent,
                    accent_soft,
                    accent_playhead: accent,
                    radius_card,
                    radius_control,
                    radius_pill,
                }
            }
        }
    }

    pub fn apply_to_ctx(&self, ctx: &egui::Context, settings: &AppSettings) {
        let mut visuals = if settings.theme_mode == ThemeMode::Light {
            Visuals::light()
        } else {
            Visuals::dark()
        };

        visuals.panel_fill = self.bg_app;
        visuals.window_fill = self.bg_settings_window;
        visuals.extreme_bg_color = self.bg_waveform;
        visuals.faint_bg_color = self.bg_card;
        visuals.override_text_color = Some(self.text_primary);
        visuals.window_rounding = Rounding::same(self.radius_card + 4.0);
        visuals.window_stroke = Stroke::new(1.0, self.border);

        visuals.widgets.noninteractive.bg_fill = self.bg_card;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, self.border);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, self.text_primary);
        visuals.widgets.noninteractive.rounding = Rounding::same(self.radius_control);

        visuals.widgets.inactive.bg_fill = self.bg_control;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, self.border);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, self.text_primary);
        visuals.widgets.inactive.rounding = Rounding::same(self.radius_control);

        visuals.widgets.hovered.bg_fill = self.bg_card_hover;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, self.accent);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, self.text_primary);
        visuals.widgets.hovered.rounding = Rounding::same(self.radius_control);

        visuals.widgets.active.bg_fill = self.accent_soft;
        visuals.widgets.active.bg_stroke = Stroke::new(1.2, self.accent);
        visuals.widgets.active.fg_stroke = Stroke::new(1.0, self.text_primary);
        visuals.widgets.active.rounding = Rounding::same(self.radius_control);

        visuals.selection.bg_fill = self.accent_soft;
        visuals.selection.stroke = Stroke::new(1.0, self.accent);

        ctx.set_visuals(visuals);
    }
}

pub fn blend(base: Color32, tint: Color32, factor: f32) -> Color32 {
    let f = factor.clamp(0.0, 1.0);
    let inv = 1.0 - f;
    Color32::from_rgb(
        (base.r() as f32 * inv + tint.r() as f32 * f) as u8,
        (base.g() as f32 * inv + tint.g() as f32 * f) as u8,
        (base.b() as f32 * inv + tint.b() as f32 * f) as u8,
    )
}

/// Loads Windows Segoe UI + Tahoma/Arial fallback so Latin, symbols, and Persian/Unicode
/// track filenames and metadata render cleanly without missing-glyph boxes.
pub fn configure_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    let candidates: &[(&str, &str)] = &[
        ("segoe_ui", r"C:\Windows\Fonts\segoeui.ttf"),
        ("tahoma", r"C:\Windows\Fonts\tahoma.ttf"),
        ("arial", r"C:\Windows\Fonts\arial.ttf"),
        ("segoe_sym", r"C:\Windows\Fonts\seguisym.ttf"),
    ];

    let mut inserted = Vec::new();
    for (name, path_str) in candidates {
        let path = Path::new(path_str);
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert((*name).to_string(), FontData::from_owned(bytes));
            inserted.push((*name).to_string());
        }
    }

    if !inserted.is_empty() {
        let prop = fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default();
        for name in inserted.iter().rev() {
            prop.insert(0, name.clone());
        }
        let mono = fonts.families.entry(FontFamily::Monospace).or_default();
        for name in &inserted {
            mono.push(name.clone());
        }
    }

    ctx.set_fonts(fonts);
}

pub fn extract_dominant_accent(rgba: &[u8]) -> Option<Color32> {
    let mut best: Option<(Color32, f32)> = None;
    for chunk in rgba.chunks_exact(4).step_by(17) {
        if chunk[3] < 180 {
            continue;
        }
        let r = chunk[0] as f32 / 255.0;
        let g = chunk[1] as f32 / 255.0;
        let b = chunk[2] as f32 / 255.0;
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let delta = max - min;
        let sat = if max > 0.001 { delta / max } else { 0.0 };
        let lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        if sat > 0.28 && (0.22..=0.82).contains(&lum) {
            let score = sat * (1.0 - (lum - 0.55).abs());
            if best.map_or(true, |(_, s)| score > s) {
                best = Some((Color32::from_rgb(chunk[0], chunk[1], chunk[2]), score));
            }
        }
    }
    best.map(|(c, _)| c)
}
