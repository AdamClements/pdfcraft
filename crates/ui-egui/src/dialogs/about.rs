//! Help ▸ About: the framework's hosted About dialog over the app's info and the baked credits.

use craft::behavior::IconId;
use craft::ui::patterns::form_dialogs::{AboutImage, AboutInfo, AboutLink, AboutTab, HostedAbout};

use crate::PdfCraftApp;

/// The ArtCraft mark, unmodified (AGENTS.md §1.2); the framework draws it through its SVG picture.
const MARK: &[u8] = if pdfcraft_engine::links::OFFICIAL { include_bytes!("../../../../docs/brand/artcraft-mark.svg") } else { &[] };
/// The ArtCraft wordmark for a light theme.
const LOGO: &[u8] = if pdfcraft_engine::links::OFFICIAL { include_bytes!("../../../../docs/brand/artcraft-logo.svg") } else { &[] };
/// The ArtCraft wordmark for a dark theme, which the light one would not read on.
const LOGO_WHITE: &[u8] = if pdfcraft_engine::links::OFFICIAL { include_bytes!("../../../../docs/brand/artcraft-logo-white.svg") } else { &[] };

/// What the About tab shows: the app's name, blurb and version, and in PdfCraft itself the ArtCraft brand and the
/// community links. A rebranded build says in plain text what it is based on, as the brand licence allows.
fn info() -> AboutInfo {
    use pdfcraft_engine::links::{NAME, OFFICIAL};
    let blurb = if OFFICIAL {
        tl!("A clean-room, open-source PDF application written in Rust. MIT OR Apache-2.0.").to_string()
    } else {
        format!(
            "{} {}",
            tl!("A PDF application written in Rust."),
            // The original's name goes in after the wording, in which the rebranded name replaces "PdfCraft".
            tl!("Based on {original} by the ArtCraft team, under the MIT OR Apache-2.0 licence.").replace("{original}", "PdfCraft")
        )
    };
    let mut info = AboutInfo::new(NAME, blurb, pdfcraft_engine::build_info::version());
    if OFFICIAL {
        info = info.mark(AboutImage::svg("ArtCraft", MARK)).part_of(AboutImage::svg("ArtCraft", LOGO).dark(LOGO_WHITE));
    }
    let info = info.built_with("Rendering: hayro (bootstrap) · UI: egui · Icons: Lucide (ISC) · Fonts: Inter, JetBrains Mono, Dancing Script (OFL)");
    info.links(pdfcraft_engine::links::LINKS.iter().enumerate().map(|(i, l)| {
        let label = if i == 0 { tl!("Join our Discord") } else { tl!(l.label) };
        AboutLink::new(label.to_string(), l.url).icon(IconId::new(l.icon))
    }))
}

impl PdfCraftApp {
    /// Opens the About window on `tab` (Help ▸ About, `help.about`).
    pub(crate) fn open_about(&mut self, tab: AboutTab) {
        crate::dialogs::host::open(self, HostedAbout::new(info(), crate::credits_data::credits()).tab(tab));
    }

    /// Opens the link the user activated in the About window, the way the `help.*` link commands do.
    pub(crate) fn about_pass(&mut self, _ctx: &egui::Context) {
        let Some(url) = self.dialogs.get_mut::<HostedAbout>().and_then(HostedAbout::take_link) else {
            return;
        };
        self.open_url(&url);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn about_community_links_keep_their_icons_and_destinations() {
        let info = super::info();
        assert_eq!(info.links.len(), pdfcraft_engine::links::LINKS.len());
        for (shown, expected) in info.links.iter().zip(pdfcraft_engine::links::LINKS) {
            assert_eq!(shown.url, expected.url);
            assert_eq!(shown.icon, Some(craft::behavior::IconId::new(expected.icon)));
        }
    }
}
