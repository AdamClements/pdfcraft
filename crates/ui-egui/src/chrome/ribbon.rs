//! The ribbon: a tab strip over groups of tool buttons, in place of the mode bar, the All tools sidebar and the view
//! rail (Preferences ▸ View ▸ Ribbon, or View ▸ Show/Hide ▸ Ribbon).
//!
//! Tabs are arranged by task: each takes the tool families of the catalogue that serve one job (Comment holds Add
//! comments and Add a stamp; Protect holds Protect, Compress and Apply PDF standards). Every button runs the command
//! the same catalogue item runs from the sidebar, so the menus, shortcuts and automation are unchanged. A group
//! whose tool family has its own panel (Edit a PDF's text formatting, Measure, Redact, Prepare a form) has a
//! launcher that opens that panel. Items the catalogue marks as planned are left off until they ship.

use craft::behavior::IconId;
use craft::keymap::CommandRef;
use craft::menu::ribbon::RibbonLook;
use craft::menu::{Ribbon, RibbonGroup, RibbonRow, RibbonTab};
use craft::ui::buttons::{Arrangement, Button};
use craft::ui::contract::{Bind, Gap, Pad, Props as _, Show as _, ShowContainer as _};
use craft::ui::layout_components::{Row, Stack};
use craft::ui::tabs::StripEnd;
use egui::Ui;
use pdfcraft_engine::catalog::{Availability, TOOL_GROUPS};

use crate::PdfCraftApp;

/// Whether the ribbon is on until the user chooses: set by building with `PDFCRAFT_RIBBON_DEFAULT` (any value).
pub(crate) const DEFAULT_ON: bool = option_env!("PDFCRAFT_RIBBON_DEFAULT").is_some();

/// The tab shown first.
pub(crate) const FIRST_TAB: &str = "Home";

/// Large icons 32 points square, the rest 17, as WordCraft's ribbon draws them, on the ribbon's own band.
const LOOK: RibbonLook = RibbonLook::new(32, 17).arrow(10).row(20).tabs(3).body();

/// One control of a group: a large button, or a column of small ones. A command is a catalogue or registry id; a
/// side panel is `view.panel:<name>`. An empty label takes the catalogue's.
enum Control {
    Big(&'static str, &'static str),
    Column(&'static [(&'static str, &'static str)]),
}

use Control::{Big, Column};

/// A group: its key, title, collapsed icon, the tool family whose panel its launcher opens, and its controls.
struct Group {
    key: &'static str,
    title: &'static str,
    icon: &'static str,
    panel: Option<&'static str>,
    controls: &'static [Control],
}

const fn group(key: &'static str, title: &'static str, icon: &'static str, controls: &'static [Control]) -> Group {
    Group { key, title, icon, panel: None, controls }
}

const fn with_panel(key: &'static str, title: &'static str, icon: &'static str, panel: &'static str, controls: &'static [Control]) -> Group {
    Group { key, title, icon, panel: Some(panel), controls }
}

/// The tabs in order, each with its groups.
const TABS: &[(&str, &[Group])] = &[
    (
        "File",
        &[
            group(
                "file.document",
                "Document",
                "open",
                &[Big("file.open", "Open"), Column(&[("file.save", ""), ("file.save_as", ""), ("file.close", "")])],
            ),
            group("file.print", "Print", "printer", &[Big("print.dialog", "Print")]),
            group("file.info", "Info", "info", &[Column(&[("file.properties", ""), ("file.word_count", ""), ("file.revert", "")])]),
            // Where the system has no menu bar the ribbon is the menus, as in WordCraft: Help's commands are here.
            group(
                "file.app",
                "PdfCraft",
                "settings",
                &[Big("app.preferences", "Preferences"), Column(&[("help.shortcuts", "Keyboard shortcuts"), ("help.about", "About PdfCraft")])],
            ),
        ],
    ),
    (
        "Home",
        &[
            group("home.undo", "Undo", "undo", &[Column(&[("edit.undo", "Undo"), ("edit.redo", "Redo")])]),
            group("home.tools", "Tools", "pointer", &[Big("view.select_tool", "Select"), Big("view.hand_tool", "Hand")]),
            group(
                "home.comment",
                "Comment",
                "highlighter",
                &[Column(&[("comment.highlight", "Highlight"), ("comment.note", ""), ("comment.freetext", "")])],
            ),
            group(
                "home.pages",
                "Pages",
                "layout_grid",
                &[Column(&[("page.rotate", "Rotate"), ("page.insert", "Insert"), ("page.delete", "Delete")])],
            ),
            with_panel("home.sign", "Sign", "signature", "fill_sign", &[Big("sign.fill.signature", "Fill &\nSign")]),
            group(
                "home.find",
                "Find",
                "search",
                &[Big("edit.find", "Find"), Column(&[("edit.advanced_search", ""), ("redact.search", "Find & redact")])],
            ),
            group("home.share", "Share", "send", &[Column(&[("file.save", ""), ("print.dialog", "Print"), ("export.docx", "To Word")])]),
        ],
    ),
    (
        "Comment",
        &[
            with_panel(
                "comment.markup",
                "Markup",
                "highlighter",
                "comment",
                &[
                    Big("comment.note", "Sticky\nnote"),
                    Big("comment.highlight", "Highlight"),
                    Column(&[("comment.underline", ""), ("comment.strikeout", ""), ("comment.squiggly", "Squiggly")]),
                    Column(&[("comment.freetext", ""), ("comment.attach", "")]),
                ],
            ),
            group(
                "comment.draw",
                "Draw",
                "pencil",
                &[
                    Big("comment.ink", "Freehand"),
                    Column(&[("comment.square", ""), ("comment.circle", "")]),
                    Column(&[("comment.line", ""), ("comment.arrow", "")]),
                ],
            ),
            with_panel("comment.stamps", "Stamp", "stamp", "stamp", &[Big("comment.stamp", "Stamps")]),
            group("comment.review", "Review", "message-square-text", &[Big("comment.list", "Comment\nlist"), Big("comment.flatten", "Flatten")]),
        ],
    ),
    (
        "Edit",
        &[
            with_panel("edit.edit", "Edit", "text-cursor-input", "edit", &[Big("edit.edit_text", "Edit text\n& images")]),
            group(
                "edit.add",
                "Add",
                "image-plus",
                &[Column(&[("edit.text", ""), ("edit.image", ""), ("edit.link", "")]), Column(&[("edit.attach", "")])],
            ),
            group(
                "edit.design",
                "Page design",
                "heading",
                &[Column(&[("edit.header_footer", ""), ("edit.watermark", ""), ("edit.background", "")]), Column(&[("edit.bates", "Bates numbers")])],
            ),
            with_panel(
                "edit.redact",
                "Redact",
                "file-x",
                "redact",
                &[Big("redact.mark", "Redact"), Column(&[("redact.pages", ""), ("redact.search", "Find & redact"), ("redact.sanitize", "Sanitize")])],
            ),
        ],
    ),
    (
        "Pages",
        &[
            group("pages.organize", "Organize", "layout_grid", &[Big("page.organize", "Page\ngrid")]),
            group(
                "pages.pages",
                "Pages",
                "file-plus-2",
                &[
                    Column(&[("page.insert", "Insert"), ("page.delete", "Delete"), ("page.extract", "Extract")]),
                    Column(&[("page.replace", ""), ("page.split", ""), ("page.duplicate", "Duplicate")]),
                ],
            ),
            group("pages.arrange", "Arrange", "rotate_cw", &[Column(&[("page.rotate", "Rotate"), ("page.reverse", "Reverse")])]),
            group(
                "pages.setup",
                "Page setup",
                "crop",
                &[Column(&[("page.crop", "Crop"), ("page.boxes", "Page boxes"), ("page.number", "Page labels")])],
            ),
            group("pages.files", "Files", "files", &[Big("page.combine", "Combine"), Big("doc.compare", "Compare")]),
        ],
    ),
    (
        "Forms & Sign",
        &[
            with_panel(
                "forms.fill",
                "Fill",
                "type",
                "fill_sign",
                &[
                    Column(&[("sign.fill.text", ""), ("sign.fill.check", ""), ("sign.fill.cross", "")]),
                    Column(&[("sign.fill.dot", ""), ("sign.fill.line", ""), ("sign.fill.date", "")]),
                ],
            ),
            with_panel(
                "forms.sign",
                "Sign",
                "signature",
                "fill_sign",
                &[Big("sign.fill.signature", "Signature"), Column(&[("sign.fill.initials", ""), ("sign.fill.signature.change", "Change")])],
            ),
            group(
                "forms.certificate",
                "Certificate",
                "badge-check",
                &[Column(&[("sign.digital", "Digital sign"), ("sign.certify", "Certify"), ("sign.validate", "Validate")])],
            ),
            with_panel(
                "forms.prepare",
                "Prepare form",
                "text-cursor-input",
                "form",
                &[
                    Big("form.detect", "Detect\nfields"),
                    Column(&[("form.add.text", ""), ("form.add.checkbox", ""), ("form.add.combo", "")]),
                    Column(&[("form.add.radio", ""), ("form.add.date", ""), ("form.add.signature", "Signature field")]),
                ],
            ),
            group(
                "forms.data",
                "Data",
                "list",
                &[Column(&[("form.clear", "Clear"), ("form.import_data", "Import"), ("form.export_data", "Export")])],
            ),
        ],
    ),
    (
        "Protect",
        &[
            group(
                "protect.security",
                "Security",
                "lock",
                &[Big("protect.password", "Password"), Column(&[("protect.properties", "Properties"), ("protect.remove", "")])],
            ),
            group(
                "protect.clean",
                "Clean up",
                "sparkles",
                &[Column(&[("protect.remove_hidden", "Remove hidden info"), ("redact.sanitize", "Sanitize")])],
            ),
            group(
                "protect.optimize",
                "Optimize",
                "file-down",
                &[Big("optimize.reduce", "Reduce\nsize"), Column(&[("optimize.advanced", "Advanced"), ("optimize.audit", "Audit space")])],
            ),
            group("protect.standards", "Standards", "file-check", &[Big("standards.pdfa", "Save as\nPDF/A")]),
        ],
    ),
    (
        "Convert",
        &[
            group(
                "convert.create",
                "Create",
                "file-plus-2",
                &[
                    Big("create.file", "From\nfile"),
                    Column(&[("create.multiple", ""), ("create.images", "")]),
                    Column(&[("create.clipboard", ""), ("create.blank", "")]),
                ],
            ),
            group(
                "convert.export",
                "Export",
                "file-output",
                &[
                    Big("export.docx", "To\nWord"),
                    Column(&[("export.pptx", "PowerPoint"), ("export.rtf", "Rich text"), ("export.text", "Plain text")]),
                    Column(&[("export.image", "Image"), ("export.all_images", "All images"), ("export.html", "Web page")]),
                ],
            ),
            group(
                "convert.ocr",
                "Recognize text",
                "scan-text",
                &[
                    Big("ocr.recognize", "OCR"),
                    Column(&[("ocr.recognize_batch", "Many files"), ("ocr.enhance", "Enhance scan"), ("ocr.correct", "Correct text")]),
                ],
            ),
        ],
    ),
    (
        "Review",
        &[
            with_panel(
                "review.accessibility",
                "Accessibility",
                "accessibility",
                "accessibility",
                &[Big("a11y.check", "Check"), Column(&[("a11y.autotag", "Auto tag"), ("a11y.alt_text", "Alt text"), ("a11y.report", "Report")])],
            ),
            group("review.compare", "Compare", "git-compare", &[Big("doc.compare", "Compare\nfiles")]),
            with_panel(
                "review.measure",
                "Measure",
                "ruler",
                "measure",
                &[
                    Column(&[("measure.distance", ""), ("measure.perimeter", ""), ("measure.area", "")]),
                    Column(&[("measure.scale", "Scale"), ("measure.export", "Export")]),
                ],
            ),
            group("review.actions", "Actions", "list-checks", &[Big("actions.wizard", "Guided\nactions")]),
        ],
    ),
    (
        "View",
        &[
            group(
                "view.show",
                "Show",
                "panel-right",
                &[
                    Column(&[("view.panel:pages", "Pages"), ("view.panel:bookmarks", "Bookmarks"), ("view.panel:comments", "Comments")]),
                    Column(&[("view.panel:fields", "Fields"), ("view.panel:layers", "Layers"), ("view.panel:attachments", "Attachments")]),
                    // The ribbon's own switch: where the system has no menu bar, View ▸ Show/Hide isn't there to turn it off.
                    Column(&[("view.rulers", "Rulers"), ("view.ribbon", "Ribbon"), ("view.quick_tools", "Quick tools")]),
                ],
            ),
            group(
                "view.display",
                "Page display",
                "columns-2",
                &[
                    Column(&[("view.layout.single", "Single"), ("view.layout.two_up", "Two-up"), ("view.continuous", "Continuous")]),
                    Column(&[("view.layout.cover", "Cover page"), ("view.page_gaps", "Page gaps")]),
                ],
            ),
            group(
                "view.zoom",
                "Zoom",
                "zoom_in",
                &[
                    Big("view.zoom.page_level", "Fit\npage"),
                    Column(&[("view.zoom.fit_width", "Fit width"), ("view.zoom.actual_size", "Actual size")]),
                    Column(&[("view.zoom.in", "Zoom in"), ("view.zoom.out", "Zoom out")]),
                ],
            ),
            group("view.read", "Read", "book-open", &[Big("view.read_mode", "Read\nmode"), Big("view.full_screen", "Full\nscreen")]),
            group("view.rotate", "Rotate", "rotate_cw", &[Column(&[("view.rotate.cw", "Clockwise"), ("view.rotate.ccw", "Anticlockwise")])]),
        ],
    ),
];

/// Every command the ribbon's buttons run, side panels as `view.panel`.
#[cfg(test)]
pub(crate) fn commands() -> Vec<CommandRef> {
    let mut all = Vec::new();
    for (_, groups) in TABS {
        for g in *groups {
            for control in g.controls {
                match control {
                    Big(id, _) => all.push(command(id)),
                    Column(rows) => all.extend(rows.iter().map(|(id, _)| command(id))),
                }
            }
        }
    }
    all
}

/// The command `id` names: `view.panel:<name>` opens that side panel.
fn command(id: &str) -> CommandRef {
    match id.split_once(':') {
        Some((panel, name)) => CommandRef::with_params(panel, serde_json::json!({ "panel": name })),
        None => CommandRef::new(id),
    }
}

/// The catalogue item that runs `id`, if any: a ready one before one not ready yet, as a command can be listed under
/// more than one tool family (Add a stamp is planned under Add comments and ready in its own family).
fn item(id: &str) -> Option<&'static pdfcraft_engine::catalog::ToolItem> {
    let mut items = TOOL_GROUPS.iter().flat_map(|g| g.sections.iter().flat_map(|s| s.items.iter())).filter(|i| i.command == id);
    let first = items.next()?;
    if first.availability == Availability::Ready {
        return Some(first);
    }
    Some(items.find(|i| i.availability == Availability::Ready).unwrap_or(first))
}

/// Whether the ribbon shows `id`: everything but a catalogue item that is not ready yet.
fn ready(id: &str) -> bool {
    item(id).is_none_or(|i| i.availability == Availability::Ready)
}

/// The icon of `id`: its catalogue item's, else one for the commands the catalogue doesn't list.
fn icon(id: &str) -> IconId {
    if let Some(item) = item(id) {
        return IconId::new(item.icon);
    }
    IconId::new(match id {
        "file.open" => "folder_open",
        "file.save" | "file.save_as" => "save",
        "file.close" => "close",
        "file.properties" | "file.word_count" => "info",
        "file.revert" | "edit.undo" => "undo",
        "edit.redo" => "redo",
        "help.shortcuts" => "keyboard",
        "help.about" => "info",
        "print.dialog" => "printer",
        "app.preferences" => "settings",
        "view.select_tool" => "pointer",
        "view.hand_tool" => "hand",
        "edit.find" | "edit.advanced_search" => "search",
        "view.zoom.in" => "zoom_in",
        "view.zoom.out" => "zoom_out",
        "view.rotate.cw" => "rotate_cw",
        "view.rotate.ccw" => "rotate_ccw",
        "view.full_screen" => "monitor",
        "view.rulers" => "ruler",
        "view.ribbon" => "rows-3",
        "view.quick_tools" => "pencil",
        "view.read_mode" => "book-open",
        "view.layout.two_up" | "view.layout.cover" => "columns-2",
        id if id.starts_with("view.panel") => "panel-right",
        id if id.starts_with("view.zoom") => "maximize_2",
        _ => "file-text",
    })
}

/// A button for `id`, labelled `label` (the catalogue's or the registry's own name when empty).
fn button(id: &'static str, label: &'static str) -> Button<'static> {
    let mut button = Button::command(command(id)).icon(icon(id));
    if !label.is_empty() {
        button = button.label(tl!(label).to_string());
    } else if let Some(item) = item(id) {
        button = button.label(tl!(item.label).to_string());
    }
    button
}

fn group_row(row: &mut RibbonRow<'_>, g: &Group) {
    // A group whose every control is still to come is left off, not shown as a bare title.
    let shown = g.controls.iter().any(|control| match control {
        Big(id, _) => ready(id),
        Column(rows) => rows.iter().any(|(id, _)| ready(id)),
    });
    if !shown {
        return;
    }
    let mut ribbon_group = RibbonGroup::new(g.key, tl!(g.title).to_string(), IconId::new(g.icon).into());
    if let Some(panel) = g.panel {
        ribbon_group = ribbon_group.launcher(CommandRef::with_params("tool.group", serde_json::json!({ "group": panel })));
    }
    // Every group's controls stand the same tight pad in from the ribbon's rules and the group's divider.
    row.group(ribbon_group, |ui| {
        let _ = Row::new().gap(Gap::Tight).pad(Pad::Tight).show(ui, |ui, _| controls(ui, g));
    });
}

/// The controls of group `g`, those still to come left off.
fn controls(ui: &mut Ui, g: &Group) {
    for control in g.controls {
        match control {
            Big(id, label) if ready(id) => {
                button(id, label).arrangement(Arrangement::Stacked).show(ui);
            }
            Big(..) => {}
            Column(rows) => {
                Stack::new().gap(Gap::Tight).show(ui, |ui, _| {
                    for (id, label) in rows.iter().filter(|(id, _)| ready(id)) {
                        button(id, label).show(ui);
                    }
                });
            }
        }
    }
}

/// The ribbon's tab names, in order.
pub(crate) fn tab_names() -> impl Iterator<Item = &'static str> {
    TABS.iter().map(|(name, _)| *name)
}

/// The tab called `name`, in any case (the `ribbon-tab` option of screenshots and the control channel).
pub(crate) fn tab_named(name: &str) -> Option<&'static str> {
    tab_names().find(|tab| tab.eq_ignore_ascii_case(name))
}

/// Shows the ribbon and keeps the tab and the minimised state the user picks.
pub(crate) fn show(app: &mut PdfCraftApp, ui: &mut Ui) {
    let tabs: Vec<RibbonTab<&'static str>> = TABS.iter().map(|(name, _)| RibbonTab::new(*name, tl!(*name).to_string())).collect();
    let ends = [StripEnd::command(tl!("Find a tool").to_string(), IconId::new("search").into(), CommandRef::new("view.palette"))];
    let mut minimised = app.ribbon_minimised;
    let out = Ribbon::new(tl!("Ribbon").to_string(), &tabs, Bind::given(app.ribbon_tab))
        .trailing(&ends)
        .minimised(Bind::bound(&mut minimised))
        .look(LOOK)
        .launcher_icon(IconId::new("maximize_2"))
        .show(ui, |row, key| {
            if let Some((_, groups)) = TABS.iter().find(|(name, _)| name == key) {
                for g in *groups {
                    group_row(row, g);
                }
            }
        });
    app.ribbon_minimised = minimised;
    if let Some(tab) = out.picked.or(out.shown) {
        app.ribbon_tab = tab;
    }
    super::mode_bar::palette(app, ui);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every ribbon button runs a command the app knows, so none shows as a dead or disabled control by mistake.
    #[test]
    fn every_ribbon_command_is_in_the_catalog() {
        let catalog = crate::commands::catalog::catalog(false).expect("catalog");
        for command in commands() {
            if !ready(&command.id) {
                continue;
            }
            assert!(
                catalog.defs().iter().any(|def| def.command.id == command.id),
                "the ribbon runs {} but the catalog has no such command",
                command.id
            );
        }
    }
}
