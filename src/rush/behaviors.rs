//! Rush Behaviors: configurable gameplay blocks that beginners attach to a
//! part without writing Luau.
//!
//! Each behavior is a reviewed Luau template that becomes an ordinary
//! `Script` under the part (`Rush_<Id>`). Settings are stored as the script's
//! Attributes and read at run time (`script:GetAttribute`), so changing a
//! setting never rewrites the code: Pro Mode users can open and edit the
//! script freely and RushStudio still won't clobber it. Regenerating the code
//! (e.g. after a template update) is only offered silently when the source
//! still matches the hash RushStudio stored when it generated it
//! (`RushSourceHash`); otherwise the user is asked first.
//!
//! Marker attributes on every generated script:
//! - `RushBehavior`: the behavior id (`damage_block`, …)
//! - `RushBehaviorVersion`: template revision
//! - `RushSourceHash`: blake3 of the generated source (first 16 hex digits)

use std::collections::BTreeMap;

use rbx_dom_weak::types::{Attributes, Variant};
use rbx_dom_weak::InstanceBuilder;

/// Bump when any template's code changes; older scripts are then offered a regenerate.
pub const TEMPLATE_VERSION: i32 = 4;

/// The last version in which a behavior's own code changed.
fn changed_in(id: &str) -> i32 {
    match id {
        "save_progress" | "game_pass" | "robux_item" | "rounds" => 4,
        _ => 3,
    }
}

pub const ATTR_KIND: &str = "RushBehavior";
pub const ATTR_VERSION: &str = "RushBehaviorVersion";
pub const ATTR_HASH: &str = "RushSourceHash";

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ParamKind {
    Number { min: f64, max: f64, step: f64, unit: &'static str },
    Bool,
    Text,
    Choice(&'static [&'static str]),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DefaultValue {
    Num(f64),
    Bool(bool),
    Text(&'static str),
}

#[derive(Debug, Clone, Copy)]
pub struct ParamSpec {
    /// Attribute name the script reads.
    pub key: &'static str,
    pub label: &'static str,
    pub help: &'static str,
    pub kind: ParamKind,
    pub default: DefaultValue,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Num(f64),
    Bool(bool),
    Text(String),
}

impl Value {
    fn to_variant(&self) -> Variant {
        match self {
            Value::Num(n) => Variant::Float64(*n),
            Value::Bool(b) => Variant::Bool(*b),
            Value::Text(s) => Variant::String(s.clone()),
        }
    }

    fn from_variant(v: &Variant) -> Option<Value> {
        Some(match v {
            Variant::Float64(n) => Value::Num(*n),
            Variant::Float32(n) => Value::Num(*n as f64),
            Variant::Int32(n) => Value::Num(*n as f64),
            Variant::Int64(n) => Value::Num(*n as f64),
            Variant::Bool(b) => Value::Bool(*b),
            other => Value::Text(attr_string(other)?),
        })
    }
}

pub type Values = BTreeMap<&'static str, Value>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Combat,
    Hazards,
    Movement,
    Progress,
    Interaction,
    Economy,
    Robux,
    People,
    Sound,
}

impl Category {
    pub const ALL: [Category; 9] = [
        Category::Combat,
        Category::Economy,
        Category::Robux,
        Category::People,
        Category::Hazards,
        Category::Movement,
        Category::Progress,
        Category::Interaction,
        Category::Sound,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Category::Combat => "Enemies and weapons",
            Category::People => "Characters and pets",
            Category::Sound => "Sound",
            Category::Hazards => "Hazards",
            Category::Movement => "Movement",
            Category::Progress => "Progress",
            Category::Interaction => "Interaction",
            Category::Economy => "Coins and shop",
            Category::Robux => "Earn Robux",
        }
    }
}

/// Part properties a behavior needs to work (applied when it's added).
#[derive(Debug, Clone, Copy)]
pub enum PartTweak {
    Anchored(bool),
    CanCollide(bool),
}

#[derive(Debug)]
pub struct Behavior {
    pub id: &'static str,
    pub name: &'static str,
    /// One-line plain-language description for Easy Mode.
    pub summary: &'static str,
    pub icon: &'static str,
    pub category: Category,
    pub params: &'static [ParamSpec],
    pub part_tweaks: &'static [PartTweak],
    /// Helpers only some behaviors need, put before the body.
    lib: &'static [&'static str],
    body: &'static str,
    /// A LocalScript kept inside, which the script puts on players' screens.
    screen: Option<&'static str>,
}

impl Behavior {
    /// The script's instance name.
    pub fn script_name(&self) -> String {
        let mut out = String::from("Rush_");
        for w in self.name.split_whitespace() {
            out.push_str(w);
        }
        out
    }

    /// The complete generated Luau source.
    pub fn source(&self) -> String {
        format!(
            "-- Rush Behavior: {name} (generated by RushStudio)\n\
             -- {summary}\n\
             -- Settings are this script's Attributes: change them in the Rush Behaviors\n\
             -- panel or in Properties > Attributes. You can edit the code below;\n\
             -- RushStudio won't overwrite your changes without asking.\n\
             \n\
             local part = script.Parent\n\
             local function setting(name, default)\n\
             \tlocal v = script:GetAttribute(name)\n\
             \tif v == nil then\n\
             \t\treturn default\n\
             \tend\n\
             \treturn v\n\
             end\n\
             {prelude}{lib}\n\
             {body}",
            name = self.name,
            summary = self.summary,
            prelude = PRELUDE,
            lib = self.lib.concat(),
            body = self.body.trim_start(),
        )
    }

    pub fn defaults(&self) -> Values {
        self.params
            .iter()
            .map(|p| {
                (
                    p.key,
                    match p.default {
                        DefaultValue::Num(n) => Value::Num(n),
                        DefaultValue::Bool(b) => Value::Bool(b),
                        DefaultValue::Text(t) => Value::Text(t.to_string()),
                    },
                )
            })
            .collect()
    }

    /// Clamps numbers into range and falls back to defaults for missing or
    /// wrongly typed values, so a hand-edited attribute can't break the UI.
    pub fn sanitize(&self, values: &Values) -> Values {
        let mut out = self.defaults();
        for p in self.params {
            let Some(v) = values.get(p.key) else { continue };
            let fixed = match (p.kind, v) {
                (ParamKind::Number { min, max, .. }, Value::Num(n)) if n.is_finite() => Some(Value::Num(n.clamp(min, max))),
                (ParamKind::Bool, Value::Bool(b)) => Some(Value::Bool(*b)),
                (ParamKind::Text, Value::Text(s)) => Some(Value::Text(s.chars().take(160).collect())),
                (ParamKind::Choice(opts), Value::Text(s)) if opts.contains(&s.as_str()) => Some(Value::Text(s.clone())),
                _ => None,
            };
            if let Some(f) = fixed {
                out.insert(p.key, f);
            }
        }
        out
    }

    /// Attributes for a script generated from this behavior.
    pub fn attributes(&self, values: &Values, source: &str) -> Attributes {
        let values = self.sanitize(values);
        let mut a = Attributes::new()
            .with(ATTR_KIND, Variant::String(self.id.into()))
            .with(ATTR_VERSION, Variant::Float64(TEMPLATE_VERSION as f64))
            .with(ATTR_HASH, Variant::String(source_hash(source)));
        for (k, v) in values {
            a = a.with(k, v.to_variant());
        }
        a
    }

    /// Reads settings back from a script's attributes (sanitized).
    pub fn read(&self, attrs: &Attributes) -> Values {
        let mut v = Values::new();
        for p in self.params {
            if let Some(val) = attrs.get(p.key).and_then(Value::from_variant) {
                v.insert(p.key, val);
            }
        }
        self.sanitize(&v)
    }

    /// The Script to insert under the part.
    pub fn script(&self, values: &Values) -> InstanceBuilder {
        let src = self.source();
        let attrs = self.attributes(values, &src);
        let b = InstanceBuilder::new("Script")
            .with_name(self.script_name())
            .with_property("Source", src)
            .with_property("Attributes", Variant::Attributes(attrs));
        match self.screen_script() {
            Some(c) => b.with_child(c),
            None => b,
        }
    }

    /// The LocalScript inside, switched off until it is on a player's screen.
    pub fn screen_script(&self) -> Option<InstanceBuilder> {
        let src = self.screen?;
        Some(InstanceBuilder::new("LocalScript").with_name("Screen").with_property("Source", src).with_property("Enabled", false).with_property("Disabled", true))
    }
}

/// Short stable hash of a script source.
pub fn source_hash(src: &str) -> String {
    let h = blake3::hash(src.replace("\r\n", "\n").as_bytes());
    h.to_hex()[..16].to_string()
}

/// A string attribute's text. Attributes written in the editor are
/// `Variant::String`, but `rbx_types` decodes string attributes read from
/// `.rbxl` / `.rbxm` files as `Variant::BinaryString`; both count.
pub fn attr_string(v: &Variant) -> Option<String> {
    match v {
        Variant::String(s) => Some(s.clone()),
        Variant::BinaryString(b) => std::str::from_utf8(b.as_ref()).ok().map(str::to_owned),
        _ => None,
    }
}

/// The behavior a script was generated from, if it carries the marker.
pub fn kind_of(attrs: &Attributes) -> Option<&'static Behavior> {
    attrs.get(ATTR_KIND).and_then(attr_string).and_then(|id| by_id(&id))
}

/// True when the script's code no longer matches what RushStudio generated.
pub fn is_modified(source: &str, attrs: &Attributes) -> bool {
    match attrs.get(ATTR_HASH).and_then(attr_string) {
        Some(h) => h != source_hash(source),
        None => true,
    }
}

/// True when the script was generated from an older template revision.
pub fn is_outdated(attrs: &Attributes) -> bool {
    let newest = attrs.get(ATTR_KIND).and_then(attr_string).map_or(TEMPLATE_VERSION, |id| changed_in(&id));
    match attrs.get(ATTR_VERSION) {
        Some(Variant::Float64(v)) => (*v as i32) < newest,
        _ => true,
    }
}

pub fn by_id(id: &str) -> Option<&'static Behavior> {
    ALL.iter().find(|b| b.id == id)
}

/// The name a piece that sells for Robux goes by, as its script works it out.
pub fn sells_as(b: &Behavior, v: &Values) -> Option<String> {
    let get = |k: &str| match v.get(k) {
        Some(Value::Text(s)) => s.clone(),
        _ => String::new(),
    };
    let (own, gives) = (get(if b.id == "game_pass" { "PassName" } else { "ItemName" }), get("Gives"));
    match b.id {
        "game_pass" | "robux_item" if !own.is_empty() => Some(own),
        "game_pass" => Some(gives),
        "robux_item" => Some(match gives.as_str() {
            "Coins" => format!("{} {}", if let Some(Value::Num(n)) = v.get("Amount") { *n as i64 } else { 500 }, get("Stat")),
            "Nothing, it's a tip" => "Leave a tip".into(),
            _ => gives,
        }),
        _ => None,
    }
}

/// The number Roblox gave a pass or product, out of what was typed or pasted.
/// The same sum as `numberIn` in `luau/lib_robux.luau`.
pub fn sale_number(b: &Behavior, v: &Values) -> Option<u64> {
    let (key, page) = if b.id == "game_pass" { ("PassId", "pass") } else { ("ProductId", "product") };
    let Some(Value::Text(s)) = v.get(key) else { return None };
    if let Ok(n) = s.trim().parse::<u64>() {
        return (n > 0).then_some(n);
    }
    s.match_indices(page).find_map(|(at, _)| {
        let rest = &s[at + page.len()..];
        let after = &rest[rest.find('/')? + 1..];
        let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
        digits.parse().ok().filter(|n| *n > 0)
    })
}

pub fn all() -> &'static [Behavior] {
    ALL
}

// ── Templates ────────────────────────────────────────────────────────────────

/// Helpers every template shares (kept in each script so it stands alone).
/// A game script with the shared pieces it asks for ("--@sounds") put in.
pub(super) fn whole(source: &str) -> String {
    let base = format!("local function setting(name, default)\n\tlocal v = script:GetAttribute(name)\n\treturn if v == nil then default else v\nend\n{PRELUDE}");
    source.replace("--@base\n", &base).replace("--@sounds\n", SOUND).replace("--@enemy\n", ENEMY).replace("--@weapon\n", &format!("{WEAPON}\n"))
}

const PRELUDE: &str = r#"local Players = game:GetService("Players")

local function playerFromHit(hit)
	local model = hit:FindFirstAncestorOfClass("Model")
	if not model then
		return nil, nil, nil
	end
	local humanoid = model:FindFirstChildOfClass("Humanoid")
	if not humanoid or humanoid.Health <= 0 then
		return nil, nil, nil
	end
	return Players:GetPlayerFromCharacter(model), humanoid, model
end

local function leaderstat(player, name, startValue)
	local stats = player:FindFirstChild("leaderstats")
	if not stats then
		stats = Instance.new("Folder")
		stats.Name = "leaderstats"
		stats.Parent = player
	end
	local value = stats:FindFirstChild(name)
	if not value then
		value = Instance.new("IntValue")
		value.Name = name
		value.Value = startValue or 0
		value.Parent = stats
	end
	return value
end
"#;

const fn num(key: &'static str, label: &'static str, help: &'static str, d: f64, min: f64, max: f64, step: f64, unit: &'static str) -> ParamSpec {
    ParamSpec { key, label, help, kind: ParamKind::Number { min, max, step, unit }, default: DefaultValue::Num(d) }
}
const fn flag(key: &'static str, label: &'static str, help: &'static str, d: bool) -> ParamSpec {
    ParamSpec { key, label, help, kind: ParamKind::Bool, default: DefaultValue::Bool(d) }
}
const fn text(key: &'static str, label: &'static str, help: &'static str, d: &'static str) -> ParamSpec {
    ParamSpec { key, label, help, kind: ParamKind::Text, default: DefaultValue::Text(d) }
}
const fn choice(key: &'static str, label: &'static str, help: &'static str, opts: &'static [&'static str], d: &'static str) -> ParamSpec {
    ParamSpec { key, label, help, kind: ParamKind::Choice(opts), default: DefaultValue::Text(d) }
}

const SOUND_ON: ParamSpec = flag("Sound", "Play a sound", "These sounds are part of Roblox, so they play after you publish too.", true);
pub(super) const SOUND: &str = include_str!("luau/lib_sound.luau");
const ENEMY: &str = include_str!("luau/lib_enemy.luau");
const WEAPON: &str = include_str!("luau/lib_weapon.luau");
const ITEMS: &str = include_str!("luau/lib_items.luau");
const HAND: &str = include_str!("luau/lib_hand.luau");
const NOTE: &str = include_str!("luau/lib_note.luau");
const ROBUX: &str = include_str!("luau/lib_robux.luau");

/// The server script behind the screen maker's screens.
pub(super) fn screens_server() -> String {
    let head = "-- Rush Screens (made by RushStudio's screen maker): the server's half.\nlocal part = script.Parent\nlocal function setting(name, default)\n\tlocal v = script:GetAttribute(name)\n\tif v == nil then\n\t\treturn default\n\tend\n\treturn v\nend\n";
    [head, PRELUDE, SOUND, WEAPON, ITEMS, HAND, include_str!("luau/screens_server.luau")].concat()
}

pub const ENEMIES: &[&str] = &["Slime", "Zombie", "Robot", "Ghost"];
pub const WEAPONS: &[&str] = &["Sword", "Hammer", "Blaster"];
pub const SHOP_ITEMS: &[&str] = &["Sword", "Hammer", "Blaster", "Health potion", "Shield", "Speed shoes", "Jump boots"];
pub const TRACKS: &[&str] = &["Happy", "Upbeat", "Adventure", "Battle", "Relaxed", "Spooky"];
pub const EFFECTS: &[&str] = &["Coin", "Win", "Hurt", "Jump", "Boost", "Checkpoint", "Click", "Buy", "Swing", "Smash", "Shoot", "Squish", "Heal"];

pub const PETS: &[&str] = &["Dog", "Cat", "Dragon", "Robot"];
pub const ANIMATIONS: &[&str] = &["Wave", "Dance", "Sit", "Attack"];
pub const ANIMATE_WHEN: &[&str] = &["Always", "When someone is near", "When tapped"];
pub const QUESTS: &[&str] = &["None", "Collect", "Defeat enemies", "Reach a place", "Talk to someone"];

pub const PASS_GIVES: &[&str] = &["Speed shoes", "Jump boots", "Shield", "Double coins", "VIP door", "Sword", "Hammer", "Blaster"];
pub const ROBUX_GIVES: &[&str] = &["Coins", "Skip a stage", "Full health", "Nothing, it's a tip"];
pub const ROUND_WINS: &[&str] = &["Last one standing", "Stay alive", "Most points", "First to the goal"];

const AXES: &[&str] = &["X", "Y", "Z"];

static ALL: &[Behavior] = &[
    Behavior {
        id: "damage_block",
        name: "Damage Block",
        summary: "Hurts players who touch it.",
        icon: "skull",
        category: Category::Hazards,
        params: &[
            num("Damage", "Damage", "Health removed per touch.", 25.0, 1.0, 100.0, 1.0, "hp"),
            flag("InstantKill", "Instant elimination", "Knock the player out at once.", false),
            num("Cooldown", "Cooldown", "Seconds before the same player is hurt again.", 0.5, 0.0, 10.0, 0.1, "s"),
            SOUND_ON,
        ],
        part_tweaks: &[PartTweak::Anchored(true)],
        lib: &[SOUND],
        body: r#"
local recent = {}

part.Touched:Connect(function(hit)
	local player, humanoid, character = playerFromHit(hit)
	if not humanoid then
		return
	end
	local key = player or character
	local now = os.clock()
	if recent[key] and now - recent[key] < setting("Cooldown", 0.5) then
		return
	end
	recent[key] = now
	playSound("Hurt", hit)
	if setting("InstantKill", false) then
		humanoid.Health = 0
	else
		humanoid:TakeDamage(setting("Damage", 25))
	end
end)
"#,
        screen: None,
    },
    Behavior {
        id: "checkpoint",
        name: "Checkpoint",
        summary: "Saves progress: players respawn here after touching it.",
        icon: "flag",
        category: Category::Progress,
        params: &[num("Stage", "Stage number", "Higher stages win: a player never goes back to an earlier one.", 1.0, 1.0, 999.0, 1.0, ""), SOUND_ON],
        part_tweaks: &[PartTweak::Anchored(true)],
        lib: &[SOUND],
        body: r#"
local function stage()
	return math.floor(setting("Stage", 1))
end

part.Touched:Connect(function(hit)
	local player = playerFromHit(hit)
	if not player then
		return
	end
	local current = player:GetAttribute("RushCheckpoint") or 0
	if stage() > current then
		player:SetAttribute("RushCheckpoint", stage())
		leaderstat(player, "Stage", 0).Value = stage()
		playSound("Checkpoint")
	end
end)

local function onCharacter(player, character)
	if (player:GetAttribute("RushCheckpoint") or 0) ~= stage() then
		return
	end
	local root = character:WaitForChild("HumanoidRootPart", 5)
	if root then
		task.wait()
		root.CFrame = part.CFrame + Vector3.new(0, part.Size.Y / 2 + 3, 0)
	end
end

local function watch(player)
	player.CharacterAdded:Connect(function(character)
		onCharacter(player, character)
	end)
end

Players.PlayerAdded:Connect(watch)
for _, player in Players:GetPlayers() do
	watch(player)
end
"#,
        screen: None,
    },
    Behavior {
        id: "teleporter",
        name: "Teleporter",
        summary: "Sends players to another part when they touch it.",
        icon: "map-pin",
        category: Category::Movement,
        params: &[
            text("Target", "Destination part name", "The name of a part in Workspace to arrive on.", "TeleportTarget"),
            num("Cooldown", "Cooldown", "Seconds before the same player can teleport again.", 1.0, 0.0, 10.0, 0.1, "s"),
            SOUND_ON,
        ],
        part_tweaks: &[PartTweak::Anchored(true)],
        lib: &[SOUND],
        body: r#"
local recent = {}

part.Touched:Connect(function(hit)
	local player, humanoid, character = playerFromHit(hit)
	if not humanoid then
		return
	end
	local key = player or character
	local now = os.clock()
	if recent[key] and now - recent[key] < setting("Cooldown", 1) then
		return
	end
	local target = workspace:FindFirstChild(setting("Target", "TeleportTarget"), true)
	if not target or not target:IsA("BasePart") then
		warn("Teleporter: no part named " .. tostring(setting("Target", "TeleportTarget")) .. " in Workspace")
		return
	end
	recent[key] = now
	local root = character:FindFirstChild("HumanoidRootPart")
	if root then
		root.CFrame = target.CFrame + Vector3.new(0, target.Size.Y / 2 + 3, 0)
		playSound("Boost", target)
	end
end)
"#,
        screen: None,
    },
    Behavior {
        id: "moving_platform",
        name: "Moving Platform",
        summary: "Slides back and forth along one direction.",
        icon: "arrows-move",
        category: Category::Movement,
        params: &[
            choice("Axis", "Direction", "World axis to move along.", AXES, "X"),
            num("Distance", "Distance", "How far it travels.", 12.0, 1.0, 200.0, 1.0, "studs"),
            num("Speed", "Speed", "Travel speed.", 6.0, 0.5, 60.0, 0.5, "studs/s"),
            num("Pause", "Pause at ends", "Wait at each end.", 0.5, 0.0, 10.0, 0.1, "s"),
            flag("PingPong", "Go back and forth", "Off: jump back to the start and repeat.", true),
        ],
        part_tweaks: &[PartTweak::Anchored(true)],
        lib: &[],
        body: r#"
local RunService = game:GetService("RunService")

local axis = ({ X = Vector3.xAxis, Y = Vector3.yAxis, Z = Vector3.zAxis })[setting("Axis", "X")] or Vector3.xAxis
local start = part.CFrame

while part.Parent do
	local distance = setting("Distance", 12)
	local speed = math.max(setting("Speed", 6), 0.1)
	local travel = distance / speed
	for _, dir in { 1, -1 } do
		if dir == -1 and not setting("PingPong", true) then
			part.CFrame = start
			break
		end
		local t = 0
		while t < travel and part.Parent do
			local dt = RunService.Heartbeat:Wait()
			t = math.min(t + dt, travel)
			local along = if dir == 1 then t / travel else 1 - t / travel
			part.CFrame = start + axis * (distance * along)
			part.AssemblyLinearVelocity = axis * (speed * dir)
		end
		part.AssemblyLinearVelocity = Vector3.zero
		task.wait(setting("Pause", 0.5))
	end
end
"#,
        screen: None,
    },
    Behavior {
        id: "disappearing_platform",
        name: "Disappearing Platform",
        summary: "Vanishes shortly after someone steps on it, then comes back.",
        icon: "ghost",
        category: Category::Hazards,
        params: &[
            num("VisibleTime", "Time before vanishing", "After the first touch.", 1.0, 0.1, 10.0, 0.1, "s"),
            num("HiddenTime", "Time hidden", "Before it reappears.", 3.0, 0.5, 30.0, 0.5, "s"),
        ],
        part_tweaks: &[PartTweak::Anchored(true)],
        lib: &[],
        body: r#"
local busy = false
local original = part.Transparency

part.Touched:Connect(function(hit)
	if busy then
		return
	end
	local _, humanoid = playerFromHit(hit)
	if not humanoid then
		return
	end
	busy = true
	task.wait(setting("VisibleTime", 1))
	part.Transparency = 0.8
	part.CanCollide = false
	task.wait(setting("HiddenTime", 3))
	part.Transparency = original
	part.CanCollide = true
	busy = false
end)
"#,
        screen: None,
    },
    Behavior {
        id: "speed_boost",
        name: "Speed Boost",
        summary: "Makes players run faster.",
        icon: "run",
        category: Category::Movement,
        params: &[
            num("WalkSpeed", "Walk speed", "Normal is 16.", 32.0, 1.0, 200.0, 1.0, ""),
            num("Duration", "Duration", "0 = keep until respawn.", 5.0, 0.0, 120.0, 1.0, "s"),
            SOUND_ON,
        ],
        part_tweaks: &[PartTweak::Anchored(true)],
        lib: &[SOUND],
        body: r#"
local active = {}

part.Touched:Connect(function(hit)
	local _, humanoid = playerFromHit(hit)
	if not humanoid or active[humanoid] then
		return
	end
	active[humanoid] = true
	local before = humanoid.WalkSpeed
	humanoid.WalkSpeed = setting("WalkSpeed", 32)
	playSound("Boost")
	local duration = setting("Duration", 5)
	if duration > 0 then
		task.wait(duration)
		if humanoid.Parent then
			humanoid.WalkSpeed = before
		end
		active[humanoid] = nil
	end
end)
"#,
        screen: None,
    },
    Behavior {
        id: "jump_boost",
        name: "Jump Boost",
        summary: "Makes players jump higher.",
        icon: "arrow-big-up",
        category: Category::Movement,
        params: &[
            num("JumpPower", "Jump power", "Normal is 50.", 100.0, 1.0, 400.0, 1.0, ""),
            num("Duration", "Duration", "0 = keep until respawn.", 5.0, 0.0, 120.0, 1.0, "s"),
            SOUND_ON,
        ],
        part_tweaks: &[PartTweak::Anchored(true)],
        lib: &[SOUND],
        body: r#"
local active = {}

part.Touched:Connect(function(hit)
	local _, humanoid = playerFromHit(hit)
	if not humanoid or active[humanoid] then
		return
	end
	active[humanoid] = true
	local beforeUse = humanoid.UseJumpPower
	local before = humanoid.JumpPower
	humanoid.UseJumpPower = true
	humanoid.JumpPower = setting("JumpPower", 100)
	playSound("Jump")
	local duration = setting("Duration", 5)
	if duration > 0 then
		task.wait(duration)
		if humanoid.Parent then
			humanoid.JumpPower = before
			humanoid.UseJumpPower = beforeUse
		end
		active[humanoid] = nil
	end
end)
"#,
        screen: None,
    },
    Behavior {
        id: "collectible_coin",
        name: "Collectible Coin",
        summary: "Gives points when collected, then hides for a while.",
        icon: "coin",
        category: Category::Economy,
        params: &[
            text("Stat", "Leaderboard stat", "Which leaderboard value to add to.", "Coins"),
            num("Value", "Value", "Points per pickup.", 1.0, 1.0, 100000.0, 1.0, ""),
            num("RespawnTime", "Respawn time", "0 = collected once only.", 10.0, 0.0, 600.0, 1.0, "s"),
            flag("Spin", "Spin", "Slowly rotate so it stands out.", true),
            SOUND_ON,
        ],
        part_tweaks: &[PartTweak::Anchored(true), PartTweak::CanCollide(false)],
        lib: &[SOUND],
        body: r#"
local collected = false
local original = part.Transparency

part.Touched:Connect(function(hit)
	if collected then
		return
	end
	local player = playerFromHit(hit)
	if not player then
		return
	end
	collected = true
	local multiplier = player:GetAttribute("RushMultiplier") or 1
	local stat = leaderstat(player, setting("Stat", "Coins"), 0)
	stat.Value += math.floor(setting("Value", 1) * multiplier)
	playSound("Coin", player.Character and player.Character:FindFirstChild("HumanoidRootPart"))
	part.Transparency = 1
	local respawn = setting("RespawnTime", 10)
	if respawn <= 0 then
		part:Destroy()
		return
	end
	task.wait(respawn)
	part.Transparency = original
	collected = false
end)

task.spawn(function()
	while part.Parent do
		local dt = task.wait()
		if setting("Spin", true) then
			part.CFrame = part.CFrame * CFrame.Angles(0, math.rad(90) * dt, 0)
		end
	end
end)
"#,
        screen: None,
    },
    Behavior {
        id: "rotating_object",
        name: "Rotating Object",
        summary: "Spins continuously.",
        icon: "rotate-clockwise",
        category: Category::Movement,
        params: &[
            choice("Axis", "Spin axis", "Axis to spin around (the part's own axes).", AXES, "Y"),
            num("Speed", "Speed", "Degrees per second (negative spins the other way).", 90.0, -720.0, 720.0, 5.0, "°/s"),
        ],
        part_tweaks: &[PartTweak::Anchored(true)],
        lib: &[],
        body: r#"
local RunService = game:GetService("RunService")

while part.Parent do
	local dt = RunService.Heartbeat:Wait()
	local angle = math.rad(setting("Speed", 90)) * dt
	local axis = setting("Axis", "Y")
	if axis == "X" then
		part.CFrame = part.CFrame * CFrame.Angles(angle, 0, 0)
	elseif axis == "Z" then
		part.CFrame = part.CFrame * CFrame.Angles(0, 0, angle)
	else
		part.CFrame = part.CFrame * CFrame.Angles(0, angle, 0)
	end
end
"#,
        screen: None,
    },
    Behavior {
        id: "door",
        name: "Door",
        summary: "Opens when a player touches it, optionally for a price.",
        icon: "door",
        category: Category::Interaction,
        params: &[
            num("OpenTime", "Stay open for", "Seconds before it closes again.", 3.0, 0.5, 60.0, 0.5, "s"),
            num("Cost", "Cost", "Coins needed to open (0 = free). Paid every time.", 0.0, 0.0, 100000.0, 1.0, ""),
            text("Stat", "Paid with", "Leaderboard stat used for the cost.", "Coins"),
            SOUND_ON,
        ],
        part_tweaks: &[PartTweak::Anchored(true)],
        lib: &[SOUND],
        body: r#"
local open = false
local original = part.Transparency

part.Touched:Connect(function(hit)
	if open then
		return
	end
	local player = playerFromHit(hit)
	if not player then
		return
	end
	local cost = setting("Cost", 0)
	if cost > 0 then
		local stat = leaderstat(player, setting("Stat", "Coins"), 0)
		if stat.Value < cost then
			return
		end
		stat.Value -= cost
	end
	open = true
	playSound("Click")
	part.CanCollide = false
	part.Transparency = 0.7
	task.wait(setting("OpenTime", 3))
	part.CanCollide = true
	part.Transparency = original
	open = false
end)
"#,
        screen: None,
    },
    Behavior {
        id: "button",
        name: "Button",
        summary: "When pressed, makes another part appear or disappear.",
        icon: "hand-click",
        category: Category::Interaction,
        params: &[
            text("Target", "Part to control", "Name of a part in Workspace.", "ButtonTarget"),
            choice("Effect", "Effect", "What pressing does to the target.", &["Hide", "Show"], "Hide"),
            num("ResetTime", "Reset after", "Seconds before the target goes back (0 = stays).", 5.0, 0.0, 120.0, 1.0, "s"),
            SOUND_ON,
        ],
        part_tweaks: &[PartTweak::Anchored(true)],
        lib: &[SOUND],
        body: r#"
local pressed = false
local clicker = Instance.new("ClickDetector")
clicker.Parent = part

local function apply(target, visible)
	target.Transparency = if visible then 0 else 1
	target.CanCollide = visible
end

local function press()
	if pressed then
		return
	end
	local target = workspace:FindFirstChild(setting("Target", "ButtonTarget"), true)
	if not target or not target:IsA("BasePart") then
		warn("Button: no part named " .. tostring(setting("Target", "ButtonTarget")) .. " in Workspace")
		return
	end
	pressed = true
	playSound("Click")
	local show = setting("Effect", "Hide") == "Show"
	apply(target, show)
	local reset = setting("ResetTime", 5)
	if reset > 0 then
		task.wait(reset)
		apply(target, not show)
		pressed = false
	end
end

clicker.MouseClick:Connect(press)
part.Touched:Connect(function(hit)
	if playerFromHit(hit) then
		press()
	end
end)
"#,
        screen: None,
    },
    Behavior {
        id: "timer",
        name: "Timer",
        summary: "Start line: starts each player's run clock (a Win Zone stops it).",
        icon: "hourglass",
        category: Category::Progress,
        params: &[flag("RestartOnTouch", "Restart when touched again", "Off: only the first touch counts.", true)],
        part_tweaks: &[PartTweak::Anchored(true)],
        lib: &[],
        body: r#"
part.Touched:Connect(function(hit)
	local player = playerFromHit(hit)
	if not player then
		return
	end
	if player:GetAttribute("RushTimerStart") and not setting("RestartOnTouch", true) then
		return
	end
	player:SetAttribute("RushTimerStart", os.clock())
end)
"#,
        screen: None,
    },
    Behavior {
        id: "spawn_point",
        name: "Spawn Point",
        summary: "Players without a checkpoint start here.",
        icon: "home",
        category: Category::Progress,
        params: &[],
        part_tweaks: &[PartTweak::Anchored(true)],
        lib: &[],
        body: r#"
local function onCharacter(player, character)
	if (player:GetAttribute("RushCheckpoint") or 0) > 0 then
		return
	end
	local root = character:WaitForChild("HumanoidRootPart", 5)
	if root then
		task.wait()
		root.CFrame = part.CFrame + Vector3.new(0, part.Size.Y / 2 + 3, 0)
	end
end

local function watch(player)
	player.CharacterAdded:Connect(function(character)
		onCharacter(player, character)
	end)
	if player.Character then
		onCharacter(player, player.Character)
	end
end

Players.PlayerAdded:Connect(watch)
for _, player in Players:GetPlayers() do
	task.spawn(watch, player)
end
"#,
        screen: None,
    },
    Behavior {
        id: "score_counter",
        name: "Score Counter",
        summary: "Adds a leaderboard value every player gets, and can grow it over time.",
        icon: "trophy",
        category: Category::Economy,
        params: &[
            text("Stat", "Stat name", "Shown on the leaderboard.", "Score"),
            num("StartValue", "Starting value", "", 0.0, 0.0, 1_000_000.0, 1.0, ""),
            num("PerSecond", "Points per second", "0 = never grows by itself.", 0.0, 0.0, 10000.0, 1.0, ""),
        ],
        part_tweaks: &[],
        lib: &[],
        body: r#"
local function add(player)
	leaderstat(player, setting("Stat", "Score"), setting("StartValue", 0))
end

Players.PlayerAdded:Connect(add)
for _, player in Players:GetPlayers() do
	add(player)
end

while script.Parent do
	task.wait(1)
	local rate = setting("PerSecond", 0)
	if rate > 0 then
		for _, player in Players:GetPlayers() do
			local multiplier = player:GetAttribute("RushMultiplier") or 1
			leaderstat(player, setting("Stat", "Score"), setting("StartValue", 0)).Value += math.floor(rate * multiplier)
		end
	end
end
"#,
        screen: None,
    },
    Behavior {
        id: "win_zone",
        name: "Win Zone",
        summary: "Finish line: counts a win, shows the run time and can send the player back to the start.",
        icon: "trophy",
        category: Category::Progress,
        params: &[
            text("Stat", "Wins stat", "Leaderboard value that counts wins.", "Wins"),
            flag("SendToStart", "Send back to start", "Respawn the player after winning.", true),
            flag("ResetCheckpoint", "Reset checkpoints", "Start the course from stage 1 again.", true),
            SOUND_ON,
        ],
        part_tweaks: &[PartTweak::Anchored(true)],
        lib: &[SOUND],
        body: r#"
local recent = {}

part.Touched:Connect(function(hit)
	local player = playerFromHit(hit)
	if not player or recent[player] then
		return
	end
	recent[player] = true
	leaderstat(player, setting("Stat", "Wins"), 0).Value += 1
	playSound("Win")
	local started = player:GetAttribute("RushTimerStart")
	if started then
		local seconds = os.clock() - started
		print(string.format("%s finished in %.2f s", player.Name, seconds))
		player:SetAttribute("RushTimerStart", nil)
	else
		print(player.Name .. " won!")
	end
	if setting("ResetCheckpoint", true) then
		player:SetAttribute("RushCheckpoint", 0)
	end
	if setting("SendToStart", true) then
		task.wait(1)
		player:LoadCharacter()
	end
	task.wait(2)
	recent[player] = nil
end)
"#,
        screen: None,
    },
    Behavior {
        id: "upgrade_pad",
        name: "Upgrade Pad",
        summary: "Spend coins to upgrade speed, jump or coin multiplier.",
        icon: "stairs",
        category: Category::Economy,
        params: &[
            choice("Upgrade", "Upgrade", "What gets better.", &["Multiplier", "WalkSpeed", "JumpPower"], "Multiplier"),
            num("Cost", "Cost", "Price per upgrade.", 10.0, 0.0, 1_000_000.0, 1.0, ""),
            num("Amount", "Amount", "How much each upgrade adds.", 1.0, 0.1, 1000.0, 0.1, ""),
            text("Stat", "Paid with", "Leaderboard stat used to pay.", "Coins"),
            SOUND_ON,
        ],
        part_tweaks: &[PartTweak::Anchored(true)],
        lib: &[SOUND, ITEMS],
        body: r#"
local recent = {}

part.Touched:Connect(function(hit)
	local player, humanoid = playerFromHit(hit)
	if not player or recent[player] then
		return
	end
	recent[player] = true
	local wallet = leaderstat(player, setting("Stat", "Coins"), 0)
	local cost = setting("Cost", 10)
	if wallet.Value >= cost then
		wallet.Value -= cost
		playSound("Buy")
		local kind = setting("Upgrade", "Multiplier")
		local amount = setting("Amount", 1)
		if kind == "WalkSpeed" then
			addBonus(player, humanoid, "Speed", amount)
		elseif kind == "JumpPower" then
			addBonus(player, humanoid, "Jump", amount)
		else
			player:SetAttribute("RushMultiplier", (player:GetAttribute("RushMultiplier") or 1) + amount)
			leaderstat(player, "Multiplier", 1).Value = math.floor(player:GetAttribute("RushMultiplier"))
		end
	end
	task.wait(1)
	recent[player] = nil
end)
"#,
        screen: None,
    },
    Behavior {
        id: "enemy",
        name: "Enemy",
        summary: "Enemies live around this part. They chase players and hit them.",
        icon: "ghost-2",
        category: Category::Combat,
        params: &[
            choice("Kind", "What it is", "", ENEMIES, "Slime"),
            num("Count", "How many", "", 2.0, 1.0, 8.0, 1.0, ""),
            num("Health", "Health", "A sword takes 25 per hit.", 60.0, 5.0, 5000.0, 5.0, "hp"),
            num("Damage", "Damage", "Health a player loses per hit. Players have 100.", 10.0, 0.0, 100.0, 1.0, "hp"),
            num("Speed", "Speed", "Players walk at 16.", 11.0, 2.0, 40.0, 1.0, ""),
            num("Size", "Size", "2 or more makes a boss.", 1.0, 0.5, 4.0, 0.1, "x"),
            num("Sight", "Sees players from", "It rests until someone is this close.", 45.0, 10.0, 300.0, 5.0, "studs"),
            num("Area", "Spread out over", "How far from the part they appear.", 12.0, 0.0, 100.0, 1.0, "studs"),
            num("RespawnTime", "Comes back after", "0 = defeated for good.", 8.0, 0.0, 300.0, 1.0, "s"),
            num("Reward", "Reward", "Coins for whoever defeats it.", 5.0, 0.0, 100000.0, 1.0, ""),
            text("Stat", "Paid in", "Leaderboard value for the reward.", "Coins"),
            text("CountStat", "Counted in", "Leaderboard value that counts defeated enemies. Empty for none.", "Defeated"),
            SOUND_ON,
        ],
        part_tweaks: &[PartTweak::Anchored(true)],
        lib: &[SOUND, ENEMY],
        body: include_str!("luau/enemy.luau"),
        screen: None,
    },
    Behavior {
        id: "enemy_waves",
        name: "Enemy Waves",
        summary: "Step on it to start a fight: waves of enemies, a boss at the end, then a win.",
        icon: "swords",
        category: Category::Combat,
        params: &[
            choice("Kind", "What comes", "", ENEMIES, "Zombie"),
            num("Waves", "Waves", "", 3.0, 1.0, 20.0, 1.0, ""),
            num("PerWave", "Enemies in the first wave", "One more joins in every wave.", 3.0, 1.0, 8.0, 1.0, ""),
            flag("Boss", "Boss in the last wave", "Twice the size, five times the health.", true),
            num("Health", "Health", "A sword takes 25 per hit.", 50.0, 5.0, 5000.0, 5.0, "hp"),
            num("Damage", "Damage", "Health a player loses per hit. Players have 100.", 10.0, 0.0, 100.0, 1.0, "hp"),
            num("Speed", "Speed", "Players walk at 16.", 11.0, 2.0, 40.0, 1.0, ""),
            num("Area", "Spread out over", "How far from the part they appear.", 24.0, 5.0, 100.0, 1.0, "studs"),
            num("Rest", "Break before a wave", "", 3.0, 0.0, 60.0, 1.0, "s"),
            num("Reward", "Reward", "Coins for each enemy.", 5.0, 0.0, 100000.0, 1.0, ""),
            text("Stat", "Paid in", "Leaderboard value for the reward.", "Coins"),
            text("CountStat", "Counted in", "Leaderboard value that counts defeated enemies. Empty for none.", "Defeated"),
            SOUND_ON,
        ],
        part_tweaks: &[PartTweak::Anchored(true)],
        lib: &[SOUND, ENEMY],
        body: include_str!("luau/waves.luau"),
        screen: None,
    },
    Behavior {
        id: "weapon",
        name: "Weapon",
        summary: "Touch it to pick up a sword, hammer or blaster. Tap the screen to use it.",
        icon: "sword",
        category: Category::Combat,
        params: &[
            choice("Weapon", "Weapon", "The sword is quick, the hammer hits everyone around you, the blaster aims by itself.", WEAPONS, "Sword"),
            num("Damage", "Damage", "Health taken per hit.", 25.0, 1.0, 1000.0, 1.0, "hp"),
            flag("Keep", "Keep it after losing", "Players still have it when they come back.", true),
            flag("HitPlayers", "Players can hit each other", "Off: it only works on enemies.", false),
            SOUND_ON,
        ],
        part_tweaks: &[PartTweak::Anchored(true)],
        lib: &[SOUND, WEAPON],
        body: include_str!("luau/weapon.luau"),
        screen: None,
    },
    Behavior {
        id: "health_pack",
        name: "Health Pack",
        summary: "Heals the player who touches it, then comes back.",
        icon: "heart-plus",
        category: Category::Combat,
        params: &[
            num("Heal", "Heals", "Players have 100.", 40.0, 1.0, 1000.0, 1.0, "hp"),
            num("RespawnTime", "Comes back after", "", 15.0, 1.0, 300.0, 1.0, "s"),
            SOUND_ON,
        ],
        part_tweaks: &[PartTweak::Anchored(true), PartTweak::CanCollide(false)],
        lib: &[SOUND],
        body: include_str!("luau/health_pack.luau"),
        screen: None,
    },
    Behavior {
        id: "shop_item",
        name: "Shop Item",
        summary: "Players buy something here with their coins.",
        icon: "building-store",
        category: Category::Economy,
        params: &[
            choice("Item", "For sale", "", SHOP_ITEMS, "Sword"),
            num("Price", "Price", "0 = free.", 25.0, 0.0, 1_000_000.0, 1.0, ""),
            text("Stat", "Paid with", "Leaderboard stat used to pay.", "Coins"),
            num("Strength", "Strength", "Damage of a weapon, health from a potion or shield, or how much faster or higher.", 35.0, 1.0, 1000.0, 1.0, ""),
            flag("Keep", "Keep weapons after losing", "Players still have them when they come back.", true),
            flag("HitPlayers", "Players can hit each other", "Off: weapons only work on enemies.", false),
            SOUND_ON,
        ],
        part_tweaks: &[PartTweak::Anchored(true)],
        lib: &[SOUND, WEAPON, ITEMS, HAND],
        body: include_str!("luau/shop_item.luau"),
        screen: None,
    },
    Behavior {
        id: "music",
        name: "Music",
        summary: "Plays music for everyone in the game.",
        icon: "music",
        category: Category::Sound,
        params: &[
            choice("Track", "Track", "From Roblox's free music library. If you're not signed in, this app plays a tune in the same style instead.", TRACKS, "Happy"),
            num("Volume", "Volume", "", 40.0, 0.0, 100.0, 5.0, "%"),
            text("OwnId", "Your own music", "The number of a sound you uploaded to Roblox. Leave empty to use the track above.", ""),
        ],
        part_tweaks: &[],
        lib: &[],
        body: include_str!("luau/music.luau"),
        screen: None,
    },
    Behavior {
        id: "sound_effect",
        name: "Sound Effect",
        summary: "Plays a sound when a player touches it.",
        icon: "volume",
        category: Category::Sound,
        params: &[
            choice("Effect", "Sound", "", EFFECTS, "Coin"),
            num("Cooldown", "Not again for", "", 1.0, 0.1, 60.0, 0.1, "s"),
            text("OwnId", "Your own sound", "The number of a sound you uploaded to Roblox. Leave empty to use the sound above.", ""),
        ],
        part_tweaks: &[PartTweak::Anchored(true)],
        lib: &[SOUND],
        body: include_str!("luau/sound_effect.luau"),
        screen: None,
    },
    Behavior {
        id: "open_screen",
        name: "Open a Screen",
        summary: "Shows one of your screens, like a shop, to whoever comes here.",
        icon: "device-mobile",
        category: Category::Interaction,
        params: &[
            text("Screen", "Screen", "Its name in the screen maker (More, Screens).", "Shop"),
            choice("How", "Opens when players", "", &["Walk onto it", "Press a button"], "Walk onto it"),
            SOUND_ON,
        ],
        part_tweaks: &[PartTweak::Anchored(true)],
        lib: &[SOUND],
        body: include_str!("luau/open_screen.luau"),
        screen: None,
    },
    Behavior {
        id: "save_progress",
        name: "Save Progress",
        summary: "Coins, levels and items are still there when players come back.",
        icon: "device-floppy",
        category: Category::Progress,
        params: &[
            num("Every", "Save every", "It also saves when a player leaves. One of these is enough for the whole game. It works on Roblox once your game is published; while you test here, progress stays on this phone. In Roblox Studio, first switch on Game Settings, Security, Studio Access to API Services.", 60.0, 30.0, 600.0, 10.0, "s"),
            text("SaveName", "Save name", "Change it to start everyone from zero. Change it back and their old progress returns.", "1"),
            flag("ShowNote", "Say welcome back", "A short note when a player's progress is loaded.", true),
            flag("Sound", "Play a sound", "When things are handed back.", false),
        ],
        part_tweaks: &[PartTweak::Anchored(true)],
        lib: &[SOUND, WEAPON, ITEMS],
        body: include_str!("luau/save_progress.luau"),
        screen: None,
    },
    Behavior {
        id: "talking_character",
        name: "Talking Character",
        summary: "Talks with players, answers questions and gives a quest.",
        icon: "message-circle",
        category: Category::People,
        params: &[
            text("CharacterName", "Name", "", "Mira"),
            text("Hello", "Says hello", "", "Hi there! Nice to see you."),
            text("Choice1", "Question 1", "What a player can ask. Leave the answer empty to hide it.", "Who are you?"),
            text("Answer1", "Answer 1", "", "I look after this place."),
            text("Choice2", "Question 2", "", "What can I do here?"),
            text("Answer2", "Answer 2", "", ""),
            choice("Quest", "Quest", "", QUESTS, "None"),
            text("QuestText", "Asks for help", "", "Could you collect some coins for me?"),
            text("Target", "What or where", "Collect: the score to collect. Reach a place: the name of a part. Talk to someone: the other character's name.", "Coins"),
            num("Goal", "How many", "For collecting and defeating.", 10.0, 1.0, 10_000.0, 1.0, ""),
            text("Thanks", "Says thank you", "", "You did it! This is for you."),
            num("Reward", "Reward", "", 50.0, 0.0, 1_000_000.0, 5.0, ""),
            text("Stat", "Reward goes to", "Leaderboard stat.", "Coins"),
            flag("Again", "Quest can be done again", "", false),
            flag("Turn", "Turns to the player", "For characters made of several parts.", true),
            num("NameHeight", "Name height", "How far the name floats above.", 5.0, 0.0, 40.0, 0.5, "studs"),
            SOUND_ON,
        ],
        part_tweaks: &[PartTweak::Anchored(true)],
        lib: &[SOUND],
        body: include_str!("luau/talking_character.luau"),
        screen: Some(include_str!("luau/talk_screen.luau")),
    },
    Behavior {
        id: "character_animation",
        name: "Animation",
        summary: "This character waves, dances, sits or attacks. Nothing to upload.",
        icon: "man",
        category: Category::People,
        params: &[
            choice("Animation", "Animation", "", ANIMATIONS, "Wave"),
            choice("When", "When", "Tapped: players get a button next to the character.", ANIMATE_WHEN, "Always"),
            num("Speed", "Speed", "1 is normal.", 1.0, 0.25, 3.0, 0.25, "x"),
            num("Near", "How near", "Only for \u{201c}When someone is near\u{201d}.", 14.0, 4.0, 100.0, 1.0, "studs"),
        ],
        part_tweaks: &[PartTweak::Anchored(true)],
        lib: &[],
        body: include_str!("luau/character_animation.luau"),
        screen: None,
    },
    Behavior {
        id: "pet",
        name: "Pet",
        summary: "Players adopt a pet here, and it follows them.",
        icon: "paw",
        category: Category::People,
        params: &[
            choice("Pet", "Pet", "", PETS, "Dog"),
            text("PetName", "Name", "Floats over it. Empty = no name.", ""),
            num("Price", "Price", "0 = free. A player pays once.", 50.0, 0.0, 1_000_000.0, 5.0, ""),
            text("Stat", "Paid with", "Leaderboard stat used to pay.", "Coins"),
            SOUND_ON,
        ],
        part_tweaks: &[PartTweak::Anchored(true)],
        lib: &[SOUND],
        body: include_str!("luau/pet.luau"),
        screen: None,
    },
    Behavior {
        id: "game_pass",
        name: "Game Pass",
        summary: "Players pay Robux once and keep what it gives forever.",
        icon: "ticket",
        category: Category::Robux,
        params: &[
            text("PassId", "Pass number", "From your pass on Roblox. Paste its number or its address. While it's empty, players get it for free in Play and can't buy it on Roblox.", ""),
            choice("Gives", "What it gives", "A VIP door only opens for players who have the pass.", PASS_GIVES, "Speed shoes"),
            text("PassName", "Name on the sign", "Empty: what it gives. The price comes from Roblox by itself.", ""),
            num("Strength", "How strong", "Speed: added to 16. Jump: added to 50. Shield: added to 100 health. Weapons: health taken per hit.", 16.0, 1.0, 500.0, 1.0, ""),
            SOUND_ON,
        ],
        part_tweaks: &[PartTweak::Anchored(true)],
        lib: &[SOUND, WEAPON, ITEMS, NOTE, ROBUX],
        body: include_str!("luau/game_pass.luau"),
        screen: Some(include_str!("luau/vip_doors.luau")),
    },
    Behavior {
        id: "robux_item",
        name: "Robux Item",
        summary: "Something players can buy with Robux again and again, like coins.",
        icon: "shopping-bag",
        category: Category::Robux,
        params: &[
            text("ProductId", "Product number", "From your developer product on Roblox. Paste its number or its address. While it's empty, players get it for free in Play and can't buy it on Roblox.", ""),
            choice("Gives", "What it gives", "Skip a stage moves the player to the next checkpoint.", ROBUX_GIVES, "Coins"),
            num("Amount", "How many coins", "", 500.0, 1.0, 100_000.0, 50.0, ""),
            text("Stat", "Coins go to", "Leaderboard stat.", "Coins"),
            text("ItemName", "Name on the sign", "Empty: what it gives. The price comes from Roblox by itself.", ""),
            SOUND_ON,
        ],
        part_tweaks: &[PartTweak::Anchored(true)],
        lib: &[SOUND, NOTE, ROBUX],
        body: include_str!("luau/robux_item.luau"),
        screen: None,
    },
    Behavior {
        id: "rounds",
        name: "Rounds",
        summary: "Runs the game in rounds: players wait here, play, someone wins, and it starts again.",
        icon: "refresh",
        category: Category::Progress,
        params: &[
            choice("Win", "How to win", "Most points counts what a player earned in the round.", ROUND_WINS, "Last one standing"),
            num("Length", "Length of a round", "", 90.0, 10.0, 1800.0, 5.0, "s"),
            num("Break", "Break in the lobby", "", 10.0, 3.0, 120.0, 1.0, "s"),
            num("Needed", "Players needed", "It waits until this many are here. 1 lets you try it alone.", 1.0, 1.0, 30.0, 1.0, ""),
            text("Start", "Players start at", "The name of a part. With several parts of this name, players are spread over them.", "Round start"),
            text("Goal", "The goal", "For First to the goal: the name of the part to reach.", "Round goal"),
            text("Points", "Points to count", "For Most points: a leaderboard stat.", "Coins"),
            num("Reward", "Reward for winning", "0 = only a win.", 25.0, 0.0, 10_000.0, 5.0, ""),
            text("Stat", "Reward goes to", "Leaderboard stat.", "Coins"),
            text("WinsStat", "Wins are counted in", "Leaderboard stat.", "Wins"),
            SOUND_ON,
        ],
        part_tweaks: &[PartTweak::Anchored(true)],
        lib: &[SOUND],
        body: include_str!("luau/rounds.luau"),
        screen: Some(include_str!("luau/rounds_screen.luau")),
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    /// A failed load must never cost anyone their progress.
    #[test]
    fn saved_progress_survives_a_data_store_that_fails() {
        let lua = mlua::Lua::new();
        let b = by_id("save_progress").unwrap();
        let said: String = lua.load(include_str!("luau/save_progress_test.luau")).set_name("save_progress_test").call(b.source()).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(said, "ok");
    }

    /// Whoever paid gets it, and gets it once.
    #[test]
    fn a_robux_purchase_is_given_exactly_once() {
        let lua = mlua::Lua::new();
        let b = by_id("robux_item").unwrap();
        let said: String = lua.load(include_str!("luau/robux_item_test.luau")).set_name("robux_item_test").call(b.source()).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(said, "ok");
        // The app reads the same numbers as the script.
        let num = |id: &str, k: &'static str, s: &str| {
            let b = by_id(id).unwrap();
            let mut v = b.defaults();
            v.insert(k, Value::Text(s.into()));
            sale_number(b, &v)
        };
        assert_eq!(num("game_pass", "PassId", " 1234 "), Some(1234));
        assert_eq!(num("game_pass", "PassId", "https://www.roblox.com/game-pass/5678/My-Pass"), Some(5678));
        assert_eq!(num("game_pass", "PassId", "https://create.roblox.com/dashboard/creations/experiences/12/passes/99/sales"), Some(99));
        assert_eq!(num("robux_item", "ProductId", "https://create.roblox.com/dashboard/creations/experiences/12/developer-products/77/configure"), Some(77));
        for s in ["", "0", "soon", "https://create.roblox.com/passes/"] {
            assert_eq!(num("game_pass", "PassId", s), None, "{s}");
        }
        let name = |id: &str| sells_as(by_id(id).unwrap(), &by_id(id).unwrap().defaults());
        assert_eq!((name("game_pass").as_deref(), name("robux_item").as_deref(), name("door")), (Some("Speed shoes"), Some("500 Coins"), None));
    }

    #[test]
    fn behaviors_have_unique_ids() {
        assert_eq!(ALL.len(), 31);
        let mut ids: Vec<_> = ALL.iter().map(|b| b.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 31);
        for b in ALL {
            assert!(by_id(b.id).is_some());
            assert!(b.script_name().starts_with("Rush_"));
            assert!(!b.script_name().contains(' '));
        }
    }

    /// Every generated script must at least compile as Luau.
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn every_template_compiles_as_luau() {
        let lua = mlua::Lua::new();
        for b in ALL {
            let src = b.source();
            if let Err(e) = lua.load(&src).set_name(b.id).into_function() {
                panic!("{} does not compile:\n{e}\n---\n{src}", b.id);
            }
            if let Some(c) = b.screen {
                lua.load(c).set_name(b.id).into_function().unwrap_or_else(|e| panic!("{}'s screen: {e}", b.id));
            }
        }
    }

    #[test]
    fn attributes_round_trip_and_sanitize() {
        let b = by_id("damage_block").unwrap();
        let mut v = b.defaults();
        v.insert("Damage", Value::Num(1000.0)); // out of range
        v.insert("InstantKill", Value::Text("yes".into())); // wrong type
        let src = b.source();
        let attrs = b.attributes(&v, &src);
        assert_eq!(kind_of(&attrs).map(|b| b.id), Some("damage_block"));
        let back = b.read(&attrs);
        assert_eq!(back.get("Damage"), Some(&Value::Num(100.0)));
        assert_eq!(back.get("InstantKill"), Some(&Value::Bool(false)));
        assert!(!is_modified(&src, &attrs));
        assert!(!is_outdated(&attrs));
    }

    #[test]
    fn user_edits_are_detected() {
        let b = by_id("checkpoint").unwrap();
        let src = b.source();
        let attrs = b.attributes(&b.defaults(), &src);
        assert!(!is_modified(&src.replace('\n', "\r\n"), &attrs), "line endings alone aren't an edit");
        let edited = format!("{src}\nprint(\"mine\")\n");
        assert!(is_modified(&edited, &attrs));
        assert!(is_modified(&src, &Attributes::new()), "unknown scripts count as modified");
    }

    #[test]
    fn markers_read_back_from_binary_string_attributes() {
        // What rbx_types hands back after a save + reopen.
        let b = by_id("teleporter").unwrap();
        let src = b.source();
        let mut a = Attributes::new();
        for (k, v) in b.attributes(&b.defaults(), &src).iter() {
            let v = match v {
                Variant::String(s) => Variant::BinaryString(s.as_bytes().to_vec().into()),
                other => other.clone(),
            };
            a.insert(k.clone(), v);
        }
        assert_eq!(kind_of(&a).map(|b| b.id), Some("teleporter"));
        assert!(!is_modified(&src, &a));
        assert_eq!(b.read(&a).get("Target"), Some(&Value::Text("TeleportTarget".into())));
    }

    #[test]
    fn choice_values_outside_the_list_fall_back() {
        let b = by_id("moving_platform").unwrap();
        let mut v = b.defaults();
        v.insert("Axis", Value::Text("W".into()));
        assert_eq!(b.sanitize(&v).get("Axis"), Some(&Value::Text("X".into())));
    }

    #[test]
    fn script_builder_carries_source_and_markers() {
        let b = by_id("collectible_coin").unwrap();
        let mut dom = rbx_dom_weak::WeakDom::new(InstanceBuilder::new("Folder"));
        let root = dom.root_ref();
        let r = dom.insert(root, b.script(&b.defaults()));
        let inst = dom.get_by_ref(r).unwrap();
        assert_eq!(inst.class, "Script");
        assert_eq!(inst.name, "Rush_CollectibleCoin");
        let Some(Variant::Attributes(a)) = inst.properties.get(&rbx_dom_weak::ustr("Attributes")) else { panic!() };
        assert_eq!(a.get("Stat"), Some(&Variant::String("Coins".into())));
        let Some(Variant::String(src)) = inst.properties.get(&rbx_dom_weak::ustr("Source")) else { panic!() };
        assert!(!is_modified(src, a));
    }
}
