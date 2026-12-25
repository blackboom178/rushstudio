//! Pro panels that only exist in the phone interface: Scripts, Plugins and
//! the Luau line under Output. (A child of `crate::mobile_ui`.)

use std::sync::Arc;

use egui::{pos2, vec2, Align2, Color32, FontFamily, FontId, Id, Pos2, Rect, ScrollArea, Sense, Stroke, StrokeKind, Ui, Vec2};
use rbx_dom_weak::types::{Ref, Variant};

use crate::android_bridge::{self, haptic, HapticKind};
use crate::app::Editor;
use crate::rush::kit::{self, Kind, Trail, W};
use crate::rush::tokens as t;
use rustudio_engine::{theme, ti};

struct Row {
    r: Ref,
    name: String,
    class: String,
    service: String,
    path: String,
    lines: usize,
}

type Rows = Arc<(Vec<Row>, [usize; 4])>;

fn rank(service: &str) -> u8 {
    ["ServerScriptService", "ReplicatedStorage", "StarterPlayer", "StarterGui", "Workspace", "ServerStorage", "StarterPack", "ReplicatedFirst"]
        .iter()
        .position(|s| *s == service)
        .unwrap_or(8) as u8
}

/// Filter chips in a line that scrolls sideways.
fn chips(ui: &mut Ui, id: &str, labels: &[(String, Option<(&'static str, Color32)>)], sel: usize) -> Option<usize> {
    let mut out = None;
    let shown = ui.available_rect_before_wrap();
    kit::claim_drag(ui.ctx(), Rect::from_min_size(shown.min, vec2(shown.width(), 40.0)));
    ScrollArea::horizontal()
        .id_salt(id)
        .scroll_source(egui::scroll_area::ScrollSource::ALL)
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                for (i, (l, icon)) in labels.iter().enumerate() {
                    let on = i == sel;
                    let ink = if on { t::on_accent() } else { t::text() };
                    let g = kit::galley(ui.painter(), l, t::TYPE_BODY - 0.5, if on { W::Semibold } else { W::Medium }, ink, 260.0, 1);
                    let lead = if icon.is_some() { 22.0 } else { 0.0 };
                    let resp = kit::pressable(ui, vec2(g.size().x + lead + 28.0, 38.0), l, |ui, r, k| {
                        ui.painter().rect_filled(r, t::radius(19), kit::pressed_fill(if on { t::accent() } else { t::elevated() }, k));
                        if let Some((name, c)) = icon {
                            ti::paint(ui.painter(), Rect::from_center_size(pos2(r.left() + 22.0, r.center().y), Vec2::splat(16.0)), name, if on { ink } else { *c });
                        }
                        ui.painter().galley(pos2(r.left() + 14.0 + lead, r.center().y - g.size().y * 0.5), g.clone(), ink);
                    });
                    if resp.clicked() {
                        haptic(HapticKind::Tick);
                        out = Some(i);
                    }
                }
            });
        });
    out
}

impl Editor {
    /// Every script in the game, sorted by where it lives. Only looked up
    /// again when the game changes.
    fn touch_script_rows(&self, ctx: &egui::Context) -> Rows {
        let id = Id::new("rush_script_rows");
        let key = (self.game.doc.revision, self.game.doc.tree_revision, self.game.doc.structure_revision, self.game.is_playing());
        if let Some((k, rows)) = ctx.data(|d| d.get_temp::<((u64, u64, u64, bool), Rows)>(id)) {
            if k == key {
                return rows;
            }
        }
        let dom = &self.game.doc.dom;
        let root = dom.root_ref();
        let mut out: Vec<Row> = Vec::new();
        let mut n = [0usize; 4];
        for inst in dom.descendants_of(root) {
            let i = match inst.class.as_str() {
                "Script" => 1,
                "LocalScript" => 2,
                "ModuleScript" => 3,
                _ => continue,
            };
            n[0] += 1;
            n[i] += 1;
            let mut chain: Vec<&str> = Vec::new();
            let mut cur = inst.parent();
            while cur != root && cur != Ref::none() {
                let Some(p) = dom.get_by_ref(cur) else { break };
                chain.push(&p.name);
                cur = p.parent();
            }
            chain.reverse();
            out.push(Row {
                r: inst.referent(),
                name: inst.name.clone(),
                class: inst.class.to_string(),
                service: chain.first().map_or_else(|| "DataModel".into(), |s| s.to_string()),
                path: chain.get(1..).map(|c| c.join(" / ")).unwrap_or_default(),
                lines: match inst.properties.get(&rbx_dom_weak::ustr("Source")) {
                    Some(Variant::String(s)) => s.split('\n').count().max(1),
                    _ => 1,
                },
            });
        }
        out.sort_by_cached_key(|s| (rank(&s.service), s.service.clone(), s.path.to_ascii_lowercase(), s.name.to_ascii_lowercase()));
        let rows: Rows = Arc::new((out, n));
        ctx.data_mut(|d| d.insert_temp(id, (key, rows.clone())));
        rows
    }

    pub(super) fn mobile_scripts_browser(&mut self, ui: &mut Ui) {
        let all = self.touch_script_rows(ui.ctx());
        let n = all.1;
        ui.spacing_mut().item_spacing.y = 8.0;
        // Back to the open script, search, new.
        let back = self.mobile_ui.active_script.filter(|r| self.game.doc.dom.get_by_ref(*r).is_some());
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if back.is_some() && kit::icon_button(ui, 42.0, "arrow-left", "Back to the open script").clicked() {
                haptic(HapticKind::Tick);
                self.mobile_ui.scripts_browser_open = false;
            }
            let w = ui.available_width() - 52.0;
            ui.allocate_ui(vec2(w, 44.0), |ui| kit::search(ui, "mobile_scripts_search", "Search scripts", &mut self.mobile_ui.scripts_search));
            let plus = kit::pressable(ui, Vec2::splat(44.0), "New script", |ui, r, k| {
                ui.painter().circle_filled(r.center(), 21.0, kit::pressed_fill(t::accent(), k));
                ti::paint(ui.painter(), Rect::from_center_size(r.center(), Vec2::splat(21.0)), "plus", t::on_accent());
            });
            if plus.clicked() {
                haptic(HapticKind::Tick);
                ui.data_mut(|d| d.insert_temp(Id::new("rush_new_script"), true));
            }
        });
        let icon = |c: &str| Some(crate::class_icons::icon_for(c));
        let labels = [
            (format!("All {}", n[0]), None),
            (format!("Server {}", n[1]), icon("Script")),
            (format!("Local {}", n[2]), icon("LocalScript")),
            (format!("Module {}", n[3]), icon("ModuleScript")),
        ];
        if let Some(i) = chips(ui, "mobile_scripts_filter_bar", &labels, self.mobile_ui.scripts_filter as usize) {
            self.mobile_ui.scripts_filter = i as u8;
        }

        let q = self.mobile_ui.scripts_search.trim().to_ascii_lowercase();
        let want = match self.mobile_ui.scripts_filter {
            1 => "Script",
            2 => "LocalScript",
            3 => "ModuleScript",
            _ => "",
        };
        let has = |s: &str| s.to_ascii_lowercase().contains(&q);
        let list: Vec<&Row> = all.0.iter().filter(|s| (want.is_empty() || s.class == want) && (q.is_empty() || has(&s.name) || has(&s.service) || has(&s.path))).collect();
        let mut pick = None;
        ScrollArea::vertical().id_salt("mobile_scripts_browser_scroll").auto_shrink([false, false]).scroll_source(egui::scroll_area::ScrollSource::ALL).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            if list.is_empty() {
                let (title, body) = if n[0] == 0 { ("No scripts yet", "Tap plus to write the first one.") } else { ("Nothing found", "Try another word, or show all kinds.") };
                kit::empty(ui, "code", title, body);
            }
            for group in list.chunk_by(|a, b| a.service == b.service) {
                ui.add_space(8.0);
                kit::label(ui, &format!("   {}", group[0].service), t::TYPE_LABEL, W::Semibold, t::text_dim());
                ui.add_space(6.0);
                kit::card(ui, |ui| {
                    for (i, s) in group.iter().enumerate() {
                        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), if s.path.is_empty() { 50.0 } else { 58.0 }), Sense::click());
                        if resp.clicked() {
                            pick = Some(s.r);
                        }
                        if !ui.is_rect_visible(r) {
                            continue;
                        }
                        let active = self.mobile_ui.active_script == Some(s.r);
                        let k = kit::press(ui, &resp).clamp(0.0, 1.0);
                        let p = ui.painter();
                        if active || k > 0.01 {
                            p.rect_filled(r.shrink2(vec2(4.0, 3.0)), t::radius(12), if active { t::accent_wash() } else { t::text().gamma_multiply(0.07 * k) });
                        }
                        let (name, ink) = crate::class_icons::icon_for(&s.class);
                        ti::paint(p, Rect::from_center_size(pos2(r.left() + 26.0, r.center().y), Vec2::splat(21.0)), name, ink);
                        let meta = if s.lines == 1 { "1 line".to_string() } else { format!("{} lines", s.lines) };
                        let m = kit::text(p, pos2(r.right() - 14.0, r.center().y), Align2::RIGHT_CENTER, &meta, t::TYPE_LABEL, W::Regular, t::text_dim());
                        if self.mobile_ui.open_scripts.contains(&s.r) {
                            p.circle_filled(pos2(m.left() - 10.0, r.center().y), 3.5, t::accent_ink());
                        }
                        let (x, w) = (r.left() + 50.0, m.left() - 22.0 - r.left() - 50.0);
                        if s.path.is_empty() {
                            kit::text_in(p, pos2(x, r.center().y), Align2::LEFT_CENTER, &s.name, t::TYPE_BODY + 0.5, W::Medium, t::text(), w);
                        } else {
                            kit::text_in(p, pos2(x, r.top() + 20.0), Align2::LEFT_CENTER, &s.name, t::TYPE_BODY + 0.5, W::Medium, t::text(), w);
                            kit::text_in(p, pos2(x, r.top() + 40.0), Align2::LEFT_CENTER, &s.path, t::TYPE_LABEL, W::Regular, t::text_dim(), w);
                        }
                        if i + 1 < group.len() {
                            p.line_segment([pos2(x, r.bottom()), pos2(r.right(), r.bottom())], Stroke::new(0.75, t::border()));
                        }
                        let nm = s.name.clone();
                        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &nm));
                    }
                });
            }
            ui.add_space(24.0);
        });
        if let Some(r) = pick {
            haptic(HapticKind::Tick);
            if !self.mobile_ui.open_scripts.contains(&r) {
                self.mobile_ui.open_scripts.push(r);
            }
            self.mobile_ui.active_script = Some(r);
            self.mobile_ui.scripts_browser_open = false;
            android_bridge::hide_keyboard_now();
        }
        self.touch_new_script_sheet(ui.ctx());
    }

    fn touch_new_script_sheet(&mut self, ctx: &egui::Context) {
        let id = Id::new("rush_new_script");
        let mut open = ctx.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
        let mut kind = None;
        kit::sheet(ctx, kit::Sheet { id: "new_script", title: "New script", tall: 0.46 }, &mut open, |ui, open| {
            kit::group(ui, "", "", |ui| {
                for (i, (class, sub)) in [
                    ("Script", "Runs the rules of the game. Goes in ServerScriptService."),
                    ("LocalScript", "Runs on each player's own device. Goes in StarterPlayerScripts."),
                    ("ModuleScript", "Code that other scripts share. Goes in ReplicatedStorage."),
                ]
                .iter()
                .enumerate()
                {
                    let (icon, c) = crate::class_icons::icon_for(class);
                    if kit::row(ui, Some((icon, c)), class, sub, Trail::Chevron, i == 2).clicked() {
                        kind = Some(*class);
                        *open = false;
                    }
                }
            });
        });
        ctx.data_mut(|d| d.insert_temp(id, open));
        if let Some(k) = kind {
            haptic(HapticKind::Click);
            self.mobile_insert_new_script(k);
        }
    }

    pub(super) fn mobile_plugins_body(&mut self, ctx: &egui::Context, ui: &mut Ui) {
        let mut act: Option<&str> = None;
        let mut click: Option<Ref> = None;
        let mut close: Option<u32> = None;
        let mut deactivate = false;
        let anim = self.native_plugin_slot(crate::anim_editor::host::PLUGIN_ID);
        let bee = self.native_plugin_slot(crate::bee_animate::host::PLUGIN_ID);
        let windows: Vec<_> = self.active_plugin_widget_slots().into_iter().filter(|(s, _, _)| Some(*s) != anim && Some(*s) != bee).collect();
        let groups = self.visible_plugin_groups();
        let installed = self.plugin_store.store.list().len();
        let hidden = self.viewport_hidden();

        ScrollArea::vertical().id_salt("rush_plugins").auto_shrink([false, false]).scroll_source(egui::scroll_area::ScrollSource::ALL).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            if let Some((msg, bad)) = self.plugin_store.ui.import_status.clone() {
                kit::card(ui, |ui| {
                    let icon = if bad { ("alert-triangle", t::danger()) } else { ("check", t::success()) };
                    if kit::row(ui, Some(icon), &msg, "Tap to hide this", Trail::None, true).clicked() {
                        self.plugin_store.ui.import_status = None;
                    }
                });
                ui.add_space(14.0);
            }
            if self.plugins.active_plugin().is_some() {
                kit::card(ui, |ui| {
                    if kit::row(ui, Some(("cursor-text", t::accent())), "A plugin's tool is on", "Tap to turn it off", Trail::None, true).clicked() {
                        deactivate = true;
                    }
                });
                ui.add_space(14.0);
            }
            if groups.is_empty() {
                let body = if installed > 0 {
                    format!("{installed} installed. The ones that add buttons show them here.")
                } else {
                    "Plugins add new tools to the editor. Get them from the Creator Store, or open a plugin file you have.".to_string()
                };
                kit::empty(ui, "puzzle", if installed > 0 { "No plugin buttons" } else { "No plugins yet" }, &body);
                ui.add_space(18.0);
            }
            for g in &groups {
                kit::label(ui, &g.name, t::TYPE_HEADING, W::Semibold, t::text());
                if !g.plugin_name.is_empty() && g.plugin_name != g.name && !g.plugin_name.starts_with("rustudio_") {
                    kit::label(ui, &g.plugin_name, t::TYPE_LABEL, W::Regular, t::text_dim());
                }
                ui.add_space(8.0);
                let w = ui.available_width();
                let cols = ((w + 8.0) / 100.0).floor().max(3.0);
                let tw = (w - 8.0 * (cols - 1.0)) / cols;
                let (full, _) = ui.allocate_exact_size(vec2(w, (g.buttons.len() as f32 / cols).ceil() * 92.0), Sense::hover());
                for (i, b) in g.buttons.iter().enumerate() {
                    let r = Rect::from_min_size(full.min + vec2((i as f32 % cols).floor() * (tw + 8.0), (i as f32 / cols).floor() * 92.0), vec2(tw, 84.0));
                    let usable = b.enabled && (!hidden || b.clickable_when_viewport_hidden);
                    let resp = ui.interact(r, ui.id().with(("plug", b.r)), if usable { Sense::click() } else { Sense::hover() });
                    let name = if b.label.trim().is_empty() { b.id.as_str() } else { b.label.trim() };
                    let dim = |c: Color32| if usable { c } else { c.gamma_multiply(0.42) };
                    kit::paint_pressable(ui, r, &resp, name, |ui, r, k| {
                        ui.painter().rect_filled(r, t::radius(16), kit::pressed_fill(if b.active { t::accent_wash() } else { t::surface() }, k));
                        ui.painter().rect_stroke(r, t::radius(16), if b.active { Stroke::new(2.0, t::accent_ink()) } else { t::hairline() }, StrokeKind::Inside);
                        let at = Rect::from_center_size(Pos2::new(r.center().x, r.top() + 31.0), Vec2::splat(32.0));
                        self.paint_plugin_icon(ctx, ui.painter(), at, &b.icon, dim(Color32::WHITE), dim(t::text()));
                        kit::text_in(ui.painter(), pos2(r.center().x, r.bottom() - 18.0), Align2::CENTER_CENTER, name, t::TYPE_LABEL, W::Medium, dim(t::text()), tw - 12.0);
                    });
                    if usable && resp.clicked() {
                        click = Some(b.r);
                    }
                }
                ui.add_space(14.0);
            }
            if !windows.is_empty() {
                kit::group(ui, "Open plugin windows", "", |ui| {
                    for (i, (slot, title, _)) in windows.iter().enumerate() {
                        if kit::row(ui, Some(("layout-grid", t::accent())), title, "Tap to close", Trail::None, i + 1 == windows.len()).clicked() {
                            close = Some(*slot);
                        }
                    }
                });
            }
            kit::group(ui, "", "", |ui| {
                let phone = cfg!(any(target_arch = "wasm32", target_os = "android", target_os = "ios"));
                let blue = Color32::from_rgb(47, 107, 255);
                let rows = [
                    ("manage_plugins", "settings", blue, "Manage plugins", "Find, turn on or off, and remove"),
                    ("plugins_folder", "folder-open", Color32::from_rgb(240, 140, 40), "Open a plugin file", ".rbxm, .rbxmx, .lua or .luau"),
                    ("save_local_plugin", "download", Color32::from_rgb(40, 160, 90), "Save as a plugin", "Keeps what you selected as a plugin on this device"),
                    ("publish_plugin", "upload", Color32::from_rgb(140, 90, 230), "Publish as a plugin", "Sends what you selected to your Roblox account"),
                ];
                for (id, icon, c, title, sub) in rows {
                    if id == "plugins_folder" && !phone {
                        continue;
                    }
                    if kit::row(ui, Some((icon, c)), title, sub, Trail::Chevron, id == "publish_plugin").clicked() {
                        act = Some(id);
                    }
                }
            });
        });

        if deactivate {
            if let Some(id) = self.plugins.active_plugin() {
                self.plugins.trigger(crate::plugin_host::Trigger::Deactivate(id));
            }
        }
        if let Some(s) = close {
            self.plugin_widget_close(s);
        }
        if let Some(r) = click {
            haptic(HapticKind::Tick);
            self.mobile_ui.open_drawer = None;
            self.plugin_fire(r, "Click");
        }
        if let Some(a) = act {
            self.ui_action(ctx, a);
        }
    }

    /// Output with a line under it that runs Luau.
    pub(super) fn touch_output(&mut self, ui: &mut Ui) {
        ui.spacing_mut().item_spacing.y = 8.0;
        let log_h = (ui.available_height() - 60.0).max(60.0);
        ui.allocate_ui(vec2(ui.available_width(), log_h), |ui| {
            ui.set_min_height(log_h);
            self.output_ui(ui);
        });
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let id = Id::new("mobile_output_cmd");
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width() - 52.0, 44.0), Sense::hover());
            let lit = ui.memory(|m| m.has_focus(id));
            ui.painter().rect_filled(r, t::radius(14), t::elevated());
            if lit {
                ui.painter().rect_stroke(r, t::radius(14), Stroke::new(2.0, t::accent()), StrokeKind::Inside);
            }
            ti::paint(ui.painter(), Rect::from_center_size(pos2(r.left() + 20.0, r.center().y), Vec2::splat(18.0)), "chevron-right", t::accent_ink());
            let te = egui::TextEdit::singleline(&mut self.mobile_ui.cmd_input)
                .id(id)
                .font(FontId::new(15.0, FontFamily::Monospace))
                .text_color(t::text())
                .hint_text("Run a line of Luau")
                .frame(egui::Frame::NONE)
                .vertical_align(egui::Align::Center);
            let te = ui.put(Rect::from_min_max(pos2(r.left() + 36.0, r.top()), pos2(r.right() - 10.0, r.bottom())), te);
            let ready = !self.mobile_ui.cmd_input.trim().is_empty();
            let run = kit::pressable(ui, Vec2::splat(44.0), "Run", |ui, r, k| {
                ui.painter().circle_filled(r.center(), 21.0, kit::pressed_fill(if ready { t::accent() } else { t::elevated() }, k));
                ti::paint(ui.painter(), Rect::from_center_size(r.center(), Vec2::splat(19.0)), "player-play-filled", if ready { t::on_accent() } else { t::text_dim() });
            });
            if ready && (run.clicked() || (te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))) {
                haptic(HapticKind::Click);
                let code = std::mem::take(&mut self.mobile_ui.cmd_input);
                self.run_command_bar_luau(&code);
            }
        });
        let _ = theme::is_dark();
    }
}
