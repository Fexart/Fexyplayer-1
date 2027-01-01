use crate::theme::AppPalette;
use egui::{Align2, Color32, FontId, Pos2, Rect, Response, Rounding, Sense, Stroke, Ui, Vec2};

/// Reference A (Smooth) Toggle Switch:
/// - ON: vibrant emerald pill track with dark obsidian circular knob on right
/// - OFF: muted slate pill track with light grey circular knob on left
/// - Smoothly animated with egui's built-in bool animator
pub fn smooth_toggle(ui: &mut Ui, on: &mut bool, pal: &AppPalette) -> Response {
    let desired_size = Vec2::new(46.0, 24.0);
    let (rect, mut response) = ui.allocate_exact_size(desired_size, Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }

    if ui.is_rect_visible(rect) {
        let how_on = ui.ctx().animate_bool(response.id, *on);
        let radius = rect.height() * 0.5;
        let track_off = Color32::from_rgb(57, 64, 60);
        let track_color = lerp_color(track_off, pal.accent, how_on);

        ui.painter()
            .rect_filled(rect, Rounding::same(radius), track_color);

        if response.hovered() {
            ui.painter().rect_stroke(
                rect,
                Rounding::same(radius),
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 55)),
            );
        }

        let knob_radius = radius - 3.5;
        let knob_x = egui::lerp((rect.left() + radius)..=(rect.right() - radius), how_on);
        let knob_color = lerp_color(Color32::from_rgb(198, 204, 200), Color32::from_rgb(14, 18, 15), how_on);
        ui.painter()
            .circle_filled(Pos2::new(knob_x, rect.center().y), knob_radius, knob_color);
    }

    response
}

/// Reference A (Smooth) Thick Pill Slider with right-aligned percentage label
pub fn smooth_pill_slider(
    ui: &mut Ui,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    label_text: &str,
    pal: &AppPalette,
) -> Response {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        let desired = Vec2::new(150.0, 24.0);
        let (rect, mut response) = ui.allocate_exact_size(desired, Sense::click_and_drag());

        let min = *range.start();
        let max = *range.end();
        let span = (max - min).max(0.0001);

        if (response.clicked() || response.dragged()) && response.interact_pointer_pos().is_some() {
            if let Some(pos) = response.interact_pointer_pos() {
                let t = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
                *value = min + t * span;
                response.mark_changed();
            }
        }

        if ui.is_rect_visible(rect) {
            let t = ((*value - min) / span).clamp(0.0, 1.0);
            let r = rect.height() * 0.5;
            let track_bg = Color32::from_rgb(51, 58, 54);
            ui.painter().rect_filled(rect, Rounding::same(r), track_bg);

            let fill_w = (rect.width() * t).max(rect.height());
            let fill_rect = Rect::from_min_size(rect.min, Vec2::new(fill_w.min(rect.width()), rect.height()));
            ui.painter().rect_filled(fill_rect, Rounding::same(r), pal.accent);

            if response.hovered() || response.dragged() {
                ui.painter().rect_stroke(
                    rect,
                    Rounding::same(r),
                    Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 65)),
                );
            }
        }

        ui.add_sized(
            Vec2::new(42.0, 24.0),
            egui::Label::new(
                egui::RichText::new(label_text)
                    .size(12.5)
                    .color(pal.text_primary),
            ),
        );

        response
    })
    .inner
}

/// Reference A (Smooth) Segmented Control Pill (e.g., Dark | Obsidian | Light)
pub fn smooth_segmented<T: Copy + PartialEq>(
    ui: &mut Ui,
    current: &mut T,
    options: &[(&str, T)],
    pal: &AppPalette,
) -> bool {
    let mut changed = false;
    let frame = egui::Frame::none()
        .fill(Color32::from_rgb(35, 41, 37))
        .rounding(Rounding::same(pal.radius_control))
        .inner_margin(egui::Margin::same(3.0));

    frame.show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            for &(label, val) in options {
                let selected = *current == val;
                let fill = if selected {
                    Color32::from_rgb(76, 84, 79)
                } else {
                    Color32::TRANSPARENT
                };
                let text_col = if selected {
                    Color32::WHITE
                } else {
                    pal.text_secondary
                };

                let btn = egui::Button::new(egui::RichText::new(label).size(12.5).color(text_col))
                    .fill(fill)
                    .stroke(Stroke::NONE)
                    .rounding(Rounding::same((pal.radius_control - 2.0).max(4.0)))
                    .min_size(Vec2::new(66.0, 26.0));

                if ui.add(btn).clicked() && !selected {
                    *current = val;
                    changed = true;
                }
            }
        });
    });

    changed
}

/// Reference A (Smooth) Setting Row Card with title, optional subtitle, optional prototype badge, and right-aligned control
pub fn smooth_setting_card(
    ui: &mut Ui,
    title: &str,
    subtitle: Option<&str>,
    prototype_badge: bool,
    pal: &AppPalette,
    add_control: impl FnOnce(&mut Ui),
) {
    let frame = egui::Frame::none()
        .fill(pal.bg_card)
        .stroke(Stroke::new(1.0, pal.border))
        .rounding(Rounding::same(pal.radius_card))
        .inner_margin(egui::Margin::symmetric(18.0, 14.0));

    frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(title)
                            .size(14.0)
                            .color(pal.text_primary),
                    );
                    if prototype_badge {
                        egui::Frame::none()
                            .fill(pal.bg_control)
                            .rounding(Rounding::same(6.0))
                            .inner_margin(egui::Margin::symmetric(6.0, 2.0))
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new("Prototype")
                                        .size(10.5)
                                        .color(pal.text_secondary),
                                );
                            });
                    }
                });
                if let Some(sub) = subtitle {
                    ui.label(
                        egui::RichText::new(sub)
                            .size(12.0)
                            .color(pal.text_muted),
                    );
                }
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                add_control(ui);
            });
        });
    });
    ui.add_space(7.0);
}

/// Reference A (Smooth) Keycap Badge for Shortcuts view
pub fn shortcut_keycap(ui: &mut Ui, text: &str, pal: &AppPalette) {
    egui::Frame::none()
        .fill(pal.bg_control)
        .stroke(Stroke::new(1.0, pal.border))
        .rounding(Rounding::same(8.0))
        .inner_margin(egui::Margin::symmetric(12.0, 5.0))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(text)
                    .size(12.5)
                    .monospace()
                    .color(pal.text_primary),
            );
        });
}

/// Reference B (KinoPlay) Circular Emerald Play Button
pub fn circular_play_button(ui: &mut Ui, active: bool, is_playing: bool, size: f32, pal: &AppPalette) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    if ui.is_rect_visible(rect) {
        let fill = if active {
            pal.accent
        } else if response.hovered() {
            pal.accent
        } else {
            Color32::from_rgb(38, 43, 40)
        };
        let glyph_col = if active || response.hovered() {
            Color32::from_rgb(12, 16, 13)
        } else {
            pal.text_primary
        };

        ui.painter().circle_filled(rect.center(), size * 0.5, fill);
        let glyph = if active && is_playing { "❚❚" } else { "▶" };
        ui.painter().text(
            rect.center() + Vec2::new(if active && is_playing { 0.0 } else { 1.0 }, 0.0),
            Align2::CENTER_CENTER,
            glyph,
            FontId::proportional(size * 0.42),
            glyph_col,
        );
    }
    response
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgb(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t) as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t) as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t) as u8,
    )
}
