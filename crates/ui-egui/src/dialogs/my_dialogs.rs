//! MyPdfCraft's own dialogs (Claude, the update check, Reduce File Size's strength). They need the
//! app while they draw, so they are a modal beside the dialog host rather than stack dialogs.

use crate::PdfCraftApp;

/// Which of MyPdfCraft's dialogs is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MyDialog {
    /// The AI assistant tools: Summarize, Ask about this document, Translate.
    Claude(crate::claude_ui::ClaudeMode),
    /// Help ▸ Check for updates…: MyPdfCraft's own update check.
    MyUpdates,
    /// File ▸ Reduce file size…: the strength, before asking where to save.
    Reduce,
}

/// Draw the open dialog, and run the update reminder when none is open.
pub(crate) fn show(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    if !matches!(app.my_dialog, Some(MyDialog::Claude(_))) {
        app.claude_draft.cancel();
    }
    app.remind_about_updates();
    let Some(dialog) = app.my_dialog else { return };
    let ctx = ui.ctx().clone();
    let width = if matches!(dialog, MyDialog::Claude(_)) { 680.0 } else { 520.0 };
    let mut next = None;
    let mut close = false;
    let mut reduce = false;
    let modal = egui::Modal::new(egui::Id::unique("mypdfcraft-dialog")).show(&ctx, |ui| {
        ui.set_width(width);
        match dialog {
            MyDialog::Claude(mode) => close = crate::claude_ui::body(ui, app, mode, &mut next),
            MyDialog::MyUpdates => close = crate::my_updates_ui::body(ui, app),
            MyDialog::Reduce => (reduce, close) = reduce_body(ui, app),
        }
        if !matches!(dialog, MyDialog::Reduce) {
            ui.add_space(8.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                if widgets::pill_button(ui, tl!("Close"), false).clicked() {
                    close = true;
                }
            });
        }
    });
    if modal.should_close() || close || reduce {
        app.my_dialog = None;
    } else if let Some(next) = next {
        app.my_dialog = Some(next);
    }
    if reduce {
        app.reduce_file_size(&ctx);
    }
}

/// Reduce File Size: pick the strength, then Reduce asks where to save. Returns `(reduce, cancel)`.
fn reduce_body(ui: &mut egui::Ui, app: &mut PdfCraftApp) -> (bool, bool) {
    use crate::optimize_ui::ReduceLevel;
    ui.heading(tl!("Reduce file size"));
    ui.add_space(6.0);
    for (level, name, about) in [
        (ReduceLevel::Light, tl!("Light"), tl!("Images above 225 ppi to 150 ppi, medium quality. Hardly visible.")),
        (ReduceLevel::Medium, tl!("Medium"), tl!("Images to 120 ppi, low quality. Good for e-mail.")),
        (ReduceLevel::Strong, tl!("Strong"), tl!("Images to 72 ppi, minimum quality. Smallest file; pictures look worse.")),
    ] {
        ui.selectable_value(&mut app.reduce_level, level, name);
        ui.small(about);
        ui.add_space(4.0);
    }
    ui.small(tl!("Mostly images and scans get smaller; a PDF of plain text changes little."));
    ui.add_space(10.0);
    let mut out = (false, false);
    ui.horizontal(|ui| {
        out.0 = widgets::pill_button(ui, tl!("Reduce"), true).clicked();
        out.1 = widgets::pill_button(ui, tl!("Cancel"), false).clicked();
    });
    out
}

/// Small stand-ins for the widget helpers PdfCraft had before its framework dialogs.
pub(crate) mod widgets {
    pub(crate) fn pill_button(ui: &mut egui::Ui, label: &str, primary: bool) -> egui::Response {
        let text = egui::RichText::new(label);
        let text = if primary { text.strong() } else { text };
        ui.add(egui::Button::new(text).corner_radius(12.0).min_size(egui::vec2(0.0, 26.0)))
    }

    pub(crate) fn mode_tab(ui: &mut egui::Ui, label: &str, selected: bool) -> egui::Response {
        ui.selectable_label(selected, label)
    }

    pub(crate) fn line(text: &mut String) -> egui::TextEdit<'_> {
        egui::TextEdit::singleline(text)
    }
}
