//! Opens a dialog on purpose, with made-up contents, for pictures and checks:
//! `RUSH_DIALOG=team-create`. Many only turn up with a Roblox sign-in, a lost
//! connection or an error. Not in the phone app.

use crate::app::{Editor, PendingAction};
use rustudio_account::{CloudOrigin, CreatorKind, VersionType};

pub(crate) const ALL: &[&str] = &[
    "team-create", "conflict", "conflict-live", "copy-save", "save-error", "local-assets", "versions", "picker", "picker-out", "join", "join-failed", "open-failed",
    "discard", "discard-roblox", "saving", "recovery", "autosaves", "about", "settings", "settings-reset", "debug", "debug-sent", "addons", "addon-permission",
    "theme", "plugins", "plugin-remove", "plugin-import", "plugin-http", "plugin-publish", "experience", "experience-1", "experience-2", "experience-3", "experience-4",
    "experience-5", "experience-6", "experience-discard", "experience-console", "collaborators", "collaborators-out", "collaborators-local", "publish", "publish-out", "publish-new",
    "publish-error", "mcp", "mcp-call", "mcp-publish", "mcp-publish-new", "play-starting", "play-failed", "avatar", "find", "toolbox-buy", "toolbox-get", "folder", "place", "bulk", "save-to-roblox", "export", "opening",
    "account", "account-add", "toast",
];

/// Every screen, sheet and panel that isn't a dialog. The ones that start with
/// `pro-` are in Pro mode; `home-` ones need Home under them.
#[cfg(test)]
pub(crate) fn screens() -> Vec<String> {
    let mut all: Vec<String> = ["Home", "Projects", "Roblox", "Templates", "Learn", "Settings"].iter().map(|s| format!("home-{s}")).collect();
    all.extend(super::settings::Cat::ALL.iter().map(|c| format!("home-set-{c:?}")));
    all.extend(["share", "share-sending", "share-link", "share-type", "share-found", "share-off", "share-sorry"].iter().map(|s| format!("home-{s}")));
    all.extend(["rename", "backups", "delete", "template", "trash", "lesson", "news", "project"].iter().map(|s| format!("home-sheet-{s}")));
    for m in ["easy", "pro"] {
        all.extend(["editor", "selected", "add", "add-1", "add-3", "add-5", "add-7", "more", "rename", "versions", "ready", "check", "check-roblox", "scripts", "script", "paint", "settings", "screens"].iter().map(|s| format!("{m}-{s}")));
    }
    all.extend(crate::mobile_ui::MobileDrawer::ALL.iter().map(|d| format!("pro-panel-{}", d.title())));
    all
}

const LONG: &str = "Builder's Extremely Long Tower Defense Simulator [BETA 2.0]";

pub(crate) fn origin(team: bool) -> CloudOrigin {
    CloudOrigin {
        universe_id: 7_012_345_678,
        place_id: 123_456_789_012_345,
        version: 1_204,
        name: "Lobby and matchmaking".into(),
        experience: LONG.into(),
        root_place_id: 123_456_789_012_345,
        creator_id: 9_012_345_678,
        creator_type: CreatorKind::User,
        creator_name: "a_builder_with_a_long_name".into(),
        team_create: Some(team),
        local_copy: false,
    }
}

impl Editor {
    fn rush_show_signed_in(&mut self) {
        self.game.account.state = crate::account_ui::SessionState::SignedIn("a_builder_with_a_long_name".into());
    }

    /// `RUSH_DIALOG`, once the screen is up.
    pub(crate) fn rush_show_from_env(&mut self) {
        thread_local!(static FRAMES: std::cell::Cell<u32> = const { std::cell::Cell::new(0) });
        let n = FRAMES.with(|f| f.replace(f.get().saturating_add(1)));
        if n == 40 {
            if let Ok(what) = std::env::var("RUSH_DIALOG") {
                self.rush_show(&what);
            }
        }
    }

    fn rush_show_screen(&mut self, what: &str) -> bool {
        use crate::rush::shell::ShellSheet as S;
        use crate::start_page::{HomeSheet as H, HomeTab};
        if let Some(what) = what.strip_prefix("home-") {
            let file = std::path::PathBuf::from("/tmp/Builder's Extremely Long Tower Defense Simulator.rbxl");
            let h = &mut self.rush.home;
            if let Some(c) = what.strip_prefix("set-") {
                h.tab = HomeTab::Settings;
                let Some(c) = super::settings::Cat::ALL.into_iter().find(|x| format!("{x:?}") == c) else { return false };
                self.rush.settings.open_on(c);
                return true;
            }
            if let Some(p) = super::share::sample(what) {
                h.tab = HomeTab::Projects;
                self.rush.share.show(p);
                return true;
            }
            if let Some(sheet) = what.strip_prefix("sheet-") {
                h.show(match sheet {
                    "project" => H::Project(file),
                    "rename" => H::Rename(file, LONG.into(), Some("There's already a project with this name.".into())),
                    "backups" => H::Backups(file),
                    "delete" => H::Delete(file),
                    "template" => H::Template(super::RushTemplate::ALL[1], LONG.into()),
                    "trash" => H::Trash,
                    "lesson" => H::Lesson(1),
                    "news" => H::News,
                    _ => return false,
                });
                return true;
            }
            h.tab = match what {
                "Roblox" => HomeTab::Projects,
                t => match HomeTab::parse(t) {
                    Some(t) => t,
                    None => return false,
                },
            };
            if what == "Roblox" {
                h.on_roblox();
                self.rush_show_signed_in();
                self.rush_show_cloud("picker");
                self.cloud.open = false;
            }
            return true;
        }
        let Some((mode, what)) = what.split_once('-') else { return false };
        self.rush.mode = match mode {
            "easy" => super::EditorMode::Easy,
            "pro" => super::EditorMode::Pro,
            _ => return false,
        };
        if what != "editor" {
            let doc = &mut self.game.doc;
            let part = doc.dom.descendants().find(|i| i.class.as_str() == "Part").map(|i| i.referent());
            doc.selection = part.into_iter().collect();
        }
        if let Some(p) = what.strip_prefix("panel-") {
            self.mobile_ui.open_drawer = crate::mobile_ui::MobileDrawer::ALL.into_iter().find(|d| d.title() == p);
            return self.mobile_ui.open_drawer.is_some();
        }
        if let Some(n) = what.strip_prefix("add-") {
            self.rush.shell.on_add_tab(n.parse().unwrap_or(0));
        }
        let shell = &mut self.rush.shell;
        match what {
            "editor" | "selected" => {}
            "more" => shell.show(S::More),
            "rename" => shell.show(S::Rename(LONG.into(), Some("There's already a project with this name.".into()))),
            "versions" => shell.show(S::Versions),
            "ready" => shell.show(S::GettingReady),
            "check" | "check-roblox" => {
                self.rush_check_now();
                self.rush.shell.show(S::Check(what == "check-roblox"));
            }
            "scripts" => shell.show(S::Scripts(None)),
            "script" => shell.show(S::Scripts(Some(1))),
            "paint" => shell.paint = true,
            "settings" => shell.settings = true,
            "screens" => self.rush_open_screens(),
            w if w.starts_with("add") => shell.show(S::Add),
            _ => return false,
        }
        true
    }

    /// True when `what` is known.
    pub(crate) fn rush_show(&mut self, what: &str) -> bool {
        let no = "Roblox answered with an error (HTTP 503: Service Unavailable). Your place is still open here. Check the connection, then save again, or save it to a file first.";
        match what {
            "team-create" => self.rush_show_cloud("team-create"),
            "conflict" | "conflict-live" => {
                self.game.doc.cloud = Some(origin(what == "conflict-live"));
                self.cloud.conflict = Some(crate::cloud_ui::Conflict { opened: 1_204, server: 1_219, vt: VersionType::Saved });
            }
            "copy-save" => {
                self.game.doc.cloud = Some(origin(true));
                self.cloud.confirm_copy_save = Some(VersionType::Published);
            }
            "save-error" => self.cloud.save_error = Some(no.into()),
            "local-assets" => self.cloud.save_error = Some(rustudio_core::local_assets::LOCAL_SAVE_WARNING.into()),
            "versions" | "picker" => {
                self.rush_show_signed_in();
                self.rush_show_cloud(what);
            }
            "picker-out" => self.cloud.open = true,
            "join" | "join-failed" | "open-failed" => self.cloud.join = Some(crate::join_ui::JoinProgress::sample(what, LONG, no)),
            "discard" | "discard-roblox" => {
                if what == "discard-roblox" {
                    self.game.doc.cloud = Some(origin(false));
                }
                let ws = self.game.doc.default_parent();
                self.game.doc.insert(ws, rbx_dom_weak::InstanceBuilder::new("Folder"));
                self.confirm_discard = Some(PendingAction::Close);
            }
            "saving" => self.rush_show_saving(),
            "recovery" => {
                self.autosave.pending_recoveries = vec![recovery(LONG, true), recovery("My Obby", false)];
                self.autosave.recovery_prompt_open = true;
            }
            "autosaves" => self.autosave.sample(vec![recovery(LONG, true), recovery("My Obby", false)]),
            "about" => self.ui.about = true,
            "settings" | "settings-reset" => self.ui.studio_settings.sample(what == "settings-reset"),
            "debug" | "debug-sent" => self.ui.debug_report.open = true,
            "addons" => self.ui.manage_addons.open = true,
            "addon-permission" => self.ui.addon_host.sample_prompt(),
            "theme" => self.ui.theme_customizer.open = true,
            "plugins" => self.plugin_store.ui.open = true,
            "plugin-remove" => {
                self.plugin_store.ui.open = true;
                self.plugin_store.ui.confirm_remove = Some(1);
            }
            "plugin-import" => {
                self.plugin_store.ui.open = true;
                self.plugin_store.ui.import_open = true;
            }
            "plugin-http" => {
                self.plugin_store.ui.open = true;
                if let Ok(mut g) = crate::plugin_store::permissions::global().lock() {
                    g.prompts = vec![crate::plugin_store::permissions::Prompt { plugin_id: "1".into(), plugin_name: LONG.into(), ask: crate::plugin_store::permissions::Ask::Http("https://a-rather-long-address.example.com".into()) }];
                }
            }
            "plugin-publish" => {
                self.plugin_store.ui.open = true;
                self.plugin_store.ui.publish = Some(crate::plugin_store::ui::PublishDialog { name: LONG.into(), description: no.into(), creator: String::new(), overwrite: String::new(), rbxm: vec![0; 9], error: Some(no.into()) });
            }
            w if w.starts_with("experience") => {
                self.game.doc.cloud = Some(origin(false));
                self.rush_show_signed_in();
                self.rush_show_experience(w);
            }
            w if w.starts_with("collaborators") => {
                if w != "collaborators-out" {
                    self.rush_show_signed_in();
                }
                if w == "collaborators" {
                    self.game.doc.cloud = Some(origin(true));
                }
                self.cloud.live_collaborators_open = true;
                self.rush_show_collaborators(w);
            }
            w if w.starts_with("publish") => {
                if w != "publish-out" {
                    self.rush_show_signed_in();
                }
                self.rush_show_publish(w, no);
            }
            "mcp" => self.mcp.panel_open = true,
            "mcp-call" => self.rush_show_mcp(),
            "mcp-publish" => self.mcp_show_publish(false),
            "mcp-publish-new" => self.mcp_show_publish(true),
            "play-starting" => self.rush.play_watch.show_bar = true,
            "play-failed" => self.rush.play_watch.failed = Some(rustudio_core::time::Instant::now()),
            "avatar" => self.avatar_settings_open = true,
            "find" => self.scripts.global_find.open = true,
            "toolbox-buy" | "toolbox-get" => {
                let asset = crate::toolbox::model::Asset { id: 1, name: LONG.into(), creator: crate::toolbox::model::Creator { name: "a_builder_with_a_long_name".into(), ..Default::default() }, ..Default::default() };
                self.toolbox.ask = Some(if what == "toolbox-buy" { crate::toolbox::Ask::Paid { asset } } else { crate::toolbox::Ask::GetPlugin { asset } });
                self.mobile_ui.open_drawer = Some(crate::mobile_ui::MobileDrawer::Toolbox);
            }
            "folder" | "place" | "bulk" => {
                self.rush_show_signed_in();
                self.mobile_ui.open_drawer = Some(crate::mobile_ui::MobileDrawer::Assets);
                self.rush_show_assets(what, LONG, no);
            }
            "save-to-roblox" => {
                self.rush_show_signed_in();
                self.save_to_roblox = Some(crate::save_to_roblox::SaveToRobloxDialog::open(crate::save_to_roblox::SaveAssetKind::Model, LONG.into(), vec![0; 9]));
            }
            "export" => self.export_jobs.sample(no),
            "opening" => self.rush_show_opening(LONG),
            "account" => self.game.account.open = true,
            "account-add" => {
                self.game.account.open = true;
                self.game.account.adding = true;
            }
            "toast" => self.rush_note(no),
            _ => return self.rush_show_screen(what),
        }
        true
    }
}

fn recovery(title: &str, roblox: bool) -> crate::autosave::RecoveryEntry {
    crate::autosave::RecoveryEntry {
        data_path: "/data/user/0/com.rushverse.rushstudio/files/autosaves/a-long-file-name-of-a-recovered-place-2026-12-27.rbxl".into(),
        meta_path: None,
        meta: roblox.then(|| serde_json::from_value(serde_json::json!({ "id": "1", "title": title, "kind": "Place", "saved_at_unix": 1_798_000_000u64, "revision": 9, "cloud": origin(true) })).ok()).flatten(),
        title: title.into(),
        kind: rustudio_core::doc::DocKind::Place,
        saved_at_unix: 1_798_000_000,
        byte_size: 4_812_345,
        instance_count: Some(12_345),
        owner_alive: false,
        is_current_session: false,
        dismissed: false,
    }
}
