//! Easy Mode / Pro Mode: two presentations of the same project.
//!
//! The mode only changes what the touch UI *shows*: Easy Mode trims the
//! mobile Panels Dock and dropdowns to the beginner set and adds the Rush
//! Behaviors panel; Pro Mode shows everything. The document is never touched
//! by a mode switch, and the saved HUD layout is never rewritten (the filter
//! runs on a per-frame copy), so switching back restores the exact layout.

use rustudio_core::mobile_layout::{HudWidget, MenuItem, MobileAction, WidgetKind};
use serde_json::Value;

const KEY: &str = "rush_editor_mode";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorMode {
    Easy,
    Pro,
}

impl EditorMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Easy => "Easy Mode",
            Self::Pro => "Pro Mode",
        }
    }

    pub fn blurb(self) -> &'static str {
        match self {
            Self::Easy => "Big controls, simple words, ready-made behaviors.",
            Self::Pro => "Every panel and tool: scripting, terrain, animation, plugins.",
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Easy => "easy",
            Self::Pro => "pro",
        }
    }

    pub fn parse(v: Option<&Value>) -> Self {
        match v.and_then(Value::as_str) {
            Some("pro") => Self::Pro,
            Some("easy") => Self::Easy,
            // First run defaults to Easy: RushStudio's audience starts there,
            // and Pro is one tap away.
            _ => Self::Easy,
        }
    }
}

/// The saved mode (Easy on first run).
pub fn current() -> EditorMode {
    EditorMode::parse(rustudio_core::rustudio_settings::saved_value(KEY).as_ref())
}

/// Saves the mode. Purely presentational: no document state changes.
pub fn set(mode: EditorMode) {
    rustudio_core::rustudio_settings::set(KEY, Some(Value::String(mode.as_str().into())));
}

/// Panels hidden in Easy Mode. Each stays one switch away in Pro Mode.
pub fn hidden_in_easy(action: MobileAction) -> bool {
    matches!(
        action,
        MobileAction::DrawerPlugins
            | MobileAction::DrawerProfiler
            | MobileAction::DrawerRigs
            | MobileAction::DrawerAnim
            | MobileAction::DrawerBeeAnimate
            | MobileAction::DrawerController
            | MobileAction::DrawerTerrain
            | MobileAction::DrawerOutput
            | MobileAction::ManagePlugins
            | MobileAction::Union
            | MobileAction::Intersect
            | MobileAction::Negate
            | MobileAction::Separate
            | MobileAction::JoinSurfaces
            | MobileAction::LocalSpace
            | MobileAction::PasteInto
    )
}

fn filter_items(items: &mut Vec<MenuItem>) {
    items.retain_mut(|it| match it {
        MenuItem::Action { action } => !hidden_in_easy(*action),
        MenuItem::Dropdown { items, .. } => {
            items.retain(|a| !hidden_in_easy(*a));
            !items.is_empty()
        }
        _ => true,
    });
    // Drop separators left dangling at either end or doubled up.
    let mut out: Vec<MenuItem> = Vec::with_capacity(items.len());
    for it in items.drain(..) {
        let sep = matches!(it, MenuItem::Separator);
        if sep && (out.is_empty() || matches!(out.last(), Some(MenuItem::Separator))) {
            continue;
        }
        out.push(it);
    }
    while matches!(out.last(), Some(MenuItem::Separator)) {
        out.pop();
    }
    *items = out;
}

fn has_action(items: &[MenuItem], a: MobileAction) -> bool {
    items.iter().any(|it| match it {
        MenuItem::Action { action } => *action == a,
        MenuItem::Dropdown { items, .. } => items.contains(&a),
        _ => false,
    })
}

/// The per-frame HUD for `mode`. Easy: advanced entries removed and Rush
/// Behaviors placed second in the Panels Dock. Pro: Rush Behaviors appended to
/// the dock if the layout doesn't already place it.
pub fn present(widgets: &[HudWidget], mode: EditorMode) -> Vec<HudWidget> {
    let mut out = widgets.to_vec();
    for w in &mut out {
        if let WidgetKind::Bar { items, .. } = &mut w.kind {
            if mode == EditorMode::Easy {
                filter_items(items);
            }
            if w.id == "drawers" && !has_action(items, MobileAction::DrawerBehaviors) {
                let entry = MenuItem::Action { action: MobileAction::DrawerBehaviors };
                if mode == EditorMode::Easy {
                    let at = items.len().min(1);
                    items.insert(at, entry);
                } else {
                    items.push(entry);
                }
            }
        }
    }
    out
}

/// Filters a dropdown's item list for `mode`.
pub fn present_dropdown(items: &[MobileAction], mode: EditorMode) -> Vec<MobileAction> {
    match mode {
        EditorMode::Pro => items.to_vec(),
        EditorMode::Easy => items.iter().copied().filter(|a| !hidden_in_easy(*a)).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustudio_core::mobile_layout::MobileLayoutConfig;

    fn dock(ws: &[HudWidget]) -> Vec<MobileAction> {
        let w = ws.iter().find(|w| w.id == "drawers").unwrap();
        let WidgetKind::Bar { items, .. } = &w.kind else { panic!() };
        items
            .iter()
            .filter_map(|i| match i {
                MenuItem::Action { action } => Some(*action),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn easy_mode_trims_dock_and_adds_behaviors() {
        let cfg = MobileLayoutConfig::default_ergonomic();
        let easy = present(&cfg.widgets, EditorMode::Easy);
        let d = dock(&easy);
        assert_eq!(d[0], MobileAction::DrawerExplorer);
        assert_eq!(d[1], MobileAction::DrawerBehaviors);
        assert!(d.contains(&MobileAction::DrawerProps));
        assert!(d.contains(&MobileAction::DrawerScripts));
        assert!(!d.contains(&MobileAction::DrawerProfiler));
        assert!(!d.contains(&MobileAction::DrawerPlugins));
        assert!(!d.contains(&MobileAction::DrawerRigs));
    }

    #[test]
    fn pro_mode_keeps_everything() {
        let cfg = MobileLayoutConfig::default_ergonomic();
        let pro = present(&cfg.widgets, EditorMode::Pro);
        let before = dock(&cfg.widgets);
        let after = dock(&pro);
        assert_eq!(&after[..before.len()], &before[..]);
        assert_eq!(after.last(), Some(&MobileAction::DrawerBehaviors));
    }

    #[test]
    fn switching_never_mutates_the_saved_layout() {
        let cfg = MobileLayoutConfig::default_ergonomic();
        let snapshot = serde_json::to_string(&cfg).unwrap();
        let _ = present(&cfg.widgets, EditorMode::Easy);
        let _ = present(&cfg.widgets, EditorMode::Pro);
        assert_eq!(serde_json::to_string(&cfg).unwrap(), snapshot);
    }

    #[test]
    fn mode_parses_with_easy_default() {
        assert_eq!(EditorMode::parse(None), EditorMode::Easy);
        assert_eq!(EditorMode::parse(Some(&Value::String("pro".into()))), EditorMode::Pro);
        assert_eq!(EditorMode::parse(Some(&Value::String("junk".into()))), EditorMode::Easy);
    }

    #[test]
    fn filter_cleans_separators() {
        let mut items = vec![
            MenuItem::Separator,
            MenuItem::Action { action: MobileAction::DrawerPlugins },
            MenuItem::Separator,
            MenuItem::Action { action: MobileAction::Undo },
            MenuItem::Separator,
            MenuItem::Separator,
        ];
        filter_items(&mut items);
        assert_eq!(items.len(), 1);
    }
}
