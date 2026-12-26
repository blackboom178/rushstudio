//! Earning Robux: what a person has to do on Roblox itself, in plain words.
//! The pieces are in `worlds.rs`, what they do is in `luau/game_pass.luau` and
//! `luau/robux_item.luau`.

use egui::Ui;

use super::kit::{self, Trail, W};
use super::tokens as t;

/// Where a game's passes and products are made. Roblox's own page.
const CREATIONS: &str = "https://create.roblox.com/dashboard/creations";

/// The steps between a piece and the first Robux.
pub(super) fn help(ui: &mut Ui) {
    kit::group(ui, "To sell it for real", "", |ui| {
        let steps = [
            ("Publish your game", "Roblox only sells in a published game"),
            ("Make the pass or product", "On your game's page: Monetization, then Passes or Developer Products"),
            ("Copy its number", "The three dots on its picture, then Copy Asset ID"),
            ("Paste it here", "Tap the piece, then Behaviors. Publish again after that"),
        ];
        for (i, (name, sub)) in steps.iter().enumerate() {
            let icon = ["number-1", "number-2", "number-3", "number-4"][i];
            kit::row(ui, Some((icon, t::accent())), name, sub, Trail::None, false);
        }
        if kit::row(ui, Some(("external-link", t::success())), "Open my games on Roblox", "In your browser", Trail::Chevron, true).clicked() {
            super::settings::open_place(ui, CREATIONS);
        }
    });
    kit::label(ui, "A pass is bought once and kept forever. A product, like coins, can be bought again and again.", t::TYPE_LABEL, W::Regular, t::text_dim());
    ui.add_space(20.0);
}
