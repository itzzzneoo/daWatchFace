//! Builder modal dialogs: the validation issues list and the Upload-to-watch
//! checklist.
//!
//! Both dialogs are drawn from cloned state so that the modal closure never
//! borrows `self.builder`; any state change (closing, opening the relevant
//! sidebar section, triggering Auto-fit, exporting instead, opening the
//! system Bluetooth settings) is applied after the modal has been shown.

use dawatchface_core::error::IssueCode;
use eframe::egui::{
    self, Align, Align2, CornerRadius, Id, Label, Layout, Margin, RichText, ScrollArea, Sense,
    Stroke, Ui, Vec2,
};

use crate::WatchFaceApp;
use crate::state::{ActionKind, BuilderDialog};
use crate::theme::{self, BtnKind, Icon, Weight};

/// Sidebar section a validation issue can be fixed in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Section {
    Background,
    Elements,
    Fonts,
}

/// Map an issue code to the sidebar section where it can be fixed, with the
/// label of the link shown on the issue card. Pack-global failures have no
/// user-fixable section.
fn section_for(code: IssueCode) -> Option<(Section, &'static str)> {
    use IssueCode::*;
    match code {
        BackgroundBad | BackgroundTooLarge | RowTooLong | BackgroundFits | MissingBackground => {
            Some((Section::Background, "Open Background"))
        }
        ElementNotSupported | ElementOutOfCanvas | TimeDoesNotFit | TooManyDigitStyles
        | InvalidElement => Some((Section::Elements, "Open Elements")),
        InvalidFont | FontTooLarge | GlyphShared | GlyphTransparent | GlyphDimsMismatch
        | GlyphBad | SpareTableDims | TableDimsMismatch | TableCount | TableTerminator
        | ElementStreamBad | TerminatorTooShort => Some((Section::Fonts, "Open Fonts")),
        BadMagic | FileTooSmall | FileTooLarge | UnalignedFileSize | PreviewNotAligned
        | PreviewBad | ContainerBad | SectionMismatch | TrailingBytes | ParseError => None,
    }
}

impl WatchFaceApp {
    /// Show whichever builder dialog is open. Call once per frame after the
    /// sidebar and canvas have been drawn.
    pub fn show_builder_dialogs(&mut self, ctx: &egui::Context) {
        let Some(dialog) = self.builder.as_ref().map(|b| b.dialog.clone()) else {
            return;
        };
        match dialog {
            BuilderDialog::None => {}
            BuilderDialog::Issues {
                heading,
                issues,
                offer_auto_fit,
                action,
                message,
            } => {
                let computing = self.builder.as_ref().is_some_and(|b| b.computing_autofit);
                self.show_issues_dialog(
                    ctx,
                    heading,
                    issues,
                    offer_auto_fit,
                    action,
                    message,
                    computing,
                );
            }
            BuilderDialog::Upload => self.show_upload_dialog(ctx),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn show_issues_dialog(
        &mut self,
        ctx: &egui::Context,
        heading: String,
        issues: Vec<dawatchface_core::error::Issue>,
        offer_auto_fit: bool,
        action: Option<ActionKind>,
        message: Option<String>,
        computing_autofit: bool,
    ) {
        let mut close = false;
        let mut do_autofit = false;
        let mut open_section: Option<Section> = None;

        let accent = if offer_auto_fit {
            theme::DANGER
        } else {
            theme::WARN
        };

        let mr = egui::Modal::new(Id::unique("builder_issues"))
            .frame(theme::modal_frame())
            .show(ctx, |ui| {
                ui.set_width(520.0);

                // -- header --------------------------------------------------
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    let (ir, _) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
                    theme::paint_icon(ui.painter(), ir, Icon::Warning, accent);
                    ui.add(
                        Label::new(
                            RichText::new(&heading)
                                .font(theme::font_w(20.0, Weight::Bold))
                                .color(theme::TEXT),
                        )
                        .wrap(),
                    );
                });
                ui.add_space(2.0);
                ui.add(
                    Label::new(
                        RichText::new(match action {
                            Some(ActionKind::Upload) => {
                                "Nothing was sent to the watch. Fix the issues below and try again."
                            }
                            _ => "Nothing was written. Fix the issues below and try again.",
                        })
                        .font(theme::font(12.5))
                        .color(theme::MUTED),
                    )
                    .wrap(),
                );

                // -- Auto-fit failure / stale message -------------------------
                if let Some(msg) = &message {
                    ui.add_space(10.0);
                    egui::Frame::new()
                        .fill(theme::DANGER_SOFT)
                        .stroke(Stroke::new(1.0, theme::DANGER))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::same(10))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal_top(|ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                let (ir, _) =
                                    ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                                theme::paint_icon(ui.painter(), ir, Icon::Warning, theme::DANGER);
                                ui.add(
                                    Label::new(
                                        RichText::new(msg)
                                            .font(theme::font_w(12.5, Weight::Medium))
                                            .color(theme::DANGER),
                                    )
                                    .wrap(),
                                );
                            });
                        });
                }

                // -- issue cards ----------------------------------------------
                ui.add_space(12.0);
                theme::caption(
                    ui,
                    &match issues.len() {
                        1 => "1 ISSUE TO FIX".to_string(),
                        n => format!("{n} ISSUES TO FIX"),
                    },
                );
                ui.add_space(2.0);
                ScrollArea::vertical()
                    .id_salt("builder_issues_scroll")
                    .auto_shrink([false; 2])
                    .max_height(280.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                        for issue in &issues {
                            let card_w = ui.available_width();
                            egui::Frame::new()
                                .fill(theme::INSET)
                                .stroke(Stroke::new(1.0, theme::BORDER))
                                .corner_radius(CornerRadius::same(8))
                                .inner_margin(Margin::same(10))
                                .show(ui, |ui| {
                                    ui.set_width((card_w - 22.0).max(120.0));
                                    ui.horizontal_top(|ui| {
                                        ui.spacing_mut().item_spacing.x = 8.0;
                                        let (ir, _) = ui.allocate_exact_size(
                                            Vec2::splat(16.0),
                                            Sense::hover(),
                                        );
                                        theme::paint_icon(
                                            ui.painter(),
                                            ir,
                                            Icon::Warning,
                                            theme::DANGER,
                                        );
                                        ui.vertical(|ui| {
                                            ui.set_min_width(ui.available_width());
                                            ui.add(
                                                Label::new(
                                                    RichText::new(&issue.message)
                                                        .font(theme::font(13.0))
                                                        .color(theme::TEXT),
                                                )
                                                .wrap(),
                                            );
                                            if let Some(hint) = &issue.hint {
                                                ui.add(
                                                    Label::new(
                                                        RichText::new(hint)
                                                            .font(theme::font(12.0))
                                                            .color(theme::MUTED),
                                                    )
                                                    .wrap(),
                                                );
                                            }
                                            ui.add_space(2.0);
                                            ui.horizontal(|ui| {
                                                ui.spacing_mut().item_spacing.x = 8.0;
                                                let _ = theme::badge(
                                                    ui,
                                                    issue.code.as_str(),
                                                    theme::MUTED,
                                                    theme::CARD,
                                                );
                                                if let Some((sec, label)) =
                                                    section_for(issue.code)
                                                {
                                                    ui.with_layout(
                                                        Layout::right_to_left(Align::Center),
                                                        |ui| {
                                                            let link = theme::button(
                                                                ui,
                                                                Some(Icon::ChevronRight),
                                                                label,
                                                                BtnKind::Ghost,
                                                            );
                                                            let link = link.on_hover_text(
                                                                "Open the section that fixes this and close this list",
                                                            );
                                                            if link.clicked() {
                                                                open_section = Some(sec);
                                                            }
                                                        },
                                                    );
                                                }
                                            });
                                        });
                                    });
                                });
                        }
                    });

                // -- buttons --------------------------------------------------
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        if offer_auto_fit {
                            let enabled = !computing_autofit;
                            let label = if computing_autofit {
                                "Searching for settings…"
                            } else {
                                "Auto-fit background"
                            };
                            let resp = ui
                                .add_enabled_ui(enabled, |ui| {
                                    theme::button(
                                        ui,
                                        Some(Icon::Sparkle),
                                        label,
                                        BtnKind::Primary,
                                    )
                                })
                                .inner;
                            let resp = if computing_autofit {
                                resp.on_disabled_hover_text(
                                    "Auto-fit is already searching for blur, colour and dither settings that fit in 64 KB.",
                                )
                            } else {
                                resp.on_hover_text(
                                    "Search more blur and fewer colours (and turn dithering off as a last resort) until the background fits in 64 KB, then retry automatically.",
                                )
                            };
                            if computing_autofit {
                                ui.add(egui::Spinner::new().size(14.0).color(theme::ACCENT));
                            }
                            if resp.clicked() && enabled {
                                do_autofit = true;
                            }
                        }
                        let close_btn = theme::button(ui, None, "Close", BtnKind::Secondary);
                        if close_btn.on_hover_text("Close (Esc)").clicked() {
                            close = true;
                        }
                    });
                });
            });

        let dismissed = mr.should_close() || close;

        if do_autofit && !dismissed {
            // Keep the dialog open; `tick` closes it or reruns the action once
            // the search finishes.
            self.auto_fit_from_ui(ctx, action);
            return;
        }
        if let Some(sec) = open_section {
            if let Some(b) = self.builder.as_mut() {
                b.dialog = BuilderDialog::None;
                match sec {
                    Section::Background => b.sec_background = true,
                    Section::Elements => {
                        b.sec_elements = true;
                        // Show the element list so the user can pick what to fix.
                        b.selection = None;
                        b.el_hex = None;
                        b.el_rename_id = None;
                        b.el_rename_buf = None;
                        b.el_rename_focus = false;
                        b.el_rename_error = None;
                        b.el_fit_error = None;
                    }
                    Section::Fonts => b.sec_fonts = true,
                }
            }
            return;
        }
        if dismissed {
            if let Some(b) = self.builder.as_mut() {
                b.dialog = BuilderDialog::None;
            }
        }
    }

    fn show_upload_dialog(&mut self, ctx: &egui::Context) {
        let supported = dawatchface_ble::upload_supported();
        let mut close = false;
        let mut export_instead = false;
        let mut open_bt_settings = false;
        let mut upload_clicked = false;

        let mr = egui::Modal::new(Id::unique("builder_upload"))
            .frame(theme::modal_frame())
            .show(ctx, |ui| {
                ui.set_width(540.0);

                // -- header --------------------------------------------------
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    let (ir, _) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
                    theme::paint_icon(ui.painter(), ir, Icon::Bluetooth, theme::ACCENT);
                    theme::heading(ui, "Upload to watch");
                });
                ui.add_space(2.0);
                ui.add(
                    Label::new(
                        RichText::new("Prepare the watch before uploading.")
                        .font(theme::font(12.5))
                        .color(theme::MUTED),
                    )
                    .wrap(),
                );

                // -- Stage 1: pair & prepare ----------------------------------
                ui.add_space(12.0);
                theme::caption(ui, "BEFORE UPLOAD");
                ui.add_space(2.0);
                checklist_item(ui, 1, "Disconnect the watch from your phone.");
                checklist_item(ui, 2, "Pair the watch with your computer.");
                checklist_item(ui, 3, "Click Upload to watch.");

                // -- capability notice ----------------------------------------
                ui.add_space(10.0);
                if !supported {
                    egui::Frame::new()
                        .fill(theme::DANGER_SOFT)
                        .stroke(Stroke::new(1.0, theme::DANGER))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::same(12))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal_top(|ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                let (ir, _) =
                                    ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
                                theme::paint_icon(ui.painter(), ir, Icon::Warning, theme::DANGER);
                                ui.vertical(|ui| {
                                    ui.set_min_width(ui.available_width());
                                    ui.add(
                                        Label::new(
                                            RichText::new(
                                                "Bluetooth upload is not available in this build.",
                                            )
                                            .font(theme::font_w(12.5, Weight::Medium))
                                            .color(theme::TEXT),
                                        )
                                        .wrap(),
                                    );
                                });
                            });
                        });
                    ui.add_space(10.0);
                }

                // -- upload button --------------------------------------------
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let send = ui
                        .add_enabled_ui(supported, |ui| {
                            theme::button(ui, Some(Icon::Upload), "Upload to watch", BtnKind::Primary)
                        })
                        .inner;
                    let send = if supported {
                        send.on_hover_text(
                            "Run the encoder and validator, then send the exact validated pack to the watch",
                        )
                    } else {
                        send.on_disabled_hover_text(
                            "Bluetooth upload is not available in this build.",
                        )
                    };
                    if send.clicked() && supported {
                        upload_clicked = true;
                    }
                });

                // -- actions ---------------------------------------------------
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        if theme::button(ui, None, "Close", BtnKind::Secondary)
                            .on_hover_text("Close (Esc)")
                            .clicked()
                        {
                            close = true;
                        }
                        let export_kind = if supported {
                            BtnKind::Secondary
                        } else {
                            BtnKind::Primary
                        };
                        if theme::button(ui, Some(Icon::Export), "Export instead", export_kind)
                            .on_hover_text("Close this dialog and export the .bin")
                            .clicked()
                        {
                            export_instead = true;
                        }
                        if theme::button(ui, Some(Icon::Bluetooth), "Open Bluetooth settings", BtnKind::Secondary)
                            .on_hover_text("Open your computer's Bluetooth settings")
                            .clicked()
                        {
                            open_bt_settings = true;
                        }
                    });
                });
            });

        let dismissed = mr.should_close() || close;
        if dismissed {
            if let Some(b) = self.builder.as_mut() {
                b.dialog = BuilderDialog::None;
            }
        }
        if open_bt_settings {
            crate::platform::open_bluetooth_settings();
        }
        if export_instead {
            if let Some(b) = self.builder.as_mut() {
                b.dialog = BuilderDialog::None;
            }
            self.run_action(ctx, ActionKind::Export);
            return;
        }
        if upload_clicked {
            log::info!("upload requested");
        }
    }
}

/// One numbered step of the pairing checklist.
fn checklist_item(ui: &mut Ui, n: u32, text: &str) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
        let painter = ui.painter();
        painter.circle_filled(rect.center(), 10.5, theme::ACCENT_SOFT);
        painter.circle_stroke(rect.center(), 10.5, Stroke::new(1.0, theme::ACCENT));
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            n.to_string(),
            theme::font_w(11.5, Weight::Bold),
            theme::ACCENT,
        );
        ui.add(
            Label::new(
                RichText::new(text)
                    .font(theme::font(12.5))
                    .color(theme::TEXT),
            )
            .wrap(),
        );
    });
    ui.add_space(2.0);
}
