//! RushStudio by Rushverse: the product layer on top of the Rustudio editor.
//!
//! - [`tokens`]: design tokens (spacing, radii, type, touch sizes, palette)
//! - [`mode`]: Easy / Pro presentation modes
//! - [`behaviors`]: Rush Behaviors (configurable gameplay → generated Luau)
//! - [`behaviors_ui`]: the Rush Behaviors panel
//! - [`templates`]: offline game templates (Baseplate, Obby, Simulator)
//! - [`academy`]: Rush Academy lessons and the live tutorial coach
//! - [`home`]: the RushStudio home hero on the start page
//! - [`onboarding`]: first-run introduction
//! - [`orientation`]: landscape editor on phones and tablets
//!
//! Everything here drives the existing editor (`Editor`) through its normal
//! document, selection and undo APIs; nothing replaces the engine.

pub mod academy;
pub mod behaviors;
pub mod behaviors_ui;
pub mod check;
pub mod contact;
pub mod copies;
pub mod news;
pub mod notices;
pub mod share;
pub mod robux;
pub mod count;
pub mod kit;
pub mod library;
pub mod licences;
pub mod mode;
pub mod motion;
pub mod onboarding;
pub mod orientation;
pub mod play_watch;
pub mod screens;
pub mod script_library;
pub mod settings;
pub mod shell;
#[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
pub(crate) mod show;
#[cfg(test)]
pub(crate) mod fit_tests;
pub mod templates;
pub mod terrain;
pub mod tokens;
pub mod update;
mod scenery;
mod battles;
mod worlds;

use crate::app::Editor;

pub use mode::EditorMode;
pub use templates::RushTemplate;

/// Per-session RushStudio UI state.
pub struct RushState {
    pub mode: EditorMode,
    mode_loaded: bool,
    pub onboarding: onboarding::OnboardingState,
    pub academy: academy::AcademyState,
    pub behaviors: behaviors_ui::BehaviorsPanel,
    /// Desktop: the Rush Behaviors floating window.
    pub behaviors_window: bool,
    pub orientation: orientation::OrientationState,
    /// Cached `orientation::enabled()` (read once, updated on toggle).
    pub landscape_editor: bool,
    pub home: crate::start_page::HomeState,
    pub settings: settings::SettingsState,
    /// The required update shows the games that can be copied out.
    pub update_copies: bool,
    pub shell: shell::ShellState,
    pub screens: screens::ScreensState,
    pub library: library::LibraryState,
    pub share: share::ShareState,
    pub play_watch: play_watch::PlayWatch,
    /// The project just deleted, while its Undo is on offer.
    pub undo_delete: Option<library::Deleted>,
    /// A short message on the home screens, and when it came up.
    pub note: Option<(String, rustudio_core::time::Instant)>,
    /// The sheet that says people are counted, while it is up.
    pub count_sheet: bool,
}

impl Default for RushState {
    fn default() -> Self {
        Self {
            mode: EditorMode::Easy,
            mode_loaded: false,
            onboarding: Default::default(),
            academy: Default::default(),
            behaviors: Default::default(),
            behaviors_window: false,
            orientation: Default::default(),
            landscape_editor: true,
            home: Default::default(),
            settings: Default::default(),
            update_copies: false,
            shell: Default::default(),
            screens: Default::default(),
            library: Default::default(),
            share: Default::default(),
            play_watch: Default::default(),
            undo_delete: None,
            count_sheet: false,
            note: None,
        }
    }
}

impl Editor {
    /// Shows a short message on the home screens.
    pub fn rush_note(&mut self, s: impl Into<String>) {
        self.rush.note = Some((s.into(), rustudio_core::time::Instant::now()));
    }

    /// Switches Easy / Pro. Presentation only: the document is untouched.
    pub fn rush_set_mode(&mut self, m: EditorMode) {
        self.rush.mode = m;
        self.rush.mode_loaded = true;
        mode::set(m);
        rustudio_core::rustudio_settings::flush();
        // Close a drawer that the new mode hides.
        if m == EditorMode::Easy {
            if let Some(d) = self.mobile_ui.open_drawer {
                let hidden = crate::rush::mode::hidden_in_easy(drawer_action(d));
                if hidden {
                    self.mobile_ui.open_drawer = None;
                }
            }
        }
    }

    /// Turns the landscape-editor policy on or off (saved).
    pub fn rush_set_landscape_editor(&mut self, on: bool) {
        self.rush.landscape_editor = on;
        orientation::set_enabled(on);
    }

    /// Android's back: closes the nearest thing, then goes home, then leaves.
    pub fn rush_back_key(&mut self, ctx: &egui::Context) {
        if !ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::BrowserBack)) {
            return;
        }
        if let Some(id) = ctx.memory(|m| m.focused()) {
            ctx.memory_mut(|m| m.surrender_focus(id));
            crate::android_bridge::hide_keyboard_now();
            if crate::android_bridge::ime_height_for(ctx) > 40.0 {
                return;
            }
        }
        if self.confirm_discard.take().is_some() {
            return;
        }
        if self.game.account.open {
            self.game.account.open = false;
            return;
        }
        if self.ui.about || self.ui.studio_settings.open {
            self.ui.about = false;
            self.ui.studio_settings.open = false;
            return;
        }
        if self.rush.share.open {
            self.rush.share.open = false;
            return;
        }
        if self.start.visible {
            if !self.rush_home_back() {
                #[cfg(target_os = "android")]
                rustudio_core::android_ffi::go_to_background();
            }
        } else if self.mobile_client_playing() {
            self.rush.play_watch.why = Some(crate::rush::play_watch::Why::You);
            self.stop_play();
        } else if !self.mobile_handle_back() {
            self.rush_go_home();
        }
    }

    /// Creates a new place from a RushStudio template and opens it.
    pub fn rush_new_from_template(&mut self, t: RushTemplate) {
        let doc = t.build();
        self.set_document(doc);
        self.info(format!("New game from the {} template", t.name()));
        self.rush.academy.note_project_created();
    }

    /// Counts this phone once a day, and says so first: on Home, once.
    fn rush_count_ui(&mut self, ctx: &egui::Context) {
        use kit::{Kind, Trail, W};
        count::tick(ctx);
        let mut open = self.rush.count_sheet || (self.start.visible && !self.rush.onboarding.visible && !self.rush.home.sheet_open && count::must_tell());
        self.rush.count_sheet = open;
        kit::sheet(ctx, kit::Sheet { id: "count", title: "Counting users", tall: (430.0 / ctx.content_rect().height()).clamp(0.4, 0.92) }, &mut open, |ui, open| {
            egui::ScrollArea::vertical().id_salt("rush_count_body").auto_shrink([false, false]).scroll_source(egui::scroll_area::ScrollSource::ALL).show(ui, |ui| {
                ui.style_mut().spacing.scroll = egui::style::ScrollStyle::floating();
                ui.add_space(4.0);
                kit::label(ui, count::WORDS, tokens::TYPE_BODY, W::Regular, tokens::text_dim());
                ui.add_space(16.0);
                kit::group(ui, "", "", |ui| {
                    kit::row(ui, Some(("adjustments", tokens::accent())), "You can turn it off any time", "Settings, Updates and problems", Trail::None, true);
                });
                let w = ui.available_width();
                let ok = kit::button(ui, w, None, "OK", Kind::Primary).clicked();
                ui.add_space(10.0);
                let no = kit::button(ui, w, None, "Don't count me", Kind::Quiet).clicked();
                if no {
                    count::set_on(false);
                }
                if ok || no {
                    crate::android_bridge::haptic(crate::android_bridge::HapticKind::Click);
                    *open = false;
                }
                ui.add_space(crate::android_bridge::safe_insets_for(ui.ctx())[3] + 24.0);
            });
        });
        if self.rush.count_sheet && !open {
            self.rush.count_sheet = false;
            count::told();
        }
    }

    /// Per-frame RushStudio overlays (onboarding, Academy, tutorial coach).
    /// Call once per frame after the main UI.
    pub fn rush_overlays(&mut self, ctx: &egui::Context) {
        if !self.rush.mode_loaded {
            self.rush.mode = mode::current();
            self.rush.landscape_editor = orientation::enabled();
            self.rush.mode_loaded = true;
        }
        // Landscape editor on phones/tablets (only while the user's own
        // orientation choice is Auto).
        let user_mode = rustudio_core::rustudio_settings::rotation_lock_mode();
        let place_open = !self.start.visible;
        self.rush.orientation.tick(user_mode, self.rush.landscape_editor, place_open);
        if self.ui.setup_open {
            // The first-run setup wizard (theme, layout, sign-in) goes first.
            return;
        }
        #[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
        self.rush_show_from_env();
        self.rush_onboarding_ui(ctx);
        self.rush_count_ui(ctx);
        notices::tick();
        self.rush_share_ui(ctx);
        self.rush_academy_ui(ctx);
        self.rush_coach_ui(ctx);
        if self.rush.behaviors_window && !self.start.visible {
            let mut open = true;
            egui::Window::new("Rush Behaviors")
                .id(egui::Id::new("rush_behaviors_window"))
                .open(&mut open)
                .default_size([360.0, 520.0])
                .show(ctx, |ui| self.rush_behaviors_ui(ui));
            self.rush.behaviors_window = open;
        }
    }
}

fn drawer_action(d: crate::mobile_ui::MobileDrawer) -> rustudio_core::mobile_layout::MobileAction {
    use crate::mobile_ui::MobileDrawer as D;
    use rustudio_core::mobile_layout::MobileAction as A;
    match d {
        D::Explorer => A::DrawerExplorer,
        D::Properties => A::DrawerProps,
        D::Output => A::DrawerOutput,
        D::Toolbox => A::DrawerToolbox,
        D::Terrain => A::DrawerTerrain,
        D::Scripts => A::DrawerScripts,
        D::Anim => A::DrawerAnim,
        D::BeeAnimate => A::DrawerBeeAnimate,
        D::Plugins => A::DrawerPlugins,
        D::Assets => A::DrawerAssets,
        D::Assistant => A::DrawerAssistant,
        D::Rigs => A::DrawerRigs,
        D::Profiler => A::DrawerProfiler,
        D::Controller => A::DrawerController,
        D::Behaviors => A::DrawerBehaviors,
    }
}
