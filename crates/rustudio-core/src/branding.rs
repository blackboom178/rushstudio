//! RushStudio product identity: the one place user-facing names, identifiers
//! and links live, so a rebrand (or an official Rushverse asset drop) touches
//! this file and the icon set in `assets/icons/rushstudio*` only.
//!
//! RushStudio is a modified version of Rustudio (GPL-3.0-only,
//! <https://github.com/rustudio-org/rustudio>). Internal crate names
//! (`rustudio-*`), environment variables (`RUSTUDIO_*`) and on-disk data
//! folders keep their upstream names on purpose: renaming them would make
//! every future upstream merge conflict and orphan users' saved data, and
//! none of them are product branding a user sees.

/// The product's display name.
pub const PRODUCT_NAME: &str = "RushStudio";
/// The publisher / brand.
pub const BRAND: &str = "Rushverse";
/// The developer shown in About and store metadata.
pub const DEVELOPER: &str = "Rushverse";
/// The product tagline.
pub const TAGLINE: &str = "Create Without Limits.";
/// One-line description used by About and store listings.
pub const DESCRIPTION: &str = "Build Roblox-compatible games from your phone or tablet.";

/// Reverse-DNS application identifier (Android package / iOS bundle id).
/// Must stay in sync with `tools/android/AndroidManifest.xml`,
/// `tools/android/java/com/rushverse/rushstudio/*` and `tools/ios/*`.
pub const APP_ID: &str = "com.rushverse.rushstudio";

/// The official Rushverse YouTube channel.
pub const YOUTUBE_URL: &str = "https://www.youtube.com/channel/UC2CHfG5si-u3ONFhpgBTq6A";

/// Rushverse on Instagram.
pub const INSTAGRAM_URL: &str = "https://www.instagram.com/menneedaura";
pub const INSTAGRAM_NAME: &str = "@menneedaura";

/// The open-source project RushStudio is built on (GPL attribution).
pub const UPSTREAM_NAME: &str = "Rustudio";
pub const UPSTREAM_REPO: &str = "https://github.com/rustudio-org/rustudio";
pub const UPSTREAM_VERSION: &str = "0.11.2";

/// Release feed for in-app update checks. `None` disables the updater: a
/// RushStudio build must never offer to "update" itself to an upstream
/// Rustudio release (different package, different product).
pub const UPDATE_FEED: Option<&str> = None;
/// Android beta manifest for in-app APK updates (same rule as [`UPDATE_FEED`]).
pub const ANDROID_UPDATE_FEED: Option<&str> = None;

/// Where RushStudio looks, once a day, for a newer version: an https address
/// that answers `{"version": "0.12", "build": 30, "page": "https://…", "notes": "…"}`
/// with `page` on the same site, or `null` while there is no download. With a
/// `file` the app can fetch and install it after a tap, and `oldest` is the
/// first build that may still be used (`src/rush/update.rs`). `None` =
/// no update button anywhere. The service is `tools/rush/service`.
pub const NEW_VERSION_URL: Option<&str> = Some("https://rushstudio-app.pages.dev/version");
/// Where "Report a problem" sends its text: an https address that takes a POST
/// of `{"content": "…"}`. `None` = no such button anywhere.
pub const PROBLEM_URL: Option<&str> = Some("https://rushstudio-app.pages.dev/problem");
/// Where a phone says, once a day, "one person used RushStudio": an https
/// address that takes a POST of `{"new": true, "once": "…"}`. What that holds
/// and what it never holds is in `src/rush/count.rs`. `None` = nobody is
/// counted and Settings has no switch for it.
pub const COUNT_URL: Option<&str> = Some("https://rushstudio-app.pages.dev/count");
/// Where the news on Home comes from (`src/rush/news.rs`): an https address
/// that answers `{"news": [{"id", "title", "text", "link", "picture", "at"}]}`.
/// `None` = no news anywhere.
pub const NEWS_URL: Option<&str> = Some("https://rushstudio-app.pages.dev/news");

/// What the phone itself looks at for notifications (`src/rush/notices.rs`): an
/// https address that answers `{"build", "version", "notes", "news", "video"}`.
/// `None` = no notifications anywhere.
pub const PING_URL: Option<&str> = Some("https://rushstudio-app.pages.dev/ping");
/// Where games are shared by link (`src/rush/share.rs`). The links themselves
/// are on the same site, `…/g/<code>`; `AndroidManifest.xml` names that site
/// too. `None` = no sharing anywhere.
pub const SHARE_URL: Option<&str> = Some("https://rushstudio-app.pages.dev/share");

/// Where a debug report (Studio Settings > Diagnostics) can be sent: an https
/// address that takes the text in a POST. `None` = the report can only be
/// copied, saved or shared, and nothing is uploaded.
pub const DEBUG_REPORT_URL: Option<&str> = None;

/// The way in for AI apps on other devices: phones dial out to
/// `wss://…/ws/<session>` and AI apps call `https://…/mcp/<session>`. The
/// service is `tools/rush/mcp`.
pub const MCP_ORIGIN: &str = "https://rushstudio-mcp.pages.dev";

/// Whether the UI offers pasting a raw `.ROBLOSECURITY` cookie. RushStudio
/// keeps this off: it never asks users for their session cookie. Sign-in uses
/// Roblox's own Quick Login (the user approves a code on roblox.com). See
/// docs/KNOWN_LIMITATIONS.md for the plan to move to registered Open Cloud OAuth.
pub const ALLOW_COOKIE_PASTE: bool = false;

/// Required unofficial-product disclaimer.
pub const DISCLAIMER: &str = "RushStudio is an independent, unofficial app by Rushverse. \
It is not made, endorsed or supported by Roblox Corporation. \
\"Roblox\" and \"Roblox Studio\" are trademarks of Roblox Corporation.";

/// Required upstream attribution line (GPL-3.0 §5: prominent modification notice).
pub const ATTRIBUTION: &str = "Based on Rustudio by the Rustudio contributors (GPL-3.0). \
Modified by Rushverse.";

/// The Contributors section of About, word for word as asked for.
pub const CONTRIBUTORS: [&str; 1] = ["Alexander — Original Developer of Rustudio"];

/// The window / task-switcher title for a document name.
pub fn window_title(doc_name: Option<&str>) -> String {
    match doc_name {
        Some(n) if !n.trim().is_empty() => format!("{n} — {PRODUCT_NAME}"),
        _ => PRODUCT_NAME.to_string(),
    }
}

/// `"RushStudio 0.11.2"` style version label.
pub fn version_label() -> String {
    format!("{PRODUCT_NAME} {}", env!("CARGO_PKG_VERSION"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_is_consistent() {
        assert_eq!(PRODUCT_NAME, "RushStudio");
        assert!(APP_ID.starts_with("com.rushverse."));
        assert!(YOUTUBE_URL.starts_with("https://www.youtube.com/"));
        assert!(DISCLAIMER.contains("not made, endorsed or supported by Roblox"));
        assert!(ATTRIBUTION.contains("Rustudio"));
        assert!(UPDATE_FEED.is_none(), "never point at upstream's release feed");
    }

    #[test]
    fn window_title_formats() {
        assert_eq!(window_title(None), "RushStudio");
        assert_eq!(window_title(Some("  ")), "RushStudio");
        assert_eq!(window_title(Some("Obby")), "Obby — RushStudio");
    }
}
