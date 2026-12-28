//! Things an AI app asks for that take longer than it waits: the start of Play
//! in a big game, a long script, a big model from Roblox, and publishing, which
//! waits for the person. The call answers after a while with how far it is, the
//! work goes on, and `check_progress` tells the rest.

use std::sync::mpsc::{channel, Receiver, TryRecvError};

use rbx_types::Ref;
use rustudio_account::cloud::{CloudApi, CloudOrigin};
use rustudio_account::VersionType;
use rustudio_core::load_trace;
use rustudio_core::time::{Duration, Instant};
use rustudio_engine::runtime::Side;
use serde_json::{json, Value as J};

use super::server::ToolResult;
use super::{tree, Op, Step};
use crate::app::Editor;
use crate::rush::kit;

/// How long a call waits before it answers "still at it". Many apps give up on
/// a tool after a minute.
pub(super) const PATIENCE: Duration = Duration::from_secs(40);
/// How long the question on the phone waits for an answer.
const ASK_LASTS: Duration = Duration::from_secs(600);
/// Results nobody asked for are dropped, oldest first.
const KEPT: usize = 8;

type R<T> = Result<T, String>;

pub(super) const IN_BACKGROUND: &str = "RushStudio is in the background, and Android draws nothing there, so there is no picture to take. Ask the person to open RushStudio on their phone, then try again. (session_info and check_progress say in_background.)";

pub(crate) struct SlowScript {
    pub id: u64,
    pub side: Option<Side>,
    pub out_from: u64,
    pub since: Instant,
    /// What it returned, once it's done.
    pub done: Option<J>,
}

pub(crate) struct Insert {
    pub asset: u64,
    parent: Ref,
    doc: u64,
    since: Instant,
    rx: Receiver<R<Vec<u8>>>,
    result: Option<R<J>>,
}

enum PublishStage {
    /// Who the place on Roblox belongs to, before anyone is asked.
    Looking(Receiver<R<CloudOrigin>>),
    Asking,
    /// Making the new experience.
    Making(Receiver<R<(u64, u64)>>),
    Sending(u64, u64),
    Done(R<J>),
}

pub(crate) struct Publish {
    client: String,
    /// A new experience, or the place in `at`.
    new: bool,
    name: String,
    description: String,
    group: Option<u64>,
    at: Option<CloudOrigin>,
    doc: u64,
    asked: Instant,
    stage: PublishStage,
}

#[derive(Default)]
pub(crate) struct Slow {
    pub scripts: Vec<SlowScript>,
    pub inserts: Vec<Insert>,
    pub publish: Option<Publish>,
    /// Keys and taps an AI app sent may still be at work until then.
    pub input_until: Option<Instant>,
    /// The AI app whose call is being run.
    pub client: String,
}

impl Slow {
    pub fn busy(&self) -> bool {
        self.scripts.iter().any(|s| s.done.is_none())
            || self.inserts.iter().any(|i| i.result.is_none())
            || self.publish.as_ref().is_some_and(|p| !matches!(p.stage, PublishStage::Done(_)))
    }
    /// Taps that an AI app sends can't press Publish anywhere in the app: only
    /// the person can.
    pub fn may_be_pressing(&self) -> bool {
        self.input_until.is_some_and(|t| Instant::now() < t)
    }
    pub fn asks(&self) -> bool {
        self.publish.as_ref().is_some_and(|p| matches!(p.stage, PublishStage::Asking))
    }
}

fn asset_id(v: Option<&J>) -> Option<u64> {
    match v? {
        J::Number(n) => n.as_u64(),
        J::String(s) => {
            let d: String = s.chars().skip_while(|c| !c.is_ascii_digit()).take_while(char::is_ascii_digit).collect();
            d.parse().ok()
        }
        _ => None,
    }
    .filter(|id| *id > 0)
}

fn megabytes(b: u64) -> f64 {
    (b as f64 / 1e5).round() / 10.0
}

/// Where the download of an asset is, in words an agent can pass on.
fn download_of(asset: u64) -> J {
    match rustudio_account::progress::downloads().into_iter().find(|d| d.0 == asset) {
        Some((_, got, all)) if all > 0 => json!({ "doing": "downloading", "megabytes": megabytes(got), "of": megabytes(all), "percent": got * 100 / all }),
        Some((_, got, _)) => json!({ "doing": "downloading", "megabytes": megabytes(got) }),
        None => json!({ "doing": "asking Roblox for it, or unpacking it" }),
    }
}

fn tenths(v: f32) -> f64 {
    (f64::from(v) * 10.0).round() / 10.0
}

fn started(took: f32, steps: &[(&'static str, f32)]) -> J {
    json!({ "seconds": tenths(took), "steps": steps.iter().filter(|s| s.1 >= 0.05).map(|(s, t)| ((*s).to_string(), json!(tenths(*t)))).collect::<serde_json::Map<_, _>>() })
}

impl Editor {
    /// Play as `check_progress` and `play` tell it.
    pub(super) fn mcp_play_progress(&self) -> J {
        let mut v = json!({ "state": if self.game.play.is_some() { "running" } else if self.game.is_play_starting() { "starting" } else if self.play_waits_for_place() { "waiting for the place to finish loading" } else { "stopped" } });
        if self.game.is_play_starting() {
            if let Some(s) = load_trace::stage() {
                v["doing"] = json!(s.doing);
                v["percent"] = json!((s.done * 100.0).round() as i32);
                v["seconds"] = json!(s.seconds.round());
            }
        }
        if let Some((took, steps)) = load_trace::last_start() {
            v["last_start"] = started(took, &steps);
        }
        if let Some(why) = self.rush.play_watch.told() {
            v["last_stop"] = why;
        }
        v
    }

    pub(super) fn mcp_check_progress(&mut self, a: &J) -> R<ToolResult> {
        let want = a.get("script").and_then(|v| v.as_u64());
        let (mut scripts, mut inserts) = (Vec::new(), Vec::new());
        let output = |ed: &Editor, from: u64| ed.mcp.output.text_since(from, 200);
        for s in &self.mcp.slow.scripts {
            if want.is_some_and(|w| w != s.id) {
                continue;
            }
            let mut v = json!({ "script": s.id, "seconds": s.since.elapsed().as_secs(), "running": s.done.is_none(), "output": output(self, s.out_from) });
            if let Some(d) = &s.done {
                let k = if d["ok"].as_bool() == Some(true) { ("returned", "values") } else { ("error", "error") };
                v[k.0] = d[k.1].clone();
            }
            scripts.push(v);
        }
        for i in &self.mcp.slow.inserts {
            inserts.push(match &i.result {
                Some(Ok(v)) => v.clone(),
                Some(Err(e)) => json!({ "asset_id": i.asset, "error": e }),
                None => json!({ "asset_id": i.asset, "seconds": i.since.elapsed().as_secs(), "progress": download_of(i.asset) }),
            });
        }
        // What was told is not told again.
        self.mcp.slow.scripts.retain(|s| s.done.is_none() || want.is_some_and(|w| w != s.id));
        self.mcp.slow.inserts.retain(|i| i.result.is_none());
        let publish = self.mcp_publish_progress();
        let mut v = json!({
            "in_background": self.app_suspended,
            "play": self.mcp_play_progress(),
            "place_loading": self.place_loading(),
            "waiting_downloads": rustudio_core::assets::content_queue_size(),
            "scripts": scripts,
            "models": inserts,
        });
        if let Some(p) = publish {
            v["publish"] = p;
        }
        Ok(ToolResult::json(&v))
    }

    /// Work that goes on after its call was answered.
    pub(super) fn mcp_slow_tick(&mut self) {
        let mut scripts = std::mem::take(&mut self.mcp.slow.scripts);
        for s in scripts.iter_mut().filter(|s| s.done.is_none()) {
            // (Play ended with the script in it.)
            s.done = if s.side.is_some() && self.game.play.is_none() {
                Some(json!({ "ok": false, "error": "Play stopped while this script was running" }))
            } else {
                self.mcp_eval_poll(s.side, s.id)
            };
            if s.done.is_some() && s.side.is_none() {
                self.game.doc.commit_pending_script_changes("Run Luau (MCP)");
            }
        }
        while scripts.len() > KEPT && scripts.iter().any(|s| s.done.is_some()) {
            let i = scripts.iter().position(|s| s.done.is_some()).unwrap_or(0);
            scripts.remove(i);
        }
        self.mcp.slow.scripts = scripts;

        let mut inserts = std::mem::take(&mut self.mcp.slow.inserts);
        for i in inserts.iter_mut().filter(|i| i.result.is_none()) {
            let bytes = match i.rx.try_recv() {
                Ok(b) => b,
                Err(TryRecvError::Empty) => continue,
                Err(TryRecvError::Disconnected) => Err("the download stopped by itself".into()),
            };
            i.result = Some(bytes.and_then(|b| {
                if self.game.doc.id != i.doc || self.game.doc.dom.get_by_ref(i.parent).is_none() {
                    return Err("another place was opened, or its parent was deleted, while it was downloading. Nothing was put in.".into());
                }
                self.mcp_writable()?;
                let refs = self.game.doc.paste(&b, i.parent, "Insert from Roblox (MCP)");
                let things: usize = refs.iter().map(|r| 1 + self.game.doc.dom.descendants_of(*r).count()).sum();
                Ok(json!({ "asset_id": i.asset, "inserted": refs.iter().map(|r| tree::path(&self.game.doc, *r)).collect::<Vec<_>>(), "instances": things, "seconds": i.since.elapsed().as_secs() }))
            }));
        }
        while inserts.len() > KEPT && inserts.iter().any(|i| i.result.is_some()) {
            let n = inserts.iter().position(|i| i.result.is_some()).unwrap_or(0);
            inserts.remove(n);
        }
        self.mcp.slow.inserts = inserts;
        self.mcp_publish_tick();
    }

    // ------------------------------------------------------------- big models

    pub(super) fn mcp_insert_from_roblox(&mut self, a: &J) -> R<Step> {
        self.mcp_writable()?;
        let asset = asset_id(a.get("asset_id")).ok_or("asset_id: the number of a model on Roblox")?;
        let parent = match a.get("parent").and_then(|p| p.as_str()) {
            Some(p) => self.mcp_resolve(p)?,
            None => self.game.doc.workspace().ok_or("no Workspace")?,
        };
        if self.mcp.slow.inserts.iter().any(|i| i.asset == asset && i.result.is_none()) {
            return Err(format!("{asset} is downloading already: ask check_progress."));
        }
        let (tx, rx) = channel();
        std::thread::Builder::new()
            .name("mcp-insert".into())
            .spawn(move || {
                let signed_in = rustudio_core::assets::wait_for_session(std::time::Duration::from_secs(2));
                let got = if signed_in { rustudio_core::assets::remote_cached(asset) } else { rustudio_core::assets::public_cached(asset).or_else(|_| rustudio_core::assets::remote_cached(asset)) };
                let r = got.map_err(|e| if signed_in { e } else { format!("{e} (nobody is signed in to Roblox in RushStudio, and most models need that)") }).and_then(|b| {
                    // Read here, so a file that isn't a model never gets near the game, and a big one doesn't stop the screen.
                    rustudio_core::doc::Document::decode(&b).map_err(|_| format!("Asset {asset} isn't a model (a picture, sound or mesh can't be put in this way)."))?;
                    Ok(b.to_vec())
                });
                let _ = tx.send(r);
            })
            .map_err(|e| e.to_string())?;
        self.mcp.slow.inserts.push(Insert { asset, parent, doc: self.game.doc.id, since: Instant::now(), rx, result: None });
        Ok(Step::Wait(Op::Insert { asset }, PATIENCE))
    }

    pub(super) fn mcp_poll_insert(&mut self, asset: u64) -> Option<ToolResult> {
        let n = self.mcp.slow.inserts.iter().position(|i| i.asset == asset)?;
        self.mcp.slow.inserts[n].result.as_ref()?;
        Some(match self.mcp.slow.inserts.remove(n).result {
            Some(Ok(v)) => ToolResult::json(&v),
            Some(Err(e)) => ToolResult::error(e),
            None => return None,
        })
    }

    pub(super) fn mcp_insert_goes_on(&self, asset: u64) -> ToolResult {
        ToolResult::json(&json!({ "still_going": true, "asset_id": asset, "progress": download_of(asset), "next": "It is put in by itself when it's here. Ask check_progress in a while." }))
    }

    // ------------------------------------------------------------- publishing

    /// `publish`: what goes where, shown to the person on their phone. Nothing
    /// leaves the phone before they press Publish there.
    pub(super) fn mcp_publish(&mut self, a: &J) -> R<Step> {
        if self.mcp.slow.publish.as_ref().is_some_and(|p| !matches!(p.stage, PublishStage::Done(_))) {
            return Err("A publish is under way already: ask check_progress.".into());
        }
        // Taps that were sent ahead must not land on the question.
        self.harness.run.input.actions.clear();
        self.mcp.slow.input_until = None;
        self.check_cloud_submission(VersionType::Published)?;
        let client = self.game.account.shared_client();
        if self.cloud.api_override.is_none() && (client.is_none() || self.game.account.user_id().is_none()) {
            return Err("Nobody is signed in to Roblox in RushStudio. The person can sign in on their phone, under Settings, Account.".into());
        }
        let text = |k: &str| a.get(k).and_then(|v| v.as_str()).map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
        let mut p = Publish {
            client: if self.mcp.slow.client.is_empty() { "An AI app".into() } else { self.mcp.slow.client.chars().filter(|c| !c.is_control()).take(40).collect() },
            new: false,
            name: String::new(),
            description: text("description").unwrap_or_default().chars().take(1000).collect(),
            group: a.get("group_id").and_then(|v| v.as_u64()),
            at: None,
            doc: self.game.doc.id,
            asked: Instant::now(),
            stage: PublishStage::Asking,
        };
        match a.get("to").and_then(|v| v.as_str()) {
            Some("new") => {
                p.new = true;
                p.name = text("name").ok_or("name: what the new experience is called")?.chars().filter(|c| !c.is_control()).take(50).collect();
            }
            Some("existing") => {
                let linked = self.live_team_create_ids().or_else(|| self.game.doc.cloud.as_ref().map(|o| (o.universe_id, o.place_id)));
                let place = a.get("place_id").and_then(|v| v.as_u64()).or(linked.map(|l| l.1)).filter(|p| *p > 0).ok_or("This game was never on Roblox, so there is no experience to publish to. Give the place_id of one, or use to: \"new\" with a name.")?;
                match self.game.doc.cloud.clone().filter(|o| o.place_id == place && !o.name.is_empty()) {
                    Some(o) => p.at = Some(o),
                    None => {
                        let (tx, rx) = channel();
                        let api = self.cloud.factory(client);
                        std::thread::Builder::new()
                            .name("mcp-publish-look".into())
                            .spawn(move || {
                                let _ = tx.send(api().ok_or_else(|| "nobody is signed in".to_string()).and_then(|a| a.resolve(place).map_err(|e| e.0)));
                            })
                            .map_err(|e| e.to_string())?;
                        p.stage = PublishStage::Looking(rx);
                    }
                }
            }
            _ => return Err("to: \"existing\" (the experience this game belongs to, or place_id) or \"new\" (with a name). Ask the person which one they want.".into()),
        }
        self.mcp.slow.publish = Some(p);
        Ok(Step::Wait(Op::Publish, PATIENCE))
    }

    fn mcp_publish_progress(&self) -> Option<J> {
        let p = self.mcp.slow.publish.as_ref()?;
        Some(match &p.stage {
            PublishStage::Looking(_) => json!({ "doing": "looking the experience up on Roblox" }),
            PublishStage::Asking => json!({ "doing": "waiting for the person", "seconds_left": ASK_LASTS.saturating_sub(p.asked.elapsed()).as_secs(), "next": if self.app_suspended { "RushStudio is in the background: ask the person to open it and press Publish there." } else { "The person has to press Publish on their phone. Ask check_progress in a while." } }),
            PublishStage::Making(_) => json!({ "doing": "making the new experience" }),
            PublishStage::Sending(..) => json!({ "doing": "sending the game to Roblox" }),
            PublishStage::Done(Ok(v)) => v.clone(),
            PublishStage::Done(Err(e)) => json!({ "published": false, "error": e }),
        })
    }

    pub(super) fn mcp_poll_publish(&mut self) -> Option<ToolResult> {
        match &self.mcp.slow.publish.as_ref()?.stage {
            PublishStage::Done(r) => Some(match r.clone() {
                Ok(v) => ToolResult::json(&v),
                Err(e) => ToolResult::error(e),
            }),
            _ => None,
        }
    }

    pub(super) fn mcp_publish_goes_on(&self) -> ToolResult {
        ToolResult::json(&json!({ "still_going": true, "publish": self.mcp_publish_progress() }))
    }

    fn mcp_publish_tick(&mut self) {
        let Some(mut p) = self.mcp.slow.publish.take() else { return };
        let gone = || "it stopped by itself".to_string();
        let next = match &p.stage {
            PublishStage::Looking(rx) => match rx.try_recv() {
                Err(TryRecvError::Empty) => None,
                Err(_) => Some(PublishStage::Done(Err(gone()))),
                Ok(Err(e)) => Some(PublishStage::Done(Err(format!("Roblox didn't tell where that place is: {e}")))),
                Ok(Ok(o)) => {
                    p.at = Some(o);
                    p.asked = Instant::now();
                    Some(PublishStage::Asking)
                }
            },
            PublishStage::Asking if self.game.doc.id != p.doc => Some(PublishStage::Done(Err("Another game was opened, so nothing was published.".into()))),
            PublishStage::Asking if p.asked.elapsed() > ASK_LASTS => Some(PublishStage::Done(Err("Nobody answered on the phone within ten minutes, so nothing was published.".into()))),
            PublishStage::Making(rx) => match rx.try_recv() {
                Err(TryRecvError::Empty) => None,
                Err(_) => Some(PublishStage::Done(Err(gone()))),
                Ok(Err(e)) => Some(PublishStage::Done(Err(format!("Roblox didn't make the experience: {e}")))),
                Ok(Ok((universe, place))) => Some(self.mcp_publish_send(p.doc, universe, place)),
            },
            PublishStage::Sending(universe, place) if !self.cloud_upload_pending() => {
                let (universe, place) = (*universe, *place);
                Some(PublishStage::Done(if let Some(c) = &self.cloud.conflict {
                    Err(format!("Roblox has a newer version of this place (version {}; this game started from {}). Nothing was published. The person can choose what to keep, on their phone.", c.server, c.opened))
                } else if let Some(e) = self.cloud.save_error.clone() {
                    Err(format!("Roblox didn't take it: {e}{}", if p.new { format!(" The new experience was made (place_id {place}): try again with to: \"existing\" and that place_id.") } else { String::new() }))
                } else {
                    let version = self.cloud.last_saved.map(|v| v.0);
                    Ok(json!({ "published": true, "new_experience": p.new, "universe_id": universe, "place_id": place, "version": version, "link": format!("https://www.roblox.com/games/{place}"), "note": if p.new { "A new experience is private until the person opens it to others, in its settings on Roblox." } else { "" } }))
                }))
            }
            _ => None,
        };
        if let Some(n) = next {
            p.stage = n;
        }
        // (another one can't have been asked for meanwhile)
        self.mcp.slow.publish = Some(p);
    }

    fn mcp_publish_send(&mut self, doc: u64, universe: u64, place: u64) -> PublishStage {
        if self.game.doc.id != doc {
            return PublishStage::Done(Err(format!("Another game was opened before this one was sent. The experience (place_id {place}) has no game in it yet.")));
        }
        self.cloud.save_error = None;
        self.cloud.conflict = None;
        match self.publish_to(universe, place) {
            Ok(()) => PublishStage::Sending(universe, place),
            Err(e) => PublishStage::Done(Err(e)),
        }
    }

    /// The person's answer to the question below.
    fn mcp_publish_answer(&mut self, yes: bool) {
        let Some(mut p) = self.mcp.slow.publish.take() else { return };
        p.stage = if !yes {
            PublishStage::Done(Err("The person said no on their phone. Nothing was published.".into()))
        } else if p.new {
            let (tx, rx) = channel();
            let api = self.cloud.factory(self.game.account.shared_client());
            let (name, about, group) = (p.name.clone(), p.description.clone(), p.group);
            let _ = std::thread::Builder::new().name("mcp-publish-new".into()).spawn(move || {
                let _ = tx.send(api().ok_or_else(|| "nobody is signed in".to_string()).and_then(|a| a.create_experience(&name, &about, group).map_err(|e| e.0)));
            });
            PublishStage::Making(rx)
        } else {
            let (u, pl) = p.at.as_ref().map(|o| (o.universe_id, o.place_id)).unwrap_or_default();
            self.mcp_publish_send(p.doc, u, pl)
        };
        self.mcp.slow.publish = Some(p);
    }

    /// The question: what an AI app wants to publish, and where to. Only a
    /// finger on this phone can answer it: taps an AI app sends are refused
    /// while it is up.
    pub(super) fn mcp_publish_ui(&mut self, ctx: &egui::Context) {
        let Some(p) = self.mcp.slow.publish.as_ref().filter(|_| self.mcp.slow.asks()) else { return };
        let title = &self.game.doc.title;
        let things = self.game.doc.dom.len();
        let things = if things > 999 { format!("{},{:03}", things / 1000, things % 1000) } else { things.to_string() };
        let who = self.game.account.profile().map_or("you".into(), |a| format!("@{}", a.name));
        // "To  The city": the word dim, what it is bright, broken like one text.
        let line = |ui: &mut egui::Ui, k: &str, v: &str| {
            let font = egui::TextStyle::Body.resolve(ui.style());
            let mut job = egui::text::LayoutJob::default();
            job.append(k, 0.0, egui::TextFormat::simple(font.clone(), crate::rush::tokens::text_dim()));
            job.append(v, 8.0, egui::TextFormat::simple(font, crate::rush::tokens::text()));
            ui.label(job);
        };
        let picked = kit::ask(
            ctx,
            "mcp_publish",
            "Publish to Roblox?",
            |ui| {
                ui.label(format!("{} wants to publish the game that is open.", p.client));
                ui.add_space(8.0);
                line(ui, "Game", &format!("{title}, {things} objects"));
                match (&p.at, p.new) {
                    (Some(o), _) => {
                        // (the experience it already is)
                        line(ui, "To", if o.experience.is_empty() { &o.name } else { &o.experience });
                        if !o.experience.is_empty() && o.experience != o.name && !o.name.is_empty() {
                            line(ui, "Place", &o.name);
                        }
                        line(ui, "Owner", &o.creator_label());
                    }
                    _ => {
                        line(ui, "To", &format!("a new experience, \"{}\"", p.name));
                        line(ui, "Owner", &p.group.map_or(who.clone(), |g| format!("your group {g}")));
                    }
                }
                ui.add_space(8.0);
                ui.label(egui::RichText::new(if p.new { "It stays private until you open it to others on Roblox." } else { "It replaces what players get there now. Older versions stay in the experience's history." }).color(crate::rush::tokens::text_dim()));
            },
            &[("Publish", kit::Kind::Primary), ("Not now", kit::Kind::Quiet)],
        );
        if let Some(i) = picked {
            self.mcp_publish_answer(i == 0);
        }
    }

    /// For the screens in `rush::show`.
    #[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
    pub(crate) fn mcp_show_publish(&mut self, new: bool) {
        self.mcp.slow.publish = Some(Publish {
            client: "Claude".into(),
            new,
            name: "The Biggest City on a Phone With Every Building You Can".chars().take(50).collect(),
            description: String::new(),
            group: None,
            at: (!new).then(|| CloudOrigin { universe_id: 1, place_id: 2, version: 7, name: "Downtown".into(), experience: "Builder's Extremely Long City Name".into(), root_place_id: 2, creator_id: 1, creator_type: rustudio_account::cloud::CreatorKind::User, creator_name: "builderperson".into(), team_create: None, local_copy: false }),
            doc: self.game.doc.id,
            asked: Instant::now(),
            stage: PublishStage::Asking,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_asset_is_a_number_a_link_or_an_id() {
        for v in [json!(857927023u64), json!("857927023"), json!("rbxassetid://857927023"), json!("https://create.roblox.com/store/asset/857927023/HD-Admin")] {
            assert_eq!(asset_id(Some(&v)), Some(857927023), "{v}");
        }
        for v in [json!(0), json!(-4), json!("HD Admin"), json!(null)] {
            assert_eq!(asset_id(Some(&v)), None, "{v}");
        }
    }

    use rustudio_account::mock::{MockReply, MockServer};
    use rustudio_account::{Cookie, Endpoints, Profile, Session};
    use std::sync::Arc;

    fn app() -> crate::app::RustudioApp {
        crate::app::RustudioApp::new_in(&egui::Context::default(), None, None, None, crate::app::Harness::test_empty(), false)
    }

    /// A Roblox that makes experience 70 (place 71), knows place 81 of
    /// experience 80, and takes uploads.
    fn roblox(ed: &mut Editor) -> MockServer {
        let server = MockServer::start(Arc::new(|r| match (r.method.as_str(), r.path.as_str()) {
            ("POST", p) if p.starts_with("/apis/universes/v1/universes/create") => MockReply::json(200, r#"{"universeId":70,"rootPlaceId":71}"#),
            ("PATCH", p) if p.starts_with("/develop/v2/universes/") => MockReply::json(200, "{}"),
            ("GET", "/apis/universes/v1/places/71/universe") => MockReply::json(200, r#"{"universeId":70}"#),
            ("GET", "/apis/universes/v1/places/81/universe") => MockReply::json(200, r#"{"universeId":80}"#),
            ("GET", "/develop/v1/universes/70") => MockReply::json(200, r#"{"id":70,"name":"New one","rootPlaceId":71}"#),
            ("GET", "/develop/v1/universes/80") => MockReply::json(200, r#"{"id":80,"name":"Old one","rootPlaceId":81}"#),
            ("PATCH", p) if p.ends_with("/71") || p.ends_with("/81") => MockReply::json(200, r#"{"path":"operations/9","done":true,"response":{"revisionId":"4","isPublished":true}}"#),
            ("GET", p) if p.ends_with("/operations/9") => MockReply::json(200, r#"{"done":true,"response":{"revisionId":"4","isPublished":true}}"#),
            _ => MockReply::json(404, r#"{"errors":[{"code":0,"message":"no route"}]}"#),
        }))
        .unwrap();
        let base = server.base.clone();
        ed.cloud.api_override = Some(Arc::new(move || {
            let session = Session::unchecked(Cookie::new("mock-session")?, Profile { id: 1, name: "builder".into(), display_name: "Builder".into() });
            Some(CloudApi::new(session, Endpoints::mock(&base), None))
        }));
        server
    }

    fn until(ed: &mut Editor, what: &str, f: impl Fn(&Editor) -> bool) {
        let ctx = egui::Context::default();
        let t = Instant::now();
        while !f(ed) {
            assert!(t.elapsed() < Duration::from_secs(20), "{what}: {:?} {:?}", ed.mcp_publish_progress(), ed.cloud.save_error);
            ed.cloud_poll(&ctx);
            ed.mcp_slow_tick();
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }
    fn uploads(s: &MockServer) -> usize {
        s.requests().iter().filter(|r| r.method != "GET").count()
    }
    fn ask(ed: &mut Editor, a: J) -> R<()> {
        ed.mcp_publish(&a).map(|_| ())
    }
    fn end(ed: &Editor) -> J {
        match &ed.mcp.slow.publish.as_ref().unwrap().stage {
            PublishStage::Done(Ok(v)) => v.clone(),
            PublishStage::Done(Err(e)) => json!({ "error": e }),
            _ => panic!("not done"),
        }
    }

    #[test]
    fn publishing_waits_for_the_person_every_time() {
        let mut app = app();
        let ed = &mut app.ed;
        let server = roblox(ed);
        // Even with every question switched off.
        ed.mcp.allow_all = true;
        ask(ed, json!({ "to": "new", "name": "City" })).unwrap();
        for _ in 0..50 {
            ed.mcp_slow_tick();
        }
        assert!(ed.mcp.slow.asks() && uploads(&server) == 0, "nothing leaves before they say yes");
        assert!(ask(ed, json!({ "to": "new", "name": "Again" })).is_err(), "one at a time");
        // An AI app can't answer: neither with taps nor by the menu.
        assert!(matches!(ed.mcp_call("send_input", &json!({ "steps": [{ "click": [10, 10] }] })), Step::Done(r) if r.is_error));
        assert!(matches!(ed.mcp_call("ui_action", &json!({ "action": "publish" })), Step::Done(r) if r.is_error));
        ed.mcp_publish_answer(false);
        assert!(end(ed)["error"].as_str().unwrap().contains("said no") && uploads(&server) == 0);

        // Yes makes the experience, then sends the game there.
        ask(ed, json!({ "to": "new", "name": "City" })).unwrap();
        ed.mcp_publish_answer(true);
        until(ed, "new", |ed| !ed.mcp.slow.busy());
        let v = end(ed);
        assert_eq!((v["published"].as_bool(), v["universe_id"].as_u64(), v["place_id"].as_u64(), v["version"].as_u64()), (Some(true), Some(70), Some(71), Some(4)), "{v}");
        assert_eq!(ed.game.doc.cloud.as_ref().map(|o| o.place_id), Some(71), "it belongs to it from now on");

        // The next one asks again, and says which experience it is.
        let before = uploads(&server);
        ask(ed, json!({ "to": "existing", "place_id": 81 })).unwrap();
        until(ed, "looked up", |ed| ed.mcp.slow.asks());
        assert_eq!(ed.mcp.slow.publish.as_ref().unwrap().at.as_ref().unwrap().experience, "Old one");
        assert_eq!(uploads(&server), before);
        // Another game opened meanwhile isn't what they were asked about.
        ed.game.doc.id += 1000;
        ed.mcp_slow_tick();
        assert!(end(ed)["error"].as_str().unwrap().contains("Another game") && uploads(&server) == before);
    }

    #[test]
    fn taps_from_an_ai_app_do_not_publish() {
        let mut app = app();
        let ed = &mut app.ed;
        let _s = roblox(ed);
        assert!(ed.check_cloud_submission(VersionType::Published).is_ok());
        ed.mcp.slow.input_until = Some(Instant::now() + Duration::from_secs(5));
        assert!(ed.check_cloud_submission(VersionType::Published).is_err());
        assert!(ed.check_cloud_submission(VersionType::Saved).is_ok());
    }

    #[test]
    fn what_was_asked_for_wrong_is_said_at_once() {
        let mut app = app();
        let ed = &mut app.ed;
        for a in [json!({}), json!({ "to": "new" }), json!({ "to": "new", "name": "  " }), json!({ "to": "existing" })] {
            let _s = roblox(ed);
            assert!(ask(ed, a.clone()).is_err(), "{a}");
        }
        ed.cloud.api_override = None;
        assert!(ask(ed, json!({ "to": "new", "name": "x" })).unwrap_err().contains("signed in"));
        ed.app_suspended = true;
        assert!(matches!(ed.mcp_call("screenshot", &json!({})), Step::Done(r) if r.is_error), "no picture in the background: said at once");
        let Step::Done(r) = ed.mcp_call("check_progress", &json!({})) else { panic!() };
        assert!(!r.is_error && r.content[0]["text"].as_str().unwrap().contains("\"in_background\": true"));
    }

    #[test]
    fn a_big_model_goes_in_when_it_is_here() {
        let mut app = app();
        let ed = &mut app.ed;
        let ws = ed.game.doc.workspace().unwrap();
        let bytes = {
            let part = ed.game.doc.insert(ws, rbx_dom_weak::InstanceBuilder::new("Part"));
            ed.game.doc.copy(&[part]).unwrap()
        };
        let count = |ed: &Editor| ed.game.doc.dom.get_by_ref(ws).unwrap().children().len();
        let n = count(ed);
        let (tx, rx) = channel();
        ed.mcp.slow.inserts.push(Insert { asset: 5, parent: ws, doc: ed.game.doc.id, since: Instant::now(), rx, result: None });
        ed.mcp_slow_tick();
        assert!(ed.mcp.slow.busy() && ed.mcp_poll_insert(5).is_none());
        tx.send(Ok(bytes.clone())).unwrap();
        ed.mcp_slow_tick();
        let r = ed.mcp_poll_insert(5).unwrap();
        assert!(!r.is_error && count(ed) == n + 1, "{:?}", r.content);
        // Its place is gone: nothing goes anywhere.
        let (tx, rx) = channel();
        ed.mcp.slow.inserts.push(Insert { asset: 6, parent: ws, doc: ed.game.doc.id + 1, since: Instant::now(), rx, result: None });
        tx.send(Ok(bytes)).unwrap();
        ed.mcp_slow_tick();
        assert!(ed.mcp_poll_insert(6).unwrap().is_error && count(ed) == n + 1);
    }
}
