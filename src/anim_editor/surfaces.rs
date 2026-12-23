//! Window and form controls shared by the animator. All styling stays local to the window.
use super::theme::AceTheme;
use egui::{
    vec2, Color32, Context, CornerRadius, Frame, Rect, Response, RichText, Sense, Stroke, Ui, Vec2,
};
use rustudio_engine::ti;

pub fn window(ctx: &Context) -> Frame {
    let style = ctx.global_style();
    let t = AceTheme::from_egui(&style.visuals);
    Frame::window(&style)
        .inner_margin(14)
        .corner_radius(10)
        .fill(t.background)
        .stroke(Stroke::new(1., t.border))
}

pub fn style(ui: &mut Ui) {
    let t = AceTheme::from_egui(ui.visuals());
    let s = ui.style_mut();
    s.spacing.item_spacing = vec2(8., 8.);
    s.spacing.button_padding = vec2(10., 5.);
    s.spacing.interact_size.y = 26.;
    s.spacing.icon_width = 15.;
    let touch = crate::rush::kit::touch();
    if touch {
        s.spacing.button_padding = vec2(14., 9.);
        s.spacing.interact_size.y = 38.;
        s.spacing.icon_width = 22.;
    }
    let v = &mut s.visuals;
    v.extreme_bg_color = if t.is_dark {
        Color32::from_rgb(18, 19, 24)
    } else {
        Color32::WHITE
    };
    let w = &mut v.widgets;
    w.inactive.weak_bg_fill = t.border.gamma_multiply(0.68);
    w.inactive.bg_stroke = Stroke::new(1., t.border);
    w.hovered.bg_stroke = Stroke::new(1., t.accent.gamma_multiply(0.8));
    w.active.bg_stroke = Stroke::new(1., t.accent);
    for state in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
        state.corner_radius = CornerRadius::same(if touch { 12 } else { 5 });
        state.expansion = 0.;
    }
}

pub fn card(ui: &Ui) -> Frame {
    let t = AceTheme::from_egui(ui.visuals());
    let touch = crate::rush::kit::touch();
    Frame::NONE
        .inner_margin(12)
        .corner_radius(if touch { 16 } else { 7 })
        .fill(if touch {
            rustudio_engine::theme::panel()
        } else if t.is_dark {
            Color32::from_rgb(34, 36, 44)
        } else {
            Color32::WHITE
        })
        .stroke(Stroke::new(1., t.border))
}

pub fn paint(ui: &Ui, r: Rect, icon: &str, color: Color32) {
    // Headless editor tests and stripped-down hosts can use egui's default fonts.
    if ui.fonts(|f| {
        f.families()
            .iter()
            .any(|family| matches!(family,egui::FontFamily::Name(n) if n.as_ref()=="tabler"))
    }) {
        ti::paint(ui.painter(), r, icon, color);
    }
}

pub fn icon(ui: &mut Ui, name: &str, size: f32, color: Color32) {
    let (r, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    paint(ui, r, name, color);
}

pub fn badge(ui: &mut Ui, name: &str, color: Color32, size: f32) {
    let (r, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    ui.painter().rect_filled(r, 7, color.gamma_multiply(0.14));
    paint(ui, r.shrink(size * 0.2), name, color);
}

pub fn icon_button(ui: &mut Ui, name: &str, hint: &str) -> Response {
    let t = AceTheme::from_egui(ui.visuals());
    let (r, resp) = ui.allocate_exact_size(Vec2::splat(if crate::rush::kit::touch() { 38. } else { 26. }), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(r, if r.width() > 30. { 12 } else { 5 }, t.border);
    }
    paint(
        ui,
        Rect::from_center_size(r.center(), Vec2::splat(if r.width() > 30. { 20. } else { 16. })),
        name,
        if resp.hovered() {
            t.text
        } else {
            ui.visuals().weak_text_color()
        },
    );
    resp.on_hover_text(hint)
}

pub fn primary(ui: &mut Ui, label: &str) -> Response {
    let t = AceTheme::from_egui(ui.visuals());
    ui.add(
        egui::Button::new(RichText::new(label).strong().color(t.accent_text))
            .fill(t.accent)
            .stroke(Stroke::NONE)
            .corner_radius(if crate::rush::kit::touch() { 13 } else { 5 })
            .min_size(if crate::rush::kit::touch() { vec2(110., 44.) } else { vec2(94., 30.) }),
    )
}

pub fn toggle(ui: &mut Ui, value: &mut bool, text: &str) -> Response {
    let t = AceTheme::from_egui(ui.visuals());
    let row = ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(if crate::rush::kit::touch() { vec2(46., 28.) } else { vec2(28., 16.) }, Sense::hover());
        let label = ui.label(text);
        let mut response = ui.interact(r.union(label.rect), ui.next_auto_id(), Sense::click());
        if response.clicked() {
            *value = !*value;
            response.mark_changed();
        }
        let amount = ui.ctx().animate_bool(response.id, *value);
        ui.painter().rect_filled(
            r,
            r.height() * 0.5,
            if *value {
                t.accent
            } else if response.hovered() {
                t.dimmed_text
            } else {
                t.border
            },
        );
        ui.painter().circle_filled(
            r.left_center() + vec2(r.height() * 0.5 + (r.width() - r.height()) * amount, 0.),
            r.height() * 0.5 - 2.4,
            Color32::WHITE,
        );
        response
    });
    row.inner
}
