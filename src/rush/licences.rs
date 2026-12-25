//! What the licences ask an app to show: whose work this is, that it was
//! changed, that there is no warranty, and the licence texts. One quiet page
//! behind one row in About, all of it in the app's smallest text size.

use eframe::egui::{self, vec2, Id, Sense, Ui};
use rustudio_core::branding as b;

use super::kit::{self, W};
use super::tokens as t;

/// The licence texts. Each opens under its own line.
const TEXTS: [(&str, &str); 4] = [
    ("GNU General Public License, version 3", include_str!("../../LICENSE")),
    ("Icons", include_str!("../../assets/tabler/LICENSE")),
    ("Fonts", rustudio_engine::fallback::FONT_NOTICES),
    ("Libraries, sounds and other parts", concat!(include_str!("../../THIRD_PARTY_NOTICES.md"), "\n\n", include_str!("../../assets/rush/licences/libraries.txt"))),
];

/// The notices, in the order they are shown.
pub fn notices() -> [(&'static str, String); 3] {
    [
        (
            "",
            format!(
                "{} {} (build {}).\nCopyright © 2026 {}, for its changes.\nCopyright © the {} contributors, for the program it is based on.\n\n{} This is a changed version of {} {}, changed since December 14, 2026.\n\nThis program is free software. You can share it and change it under the terms of the GNU General Public License, version 3. It comes with no warranty, as far as the law allows. The licence is below. The source code of this version is offered where the app is downloaded.",
                b::PRODUCT_NAME,
                env!("CARGO_PKG_VERSION"),
                super::contact::build_number(),
                b::BRAND,
                b::UPSTREAM_NAME,
                b::ATTRIBUTION,
                b::UPSTREAM_NAME,
                b::UPSTREAM_VERSION,
            ),
        ),
        ("Contributors", b::CONTRIBUTORS.join("\n")),
        ("Also inside", "Tabler Icons by Paweł Kuna. Sounds played on FluidR3 GM by Frank Wen. Motion rules after a guide by Emil Kowalski. Luau, mlua, egui, wgpu, rapier, rustls, rbx-dom and other libraries, each under its own licence.".to_string()),
    ]
}

/// The whole page, without a heading of its own.
pub fn show(ui: &mut Ui) {
    let small = t::TYPE_CAPTION;
    for (head, text) in notices() {
        if !head.is_empty() {
            kit::label(ui, head, small, W::Regular, t::text_dim());
        }
        kit::label(ui, &text, small, W::Regular, t::text_dim());
        ui.add_space(14.0);
    }
    for (name, text) in TEXTS {
        let id = Id::new(("licence_text", name));
        let mut open = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
        if line(ui, name, if open { "chevron-down" } else { "chevron-right" }).clicked() {
            open = !open;
            ui.data_mut(|d| d.insert_temp(id, open));
        }
        if open {
            for part in parts(text) {
                kit::label(ui, part, small, W::Regular, t::text_dim());
            }
            ui.add_space(14.0);
        }
    }
}

/// A finger-sized line in the smallest text.
pub fn line(ui: &mut Ui, name: &str, icon: &str) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), t::TOUCH_COMPACT), Sense::click());
    kit::paint_pressable(ui, r, &resp, name, |ui, r, _| {
        let c = t::text_dim();
        kit::text(ui.painter(), r.left_center(), egui::Align2::LEFT_CENTER, name, t::TYPE_CAPTION, W::Regular, c);
        let i = egui::Rect::from_center_size(egui::pos2(r.right() - 10.0, r.center().y), vec2(16.0, 16.0));
        rustudio_engine::ti::paint(ui.painter(), i, icon, c);
    });
    resp
}

/// Long texts in pieces, cut at line ends, so that no single one is slow to
/// lay out on a weak phone.
fn parts(s: &'static str) -> impl Iterator<Item = &'static str> {
    let mut rest = s.trim();
    std::iter::from_fn(move || {
        if rest.is_empty() {
            return None;
        }
        let mut at = rest.len().min(2000);
        while !rest.is_char_boundary(at) {
            at += 1;
        }
        let cut = rest[at..].find('\n').map_or(rest.len(), |n| at + n);
        let (a, b) = rest.split_at(cut);
        rest = b.trim_start_matches('\n');
        Some(a)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_the_licences_ask_for_is_on_the_page() {
        let n = notices();
        let all = n.iter().map(|(h, t)| format!("{h}\n{t}\n")).collect::<String>();
        for must in ["Copyright © 2026 Rushverse", "Copyright © the Rustudio contributors", "changed since", "no warranty", "GNU General Public License, version 3", "source code"] {
            assert!(all.contains(must), "{must}");
        }
        let c = n.iter().find(|(h, _)| *h == "Contributors").unwrap();
        assert_eq!(c.1, "Alexander — Original Developer of Rustudio");
        assert!(TEXTS[0].1.contains("TERMS AND CONDITIONS") && TEXTS[0].1.contains("END OF TERMS AND CONDITIONS"));
        assert!(TEXTS[3].1.contains("egui") && TEXTS[3].1.contains("Frank Wen"));
    }

    #[test]
    fn pieces_lose_no_words() {
        for (name, text) in TEXTS {
            let words = |s: &str| s.split_whitespace().map(str::to_string).collect::<Vec<_>>();
            let got: Vec<String> = parts(text).flat_map(|p| words(p)).collect();
            assert_eq!(got, words(text), "{name}");
        }
    }
}
