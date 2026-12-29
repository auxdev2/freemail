//! freemail: a native mail client in Rust, shaped like Gmail.
//!
//! Milestone 1 draws the window from a demo mailbox so the layout can be
//! judged before any account is connected. The IMAP layer plugs into the same
//! `Message` shape.

mod model;
mod theme;

use eframe::egui;
use model::{demo_mailbox, Folder, Message};

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 760.0])
            .with_min_inner_size([920.0, 560.0])
            .with_title("Freemail"),
        ..Default::default()
    };
    eframe::run_native(
        "freemail",
        options,
        Box::new(|cc| Ok(Box::new(MailApp::new(cc)))),
    )
}

struct MailApp {
    messages: Vec<Message>,
    folder: Folder,
    selected: Option<usize>,
    query: String,
}

impl MailApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::light());
        cc.egui_ctx.all_styles_mut(|style| {
            style.spacing.item_spacing = egui::vec2(6.0, 6.0);
            style.visuals.panel_fill = theme::WHITE;
            style.visuals.window_fill = theme::WHITE;
            style.visuals.override_text_color = Some(theme::TEXT);
        });

        let messages = demo_mailbox();
        let selected = messages
            .iter()
            .position(|message| message.folder == Folder::Inbox);
        Self {
            messages,
            folder: Folder::Inbox,
            selected,
            query: String::new(),
        }
    }

    fn visible(&self) -> Vec<usize> {
        model::filter(&self.messages, self.folder, &self.query)
    }

    fn count(&self, folder: Folder) -> usize {
        self.messages
            .iter()
            .filter(|message| match folder {
                Folder::Starred => message.starred,
                folder => message.folder == folder,
            })
            .count()
    }

    fn unread(&self, folder: Folder) -> usize {
        self.messages
            .iter()
            .filter(|message| message.folder == folder && message.unread)
            .count()
    }
}

impl eframe::App for MailApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.top_bar(ui);
        self.folder_panel(ui);
        self.reader_panel(ui);
        self.message_list(ui);
    }
}

impl MailApp {
    fn top_bar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("top")
            .frame(
                egui::Frame::new()
                    .fill(theme::WHITE)
                    .inner_margin(egui::Margin::symmetric(18, 12)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("Freemail")
                            .size(22.0)
                            .strong()
                            .color(theme::TEXT),
                    );
                    ui.add_space(24.0);

                    egui::Frame::new()
                        .fill(theme::SEARCH)
                        .corner_radius(20)
                        .inner_margin(egui::Margin::symmetric(16, 8))
                        .show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut self.query)
                                    .hint_text("Search mail")
                                    .desired_width(460.0)
                                    .frame(egui::Frame::NONE)
                                    .text_color(theme::TEXT),
                            );
                        });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (rect, _) =
                            ui.allocate_exact_size(egui::vec2(34.0, 34.0), egui::Sense::hover());
                        ui.painter().circle_filled(rect.center(), 17.0, theme::BLUE);
                        ui.painter().text(
                            rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "Y",
                            egui::FontId::proportional(15.0),
                            theme::WHITE,
                        );
                    });
                });
            });

        egui::Panel::top("rule")
            .exact_size(1.0)
            .frame(egui::Frame::new().fill(theme::BORDER))
            .show(ui, |_ui| {});
    }

    fn folder_panel(&mut self, ui: &mut egui::Ui) {
        egui::Panel::left("folders")
            .resizable(false)
            .exact_size(232.0)
            .frame(
                egui::Frame::new()
                    .fill(theme::PANEL)
                    .inner_margin(egui::Margin::symmetric(12, 16)),
            )
            .show(ui, |ui| {
                let compose = egui::Button::new(
                    egui::RichText::new("Compose")
                        .size(14.0)
                        .strong()
                        .color(theme::WHITE),
                )
                .fill(theme::BLUE)
                .corner_radius(18)
                .min_size(egui::vec2(ui.available_width(), 44.0));
                ui.add(compose);
                ui.add_space(14.0);

                for folder in Folder::ALL {
                    let selected = self.folder == folder;
                    let response = folder_row(
                        ui,
                        folder.icon(),
                        folder.name(),
                        self.count(folder),
                        self.unread(folder),
                        selected,
                    );
                    if response.clicked() {
                        self.folder = folder;
                        self.selected = None;
                    }
                }

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.label(
                        egui::RichText::new("demo mailbox")
                            .size(11.0)
                            .color(theme::MUTED),
                    );
                });
            });
    }

    fn reader_panel(&mut self, ui: &mut egui::Ui) {
        egui::Panel::right("reader")
            .resizable(true)
            .default_size(440.0)
            .min_size(320.0)
            .frame(
                egui::Frame::new()
                    .fill(theme::WHITE)
                    .inner_margin(egui::Margin::symmetric(22, 20)),
            )
            .show(ui, |ui| {
                let Some(index) = self.selected else {
                    ui.centered_and_justified(|ui| {
                        ui.label(
                            egui::RichText::new("Select a message to read it")
                                .size(13.0)
                                .color(theme::MUTED),
                        );
                    });
                    return;
                };
                let message = self.messages[index].clone();

                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(&message.subject)
                            .size(19.0)
                            .strong()
                            .color(theme::TEXT),
                    );
                });
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(format!("{} · {}", message.sender, message.email))
                        .size(12.5)
                        .color(theme::MUTED),
                );
                ui.add_space(14.0);
                ui.separator();
                ui.add_space(10.0);

                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(&message.body)
                                    .size(13.5)
                                    .color(theme::TEXT),
                            )
                            .wrap(),
                        );
                    });
            });
    }

    fn message_list(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(theme::WHITE)
                    .inner_margin(egui::Margin::symmetric(10, 10)),
            )
            .show(ui, |ui| {
                let visible = self.visible();
                if visible.is_empty() {
                    ui.centered_and_justified(|ui| {
                        ui.label(
                            egui::RichText::new("Nothing here")
                                .size(13.0)
                                .color(theme::MUTED),
                        );
                    });
                    return;
                }

                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for index in visible {
                            let selected = self.selected == Some(index);
                            let message = self.messages[index].clone();
                            if message_row(ui, &message, selected).clicked() {
                                self.selected = Some(index);
                                self.messages[index].unread = false;
                            }
                            ui.add_space(2.0);
                        }
                    });
            });
    }
}

fn folder_row(
    ui: &mut egui::Ui,
    _icon: &str,
    name: &str,
    count: usize,
    unread: usize,
    selected: bool,
) -> egui::Response {
    let fill = if selected {
        theme::SELECTED
    } else {
        egui::Color32::TRANSPARENT
    };
    let response = egui::Frame::new()
        .fill(fill)
        .corner_radius(18)
        .inner_margin(egui::Margin::symmetric(16, 9))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let label = egui::RichText::new(name).size(13.5).color(theme::TEXT);
                ui.label(if selected { label.strong() } else { label });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if unread > 0 {
                        ui.label(
                            egui::RichText::new(unread.to_string())
                                .size(12.0)
                                .strong()
                                .color(theme::BLUE),
                        );
                    } else if count > 0 {
                        ui.label(
                            egui::RichText::new(count.to_string())
                                .size(12.0)
                                .color(theme::MUTED),
                        );
                    }
                });
            });
        })
        .response;
    response.interact(egui::Sense::click())
}

fn message_row(ui: &mut egui::Ui, message: &Message, selected: bool) -> egui::Response {
    let fill = if selected {
        theme::SELECTED
    } else {
        theme::WHITE
    };
    let response = egui::Frame::new()
        .fill(fill)
        .corner_radius(14)
        .inner_margin(egui::Margin::symmetric(14, 11))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                avatar(ui, &message.initial(), theme::avatar_color(&message.sender));
                ui.add_space(8.0);
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        let sender = egui::RichText::new(&message.sender)
                            .size(13.5)
                            .color(theme::TEXT);
                        ui.label(if message.unread {
                            sender.strong()
                        } else {
                            sender
                        });
                        if message.starred {
                            ui.label(egui::RichText::new("\u{2605}").size(12.0).color(theme::MUTED));
                        }
                        ui.with_layout(
                            egui::Layout::right_to_left(egui::Align::Center),
                            |ui| {
                                ui.label(
                                    egui::RichText::new(&message.time)
                                        .size(11.5)
                                        .color(theme::MUTED),
                                );
                            },
                        );
                    });
                    let subject = egui::RichText::new(&message.subject)
                        .size(13.0)
                        .color(theme::TEXT);
                    let subject = if message.unread {
                        subject.strong()
                    } else {
                        subject
                    };
                    ui.add(egui::Label::new(subject).truncate());
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(&message.preview)
                                .size(12.0)
                                .color(theme::MUTED),
                        )
                        .truncate(),
                    );
                });
            });
        })
        .response;
    response.interact(egui::Sense::click())
}

fn avatar(ui: &mut egui::Ui, letter: &str, color: egui::Color32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(38.0, 38.0), egui::Sense::hover());
    ui.painter().circle_filled(rect.center(), 19.0, color);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        letter,
        egui::FontId::proportional(15.0),
        theme::WHITE,
    );
}
