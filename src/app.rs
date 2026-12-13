use std::path::{Path, PathBuf};
use std::time::Instant;

use chrono::{Datelike, NaiveDate, Weekday};
use eframe::egui;
use egui::{Color32, FontFamily, FontId, Margin, RichText, Rounding, Stroke, TextStyle};

use crate::crypto::Vault;
use crate::i18n::{self, Key};
use crate::model::{self, Entry, Language, Theme};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Calendar,
    Emergency,
    Journal,
    Settings,
}

struct Breath {
    started: Instant,
}

#[derive(Clone, Copy)]
struct Colors {
    accent: Color32,
    muted: Color32,
    danger: Color32,
    panel: Color32,
    card: Color32,
    field: Color32,
}

fn colors_for(theme: Theme) -> Colors {
    match theme {
        Theme::Dark => Colors {
            accent: Color32::from_rgb(0xD8, 0xB4, 0x5A),
            muted: Color32::from_rgb(0x8C, 0x91, 0x9E),
            danger: Color32::from_rgb(0xE0, 0x6C, 0x6C),
            panel: Color32::from_rgb(0x12, 0x14, 0x1A),
            card: Color32::from_rgb(0x1B, 0x1E, 0x27),
            field: Color32::from_rgb(0x0E, 0x10, 0x15),
        },
        Theme::Light => Colors {
            accent: Color32::from_rgb(0x7A, 0x5C, 0x1E),
            muted: Color32::from_rgb(0x64, 0x68, 0x70),
            danger: Color32::from_rgb(0xA3, 0x3B, 0x35),
            panel: Color32::from_rgb(0xE3, 0xE5, 0xE8),
            card: Color32::from_rgb(0xF1, 0xF3, 0xF5),
            field: Color32::from_rgb(0xFA, 0xFB, 0xFC),
        },
    }
}

pub struct SvetilnikApp {
    vault: Option<Vault>,
    data_path: PathBuf,
    password: String,
    password2: String,
    error: String,
    tab: Tab,
    view_year: i32,
    view_month: u32,
    selected_day: Option<NaiveDate>,
    trigger_input: String,
    note_input: String,
    quote_idx: usize,
    breath: Option<Breath>,
    old_pw: String,
    new_pw: String,
    new_pw2: String,
    password_msg: String,
    wipe_msg: String,
    wipe_confirm: String,
    focus_password: bool,
    victory_at: Option<Instant>,
    ui_language: Language,
}

impl SvetilnikApp {
    pub fn new(cc: &eframe::CreationContext<'_>, custom_path: Option<PathBuf>) -> Self {
        install_fonts(&cc.egui_ctx);
        let today = model::today();
        let path = custom_path.unwrap_or_else(data_path);
        let ui_language = read_language(&path).unwrap_or_default();
        Self {
            vault: None,
            data_path: path,
            password: String::new(),
            password2: String::new(),
            error: String::new(),
            tab: Tab::Calendar,
            view_year: today.year(),
            view_month: today.month(),
            selected_day: None,
            trigger_input: String::new(),
            note_input: String::new(),
            quote_idx: 0,
            breath: None,
            old_pw: String::new(),
            new_pw: String::new(),
            new_pw2: String::new(),
            password_msg: String::new(),
            wipe_msg: String::new(),
            wipe_confirm: String::new(),
            focus_password: true,
            victory_at: None,
            ui_language,
        }
    }

    fn lang(&self) -> Language {
        self.vault
            .as_ref()
            .map(|v| v.data.language)
            .unwrap_or(self.ui_language)
    }

    fn set_language(&mut self, lang: Language) {
        self.ui_language = lang;
        let res = if let Some(v) = self.vault.as_mut() {
            v.data.language = lang;
            v.save()
        } else {
            Ok(())
        };
        if let Err(e) = res {
            self.error = format!("{e:#}");
        }
        write_language(&self.data_path, lang);
        self.password_msg.clear();
        self.wipe_msg.clear();
    }

    fn colors(&self) -> Colors {
        colors_for(
            self.vault
                .as_ref()
                .map(|v| v.data.theme)
                .unwrap_or(Theme::Dark),
        )
    }

    fn apply_theme(&self, ctx: &egui::Context) {
        let theme = self
            .vault
            .as_ref()
            .map(|v| v.data.theme)
            .unwrap_or(Theme::Dark);
        let c = colors_for(theme);
        let mut style = (*ctx.style()).clone();

        style.text_styles = [
            (
                TextStyle::Heading,
                FontId::new(28.0, FontFamily::Proportional),
            ),
            (TextStyle::Body, FontId::new(18.0, FontFamily::Proportional)),
            (
                TextStyle::Monospace,
                FontId::new(16.0, FontFamily::Monospace),
            ),
            (
                TextStyle::Button,
                FontId::new(18.0, FontFamily::Proportional),
            ),
            (TextStyle::Small, FontId::new(14.0, FontFamily::Proportional)),
        ]
        .into();
        style.spacing.item_spacing = egui::vec2(12.0, 10.0);
        style.spacing.button_padding = egui::vec2(16.0, 8.0);
        style.spacing.interact_size = egui::vec2(46.0, 34.0);
        style.spacing.menu_margin = Margin::same(8.0);

        let mut v = match theme {
            Theme::Dark => egui::Visuals::dark(),
            Theme::Light => egui::Visuals::light(),
        };
        v.panel_fill = c.panel;
        v.window_fill = c.card;
        v.faint_bg_color = c.card;
        v.extreme_bg_color = c.field;
        let light = theme == Theme::Light;
        v.selection.bg_fill = if light {
            mix(c.card, c.accent, 0.16)
        } else {
            c.accent.gamma_multiply(0.35)
        };
        v.selection.stroke = Stroke::new(1.0_f32, c.accent);
        v.hyperlink_color = c.accent;
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, c.muted.gamma_multiply(0.25));
        if light {
            v.widgets.inactive.weak_bg_fill = mix(c.card, c.muted, 0.08);
            v.widgets.inactive.bg_fill = mix(c.card, c.muted, 0.08);
            v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, mix(c.card, c.muted, 0.35));
            v.widgets.hovered.weak_bg_fill = mix(c.card, c.muted, 0.14);
            v.widgets.hovered.bg_fill = mix(c.card, c.muted, 0.14);
            v.widgets.active.weak_bg_fill = mix(c.card, c.accent, 0.18);
            v.widgets.active.bg_fill = mix(c.card, c.accent, 0.18);
        }
        v.widgets.inactive.rounding = Rounding::same(8.0);
        v.widgets.hovered.rounding = Rounding::same(8.0);
        v.widgets.active.rounding = Rounding::same(8.0);
        v.widgets.open.rounding = Rounding::same(8.0);
        v.window_rounding = Rounding::same(14.0);
        v.menu_rounding = Rounding::same(10.0);
        let text_color = match theme {
            Theme::Dark => Color32::from_rgb(0xE9, 0xE5, 0xDB),
            Theme::Light => Color32::from_rgb(0x20, 0x23, 0x29),
        };
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, text_color);
        v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, text_color);
        v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, text_color);
        v.widgets.active.fg_stroke = Stroke::new(1.0_f32, text_color);
        v.widgets.open.fg_stroke = Stroke::new(1.0_f32, text_color);

        style.visuals = v;
        ctx.set_style(style);
    }

    fn unlock_ui(&mut self, ctx: &egui::Context) {
        let c = self.colors();
        let lang = self.lang();
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(42.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("СВЕТИЛЬНИК").size(46.0).strong().color(c.accent));
                ui.label(
                    RichText::new(i18n::t(lang, Key::Tagline))
                        .size(18.0)
                        .italics()
                        .color(c.muted),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(i18n::t(lang, Key::UnlockIntro))
                        .size(15.0)
                        .color(c.muted),
                );
            });
            ui.add_space(26.0);
            ui.vertical_centered(|ui| {
                egui::Frame::none()
                    .fill(c.card)
                    .rounding(Rounding::same(18.0))
                    .inner_margin(Margin::same(28.0))
                    .stroke(Stroke::new(1.0_f32, c.muted.gamma_multiply(0.25)))
                    .show(ui, |ui| {
                        ui.set_width(420.0);
                        if self.data_path.exists() {
                            ui.label(
                                RichText::new(i18n::t(lang, Key::LoginTitle))
                                    .size(24.0)
                                    .strong(),
                            );
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(i18n::t(lang, Key::LoginHint))
                                    .size(15.0)
                                    .color(c.muted),
                            );
                            ui.add_space(14.0);
                            let resp = ui.add_sized(
                                [420.0, 44.0],
                                egui::TextEdit::singleline(&mut self.password)
                                    .password(true)
                                    .margin(egui::Margin::symmetric(12.0, 11.0))
                                    .hint_text(hint_text(i18n::t(lang, Key::Password), c)),
                            );
                            if self.focus_password {
                                resp.request_focus();
                                self.focus_password = false;
                            }
                            ui.add_space(12.0);
                            if ui
                                .add_sized(
                                    [420.0, 46.0],
                                    egui::Button::new(
                                        RichText::new(i18n::t(lang, Key::Open)).size(19.0),
                                    ),
                                )
                                .clicked()
                            {
                                self.try_unlock();
                            }
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(i18n::t(lang, Key::EnterOpen))
                                    .size(13.0)
                                    .color(c.muted),
                            );
                        } else {
                            ui.label(
                                RichText::new(i18n::t(lang, Key::FirstRun))
                                    .size(24.0)
                                    .strong(),
                            );
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(i18n::t(lang, Key::FirstRunHint))
                                    .size(15.0)
                                    .color(c.muted),
                            );
                            ui.add_space(14.0);
                            let resp = ui.add_sized(
                                [420.0, 44.0],
                                egui::TextEdit::singleline(&mut self.password)
                                    .password(true)
                                    .margin(egui::Margin::symmetric(12.0, 11.0))
                                    .hint_text(hint_text(
                                        i18n::t(lang, Key::NewPassword),
                                        c,
                                    )),
                            );
                            if self.focus_password {
                                resp.request_focus();
                                self.focus_password = false;
                            }
                            ui.add_space(8.0);
                            ui.add_sized(
                                [420.0, 44.0],
                                egui::TextEdit::singleline(&mut self.password2)
                                    .password(true)
                                    .margin(egui::Margin::symmetric(12.0, 11.0))
                                    .hint_text(hint_text(
                                        i18n::t(lang, Key::RepeatPassword),
                                        c,
                                    )),
                            );
                            ui.add_space(12.0);
                            if ui
                                .add_sized(
                                    [420.0, 46.0],
                                    egui::Button::new(
                                        RichText::new(i18n::t(lang, Key::CreateVault)).size(19.0),
                                    ),
                                )
                                .clicked()
                            {
                                self.try_create();
                            }
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(i18n::t(lang, Key::EnterCreate))
                                    .size(13.0)
                                    .color(c.muted),
                            );
                        }
                        if !self.error.is_empty() {
                            ui.add_space(10.0);
                            ui.colored_label(c.danger, RichText::new(&self.error).size(15.0));
                        }
                    });
            });
        });
    }

    fn main_ui(&mut self, ctx: &egui::Context) {
        let c = self.colors();
        let lang = self.lang();
        let mut nav_to: Option<Tab> = None;
        let mut do_lock = false;
        egui::SidePanel::left("nav")
            .exact_width(220.0)
            .resizable(false)
            .frame(
                egui::Frame::none()
                    .fill(c.card)
                    .inner_margin(Margin::same(16.0)),
            )
            .show(ctx, |ui| {
                ui.label(
                    RichText::new("СВЕТИЛЬНИК")
                        .size(19.0)
                        .strong()
                        .color(c.accent),
                );
                ui.add_space(18.0);
                let tabs = [
                    (
                        Tab::Calendar,
                        i18n::t(lang, Key::TabCalendar),
                        "Ctrl+1",
                    ),
                    (
                        Tab::Emergency,
                        i18n::t(lang, Key::TabEmergency),
                        i18n::t(lang, Key::HintCtrl2),
                    ),
                    (
                        Tab::Journal,
                        i18n::t(lang, Key::TabJournal),
                        "Ctrl+3",
                    ),
                    (
                        Tab::Settings,
                        i18n::t(lang, Key::TabSettings),
                        "Ctrl+4",
                    ),
                ];
                for (tab, name, hint) in tabs {
                    let selected = self.tab == tab;
                    let fill = if selected {
                        mix(c.card, c.accent, 0.16)
                    } else {
                        Color32::TRANSPARENT
                    };
                    let mut text = RichText::new(name).size(17.0);
                    if selected {
                        text = text.color(c.accent);
                    }
                    let resp = ui.add(
                        egui::Button::new(text)
                            .fill(fill)
                            .min_size(egui::vec2(188.0, 42.0)),
                    );
                    if resp.clicked() {
                        nav_to = Some(tab);
                    }
                    resp.on_hover_text(hint);
                    ui.add_space(6.0);
                }
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(i18n::t(lang, Key::Lock)).size(15.0),
                            )
                            .min_size(egui::vec2(188.0, 34.0)),
                        )
                        .clicked()
                    {
                        do_lock = true;
                    }
                    ui.add_space(10.0);
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(i18n::t(lang, Key::Struggling))
                                    .size(16.0)
                                    .color(c.panel),
                            )
                            .fill(c.accent)
                            .min_size(egui::vec2(188.0, 46.0)),
                        )
                        .clicked()
                    {
                        nav_to = Some(Tab::Emergency);
                    }
                });
            });
        if let Some(tab) = nav_to {
            self.tab = tab;
        }
        if do_lock {
            self.lock();
        }

        if self.vault.is_none() {
            return;
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            if !self.error.is_empty() {
                ui.horizontal(|ui| {
                    ui.colored_label(c.danger, RichText::new(&self.error).size(15.0));
                    if ui
                        .small_button(RichText::new(i18n::t(lang, Key::Hide)))
                        .clicked()
                    {
                        self.error.clear();
                    }
                });
                ui.add_space(4.0);
            }
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| match self.tab {
                    Tab::Calendar => self.calendar_ui(ui),
                    Tab::Emergency => self.emergency_ui(ui),
                    Tab::Journal => self.journal_ui(ui),
                    Tab::Settings => self.settings_ui(ui),
                });
        });
    }

    fn calendar_ui(&mut self, ui: &mut egui::Ui) {
        let c = self.colors();
        let lang = self.lang();
        let today = model::today();
        let mut year = self.view_year;
        let mut month = self.view_month;
        let mut changed = false;
        let mut clicked: Option<NaiveDate> = None;
        let selected = self.selected_day;

        let block_w: f32 = 760.0;
        let pad = ((ui.available_width() - block_w) / 2.0).max(0.0);

        ui.horizontal(|ui| {
            ui.add_space(pad);
            ui.vertical(|ui| {
                ui.set_width(block_w);

                let (streak, best, wins) = self.vault.as_ref().map_or((0, 0, 0), |v| {
                    (
                        v.data.current_streak(),
                        v.data.best_streak(),
                        v.data.victories,
                    )
                });
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(streak.to_string())
                            .size(54.0)
                            .strong()
                            .color(c.accent),
                    );
                    ui.add_space(2.0);
                    ui.vertical(|ui| {
                        ui.add_space(10.0);
                        ui.label(
                            RichText::new(i18n::t(lang, Key::StatDaysLower)).size(17.0),
                        );
                        ui.label(
                            RichText::new(format!(
                                "{}: {} · {}: {}",
                                i18n::t(lang, Key::StatBest),
                                best,
                                i18n::t(lang, Key::StatVictories),
                                wins
                            ))
                            .size(13.0)
                            .color(c.muted),
                        );
                    });
                });
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    ui.allocate_ui_with_layout(
                        egui::vec2(160.0, 40.0),
                        egui::Layout::top_down(egui::Align::Center),
                        |ui| {
                            if ui
                                .add(
                                    egui::Button::new(RichText::new("<").size(20.0))
                                        .min_size(egui::vec2(40.0, 36.0)),
                                )
                                .clicked()
                            {
                                shift_month(&mut year, &mut month, -1);
                                changed = true;
                            }
                        },
                    );
                    ui.allocate_ui_with_layout(
                        egui::vec2(440.0, 40.0),
                        egui::Layout::top_down(egui::Align::Center),
                        |ui| {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(i18n::month_title(lang, month, year))
                                        .size(26.0)
                                        .strong()
                                        .color(c.accent),
                                )
                                .wrap(false),
                            );
                        },
                    );
                    ui.allocate_ui_with_layout(
                        egui::vec2(160.0, 40.0),
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| {
                            if ui
                                .button(RichText::new(i18n::t(lang, Key::Today)).size(15.0))
                                .clicked()
                            {
                                year = today.year();
                                month = today.month();
                                changed = true;
                            }
                            if ui
                                .add(
                                    egui::Button::new(RichText::new(">").size(20.0))
                                        .min_size(egui::vec2(40.0, 36.0)),
                                )
                                .clicked()
                            {
                                shift_month(&mut year, &mut month, 1);
                                changed = true;
                            }
                        },
                    );
                });

                let days = days_in_month(year, month);
                let offset = NaiveDate::from_ymd_opt(year, month, 1)
                    .map(|d| d.weekday().num_days_from_monday())
                    .unwrap_or(0);
                let relapses: Vec<bool> = if let Some(v) = &self.vault {
                    (1..=days)
                        .map(|d| {
                            NaiveDate::from_ymd_opt(year, month, d)
                                .and_then(|date| v.data.entry(date))
                                .is_some()
                        })
                        .collect()
                } else {
                    vec![false; days as usize]
                };

                let grid_width: f32 = 7.0 * 62.0 + 6.0 * 8.0;
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.add_space((block_w - grid_width) / 2.0);
                    egui::Grid::new("calendar_grid")
                        .num_columns(7)
                        .spacing([8.0, 4.0])
                        .show(ui, |ui| {
                            for wd in [
                                Weekday::Mon,
                                Weekday::Tue,
                                Weekday::Wed,
                                Weekday::Thu,
                                Weekday::Fri,
                                Weekday::Sat,
                                Weekday::Sun,
                            ] {
                                ui.add_sized(
                                    [62.0, 18.0],
                                    egui::Label::new(
                                        RichText::new(i18n::weekday_short(lang, wd))
                                            .size(13.0)
                                            .strong()
                                            .color(c.muted),
                                    ),
                                );
                            }
                            ui.end_row();
                            let mut col: u32 = 0;
                            for _ in 0..offset {
                                ui.allocate_exact_size(
                                    egui::vec2(62.0, 46.0),
                                    egui::Sense::hover(),
                                );
                                col += 1;
                            }
                            for day in 1..=days {
                                let date = NaiveDate::from_ymd_opt(year, month, day).unwrap();
                                let is_relapse =
                                    relapses.get((day - 1) as usize).copied().unwrap_or(false);
                                let future = date > today;
                                let sense = if future {
                                    egui::Sense::hover()
                                } else {
                                    egui::Sense::click()
                                };
                                let (rect, resp) = ui.allocate_exact_size(
                                    egui::vec2(62.0, 46.0),
                                    sense,
                                );
                                let fill = if selected == Some(date) {
                                    mix(c.card, c.accent, 0.25)
                                } else if is_relapse {
                                    mix(c.card, c.danger, 0.18)
                                } else if resp.hovered() && !future {
                                    mix(c.card, c.muted, 0.18)
                                } else {
                                    c.field
                                };
                                let edge = if date == today {
                                    Stroke::new(2.0_f32, c.accent)
                                } else {
                                    Stroke::NONE
                                };
                                ui.painter().rect(rect, Rounding::same(10.0), fill, edge);
                                let color = if future {
                                    c.muted.gamma_multiply(0.45)
                                } else {
                                    ui.visuals().text_color()
                                };
                                ui.painter().text(
                                    rect.center(),
                                    egui::Align2::CENTER_CENTER,
                                    format!("{day}"),
                                    FontId::proportional(17.0),
                                    color,
                                );
                                if is_relapse {
                                    ui.painter().circle_filled(
                                        rect.center_bottom() - egui::vec2(0.0, 8.0),
                                        3.0,
                                        c.danger,
                                    );
                                }
                                if resp.clicked() {
                                    clicked = Some(date);
                                }
                                col += 1;
                                if col % 7 == 0 {
                                    ui.end_row();
                                }
                            }
                            if col % 7 != 0 {
                                ui.end_row();
                            }
                        });
                });
                ui.add_space(4.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new(i18n::t(lang, Key::CalendarLegend))
                            .size(13.0)
                            .color(c.muted),
                    );
                });

                if changed {
                    self.view_year = year;
                    self.view_month = month;
                }
                if let Some(d) = clicked {
                    self.selected_day = Some(d);
                    let e = self.vault.as_ref().and_then(|v| v.data.entry(d)).cloned();
                    self.trigger_input =
                        e.as_ref().map(|x| x.trigger.clone()).unwrap_or_default();
                    self.note_input = e.as_ref().map(|x| x.note.clone()).unwrap_or_default();
                }
            });
        });

        ui.add_space(8.0);
        let card_w: f32 = 720.0;
        let card_pad = ((ui.available_width() - card_w) / 2.0).max(0.0);
        ui.horizontal(|ui| {
            ui.add_space(card_pad);
            ui.vertical(|ui| {
                ui.set_width(card_w);
                self.day_card(ui, c);
            });
        });
    }

    fn day_card(&mut self, ui: &mut egui::Ui, c: Colors) {
        let lang = self.lang();
        let texts = i18n::texts(lang);
        let selected = self.selected_day;
        let entry = selected.and_then(|d| self.vault.as_ref().and_then(|v| v.data.entry(d)).cloned());

        egui::Frame::none()
            .fill(c.card)
            .rounding(Rounding::same(16.0))
            .inner_margin(Margin::same(16.0))
            .stroke(Stroke::new(1.0_f32, c.muted.gamma_multiply(0.25)))
            .show(ui, |ui| {
                ui.set_width(688.0);
                let Some(date) = selected else {
                    ui.vertical_centered(|ui| {
                        ui.label(
                            RichText::new(i18n::t(lang, Key::DayNotSelected))
                                .size(22.0)
                                .strong()
                                .color(c.accent),
                        );
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(i18n::t(lang, Key::DayNotSelectedHint))
                                .size(15.0)
                                .color(c.muted),
                        );
                        ui.add_space(12.0);
                        let (text, source) = texts.quotes[self.quote_idx % texts.quotes.len()];
                        ui.label(RichText::new(format!("«{text}»")).size(16.0).italics());
                        ui.label(
                            RichText::new(format!("— {source}"))
                                .size(13.0)
                                .color(c.accent),
                        );
                    });
                    return;
                };

                let mut clear = false;
                let mut remove = false;
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(date.format("%d.%m.%Y").to_string())
                            .size(22.0)
                            .strong()
                            .color(c.accent),
                    );
                    ui.label(
                        RichText::new(i18n::weekday_full(lang, date.weekday()))
                            .size(14.0)
                            .color(c.muted),
                    );
                    if ui
                        .button(RichText::new(i18n::t(lang, Key::ClearSelection)).size(14.0))
                        .clicked()
                    {
                        clear = true;
                    }
                    if entry.is_some()
                        && ui
                            .button(RichText::new(i18n::t(lang, Key::DeleteMark)).size(14.0))
                            .clicked()
                    {
                        remove = true;
                    }
                });
                if clear {
                    self.selected_day = None;
                    return;
                }
                if remove {
                    self.remove_relapse(date);
                    return;
                }

                match &entry {
                    Some(e) => {
                        ui.add_space(2.0);
                        ui.label(
                            RichText::new(if e.trigger.trim().is_empty() && e.note.trim().is_empty() {
                                i18n::t(lang, Key::RelapseMarkedNoDetails)
                            } else {
                                i18n::t(lang, Key::RelapseMarked)
                            })
                            .size(15.0)
                            .color(c.danger),
                        );
                        if !e.trigger.trim().is_empty() {
                            ui.label(
                                RichText::new(format!(
                                    "{} {}",
                                    i18n::t(lang, Key::TriggerPrefix),
                                    e.trigger
                                ))
                                .size(15.0),
                            );
                        }
                        if !e.note.trim().is_empty() {
                            ui.label(
                                RichText::new(format!(
                                    "{} {}",
                                    i18n::t(lang, Key::NotePrefix),
                                    e.note
                                ))
                                .size(15.0),
                            );
                        }
                    }
                    None => {
                        ui.add_space(2.0);
                        ui.label(
                            RichText::new(i18n::t(lang, Key::CleanDay))
                                .size(15.0)
                                .italics()
                                .color(c.muted),
                        );
                    }
                }

                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    for tag in texts.triggers {
                        let on = self.trigger_input == *tag;
                        if ui
                            .selectable_label(on, RichText::new(*tag).size(14.0))
                            .clicked()
                        {
                            self.trigger_input = (*tag).to_string();
                        }
                    }
                });
                ui.add_space(6.0);
                let field_w = (ui.available_width() - 12.0) / 2.0;
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(field_w);
                        ui.label(
                            RichText::new(i18n::t(lang, Key::TriggerLabel))
                                .size(14.0)
                                .strong(),
                        );
                        ui.add(
                            egui::TextEdit::singleline(&mut self.trigger_input)
                                .desired_width(f32::INFINITY)
                                .margin(egui::Margin::symmetric(12.0, 8.0))
                                .hint_text(hint_text(i18n::t(lang, Key::TriggerHint), c)),
                        );
                    });
                    ui.vertical(|ui| {
                        ui.set_width(field_w);
                        ui.label(
                            RichText::new(i18n::t(lang, Key::NoteLabel))
                                .size(14.0)
                                .strong(),
                        );
                        ui.add(
                            egui::TextEdit::multiline(&mut self.note_input)
                                .desired_width(f32::INFINITY)
                                .desired_rows(2),
                        );
                    });
                });
                ui.add_space(8.0);
                let width = ui.available_width();
                if ui
                    .add_sized(
                        [width, 40.0],
                        egui::Button::new(
                            RichText::new(i18n::t(lang, Key::MarkButton)).size(16.0),
                        )
                        .fill(c.danger.gamma_multiply(0.18)),
                    )
                    .clicked()
                {
                    self.mark_relapse(date);
                }
            });
    }

    fn emergency_ui(&mut self, ui: &mut egui::Ui) {
        let c = self.colors();
        let lang = self.lang();
        let texts = i18n::texts(lang);
        ui.horizontal(|ui| {
            ui.heading(i18n::t(lang, Key::EmergencyTitle));
            ui.add_space(8.0);
            ui.label(
                RichText::new(i18n::t(lang, Key::EmergencySubtitle))
                    .size(16.0)
                    .italics()
                    .color(c.muted),
            );
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if ui
                .add(
                    egui::Button::new(RichText::new(i18n::t(lang, Key::BreathButton)).size(17.0))
                        .min_size(egui::vec2(180.0, 42.0)),
                )
                .clicked()
            {
                self.breath = Some(Breath {
                    started: Instant::now(),
                });
            }
            if ui
                .add(
                    egui::Button::new(RichText::new(i18n::t(lang, Key::OtherQuote)).size(17.0))
                        .min_size(egui::vec2(210.0, 42.0)),
                )
                .clicked()
            {
                self.quote_idx = (self.quote_idx + 1) % texts.quotes.len();
            }
            if ui
                .add(
                    egui::Button::new(RichText::new(i18n::t(lang, Key::ICoped)).size(17.0))
                        .min_size(egui::vec2(160.0, 42.0))
                        .fill(c.accent.gamma_multiply(0.22)),
                )
                .clicked()
            {
                self.victory();
            }
            if self.breath.is_some()
                && ui
                    .add(
                        egui::Button::new(RichText::new(i18n::t(lang, Key::Stop)).size(15.0))
                            .min_size(egui::vec2(70.0, 42.0)),
                    )
                    .clicked()
            {
                self.breath = None;
            }
        });

        let mut clear_victory = false;
        if let Some(t) = self.victory_at {
            if t.elapsed() < std::time::Duration::from_secs(4) {
                if let Some(v) = &self.vault {
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(
                            i18n::t(lang, Key::VictoryToast)
                                .replace("{n}", &v.data.victories.to_string()),
                        )
                        .size(16.0)
                        .strong()
                        .color(c.accent),
                    );
                }
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_millis(200));
            } else {
                clear_victory = true;
            }
        }
        if clear_victory {
            self.victory_at = None;
        }

        let mut stop = false;
        if let Some(b) = &self.breath {
            let elapsed = b.started.elapsed().as_secs();
            if elapsed >= 38 {
                stop = true;
            } else {
                let pos = elapsed % 19;
                let (label, left) = if pos < 4 {
                    (i18n::t(lang, Key::BreathIn), 4 - pos)
                } else if pos < 11 {
                    (i18n::t(lang, Key::BreathHold), 11 - pos)
                } else {
                    (i18n::t(lang, Key::BreathOut), 19 - pos)
                };
                ui.add_space(10.0);
                egui::Frame::none()
                    .fill(c.card)
                    .rounding(Rounding::same(14.0))
                    .inner_margin(Margin::same(16.0))
                    .stroke(Stroke::new(1.0_f32, c.accent.gamma_multiply(0.4)))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(label).size(28.0).strong().color(c.accent));
                            ui.label(
                                RichText::new(format!(
                                    "{left} {}",
                                    i18n::t(lang, Key::SecShort)
                                ))
                                .size(22.0)
                                .color(c.muted),
                            );
                        });
                        ui.label(
                            RichText::new(
                                i18n::t(lang, Key::CircleTemplate)
                                    .replace("{n}", &(elapsed / 19 + 1).to_string()),
                            )
                            .size(14.0)
                            .color(c.muted),
                        );
                    });
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_millis(150));
            }
        }
        if stop {
            self.breath = None;
        }

        ui.add_space(8.0);
        ui.columns(2, |cols| {
            {
                let ui = &mut cols[0];
                egui::Frame::none()
                    .fill(c.card)
                    .rounding(Rounding::same(16.0))
                    .inner_margin(Margin::same(18.0))
                    .stroke(Stroke::new(1.0_f32, c.muted.gamma_multiply(0.25)))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        let (text, source) =
                            texts.quotes[self.quote_idx % texts.quotes.len()];
                        ui.label(
                            RichText::new(i18n::t(lang, Key::ScriptureLabel))
                                .size(13.0)
                                .strong()
                                .color(c.muted),
                        );
                        ui.add_space(4.0);
                        ui.label(RichText::new(format!("«{text}»")).size(19.0).italics());
                        ui.label(
                            RichText::new(format!("— {source}")).size(15.0).color(c.accent),
                        );
                    });
                ui.add_space(10.0);
                egui::Frame::none()
                    .fill(c.card)
                    .rounding(Rounding::same(16.0))
                    .inner_margin(Margin::same(18.0))
                    .stroke(Stroke::new(1.0_f32, c.muted.gamma_multiply(0.25)))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            RichText::new(i18n::t(lang, Key::ActionsHeading))
                                .size(20.0)
                                .strong()
                                .color(c.accent),
                        );
                        ui.add_space(2.0);
                        ui.spacing_mut().item_spacing.y = 4.0;
                        for (i, action) in texts.actions.iter().enumerate() {
                            ui.label(RichText::new(format!("{}. {action}", i + 1)).size(15.0));
                        }
                    });
            }
            {
                let ui = &mut cols[1];
                egui::Frame::none()
                    .fill(c.card)
                    .rounding(Rounding::same(16.0))
                    .inner_margin(Margin::same(18.0))
                    .stroke(Stroke::new(1.0_f32, c.muted.gamma_multiply(0.25)))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            RichText::new(i18n::t(lang, Key::PrayerHeading))
                                .size(20.0)
                                .strong()
                                .color(c.accent),
                        );
                        for (title, text) in texts.prayers.iter() {
                            ui.collapsing(*title, |ui| {
                                ui.label(RichText::new(*text).size(16.0));
                            });
                        }
                    });
                ui.add_space(10.0);
                egui::Frame::none()
                    .fill(c.card)
                    .rounding(Rounding::same(16.0))
                    .inner_margin(Margin::same(18.0))
                    .stroke(Stroke::new(1.0_f32, c.muted.gamma_multiply(0.25)))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            RichText::new(i18n::t(lang, Key::GroundingHeading))
                                .size(20.0)
                                .strong()
                                .color(c.accent),
                        );
                        for (title, hint) in texts.grounding.iter() {
                            ui.label(RichText::new(*title).size(16.0).strong());
                            ui.label(RichText::new(*hint).size(15.0).color(c.muted));
                            ui.add_space(2.0);
                        }
                    });
            }
        });
    }

    fn journal_ui(&mut self, ui: &mut egui::Ui) {
        let c = self.colors();
        let lang = self.lang();
        let (started, current, best, total, victories, entries): (
            String,
            i64,
            i64,
            usize,
            u32,
            Vec<(String, Entry)>,
        ) = if let Some(v) = &self.vault {
            (
                v.data.started.clone(),
                v.data.current_streak(),
                v.data.best_streak(),
                v.data.relapses.len(),
                v.data.victories,
                v.data
                    .relapses
                    .iter()
                    .rev()
                    .map(|(k, e)| (k.clone(), e.clone()))
                    .collect(),
            )
        } else {
            (String::new(), 0, 0, 0, 0, Vec::new())
        };

        ui.heading(i18n::t(lang, Key::TabJournal));
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            stat_chip(ui, c, i18n::t(lang, Key::StatDaysLower), current.to_string());
            stat_chip(ui, c, i18n::t(lang, Key::StatBestLower), best.to_string());
            stat_chip(
                ui,
                c,
                i18n::t(lang, Key::StatRelapsesLower),
                total.to_string(),
            );
            stat_chip(
                ui,
                c,
                i18n::t(lang, Key::StatVictoriesLower),
                victories.to_string(),
            );
        });
        ui.add_space(4.0);
        let started_pretty = NaiveDate::parse_from_str(&started, "%Y-%m-%d")
            .map(|d| d.format("%d.%m.%Y").to_string())
            .unwrap_or_else(|_| started.clone());
        ui.label(
            RichText::new(format!(
                "{} {started_pretty}",
                i18n::t(lang, Key::StartedAt)
            ))
            .size(14.0)
            .color(c.muted),
        );
        ui.separator();
        ui.add_space(2.0);
        ui.label(
            RichText::new(i18n::t(lang, Key::Records))
                .size(18.0)
                .strong()
                .color(c.accent),
        );

        if entries.is_empty() {
            ui.label(
                RichText::new(i18n::t(lang, Key::JournalEmpty))
                    .size(18.0)
                    .italics(),
            );
            return;
        }

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (date, e) in entries {
                    egui::Frame::none()
                        .fill(c.card)
                        .rounding(Rounding::same(12.0))
                        .inner_margin(Margin::same(16.0))
                        .stroke(Stroke::new(1.0_f32, c.muted.gamma_multiply(0.25)))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            let pretty = NaiveDate::parse_from_str(&date, "%Y-%m-%d")
                                .map(|d| d.format("%d.%m.%Y").to_string())
                                .unwrap_or_else(|_| date.clone());
                            ui.label(RichText::new(pretty).size(18.0).strong().color(c.accent));
                            if !e.trigger.trim().is_empty() {
                                ui.label(
                                    RichText::new(format!(
                                        "{} {}",
                                        i18n::t(lang, Key::TriggerPrefix),
                                        e.trigger
                                    ))
                                    .size(16.0),
                                );
                            }
                            if !e.note.trim().is_empty() {
                                ui.label(
                                    RichText::new(format!(
                                        "{} {}",
                                        i18n::t(lang, Key::NotePrefix),
                                        e.note
                                    ))
                                    .size(16.0),
                                );
                            }
                        });
                    ui.add_space(8.0);
                }
            });
    }

    fn settings_ui(&mut self, ui: &mut egui::Ui) {
        let c = self.colors();
        let lang = self.lang();
        let theme = self.vault.as_ref().map(|v| v.data.theme).unwrap_or(Theme::Dark);
        ui.heading(i18n::t(lang, Key::TabSettings));
        ui.label(
            RichText::new(i18n::t(lang, Key::EncryptedNote))
                .size(12.0)
                .color(c.muted),
        );
        ui.add_space(6.0);
        ui.columns(2, |cols| {
            {
                let ui = &mut cols[0];
                egui::Frame::none()
                    .fill(c.card)
                    .rounding(Rounding::same(16.0))
                    .inner_margin(Margin::same(18.0))
                    .stroke(Stroke::new(1.0_f32, c.muted.gamma_multiply(0.25)))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            RichText::new(i18n::t(lang, Key::Appearance))
                                .size(20.0)
                                .strong()
                                .color(c.accent),
                        );
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(i18n::t(lang, Key::Theme)).size(16.0));
                            if ui
                                .selectable_label(
                                    theme == Theme::Dark,
                                    RichText::new(i18n::t(lang, Key::Dark)).size(16.0),
                                )
                                .clicked()
                                && theme != Theme::Dark
                            {
                                self.set_theme(Theme::Dark);
                            }
                            if ui
                                .selectable_label(
                                    theme == Theme::Light,
                                    RichText::new(i18n::t(lang, Key::Light)).size(16.0),
                                )
                                .clicked()
                                && theme != Theme::Light
                            {
                                self.set_theme(Theme::Light);
                            }
                        });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(i18n::t(lang, Key::Language)).size(16.0));
                            let mut new_lang = lang;
                            egui::ComboBox::from_id_source("language_select")
                                .selected_text(new_lang.native_name())
                                .width(160.0)
                                .show_ui(ui, |ui| {
                                    for l in Language::ALL {
                                        ui.selectable_value(&mut new_lang, l, l.native_name());
                                    }
                                });
                            if new_lang != lang {
                                self.set_language(new_lang);
                            }
                        });
                    });
                ui.add_space(10.0);
                egui::Frame::none()
                    .fill(c.card)
                    .rounding(Rounding::same(16.0))
                    .inner_margin(Margin::same(18.0))
                    .stroke(Stroke::new(1.0_f32, c.muted.gamma_multiply(0.25)))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            RichText::new(i18n::t(lang, Key::PasswordSection))
                                .size(20.0)
                                .strong()
                                .color(c.accent),
                        );
                        ui.label(
                            RichText::new(i18n::t(lang, Key::PasswordNote))
                                .size(14.0)
                                .color(c.muted),
                        );
                        ui.add_space(6.0);
                        let w = ui.available_width();
                        ui.add_sized(
                            [w, 40.0],
                            egui::TextEdit::singleline(&mut self.old_pw)
                                .password(true)
                                .margin(egui::Margin::symmetric(12.0, 9.0))
                                .hint_text(hint_text(i18n::t(lang, Key::CurrentPassword), c)),
                        );
                        ui.add_space(6.0);
                        ui.add_sized(
                            [w, 40.0],
                            egui::TextEdit::singleline(&mut self.new_pw)
                                .password(true)
                                .margin(egui::Margin::symmetric(12.0, 9.0))
                                .hint_text(hint_text(i18n::t(lang, Key::NewPassword), c)),
                        );
                        ui.add_space(6.0);
                        ui.add_sized(
                            [w, 40.0],
                            egui::TextEdit::singleline(&mut self.new_pw2)
                                .password(true)
                                .margin(egui::Margin::symmetric(12.0, 9.0))
                                .hint_text(hint_text(i18n::t(lang, Key::RepeatNewPassword), c)),
                        );
                        ui.add_space(8.0);
                        if ui
                            .add_sized(
                                [w, 40.0],
                                egui::Button::new(
                                    RichText::new(i18n::t(lang, Key::ChangePassword)).size(16.0),
                                ),
                            )
                            .clicked()
                        {
                            self.change_password();
                        }
                        if !self.password_msg.is_empty() {
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(&self.password_msg).size(14.0).color(c.accent),
                            );
                        }
                    });
            }
            {
                let ui = &mut cols[1];
                egui::Frame::none()
                    .fill(c.card)
                    .rounding(Rounding::same(16.0))
                    .inner_margin(Margin::same(18.0))
                    .stroke(Stroke::new(1.0_f32, c.muted.gamma_multiply(0.25)))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            RichText::new(i18n::t(lang, Key::Privacy))
                                .size(20.0)
                                .strong()
                                .color(c.accent),
                        );
                        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                            ui.label(
                                RichText::new(i18n::t(lang, Key::PrivacyText))
                                    .size(15.0)
                                    .color(c.muted),
                            );
                        });
                    });
                ui.add_space(10.0);
                egui::Frame::none()
                    .fill(c.card)
                    .rounding(Rounding::same(16.0))
                    .inner_margin(Margin::same(18.0))
                    .stroke(Stroke::new(1.0_f32, c.muted.gamma_multiply(0.25)))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            RichText::new(i18n::t(lang, Key::Hotkeys))
                                .size(20.0)
                                .strong()
                                .color(c.accent),
                        );
                        ui.add_space(2.0);
                        let items = [
                            ("Ctrl+1…4", i18n::t(lang, Key::HotkeysTabs)),
                            ("Ctrl+E", i18n::t(lang, Key::HotkeysEmergency)),
                            ("Ctrl+L", i18n::t(lang, Key::HotkeysLock)),
                            ("Ctrl+Q", i18n::t(lang, Key::HotkeysExit)),
                            ("Enter", i18n::t(lang, Key::HotkeysLogin)),
                        ];
                        egui::Grid::new("hotkeys_grid")
                            .num_columns(2)
                            .spacing([28.0, 6.0])
                            .show(ui, |ui| {
                                for (i, (keys, action)) in items.iter().enumerate() {
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(*keys)
                                                .monospace()
                                                .size(14.0)
                                                .color(c.accent),
                                        );
                                        ui.label(
                                            RichText::new(*action).size(14.0).color(c.muted),
                                        );
                                    });
                                    if i % 2 == 1 {
                                        ui.end_row();
                                    }
                                }
                                if items.len() % 2 != 0 {
                                    ui.end_row();
                                }
                            });
                    });
                ui.add_space(10.0);
                egui::Frame::none()
                    .fill(c.danger.gamma_multiply(0.12))
                    .rounding(Rounding::same(16.0))
                    .inner_margin(Margin::same(18.0))
                    .stroke(Stroke::new(1.0_f32, c.danger.gamma_multiply(0.45)))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            RichText::new(i18n::t(lang, Key::Wipe))
                                .size(20.0)
                                .strong()
                                .color(c.danger),
                        );
                        ui.label(
                            RichText::new(i18n::t(lang, Key::WipeNote))
                                .size(14.0)
                                .color(c.muted),
                        );
                        ui.add_space(6.0);
                        let w = ui.available_width();
                        let wipe_word = i18n::wipe_word(lang);
                        let wipe_hint = i18n::t(lang, Key::WipeHintTemplate)
                            .replace("{w}", wipe_word);
                        ui.add_sized(
                            [w, 40.0],
                            egui::TextEdit::singleline(&mut self.wipe_confirm)
                                .margin(egui::Margin::symmetric(12.0, 9.0))
                                .hint_text(hint_text(&wipe_hint, c)),
                        );
                        ui.add_space(8.0);
                        if ui
                            .add_sized(
                                [w, 40.0],
                                egui::Button::new(
                                    RichText::new(i18n::t(lang, Key::WipeButton)).size(16.0),
                                )
                                .fill(c.danger.gamma_multiply(0.2)),
                            )
                            .clicked()
                        {
                            self.wipe();
                        }
                        if !self.wipe_msg.is_empty() {
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(&self.wipe_msg).size(14.0).color(c.muted),
                            );
                        }
                    });
            }
        });
    }

    fn handle_hotkeys(&mut self, ctx: &egui::Context) {
        let ctrl = egui::Modifiers::CTRL;
        if ctx.input_mut(|i| i.consume_key(ctrl, egui::Key::Num1)) {
            self.tab = Tab::Calendar;
        }
        if ctx.input_mut(|i| i.consume_key(ctrl, egui::Key::Num2))
            || ctx.input_mut(|i| i.consume_key(ctrl, egui::Key::E))
        {
            self.tab = Tab::Emergency;
        }
        if ctx.input_mut(|i| i.consume_key(ctrl, egui::Key::Num3)) {
            self.tab = Tab::Journal;
        }
        if ctx.input_mut(|i| i.consume_key(ctrl, egui::Key::Num4)) {
            self.tab = Tab::Settings;
        }
        if ctx.input_mut(|i| i.consume_key(ctrl, egui::Key::L)) {
            self.lock();
            return;
        }
        if ctx.input_mut(|i| i.consume_key(ctrl, egui::Key::Q)) {
            self.lock();
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn try_unlock(&mut self) {
        let path = self.data_path.clone();
        let pw = self.password.clone();
        match Vault::open(&path, &pw) {
            Ok(v) => {
                let today = model::today();
                self.view_year = today.year();
                self.view_month = today.month();
                let entry = v.data.entry(today).cloned();
                self.trigger_input = entry
                    .as_ref()
                    .map(|x| x.trigger.clone())
                    .unwrap_or_default();
                self.note_input = entry.as_ref().map(|x| x.note.clone()).unwrap_or_default();
                self.ui_language = v.data.language;
                write_language(&self.data_path, v.data.language);
                self.vault = Some(v);
                self.selected_day = Some(today);
                self.focus_password = false;
                self.error.clear();
                self.password.clear();
            }
            Err(_) => {
                self.error = i18n::t(self.lang(), Key::ErrWrongPassword).to_string();
                self.password.clear();
            }
        }
    }

    fn try_create(&mut self) {
        if self.password.chars().count() < 8 {
            self.error = i18n::t(self.lang(), Key::ErrPasswordShort).to_string();
            return;
        }
        if self.password != self.password2 {
            self.error = i18n::t(self.lang(), Key::ErrPasswordMismatch).to_string();
            return;
        }
        let path = self.data_path.clone();
        let pw = self.password.clone();
        match Vault::create(&path, &pw) {
            Ok(v) => {
                self.ui_language = v.data.language;
                write_language(&self.data_path, v.data.language);
                self.vault = Some(v);
                self.password.clear();
                self.password2.clear();
                self.error.clear();
            }
            Err(e) => self.error = format!("{e:#}"),
        }
    }

    fn lock(&mut self) {
        let _ = self.vault.as_ref().map(|v| v.save());
        self.vault = None;
        self.password.clear();
        self.password2.clear();
        self.old_pw.clear();
        self.new_pw.clear();
        self.new_pw2.clear();
        self.password_msg.clear();
        self.wipe_msg.clear();
        self.selected_day = None;
        self.breath = None;
        self.victory_at = None;
        self.focus_password = true;
        self.error.clear();
        self.tab = Tab::Calendar;
    }

    fn mark_relapse(&mut self, date: NaiveDate) {
        let trigger = self.trigger_input.trim().to_string();
        let note = self.note_input.trim().to_string();
        let res = if let Some(v) = self.vault.as_mut() {
            v.data.mark_relapse(date, trigger, note);
            v.save()
        } else {
            Ok(())
        };
        if let Err(e) = res {
            self.error = format!("{e:#}");
        }
        self.trigger_input.clear();
        self.note_input.clear();
    }

    fn remove_relapse(&mut self, date: NaiveDate) {
        let res = if let Some(v) = self.vault.as_mut() {
            v.data.remove_relapse(date);
            v.save()
        } else {
            Ok(())
        };
        if let Err(e) = res {
            self.error = format!("{e:#}");
        }
        self.trigger_input.clear();
        self.note_input.clear();
    }

    fn victory(&mut self) {
        let res = if let Some(v) = self.vault.as_mut() {
            v.data.victories += 1;
            v.save()
        } else {
            Ok(())
        };
        if let Err(e) = res {
            self.error = format!("{e:#}");
        }
        self.victory_at = Some(Instant::now());
    }

    fn set_theme(&mut self, theme: Theme) {
        let res = if let Some(v) = self.vault.as_mut() {
            v.data.theme = theme;
            v.save()
        } else {
            Ok(())
        };
        if let Err(e) = res {
            self.error = format!("{e:#}");
        }
    }

    fn change_password(&mut self) {
        self.password_msg.clear();
        let lang = self.lang();
        if self.new_pw.chars().count() < 8 {
            self.password_msg = i18n::t(lang, Key::ErrNewPasswordShort).to_string();
            return;
        }
        if self.new_pw != self.new_pw2 {
            self.password_msg = i18n::t(lang, Key::ErrPasswordMismatch).to_string();
            return;
        }
        let path = self.data_path.clone();
        let old = self.old_pw.clone();
        if Vault::open(&path, &old).is_err() {
            self.password_msg = i18n::t(lang, Key::MsgCurrentWrong).to_string();
            return;
        }
        let new_pw = self.new_pw.clone();
        let res = if let Some(v) = self.vault.as_mut() {
            v.change_password(&new_pw)
        } else {
            Ok(())
        };
        match res {
            Ok(()) => {
                self.password_msg = i18n::t(lang, Key::MsgPasswordChanged).to_string();
                self.old_pw.clear();
                self.new_pw.clear();
                self.new_pw2.clear();
            }
            Err(e) => self.password_msg = format!("{e:#}"),
        }
    }

    fn wipe(&mut self) {
        let lang = self.lang();
        let word = i18n::wipe_word(lang);
        if self.wipe_confirm.trim() != word {
            self.wipe_msg = i18n::t(lang, Key::MsgWipeConfirmTemplate).replace("{w}", word);
            return;
        }
        let res = if let Some(v) = self.vault.as_mut() {
            v.data.relapses.clear();
            v.data.victories = 0;
            v.data.started = model::today().format("%Y-%m-%d").to_string();
            v.save()
        } else {
            Ok(())
        };
        match res {
            Ok(()) => {
                self.wipe_msg = i18n::t(lang, Key::MsgWipeDone).to_string();
                self.wipe_confirm.clear();
            }
            Err(e) => self.wipe_msg = format!("{e:#}"),
        }
    }
}

impl eframe::App for SvetilnikApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.apply_theme(ctx);
        if self.vault.is_none() {
            if ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
                if self.data_path.exists() {
                    self.try_unlock();
                } else {
                    self.try_create();
                }
            }
            self.unlock_ui(ctx);
            return;
        }
        self.handle_hotkeys(ctx);
        if self.vault.is_some() {
            self.main_ui(ctx);
        }
    }
}

fn mix(base: Color32, tint: Color32, amount: f32) -> Color32 {
    let a = amount.clamp(0.0, 1.0);
    let r = (base.r() as f32 * (1.0 - a) + tint.r() as f32 * a).round() as u8;
    let g = (base.g() as f32 * (1.0 - a) + tint.g() as f32 * a).round() as u8;
    let b = (base.b() as f32 * (1.0 - a) + tint.b() as f32 * a).round() as u8;
    Color32::from_rgb(r, g, b)
}

fn hint_text(text: &str, c: Colors) -> RichText {
    RichText::new(text)
        .size(15.0)
        .italics()
        .color(Color32::from_rgba_unmultiplied(
            c.muted.r(),
            c.muted.g(),
            c.muted.b(),
            120,
        ))
}

fn stat_chip(ui: &mut egui::Ui, c: Colors, label: &str, value: String) {
    egui::Frame::none()
        .fill(c.card)
        .rounding(Rounding::same(12.0))
        .inner_margin(Margin::symmetric(16.0, 10.0))
        .stroke(Stroke::new(1.0_f32, c.muted.gamma_multiply(0.2)))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new(value).size(24.0).strong().color(c.accent));
                ui.label(RichText::new(label).size(13.0).color(c.muted));
            });
        });
}

fn data_path() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("svetilnik")
        .join("vault.dat")
}

fn language_sidecar(data_path: &Path) -> PathBuf {
    data_path.with_file_name("svetilnik.lang")
}

fn read_language(data_path: &Path) -> Option<Language> {
    std::fs::read_to_string(language_sidecar(data_path))
        .ok()
        .and_then(|s| Language::from_code(&s))
}

fn write_language(data_path: &Path, lang: Language) {
    let _ = std::fs::write(language_sidecar(data_path), lang.code());
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    fonts.font_data.insert(
        "noto".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/NotoSans-Regular.ttf")),
    );
    fonts.font_data.insert(
        "armenian".to_owned(),
        egui::FontData::from_static(include_bytes!(
            "../assets/fonts/NotoSansArmenian-Regular.ttf"
        )),
    );
    fonts.font_data.insert(
        "cjk".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/NotoSansSC-Subset.otf")),
    );

    let proportional = fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default();
    proportional.insert(0, "noto".to_owned());
    proportional.push("armenian".to_owned());
    proportional.push("cjk".to_owned());

    let monospace = fonts
        .families
        .entry(egui::FontFamily::Monospace)
        .or_default();
    monospace.push("noto".to_owned());
    monospace.push("armenian".to_owned());
    monospace.push("cjk".to_owned());

    ctx.set_fonts(fonts);
}

fn shift_month(year: &mut i32, month: &mut u32, delta: i32) {
    let idx = *year * 12 + (*month as i32 - 1) + delta;
    *year = idx.div_euclid(12);
    *month = (idx.rem_euclid(12) + 1) as u32;
}

fn days_in_month(year: i32, month: u32) -> u32 {
    let (ny, nm) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };
    NaiveDate::from_ymd_opt(ny, nm, 1)
        .and_then(|d| d.pred_opt())
        .map(|d| d.day())
        .unwrap_or(30)
}