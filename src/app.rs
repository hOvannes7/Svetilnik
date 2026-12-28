use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use chrono::{Datelike, NaiveDate, Weekday};
use eframe::egui::{
    self, Align, Align2, Color32, CursorIcon, Layout, Margin, Pos2, Rect, RichText, Rounding, Sense,
    Stroke, Ui, Vec2,
};

use crate::crypto::Vault;
use crate::i18n::{self, Key};
use crate::model::{self, Entry, Language, Theme};
use crate::theme::{self, with_alpha, Palette};
use crate::widgets::{self, BtnKind, Icon};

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

const RIGHT_W: f32 = 456.0;
const COL_GAP: f32 = 28.0;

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
    day_editing: bool,
    quote_idx: usize,
    breath: Option<Breath>,
    action_done: Vec<bool>,
    actions_expanded: bool,
    open_prayer: Option<usize>,
    open_grounding: Option<usize>,
    old_pw: String,
    new_pw: String,
    new_pw2: String,
    password_msg: String,
    password_msg_ok: bool,
    wipe_msg: String,
    wipe_confirm: String,
    wipe_msg_ok: bool,
    focus_password: bool,
    victory_at: Option<Instant>,
    ui_language: Language,
}

impl SvetilnikApp {
    pub fn new(cc: &eframe::CreationContext<'_>, custom_path: Option<PathBuf>) -> Self {
        theme::install_fonts(&cc.egui_ctx);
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
            day_editing: false,
            quote_idx: 0,
            breath: None,
            action_done: vec![false; 12],
            actions_expanded: false,
            open_prayer: None,
            open_grounding: None,
            old_pw: String::new(),
            new_pw: String::new(),
            new_pw2: String::new(),
            password_msg: String::new(),
            password_msg_ok: true,
            wipe_msg: String::new(),
            wipe_confirm: String::new(),
            wipe_msg_ok: true,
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

    fn palette(&self) -> Palette {
        Palette::for_theme(
            self.vault
                .as_ref()
                .map(|v| v.data.theme)
                .unwrap_or(Theme::Dark),
        )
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

    fn select_day(&mut self, date: NaiveDate) {
        self.selected_day = Some(date);
        let entry = self.vault.as_ref().and_then(|v| v.data.entry(date)).cloned();
        if let Some(e) = entry {
            self.trigger_input = e.trigger;
            self.note_input = e.note;
            self.day_editing = true;
        } else {
            self.trigger_input.clear();
            self.note_input.clear();
            self.day_editing = false;
        }
    }

    fn jump_to_day(&mut self, date: NaiveDate) {
        self.view_year = date.year();
        self.view_month = date.month();
        self.tab = Tab::Calendar;
        self.select_day(date);
    }
}

impl eframe::App for SvetilnikApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let c = self.palette();
        theme::apply_style(ctx, &c);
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

impl SvetilnikApp {
    // ------------------------------------------------------------------
    // Unlock / first run
    // ------------------------------------------------------------------
    fn unlock_ui(&mut self, ctx: &egui::Context) {
        let c = Palette::dark();
        let lang = self.lang();
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(c.page))
            .show(ctx, |ui| {
                let area = ui.available_rect_before_wrap();
                let left_w = (area.width() * 0.42).clamp(420.0, 590.0);
                let left = Rect::from_min_size(area.min, Vec2::new(left_w, area.height()));
                let right = Rect::from_min_max(
                    Pos2::new(left.right(), area.top()),
                    area.max,
                );
                ui.painter().rect_filled(left, 0.0, c.sidebar);
                // A hairline between the brand panel and the form.
                ui.painter().line_segment(
                    [Pos2::new(left.right(), left.top() + 32.0), Pos2::new(left.right(), left.bottom() - 32.0)],
                    Stroke::new(1.0, with_alpha(c.line, 160)),
                );

                let cx = left.center().x;
                let il_rect = Rect::from_center_size(
                    Pos2::new(cx, left.top() + left.height() * 0.34),
                    Vec2::new(320.0, 290.0),
                );
                widgets::paint_lantern(ui.painter(), il_rect, &c);

                ui.painter().text(
                    Pos2::new(cx, left.top() + left.height() * 0.585),
                    Align2::CENTER_CENTER,
                    "Светильник",
                    theme::semibold(33.0),
                    c.fg,
                );
                ui.painter().text(
                    Pos2::new(cx, left.top() + left.height() * 0.585 + 34.0),
                    Align2::CENTER_CENTER,
                    i18n::t(lang, Key::Tagline),
                    theme::font(14.5),
                    c.fg3,
                );

                let texts = i18n::texts(lang);
                let (quote, source) = texts.quotes[0];
                let qfont = theme::serif_italic(17.0);
                let qgalley = ui.painter().layout(
                    format!("«{quote}»"),
                    qfont,
                    c.fg2,
                    (left.width() * 0.72).min(410.0),
                );
                let qwidth = qgalley.size().x;
                let qy = left.bottom() - 152.0;
                ui.painter().galley(
                    Pos2::new(cx - qwidth * 0.5, qy),
                    qgalley,
                    c.fg2,
                );
                ui.painter().text(
                    Pos2::new(cx, qy + 84.0),
                    Align2::CENTER_CENTER,
                    format!("— {source}"),
                    theme::font(12.5),
                    c.fg3,
                );

                let form_w = 400.0;
                let form_left = right.center().x - form_w * 0.5;
                let form_top = right.top() + 180.0;
                let form_rect = Rect::from_min_size(
                    Pos2::new(form_left, form_top),
                    Vec2::new(form_w, right.height() - 320.0),
                );
                let mut submit = false;
                ui.allocate_ui_at_rect(form_rect, |ui| {
                    ui.set_width(form_w);
                    ui.spacing_mut().item_spacing = Vec2::new(10.0, 0.0);
                    let exists = self.data_path.exists();
                    if exists {
                        ui.label(
                            RichText::new(i18n::t(lang, Key::LoginTitle))
                                .font(theme::semibold(26.0))
                                .color(c.fg),
                        );
                        ui.add_space(8.0);
                        widgets::paragraph(
                            ui,
                            i18n::t(lang, Key::LoginHint),
                            theme::font(14.5),
                            c.fg2,
                            form_w,
                            Some(21.0),
                        );
                        ui.add_space(22.0);
                        ui.label(
                            RichText::new(i18n::t(lang, Key::Password))
                                .font(theme::font(13.5))
                                .color(c.fg2),
                        );
                        ui.add_space(7.0);
                        let resp = widgets::input(
                            ui,
                            form_w,
                            &mut self.password,
                            "",
                            &c,
                        );
                        if self.focus_password {
                            resp.request_focus();
                            self.focus_password = false;
                        }
                        ui.add_space(18.0);
                        if widgets::button(
                            ui,
                            Vec2::new(form_w, 48.0),
                            i18n::t(lang, Key::Open),
                            Some(Icon::ArrowRight),
                            BtnKind::Primary,
                            &c,
                        )
                        .clicked()
                        {
                            submit = true;
                        }
                        ui.add_space(14.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new(i18n::t(lang, Key::EnterOpen))
                                    .font(theme::font(12.5))
                                    .color(c.fg3),
                            );
                        });
                    } else {
                        ui.label(
                            RichText::new(i18n::t(lang, Key::FirstRun))
                                .font(theme::semibold(26.0))
                                .color(c.fg),
                        );
                        ui.add_space(8.0);
                        widgets::paragraph(
                            ui,
                            i18n::t(lang, Key::FirstRunHint),
                            theme::font(14.5),
                            c.fg2,
                            form_w,
                            Some(21.5),
                        );
                        ui.add_space(22.0);
                        ui.label(
                            RichText::new(i18n::t(lang, Key::NewPassword))
                                .font(theme::font(13.5))
                                .color(c.fg2),
                        );
                        ui.add_space(7.0);
                        let resp = widgets::input(
                            ui,
                            form_w,
                            &mut self.password,
                            "",
                            &c,
                        );
                        if self.focus_password {
                            resp.request_focus();
                            self.focus_password = false;
                        }
                        ui.add_space(14.0);
                        ui.label(
                            RichText::new(i18n::t(lang, Key::RepeatPassword))
                                .font(theme::font(13.5))
                                .color(c.fg2),
                        );
                        ui.add_space(7.0);
                        widgets::input(ui, form_w, &mut self.password2, "", &c);
                        ui.add_space(20.0);
                        if widgets::button(
                            ui,
                            Vec2::new(form_w, 48.0),
                            i18n::t(lang, Key::CreateVault),
                            Some(Icon::ArrowRight),
                            BtnKind::Primary,
                            &c,
                        )
                        .clicked()
                        {
                            submit = true;
                        }
                        ui.add_space(14.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new(i18n::t(lang, Key::EnterCreate))
                                    .font(theme::font(12.5))
                                    .color(c.fg3),
                            );
                        });
                    }
                    if !self.error.is_empty() {
                        ui.add_space(16.0);
                        widgets::paragraph(
                            ui,
                            &self.error,
                            theme::font(14.0),
                            c.danger_text,
                            form_w,
                            Some(20.0),
                        );
                    }
                });
                if submit {
                    if self.data_path.exists() {
                        self.try_unlock();
                    } else {
                        self.try_create();
                    }
                }
            });
    }

    // ------------------------------------------------------------------
    // Main shell
    // ------------------------------------------------------------------
    fn main_ui(&mut self, ctx: &egui::Context) {
        let c = self.palette();
        let mut nav_to: Option<Tab> = None;
        let mut do_lock = false;

        egui::SidePanel::left("nav")
            .exact_width(236.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(
                egui::Frame::none()
                    .fill(c.sidebar)
                    .inner_margin(Margin::symmetric(20.0, 26.0)),
            )
            .show(ctx, |ui| {
                let origin = ui.min_rect().min;
                let mark = Rect::from_min_size(origin, Vec2::splat(32.0));
                widgets::paint_logo_mark(ui.painter(), mark, &c);
                let lang = self.lang();
                ui.painter().text(
                    Pos2::new(origin.x + 44.0, mark.center().y - 1.0),
                    Align2::LEFT_CENTER,
                    "Светильник",
                    theme::semibold(18.5),
                    c.fg,
                );

                let nav_top = origin.y + 32.0 + 36.0;
                let items = [
                    (Tab::Calendar, Key::TabCalendar, Icon::Calendar),
                    (Tab::Journal, Key::TabJournal, Icon::Journal),
                    (Tab::Settings, Key::TabSettings, Icon::Sliders),
                ];
                for (i, (tab, key, icon)) in items.iter().enumerate() {
                    let rect = Rect::from_min_size(
                        Pos2::new(origin.x, nav_top + i as f32 * 44.0),
                        Vec2::new(196.0, 38.0),
                    );
                    let resp = ui
                        .interact(rect, ui.id().with(("nav", i)), Sense::click())
                        .on_hover_cursor(CursorIcon::PointingHand);
                    let selected = self.tab == *tab;
                    let hovered = resp.hovered();
                    if selected {
                        ui.painter()
                            .rect_filled(rect, Rounding::same(11.0), c.accent_wash);
                    } else if hovered {
                        ui.painter()
                            .rect_filled(rect, Rounding::same(11.0), c.surface_2);
                    }
                    let icol = if selected {
                        c.accent_text
                    } else if hovered {
                        c.fg
                    } else {
                        c.fg3
                    };
                    widgets::paint_icon(
                        ui.painter(),
                        Rect::from_center_size(
                            Pos2::new(rect.left() + 24.0, rect.center().y),
                            Vec2::splat(18.0),
                        ),
                        *icon,
                        icol,
                        1.65,
                    );
                    let tcol = if selected {
                        c.accent_text
                    } else if hovered {
                        c.fg
                    } else {
                        c.fg2
                    };
                    let font = if selected {
                        theme::semibold(14.5)
                    } else {
                        theme::font(14.5)
                    };
                    let g = ui.painter().layout_no_wrap(
                        i18n::t(lang, *key).to_owned(),
                        font,
                        tcol,
                    );
                    ui.painter().galley(
                        Pos2::new(rect.left() + 44.0, rect.center().y - g.size().y * 0.5),
                        g,
                        tcol,
                    );
                    if resp.clicked() {
                        nav_to = Some(*tab);
                    }
                }

                let bottom = ui.max_rect().bottom();
                let lock_rect = Rect::from_min_size(
                    Pos2::new(origin.x, bottom - 36.0),
                    Vec2::new(196.0, 34.0),
                );
                ui.allocate_ui_at_rect(lock_rect, |ui| {
                    ui.set_width(196.0);
                    let r = widgets::button(
                        ui,
                        Vec2::new(196.0, 34.0),
                        i18n::t(lang, Key::Lock),
                        Some(Icon::Lock),
                        BtnKind::Ghost,
                        &c,
                    );
                    if r.on_hover_text("Ctrl+L").clicked() {
                        do_lock = true;
                    }
                });

                let cta_rect = Rect::from_min_size(
                    Pos2::new(origin.x, lock_rect.top() - 10.0 - 46.0),
                    Vec2::new(196.0, 46.0),
                );
                ui.allocate_ui_at_rect(cta_rect, |ui| {
                    ui.set_width(196.0);
                    let kind = if self.tab == Tab::Emergency {
                        BtnKind::AccentSoft
                    } else {
                        BtnKind::Primary
                    };
                    if widgets::button(
                        ui,
                        Vec2::new(196.0, 46.0),
                        i18n::t(lang, Key::Struggling),
                        Some(Icon::LifeBuoy),
                        kind,
                        &c,
                    )
                    .clicked()
                    {
                        nav_to = Some(Tab::Emergency);
                    }
                });
            });

        if do_lock {
            self.lock();
            return;
        }
        if let Some(tab) = nav_to {
            self.tab = tab;
        }
        if self.vault.is_none() {
            return;
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(c.page).inner_margin(Margin {
                left: 40.0,
                right: 40.0,
                top: 30.0,
                bottom: 30.0,
            }))
            .show(ctx, |ui| {
                let area = ui.available_rect_before_wrap();
                match self.tab {
                    Tab::Calendar => self.calendar_ui(ui, area, c),
                    Tab::Emergency => self.emergency_ui(ui, area, c),
                    Tab::Journal => self.journal_ui(ui, area, c),
                    Tab::Settings => self.settings_ui(ui, area, c),
                }
                if !self.error.is_empty() {
                    let text = self.error.clone();
                    let galley = ui.painter().layout(
                        text,
                        theme::font(13.5),
                        c.danger_text,
                        300.0,
                    );
                    let w = galley.size().x + 28.0;
                    let h = galley.size().y + 20.0;
                    let rect = Rect::from_min_size(
                        Pos2::new(area.right() - w, area.bottom() - h),
                        Vec2::new(w, h),
                    );
                    ui.painter().rect_filled(rect, Rounding::same(12.0), c.danger_wash);
                    ui.painter().galley(
                        Pos2::new(rect.left() + 14.0, rect.top() + 10.0),
                        galley,
                        c.danger_text,
                    );
                    let resp = ui
                        .interact(rect, ui.id().with("error_toast"), Sense::click())
                        .on_hover_cursor(CursorIcon::PointingHand);
                    if resp.clicked() {
                        self.error.clear();
                    }
                }
            });
    }

    // ------------------------------------------------------------------
    // Calendar
    // ------------------------------------------------------------------
    fn calendar_ui(&mut self, ui: &mut Ui, area: Rect, c: Palette) {
        let lang = self.lang();
        let today = model::today();
        let (streak, best, wins, relapses) = if let Some(v) = &self.vault {
            (
                v.data.current_streak(),
                v.data.best_streak(),
                v.data.victories,
                v.data.relapses.clone(),
            )
        } else {
            (0, 0, 0, Default::default())
        };

        ui.painter().text(
            Pos2::new(area.left(), area.top() + 20.0),
            Align2::LEFT_CENTER,
            i18n::t(lang, Key::TabCalendar),
            theme::semibold(26.0),
            c.fg,
        );
        ui.painter().text(
            Pos2::new(area.right(), area.top() + 21.0),
            Align2::RIGHT_CENTER,
            i18n::full_date(lang, today),
            theme::font(13.5),
            c.fg3,
        );

        let body_top = area.top() + 54.0;
        let body_h = area.bottom() - body_top;
        let left_w = area.width() - RIGHT_W - COL_GAP;
        let left = Rect::from_min_size(
            Pos2::new(area.left(), body_top),
            Vec2::new(left_w, body_h),
        );
        let right = Rect::from_min_size(
            Pos2::new(left.right() + COL_GAP, body_top),
            Vec2::new(RIGHT_W, body_h),
        );

        // Streak composition.
        let streak_rect = Rect::from_min_size(left.min, Vec2::new(left_w, 126.0));
        self.paint_streak(ui, streak_rect, streak, best, wins, today, &relapses, &c);

        // Calendar card.
        let days = days_in_month(self.view_year, self.view_month);
        let offset = NaiveDate::from_ymd_opt(self.view_year, self.view_month, 1)
            .map(|d| d.weekday().num_days_from_monday() as usize)
            .unwrap_or(0);
        let weeks = ((offset + days as usize + 6) / 7).max(5);
        let cell_h = 54.0;
        let grid_gap = 6.0;
        let card_h = 24.0 + 40.0 + 8.0 + 22.0 + 8.0
            + weeks as f32 * cell_h
            + (weeks as f32 - 1.0) * grid_gap
            + 14.0
            + 18.0
            + 24.0;
        let cal_rect = Rect::from_min_size(
            Pos2::new(left.left(), streak_rect.bottom() + 20.0),
            Vec2::new(left_w, card_h),
        );
        let mut nav_delta: i32 = 0;
        let mut go_today = false;
        let mut clicked_day: Option<NaiveDate> = None;
        let selected = self.selected_day;
        let view_year = self.view_year;
        let view_month = self.view_month;

        widgets::card(ui, cal_rect, &c, 22.0, 24.0, |ui| {
            let inner = ui.available_rect_before_wrap();
            let inner_w = inner.width();
            let painter = ui.painter().clone();
            painter.text(
                Pos2::new(inner.left(), inner.top() + 20.0),
                Align2::LEFT_CENTER,
                i18n::month_title(lang, view_month, view_year),
                theme::semibold(20.5),
                c.fg,
            );

            let ctrl_w = 196.0;
            let ctrl_rect = Rect::from_min_size(
                Pos2::new(inner.right() - ctrl_w, inner.top()),
                Vec2::new(ctrl_w, 40.0),
            );
            ui.allocate_ui_at_rect(ctrl_rect, |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if widgets::icon_button(ui, 32.0, Icon::ChevronRight, "", false, &c).clicked() {
                        nav_delta = 1;
                    }
                    if widgets::text_button(ui, i18n::t(lang, Key::Today), None, BtnKind::Ghost, &c)
                        .clicked()
                    {
                        go_today = true;
                    }
                    if widgets::icon_button(ui, 32.0, Icon::ChevronLeft, "", false, &c).clicked() {
                        nav_delta = -1;
                    }
                });
            });

            let col_w = (inner_w - grid_gap * 6.0) / 7.0;
            let weekdays = [
                Weekday::Mon,
                Weekday::Tue,
                Weekday::Wed,
                Weekday::Thu,
                Weekday::Fri,
                Weekday::Sat,
                Weekday::Sun,
            ];
            for (i, wd) in weekdays.iter().enumerate() {
                let cx = inner.left() + i as f32 * (col_w + grid_gap) + col_w * 0.5;
                painter.text(
                    Pos2::new(cx, inner.top() + 40.0 + 8.0 + 11.0),
                    Align2::CENTER_CENTER,
                    i18n::weekday_short(lang, *wd),
                    theme::font(12.0),
                    c.fg3,
                );
            }

            let grid_top = inner.top() + 40.0 + 8.0 + 22.0 + 8.0;
            for row in 0..weeks {
                for col in 0..7 {
                    let slot = row * 7 + col;
                    if slot < offset || slot >= offset + days as usize {
                        continue;
                    }
                    let day = (slot - offset + 1) as u32;
                    let Some(date) = NaiveDate::from_ymd_opt(view_year, view_month, day) else {
                        continue;
                    };
                    let cell = Rect::from_min_size(
                        Pos2::new(
                            inner.left() + col as f32 * (col_w + grid_gap),
                            grid_top + row as f32 * (cell_h + grid_gap),
                        ),
                        Vec2::new(col_w, cell_h),
                    );
                    let future = date > today;
                    let sense = if future {
                        Sense::hover()
                    } else {
                        Sense::click()
                    };
                    let resp = ui.interact(cell, ui.id().with(("cal", day)), sense);
                    let hovered = resp.hovered() && !future;
                    let is_sel = selected == Some(date);
                    let key = date.format("%Y-%m-%d").to_string();
                    let relapse = relapses.contains_key(&key);

                    if is_sel {
                        painter.rect_filled(cell, Rounding::same(12.0), c.accent_wash);
                    } else if relapse {
                        painter.rect_filled(
                            cell,
                            Rounding::same(12.0),
                            theme::mix(c.surface, c.danger, if c.dark { 0.10 } else { 0.09 }),
                        );
                    } else if hovered {
                        painter.rect_filled(cell, Rounding::same(12.0), c.surface_2);
                    }

                    let num_center = Pos2::new(cell.center().x, cell.center().y - 4.0);
                    if date == today {
                        painter.circle_stroke(
                            num_center,
                            15.5,
                            Stroke::new(1.6, if is_sel { c.accent_hi } else { c.accent }),
                        );
                    }
                    let num_color = if future {
                        c.fg_disabled
                    } else if is_sel {
                        c.accent_text
                    } else if relapse {
                        c.danger_text
                    } else {
                        c.fg2
                    };
                    let num_font = if is_sel || date == today || relapse {
                        theme::semibold(15.0)
                    } else {
                        theme::font(15.0)
                    };
                    painter.text(
                        num_center,
                        Align2::CENTER_CENTER,
                        format!("{day}"),
                        num_font,
                        num_color,
                    );
                    if relapse {
                        painter.circle_filled(
                            Pos2::new(cell.center().x, cell.bottom() - 9.0),
                            2.6,
                            c.danger,
                        );
                    }
                    if resp.clicked() && !future {
                        clicked_day = Some(date);
                    }
                }
            }

            let grid_bottom = grid_top
                + weeks as f32 * cell_h
                + (weeks as f32 - 1.0) * grid_gap;
            painter.text(
                Pos2::new(inner.left(), grid_bottom + 14.0 + 9.0),
                Align2::LEFT_CENTER,
                i18n::t(lang, Key::CalendarLegend),
                theme::font(12.5),
                c.fg3,
            );
        });

        if nav_delta != 0 {
            shift_month(&mut self.view_year, &mut self.view_month, nav_delta);
        }
        if go_today {
            self.view_year = today.year();
            self.view_month = today.month();
        }
        if let Some(d) = clicked_day {
            self.select_day(d);
        }

        let left_height = cal_rect.bottom() - left.top();
        let day_rect = Rect::from_min_size(
            Pos2::new(right.left(), left.top()),
            Vec2::new(RIGHT_W, left_height),
        );
        self.day_panel(ui, day_rect, &c, &lang);
    }

    fn paint_streak(
        &self,
        ui: &mut Ui,
        rect: Rect,
        streak: i64,
        best: i64,
        wins: u32,
        today: NaiveDate,
        relapses: &std::collections::BTreeMap<String, Entry>,
        c: &Palette,
    ) {
        let lang = self.lang();
        let painter = ui.painter();
        let num = painter.layout_no_wrap(
            streak.to_string(),
            theme::extrabold(74.0),
            c.accent_text,
        );
        let num_w = num.size().x;
        let num_pos = Pos2::new(rect.left(), rect.center().y - num.size().y * 0.5 - 2.0);
        painter.galley(num_pos, num, c.accent_text);

        let text_x = rect.left() + num_w + 18.0;
        painter.text(
            Pos2::new(text_x, rect.center().y - 17.0),
            Align2::LEFT_CENTER,
            i18n::t(lang, Key::StatDaysLower),
            theme::semibold(17.5),
            c.fg,
        );
        painter.text(
            Pos2::new(text_x, rect.center().y + 14.0),
            Align2::LEFT_CENTER,
            format!(
                "{}: {best}  ·  {}: {wins}",
                i18n::t(lang, Key::StatBest),
                i18n::t(lang, Key::StatVictories)
            ),
            theme::font(13.5),
            c.fg3,
        );

        // Last three weeks at a glance.
        let cell = 9.0;
        let gap = 5.0;
        let strip_w = 7.0 * cell + 6.0 * gap;
        let strip_h = 3.0 * cell + 2.0 * gap;
        let sx = rect.right() - strip_w;
        let sy = rect.center().y - strip_h * 0.5;
        for i in 0..21 {
            let date = today - chrono::Duration::days(20 - i);
            let key = date.format("%Y-%m-%d").to_string();
            let r = Rect::from_min_size(
                Pos2::new(sx + (i % 7) as f32 * (cell + gap), sy + (i / 7) as f32 * (cell + gap)),
                Vec2::splat(cell),
            );
            let fill = if relapses.contains_key(&key) {
                c.danger
            } else if date == today {
                c.accent_hi
            } else if c.dark {
                with_alpha(c.accent, 135)
            } else {
                theme::mix(c.accent, c.accent_text, 0.25)
            };
            painter.rect_filled(r, Rounding::same(2.5), fill);
        }
    }

    fn day_panel(&mut self, ui: &mut Ui, rect: Rect, c: &Palette, lang: &Language) {
        let date_opt = self.selected_day;
        let entry = date_opt
            .and_then(|d| self.vault.as_ref().and_then(|v| v.data.entry(d)))
            .cloned();
        let mut start_edit = false;
        let mut save_clicked = false;
        let mut delete_clicked = false;
        let c2 = *c;
        let lang2 = *lang;

        widgets::card(ui, rect, &c2, 22.0, 30.0, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let Some(date) = date_opt else {
                ui.vertical_centered(|ui| {
                    ui.add_space(rect.height() * 0.30);
                    ui.label(
                        RichText::new(i18n::t(lang2, Key::DayNotSelected))
                            .font(theme::semibold(19.0))
                            .color(c2.fg),
                    );
                    ui.add_space(8.0);
                    widgets::paragraph(
                        ui,
                        i18n::t(lang2, Key::DayNotSelectedHint),
                        theme::font(14.0),
                        c2.fg3,
                        rect.width() - 110.0,
                        Some(21.0),
                    );
                });
                return;
            };

            let full_date = i18n::full_date(lang2, date);
            let saved = entry.is_some();
            let editing = saved || self.day_editing;

            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(&full_date)
                        .font(theme::semibold(20.0))
                        .color(c2.fg),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let (text, fg, dot, wash) = if saved {
                        (
                            i18n::t(lang2, Key::RelapseMarked).trim_end_matches('.'),
                            c2.danger_text,
                            c2.danger,
                            c2.danger_wash,
                        )
                    } else {
                        (
                            i18n::t(lang2, Key::CleanDay).trim_end_matches('.'),
                            c2.accent_text,
                            c2.accent,
                            c2.accent_wash,
                        )
                    };
                    let galley = ui.painter().layout_no_wrap(
                        text.to_owned(),
                        theme::semibold(12.3),
                        fg,
                    );
                    let w = galley.size().x + 32.0;
                    let (r, _) = ui.allocate_exact_size(Vec2::new(w, 26.0), Sense::hover());
                    ui.painter().rect_filled(r, Rounding::same(13.0), wash);
                    ui.painter().circle_filled(
                        Pos2::new(r.left() + 12.0, r.center().y),
                        3.2,
                        dot,
                    );
                    ui.painter().galley(
                        Pos2::new(r.left() + 21.0, r.center().y - galley.size().y * 0.5),
                        galley,
                        fg,
                    );
                });
            });
            ui.add_space(20.0);

            if !editing {
                let avail_h = ui.available_height();
                ui.vertical_centered(|ui| {
                    ui.add_space((avail_h * 0.12).max(8.0));
                    let (erect, _) =
                        ui.allocate_exact_size(Vec2::new(ui.available_width(), 138.0), Sense::hover());
                    let center = erect.center();
                    let p = ui.painter();
                    p.circle_stroke(center, 54.0, Stroke::new(1.0, with_alpha(c2.accent, 34)));
                    p.circle_filled(center, 42.0, c2.accent_wash);
                    p.circle_stroke(
                        center,
                        42.0,
                        Stroke::new(1.5, with_alpha(c2.accent, 125)),
                    );
                    widgets::paint_icon(
                        p,
                        Rect::from_center_size(center, Vec2::splat(28.0)),
                        Icon::Flame,
                        c2.accent_text,
                        1.9,
                    );
                    ui.add_space(16.0);
                    ui.label(
                        RichText::new(i18n::t(lang2, Key::CleanDay))
                            .font(theme::semibold(19.0))
                            .color(c2.fg),
                    );
                    ui.add_space(16.0);
                    if widgets::button(
                        ui,
                        Vec2::new(210.0, 42.0),
                        i18n::t(lang2, Key::RecordRelapse),
                        Some(Icon::Plus),
                        BtnKind::Outline,
                        &c2,
                    )
                    .clicked()
                    {
                        start_edit = true;
                    }
                });
                return;
            }

            let width = ui.available_width();
            widgets::paragraph(
                ui,
                i18n::t(lang2, Key::TriggerLabel),
                theme::font(13.2),
                c2.fg2,
                width,
                None,
            );
            ui.add_space(8.0);
            let texts = i18n::texts(lang2);
            let mut picked: Option<&'static str> = None;
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                for tag in texts.triggers {
                    let on = self.trigger_input == *tag;
                    if widgets::chip(ui, tag, on, &c2).clicked() {
                        picked = Some(*tag);
                    }
                }
            });
            if let Some(tag) = picked {
                if self.trigger_input == tag {
                    self.trigger_input.clear();
                } else {
                    self.trigger_input = tag.to_string();
                }
            }
            ui.add_space(10.0);
            widgets::input(
                ui,
                width,
                &mut self.trigger_input,
                i18n::t(lang2, Key::TriggerHint),
                &c2,
            );
            ui.add_space(16.0);
            widgets::paragraph(
                ui,
                i18n::t(lang2, Key::NoteLabel),
                theme::font(13.2),
                c2.fg2,
                width,
                None,
            );
            ui.add_space(8.0);
            widgets::textarea(
                ui,
                width,
                6,
                &mut self.note_input,
                "",
                &c2,
            );
            ui.add_space(20.0);
            let save_label = if saved {
                i18n::t(lang2, Key::SaveChanges)
            } else {
                i18n::t(lang2, Key::RecordRelapse)
            };
            if widgets::button(
                ui,
                Vec2::new(width, 44.0),
                save_label,
                Some(Icon::Check),
                BtnKind::Ink,
                &c2,
            )
            .clicked()
            {
                save_clicked = true;
            }
            if saved {
                ui.add_space(6.0);
                if widgets::button(
                    ui,
                    Vec2::new(width, 32.0),
                    i18n::t(lang2, Key::DeleteMark),
                    Some(Icon::Trash),
                    BtnKind::DangerGhost,
                    &c2,
                )
                .clicked()
                {
                    delete_clicked = true;
                }
            }
        });

        if start_edit {
            self.day_editing = true;
            self.trigger_input.clear();
            self.note_input.clear();
        }
        if let Some(date) = date_opt {
            if save_clicked {
                self.mark_relapse(date);
            }
            if delete_clicked {
                self.remove_relapse(date);
            }
        }
    }

    // ------------------------------------------------------------------
    // Emergency
    // ------------------------------------------------------------------
    fn emergency_ui(&mut self, ui: &mut Ui, area: Rect, c: Palette) {
        let lang = self.lang();
        let texts = i18n::texts(lang);
        let mut coped = false;

        ui.painter().text(
            Pos2::new(area.left(), area.top() + 16.0),
            Align2::LEFT_CENTER,
            i18n::t(lang, Key::EmergencyTitle),
            theme::semibold(26.0),
            c.fg,
        );
        ui.painter().text(
            Pos2::new(area.left(), area.top() + 50.0),
            Align2::LEFT_CENTER,
            i18n::t(lang, Key::EmergencySubtitle),
            theme::font(14.2),
            c.fg2,
        );
        let coped_rect = Rect::from_min_size(
            Pos2::new(area.right() - 176.0, area.top() + 2.0),
            Vec2::new(176.0, 44.0),
        );
        ui.allocate_ui_at_rect(coped_rect, |ui| {
            ui.set_width(176.0);
            if widgets::button(
                ui,
                Vec2::new(176.0, 44.0),
                i18n::t(lang, Key::ICoped),
                Some(Icon::Check),
                BtnKind::Primary,
                &c,
            )
            .clicked()
            {
                coped = true;
            }
        });
        if coped {
            self.victory();
        }

        // Gentle toast when a win is recorded.
        let mut clear_victory = false;
        if let Some(t) = self.victory_at {
            if t.elapsed() < Duration::from_secs(4) {
                if let Some(v) = &self.vault {
                    let text = i18n::t(lang, Key::VictoryToast)
                        .replace("{n}", &v.data.victories.to_string());
                    let g = ui.painter().layout_no_wrap(
                        text,
                        theme::semibold(13.5),
                        c.accent_text,
                    );
                    let w = g.size().x + 46.0;
                    let rect = Rect::from_min_size(
                        Pos2::new(area.right() - w, area.top() + 58.0),
                        Vec2::new(w, 34.0),
                    );
                    ui.painter().rect_filled(rect, Rounding::same(17.0), c.accent_wash);
                    widgets::paint_icon(
                        ui.painter(),
                        Rect::from_center_size(
                            Pos2::new(rect.left() + 18.0, rect.center().y),
                            Vec2::splat(15.0),
                        ),
                        Icon::Check,
                        c.accent_text,
                        1.8,
                    );
                    ui.painter().galley(
                        Pos2::new(rect.left() + 34.0, rect.center().y - g.size().y * 0.5),
                        g,
                        c.accent_text,
                    );
                }
                ui.ctx().request_repaint_after(Duration::from_millis(120));
            } else {
                clear_victory = true;
            }
        }
        if clear_victory {
            self.victory_at = None;
        }

        let body_top = area.top() + 82.0;
        let body_h = area.bottom() - body_top;
        let left_w = 628.0;
        let left = Rect::from_min_size(
            Pos2::new(area.left(), body_top),
            Vec2::new(left_w, body_h),
        );
        let right = Rect::from_min_size(
            Pos2::new(left.right() + COL_GAP, body_top),
            Vec2::new(area.width() - left_w - COL_GAP, body_h),
        );

        // Left: breathing + actions.
        let breath_rect = Rect::from_min_size(left.min, Vec2::new(left_w, 322.0));
        self.breath_card(ui, breath_rect, &c, lang);
        let action_rect = Rect::from_min_size(
            Pos2::new(left.left(), breath_rect.bottom() + 18.0),
            Vec2::new(left_w, left.bottom() - breath_rect.bottom() - 18.0),
        );
        self.actions_card(ui, action_rect, &c, lang, texts);

        // Right: scripture, prayers, grounding.
        ui.allocate_ui_at_rect(right, |ui| {
            ui.set_width(right.width());
            egui::ScrollArea::vertical()
                .id_source("emergency_right")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width(right.width() - 2.0);
                    ui.spacing_mut().item_spacing.y = 16.0;
                    self.scripture_card(ui, &c, lang, texts);
                    self.prayer_card(ui, &c, lang, texts);
                    self.grounding_card(ui, &c, lang, texts);
                });
        });
    }

    fn breath_card(&mut self, ui: &mut Ui, rect: Rect, c: &Palette, lang: Language) {
        let c = *c;
        ui.painter().rect_filled(rect, Rounding::same(22.0), c.surface);
        let cx = rect.center().x;
        let top = rect.top();
        let cy = top + 148.0;

        ui.painter().text(
            Pos2::new(rect.left() + 26.0, top + 34.0),
            Align2::LEFT_CENTER,
            i18n::t(lang, Key::BreathButton),
            theme::semibold(18.0),
            c.fg,
        );

        let mut stop_clicked = false;
        let mut start_clicked = false;
        let mut stop_after = false;

        if let Some(b) = &self.breath {
            let elapsed = b.started.elapsed().as_secs_f32();
            if elapsed >= 38.0 {
                stop_after = true;
            }
            let pos = elapsed % 19.0;
            let (phase, remaining, phase_p) = if pos < 4.0 {
                (0usize, (4.0 - pos).ceil() as i32, pos / 4.0)
            } else if pos < 11.0 {
                (1usize, (11.0 - pos).ceil() as i32, (pos - 4.0) / 7.0)
            } else {
                (2usize, (19.0 - pos).ceil() as i32, (pos - 11.0) / 8.0)
            };
            let calm = if phase == 0 {
                phase_p
            } else if phase == 1 {
                1.0
            } else {
                1.0 - phase_p
            };
            let radius = 66.0 + 18.0 * calm;
            let p = ui.painter();

            p.circle_stroke(Pos2::new(cx, cy), 88.0, Stroke::new(2.0, c.line));
            // Cycle progress arc.
            let start_angle = -90.0_f32;
            let sweep = 360.0 * (pos / 19.0).clamp(0.0, 1.0);
            let n = 48;
            let pts: Vec<Pos2> = (0..=n)
                .map(|i| {
                    let a = (start_angle + sweep * i as f32 / n as f32).to_radians();
                    Pos2::new(cx + 88.0 * a.cos(), cy + 88.0 * a.sin())
                })
                .collect();
            if sweep > 0.5 {
                p.add(egui::Shape::line(pts.clone(), Stroke::new(2.6, c.accent)));
                p.circle_filled(pts[0], 1.8, c.accent);
                p.circle_filled(*pts.last().unwrap(), 1.8, c.accent);
            }

            let fill = theme::mix(c.surface, c.accent, if c.dark { 0.15 } else { 0.17 });
            p.circle_filled(Pos2::new(cx, cy), radius, fill);
            p.circle_stroke(Pos2::new(cx, cy), radius, Stroke::new(2.0, c.accent));
            p.circle_stroke(
                Pos2::new(cx, cy),
                (radius - 13.0).max(10.0),
                Stroke::new(1.0, with_alpha(c.accent, 55)),
            );

            let phase_label = match phase {
                0 => i18n::t(lang, Key::BreathIn),
                1 => i18n::t(lang, Key::BreathHold),
                _ => i18n::t(lang, Key::BreathOut),
            };
            p.text(
                Pos2::new(cx, cy - 27.0),
                Align2::CENTER_CENTER,
                phase_label,
                theme::semibold(12.8),
                c.fg2,
            );
            p.text(
                Pos2::new(cx, cy + 6.0),
                Align2::CENTER_CENTER,
                format!("{}", remaining.max(0)),
                theme::extrabold(40.0),
                c.accent_text,
            );
            p.text(
                Pos2::new(cx, cy + 35.0),
                Align2::CENTER_CENTER,
                i18n::t(lang, Key::SecShort),
                theme::font(11.5),
                c.fg3,
            );

            // Stop button in the header.
            let stop_rect = Rect::from_min_size(
                Pos2::new(rect.right() - 26.0 - 84.0, top + 18.0),
                Vec2::new(84.0, 32.0),
            );
            let stop_resp = ui.interact(stop_rect, ui.id().with("breath_stop"), Sense::click());
            if stop_resp.hovered() {
                ui.painter()
                    .rect_filled(stop_rect, Rounding::same(10.0), c.surface_2);
            }
            ui.painter().text(
                stop_rect.center(),
                Align2::CENTER_CENTER,
                i18n::t(lang, Key::Stop),
                theme::semibold(13.5),
                if stop_resp.hovered() { c.fg } else { c.fg2 },
            );
            if stop_resp.clicked() {
                stop_clicked = true;
            }

            // Phase pills.
            let pill_labels = [
                format!("{} · 4", i18n::t(lang, Key::BreathIn)),
                format!("{} · 7", i18n::t(lang, Key::BreathHold)),
                format!("{} · 8", i18n::t(lang, Key::BreathOut)),
            ];
            let galleys: Vec<_> = pill_labels
                .iter()
                .map(|s| {
                    ui.painter().layout_no_wrap(
                        s.clone(),
                        if phase == 0 || true { theme::semibold(12.8) } else { theme::font(12.8) },
                        c.fg2,
                    )
                })
                .collect();
            let widths: Vec<f32> = galleys.iter().map(|g| g.size().x + 24.0).collect();
            let total: f32 = widths.iter().sum::<f32>() + 10.0 * 2.0;
            let mut x = cx - total * 0.5;
            let py = rect.bottom() - 24.0 - 30.0;
            for i in 0..3 {
                let pr = Rect::from_min_size(Pos2::new(x, py), Vec2::new(widths[i], 30.0));
                let active = i == phase;
                ui.painter().rect_filled(
                    pr,
                    Rounding::same(15.0),
                    if active { c.accent_wash } else { c.surface_2 },
                );
                let col = if active { c.accent_text } else { c.fg3 };
                let g = ui.painter().layout_no_wrap(
                    pill_labels[i].clone(),
                    if active {
                        theme::semibold(12.8)
                    } else {
                        theme::font(12.8)
                    },
                    col,
                );
                ui.painter().galley(
                    Pos2::new(pr.center().x - g.size().x * 0.5, pr.center().y - g.size().y * 0.5),
                    g,
                    col,
                );
                x += widths[i] + 10.0;
            }

            ui.ctx().request_repaint_after(Duration::from_millis(33));
        } else {
            let hit_rect = Rect::from_center_size(Pos2::new(cx, cy), Vec2::splat(178.0));
            let resp = ui
                .interact(hit_rect, ui.id().with("breath_start"), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            let hovered = resp.hovered();
            let p = ui.painter();
            p.circle_stroke(Pos2::new(cx, cy), 88.0, Stroke::new(1.5, with_alpha(c.line, 200)));
            let fill = if hovered {
                theme::mix(c.accent_wash, c.accent, 0.12)
            } else {
                c.accent_wash
            };
            p.circle_filled(Pos2::new(cx, cy), 78.0, fill);
            p.circle_stroke(
                Pos2::new(cx, cy),
                78.0,
                Stroke::new(2.0, if hovered { c.accent_hi } else { c.accent }),
            );
            p.circle_stroke(
                Pos2::new(cx, cy),
                64.0,
                Stroke::new(1.0, with_alpha(c.accent, 60)),
            );
            p.text(
                Pos2::new(cx, cy - 2.0),
                Align2::CENTER_CENTER,
                i18n::t(lang, Key::Start),
                theme::semibold(17.0),
                c.accent_text,
            );
            if resp.clicked() {
                start_clicked = true;
            }

            let labels = [
                format!("{} · 4", i18n::t(lang, Key::BreathIn)),
                format!("{} · 7", i18n::t(lang, Key::BreathHold)),
                format!("{} · 8", i18n::t(lang, Key::BreathOut)),
            ];
            let galleys: Vec<_> = labels
                .iter()
                .map(|s| ui.painter().layout_no_wrap(s.clone(), theme::font(12.8), c.fg3))
                .collect();
            let widths: Vec<f32> = galleys.iter().map(|g| g.size().x + 24.0).collect();
            let total: f32 = widths.iter().sum::<f32>() + 10.0 * 2.0;
            let mut x = cx - total * 0.5;
            let py = rect.bottom() - 24.0 - 30.0;
            for i in 0..3 {
                let pr = Rect::from_min_size(Pos2::new(x, py), Vec2::new(widths[i], 30.0));
                ui.painter()
                    .rect_filled(pr, Rounding::same(15.0), c.surface_2);
                let g = ui.painter().layout_no_wrap(
                    labels[i].clone(),
                    theme::font(12.8),
                    c.fg3,
                );
                ui.painter().galley(
                    Pos2::new(pr.center().x - g.size().x * 0.5, pr.center().y - g.size().y * 0.5),
                    g,
                    c.fg3,
                );
                x += widths[i] + 10.0;
            }
        }

        if start_clicked {
            self.breath = Some(Breath {
                started: Instant::now(),
            });
        }
        if stop_clicked || stop_after {
            self.breath = None;
        }
    }

    fn actions_card(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        c: &Palette,
        lang: Language,
        texts: &'static i18n::Texts,
    ) {
        let c2 = *c;
        widgets::card(ui, rect, &c2, 22.0, 22.0, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.label(
                RichText::new(i18n::t(lang, Key::ActionsHeading))
                    .font(theme::semibold(18.0))
                    .color(c2.fg),
            );
            ui.add_space(8.0);
            let inner_w = ui.available_width();
            let inner_h = ui.available_height();
            let list_h = (inner_h - 26.0 - 8.0 - 32.0 - 2.0).max(80.0);
            let count = if self.actions_expanded {
                texts.actions.len()
            } else {
                texts.actions.len().min(6)
            };
            let mut toggled: Option<usize> = None;
            if self.actions_expanded {
                egui::ScrollArea::vertical()
                    .id_source("actions_scroll")
                    .max_height(list_h)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_width(inner_w);
                        ui.spacing_mut().item_spacing.y = 2.0;
                        for i in 0..count {
                            let done = self.action_done.get(i).copied().unwrap_or(false);
                            if widgets::check_row(ui, inner_w, texts.actions[i], done, &c2).clicked() {
                                toggled = Some(i);
                            }
                        }
                    });
            } else {
                ui.spacing_mut().item_spacing.y = 2.0;
                for i in 0..count {
                    let done = self.action_done.get(i).copied().unwrap_or(false);
                    if widgets::check_row(ui, inner_w, texts.actions[i], done, &c2).clicked() {
                        toggled = Some(i);
                    }
                }
                ui.spacing_mut().item_spacing.y = 0.0;
            }
            if let Some(i) = toggled {
                if i < self.action_done.len() {
                    self.action_done[i] = !self.action_done[i];
                }
            }
            ui.add_space(2.0);
            let more = texts.actions.len() > 6;
            if more {
                let (label, icon) = if self.actions_expanded {
                    (i18n::t(lang, Key::Collapse), Icon::ChevronUp)
                } else {
                    (i18n::t(lang, Key::ShowMore), Icon::ChevronDown)
                };
                if widgets::text_button(ui, label, Some(icon), BtnKind::Ghost, &c2).clicked() {
                    self.actions_expanded = !self.actions_expanded;
                }
            }
        });
    }

    fn scripture_card(
        &mut self,
        ui: &mut Ui,
        c: &Palette,
        lang: Language,
        texts: &'static i18n::Texts,
    ) {
        let mut next = false;
        egui::Frame::none()
            .fill(c.surface)
            .rounding(Rounding::same(22.0))
            .inner_margin(Margin::same(22.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 0.0;
                let (text, source) = texts.quotes[self.quote_idx % texts.quotes.len()];
                let w = ui.available_width();
                widgets::paragraph(
                    ui,
                    &format!("«{text}»"),
                    theme::serif_italic(18.0),
                    c.fg,
                    w,
                    Some(26.5),
                );
                ui.add_space(10.0);
                widgets::paragraph(
                    ui,
                    &format!("— {source}"),
                    theme::font(13.0),
                    c.fg3,
                    w,
                    Some(18.0),
                );
                ui.add_space(12.0);
                if widgets::text_button(
                    ui,
                    i18n::t(lang, Key::OtherQuote),
                    Some(Icon::Refresh),
                    BtnKind::Ghost,
                    c,
                )
                .clicked()
                {
                    next = true;
                }
            });
        if next {
            self.quote_idx = (self.quote_idx + 1) % texts.quotes.len();
        }
    }

    fn prayer_card(
        &mut self,
        ui: &mut Ui,
        c: &Palette,
        lang: Language,
        texts: &'static i18n::Texts,
    ) {
        let open = self.open_prayer;
        let mut toggle: Option<usize> = None;
        egui::Frame::none()
            .fill(c.surface)
            .rounding(Rounding::same(22.0))
            .inner_margin(Margin::same(20.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.label(
                    RichText::new(i18n::t(lang, Key::PrayerHeading))
                        .font(theme::semibold(17.5))
                        .color(c.fg),
                );
                ui.add_space(4.0);
                let w = ui.available_width();
                for (i, (title, body)) in texts.prayers.iter().enumerate() {
                    let is_open = open == Some(i);
                    if widgets::accordion_row(ui, w, title, is_open, c).clicked() {
                        toggle = Some(i);
                    }
                    if is_open {
                        ui.add_space(2.0);
                        widgets::paragraph(
                            ui,
                            body,
                            theme::serif(15.0),
                            c.fg2,
                            w - 8.0,
                            Some(23.0),
                        );
                        ui.add_space(8.0);
                    }
                }
            });
        if let Some(i) = toggle {
            self.open_prayer = if open == Some(i) { None } else { Some(i) };
        }
    }

    fn grounding_card(
        &mut self,
        ui: &mut Ui,
        c: &Palette,
        lang: Language,
        texts: &'static i18n::Texts,
    ) {
        let open = self.open_grounding;
        let mut toggle: Option<usize> = None;
        egui::Frame::none()
            .fill(c.surface)
            .rounding(Rounding::same(22.0))
            .inner_margin(Margin::same(20.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.label(
                    RichText::new(i18n::t(lang, Key::GroundingHeading))
                        .font(theme::semibold(17.5))
                        .color(c.fg),
                );
                ui.add_space(4.0);
                let w = ui.available_width();
                for (i, (title, hint)) in texts.grounding.iter().enumerate() {
                    let is_open = open == Some(i);
                    if widgets::accordion_row(ui, w, title, is_open, c).clicked() {
                        toggle = Some(i);
                    }
                    if is_open {
                        ui.add_space(2.0);
                        widgets::paragraph(
                            ui,
                            hint,
                            theme::font(14.0),
                            c.fg2,
                            w - 8.0,
                            Some(21.0),
                        );
                        ui.add_space(8.0);
                    }
                }
            });
        if let Some(i) = toggle {
            self.open_grounding = if open == Some(i) { None } else { Some(i) };
        }
    }

    // ------------------------------------------------------------------
    // Journal
    // ------------------------------------------------------------------
    fn journal_ui(&mut self, ui: &mut Ui, area: Rect, c: Palette) {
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

        ui.painter().text(
            Pos2::new(area.left(), area.top() + 20.0),
            Align2::LEFT_CENTER,
            i18n::t(lang, Key::TabJournal),
            theme::semibold(26.0),
            c.fg,
        );
        let started_pretty = NaiveDate::parse_from_str(&started, "%Y-%m-%d")
            .map(|d| short_date(lang, d))
            .unwrap_or_else(|_| started.clone());
        ui.painter().text(
            Pos2::new(area.right(), area.top() + 21.0),
            Align2::RIGHT_CENTER,
            format!("{} {started_pretty}", i18n::t(lang, Key::StartedAt)),
            theme::font(13.5),
            c.fg3,
        );

        // Summary strip.
        let sum_top = area.top() + 64.0;
        let painter = ui.painter();
        let num = painter.layout_no_wrap(
            current.to_string(),
            theme::extrabold(62.0),
            c.accent_text,
        );
        let num_w = num.size().x;
        painter.galley(
            Pos2::new(area.left(), sum_top + 46.0 - num.size().y * 0.5),
            num,
            c.accent_text,
        );
        painter.text(
            Pos2::new(area.left() + num_w + 16.0, sum_top + 36.0),
            Align2::LEFT_CENTER,
            i18n::t(lang, Key::StatDaysLower),
            theme::semibold(17.0),
            c.fg,
        );
        let stats = [
            (best.to_string(), i18n::t(lang, Key::StatBestLower)),
            (total.to_string(), i18n::t(lang, Key::StatRelapsesLower)),
            (victories.to_string(), i18n::t(lang, Key::StatVictoriesLower)),
        ];
        let stats_x = area.left() + (num_w + 330.0).min(area.width() * 0.56);
        for (i, (val, label)) in stats.iter().enumerate() {
            let x = stats_x + i as f32 * 126.0;
            painter.text(
                Pos2::new(x, sum_top + 28.0),
                Align2::LEFT_CENTER,
                val,
                theme::semibold(24.0),
                c.fg,
            );
            painter.text(
                Pos2::new(x, sum_top + 56.0),
                Align2::LEFT_CENTER,
                *label,
                theme::font(12.8),
                c.fg3,
            );
        }

        let list_top = sum_top + 96.0;
        ui.painter().text(
            Pos2::new(area.left(), list_top + 10.0),
            Align2::LEFT_CENTER,
            i18n::t(lang, Key::Records),
            theme::semibold(18.0),
            c.fg,
        );
        let list_rect = Rect::from_min_max(
            Pos2::new(area.left(), list_top + 30.0),
            area.max,
        );

        let mut jump: Option<NaiveDate> = None;
        widgets::card(ui, list_rect, &c, 22.0, 8.0, |ui| {
            if entries.is_empty() {
                let p = ui.painter();
                let center = ui.available_rect_before_wrap().center();
                p.text(
                    Pos2::new(center.x, center.y - 10.0),
                    Align2::CENTER_CENTER,
                    i18n::t(lang, Key::JournalEmpty),
                    theme::semibold(18.0),
                    c.fg2,
                );
                return;
            }
            egui::ScrollArea::vertical()
                .id_source("journal_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 0.0;
                    let w = ui.available_width();
                    let mut last_month: Option<(i32, u32)> = None;
                    for (date_str, e) in &entries {
                        let Ok(date) = NaiveDate::parse_from_str(date_str, "%Y-%m-%d") else {
                            continue;
                        };
                        let mkey = (date.year(), date.month());
                        if last_month != Some(mkey) {
                            if last_month.is_some() {
                                ui.add_space(6.0);
                            }
                            ui.add_space(4.0);
                            widgets::paragraph(
                                ui,
                                &i18n::month_title(lang, date.month(), date.year()),
                                theme::semibold(14.0),
                                c.fg2,
                                w,
                                None,
                            );
                            ui.add_space(2.0);
                            last_month = Some(mkey);
                        }
                        if journal_row(ui, w, date, e, lang, &c).clicked() {
                            jump = Some(date);
                        }
                        ui.add_space(2.0);
                    }
                    ui.add_space(4.0);
                });
        });

        if let Some(date) = jump {
            self.jump_to_day(date);
        }
    }

    // ------------------------------------------------------------------
    // Settings
    // ------------------------------------------------------------------
    fn settings_ui(&mut self, ui: &mut Ui, area: Rect, c: Palette) {
        let lang = self.lang();
        ui.painter().text(
            Pos2::new(area.left(), area.top() + 20.0),
            Align2::LEFT_CENTER,
            i18n::t(lang, Key::TabSettings),
            theme::semibold(26.0),
            c.fg,
        );

        let top = area.top() + 56.0;
        let col_w = (area.width() - COL_GAP) * 0.5;
        let left = Rect::from_min_max(
            Pos2::new(area.left(), top),
            Pos2::new(area.left() + col_w, area.bottom()),
        );
        let right = Rect::from_min_max(
            Pos2::new(left.right() + COL_GAP, top),
            area.max,
        );

        let mut new_theme: Option<Theme> = None;
        let mut new_lang: Option<Language> = None;

        ui.allocate_ui_at_rect(left, |ui| {
            ui.set_width(col_w);
            ui.spacing_mut().item_spacing.y = 0.0;
            section_title(ui, i18n::t(lang, Key::Appearance), &c);
            egui::Frame::none()
                .fill(c.surface)
                .rounding(Rounding::same(20.0))
                .inner_margin(Margin::same(22.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let theme = self.vault.as_ref().map(|v| v.data.theme).unwrap_or(Theme::Dark);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(
                                i18n::t(lang, Key::Theme).trim_end_matches(':'),
                            )
                            .font(theme::font(15.0))
                            .color(c.fg2),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let sel = if theme == Theme::Dark { 0 } else { 1 };
                            let labels = [i18n::t(lang, Key::Dark), i18n::t(lang, Key::Light)];
                            if let Some(idx) = widgets::segmented(ui, 104.0, &labels, sel, &c) {
                                new_theme = Some(if idx == 0 { Theme::Dark } else { Theme::Light });
                            }
                        });
                    });
                    ui.add_space(14.0);
                    ui.label(
                        RichText::new(
                            i18n::t(lang, Key::Language).trim_end_matches(':'),
                        )
                        .font(theme::font(15.0))
                        .color(c.fg2),
                    );
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                        for l in Language::ALL {
                            if widgets::chip(ui, l.native_name(), l == lang, &c).clicked() && l != lang {
                                new_lang = Some(l);
                            }
                        }
                    });
                });
            ui.add_space(22.0);
            section_title(ui, i18n::t(lang, Key::PasswordSection), &c);
            egui::Frame::none()
                .fill(c.surface)
                .rounding(Rounding::same(20.0))
                .inner_margin(Margin::same(22.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let w = ui.available_width();
                    widgets::paragraph(
                        ui,
                        i18n::t(lang, Key::PasswordNote),
                        theme::font(13.2),
                        c.fg3,
                        w,
                        Some(19.5),
                    );
                    ui.add_space(14.0);
                    let field = |ui: &mut Ui, label: &str, value: &mut String, hint: &str| {
                        ui.label(
                            RichText::new(label)
                                .font(theme::font(13.0))
                                .color(c.fg2),
                        );
                        ui.add_space(6.0);
                        widgets::input(ui, w, value, hint, &c);
                    };
                    field(
                        ui,
                        i18n::t(lang, Key::CurrentPassword),
                        &mut self.old_pw,
                        "",
                    );
                    ui.add_space(12.0);
                    field(
                        ui,
                        i18n::t(lang, Key::NewPassword),
                        &mut self.new_pw,
                        "",
                    );
                    ui.add_space(12.0);
                    field(
                        ui,
                        i18n::t(lang, Key::RepeatNewPassword),
                        &mut self.new_pw2,
                        "",
                    );
                    ui.add_space(14.0);
                    if widgets::button(
                        ui,
                        Vec2::new(w, 42.0),
                        i18n::t(lang, Key::ChangePassword),
                        None,
                        BtnKind::Ink,
                        &c,
                    )
                    .clicked()
                    {
                        self.change_password();
                    }
                    if !self.password_msg.is_empty() {
                        ui.add_space(10.0);
                        let col = if self.password_msg_ok {
                            c.accent_text
                        } else {
                            c.danger_text
                        };
                        widgets::paragraph(
                            ui,
                            &self.password_msg,
                            theme::font(13.2),
                            col,
                            w,
                            Some(19.0),
                        );
                    }
                });
        });

        ui.allocate_ui_at_rect(right, |ui| {
            ui.set_width(col_w);
            ui.spacing_mut().item_spacing.y = 0.0;
            section_title(ui, i18n::t(lang, Key::Privacy), &c);
            egui::Frame::none()
                .fill(c.surface)
                .rounding(Rounding::same(20.0))
                .inner_margin(Margin::same(22.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let w = ui.available_width();
                    ui.horizontal_top(|ui| {
                        let (r, _) = ui.allocate_exact_size(Vec2::new(22.0, 22.0), Sense::hover());
                        widgets::paint_icon(ui.painter(), r, Icon::Shield, c.accent_text, 1.7);
                        ui.add_space(2.0);
                        widgets::paragraph(
                            ui,
                            i18n::t(lang, Key::PrivacyText),
                            theme::font(13.8),
                            c.fg2,
                            w - 34.0,
                            Some(21.0),
                        );
                    });
                });
            ui.add_space(22.0);
            section_title(ui, i18n::t(lang, Key::Hotkeys), &c);
            egui::Frame::none()
                .fill(c.surface)
                .rounding(Rounding::same(20.0))
                .inner_margin(Margin::same(22.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let items = [
                        ("Ctrl+1…4", i18n::t(lang, Key::HotkeysTabs)),
                        ("Ctrl+E", i18n::t(lang, Key::HotkeysEmergency)),
                        ("Ctrl+L", i18n::t(lang, Key::HotkeysLock)),
                        ("Ctrl+Q", i18n::t(lang, Key::HotkeysExit)),
                        ("Enter", i18n::t(lang, Key::HotkeysLogin)),
                    ];
                    ui.columns(2, |cols| {
                        for col in 0..2 {
                            let ui = &mut cols[col];
                            let range = if col == 0 { 0..3 } else { 3..5 };
                            for i in range {
                                let (keys, action) = items[i];
                                ui.horizontal(|ui| {
                                    widgets::keycap(ui, keys, &c);
                                    ui.label(
                                        RichText::new(action)
                                            .font(theme::font(13.5))
                                            .color(c.fg2),
                                    );
                                });
                                ui.add_space(8.0);
                            }
                        }
                    });
                });
            ui.add_space(22.0);
            section_title(ui, i18n::t(lang, Key::Wipe), &c);
            egui::Frame::none()
                .fill(c.surface)
                .rounding(Rounding::same(20.0))
                .inner_margin(Margin::same(22.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let w = ui.available_width();
                    widgets::paragraph(
                        ui,
                        i18n::t(lang, Key::WipeNote),
                        theme::font(13.2),
                        c.fg3,
                        w,
                        Some(19.5),
                    );
                    ui.add_space(12.0);
                    let wipe_word = i18n::wipe_word(lang);
                    let hint = i18n::t(lang, Key::WipeHintTemplate).replace("{w}", wipe_word);
                    widgets::input(ui, w, &mut self.wipe_confirm, &hint, &c);
                    ui.add_space(12.0);
                    if widgets::button(
                        ui,
                        Vec2::new(w, 42.0),
                        i18n::t(lang, Key::WipeButton),
                        Some(Icon::Trash),
                        BtnKind::DangerOutline,
                        &c,
                    )
                    .clicked()
                    {
                        self.wipe();
                    }
                    if !self.wipe_msg.is_empty() {
                        ui.add_space(10.0);
                        let col = if self.wipe_msg_ok {
                            c.fg2
                        } else {
                            c.danger_text
                        };
                        widgets::paragraph(
                            ui,
                            &self.wipe_msg,
                            theme::font(13.2),
                            col,
                            w,
                            Some(19.0),
                        );
                    }
                });
        });

        if let Some(t) = new_theme {
            self.set_theme(t);
        }
        if let Some(l) = new_lang {
            self.set_language(l);
        }
    }

    // ------------------------------------------------------------------
    // Hotkeys and state actions
    // ------------------------------------------------------------------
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
                self.ui_language = v.data.language;
                write_language(&self.data_path, v.data.language);
                self.vault = Some(v);
                self.select_day(today);
                self.action_done = vec![false; 12];
                self.actions_expanded = false;
                self.open_prayer = None;
                self.open_grounding = None;
                self.focus_password = false;
                self.error.clear();
                self.password.clear();
                self.tab = Tab::Calendar;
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
                let today = model::today();
                self.select_day(today);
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
        self.day_editing = false;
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
        self.day_editing = false;
        if let Some(e) = self.vault.as_ref().and_then(|v| v.data.entry(date)).cloned() {
            self.trigger_input = e.trigger;
            self.note_input = e.note;
        } else {
            self.trigger_input.clear();
            self.note_input.clear();
        }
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
        self.day_editing = false;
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
            self.password_msg_ok = false;
            return;
        }
        if self.new_pw != self.new_pw2 {
            self.password_msg = i18n::t(lang, Key::ErrPasswordMismatch).to_string();
            self.password_msg_ok = false;
            return;
        }
        let path = self.data_path.clone();
        let old = self.old_pw.clone();
        if Vault::open(&path, &old).is_err() {
            self.password_msg = i18n::t(lang, Key::MsgCurrentWrong).to_string();
            self.password_msg_ok = false;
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
                self.password_msg_ok = true;
                self.old_pw.clear();
                self.new_pw.clear();
                self.new_pw2.clear();
            }
            Err(e) => {
                self.password_msg = format!("{e:#}");
                self.password_msg_ok = false;
            }
        }
    }

    fn wipe(&mut self) {
        let lang = self.lang();
        let word = i18n::wipe_word(lang);
        if self.wipe_confirm.trim() != word {
            self.wipe_msg = i18n::t(lang, Key::MsgWipeConfirmTemplate).replace("{w}", word);
            self.wipe_msg_ok = false;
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
                self.wipe_msg_ok = true;
                self.wipe_confirm.clear();
            }
            Err(e) => {
                self.wipe_msg = format!("{e:#}");
                self.wipe_msg_ok = false;
            }
        }
    }
}

fn section_title(ui: &mut Ui, text: &str, c: &Palette) {
    ui.label(
        RichText::new(text)
            .font(theme::semibold(17.0))
            .color(c.fg),
    );
    ui.add_space(10.0);
}

fn journal_row(
    ui: &mut Ui,
    width: f32,
    date: NaiveDate,
    e: &Entry,
    lang: Language,
    c: &Palette,
) -> egui::Response {
    let content_x = 112.0;
    let content_w = (width - content_x - 16.0).max(60.0);
    let trigger = e.trigger.trim();
    let note = e.note.trim();
    let trigger_w = if trigger.is_empty() {
        0.0
    } else {
        let g = ui
            .painter()
            .layout_no_wrap(trigger.to_owned(), theme::semibold(12.8), c.danger_text);
        g.size().x + 22.0
    };
    let note_galley = if note.is_empty() {
        None
    } else {
        Some(ui.painter().layout(
            note.to_owned(),
            theme::font(14.8),
            c.fg2,
            content_w,
        ))
    };
    let content_h = if trigger.is_empty() { 0.0 } else { 26.0 }
        + if trigger.is_empty() || note.is_empty() { 0.0 } else { 8.0 }
        + note_galley.as_ref().map(|g| g.size().y).unwrap_or(0.0);
    let h = (content_h + 22.0).max(62.0);

    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, h), Sense::click());
    let painter = ui.painter();
    let hovered = resp.hovered();
    if hovered {
        painter.rect_filled(rect, Rounding::same(14.0), c.surface_2);
    }
    let day_str = format!("{}", date.day());
    let day_galley = painter.layout_no_wrap(day_str, theme::semibold(25.0), c.fg);
    let x0 = rect.left() + 14.0;
    painter.galley(Pos2::new(x0, rect.top() + 11.0), day_galley, c.fg);
    painter.text(
        Pos2::new(x0, rect.top() + 11.0 + 36.0),
        Align2::LEFT_CENTER,
        i18n::month_genitive(lang, date.month()),
        theme::font(12.8),
        c.fg3,
    );

    let cx = rect.left() + content_x;
    let mut cy = rect.top() + 11.0;
    if !trigger.is_empty() {
        let tr = Rect::from_min_size(Pos2::new(cx, cy), Vec2::new(trigger_w, 26.0));
        painter.rect_filled(tr, Rounding::same(13.0), c.danger_wash);
        let g = painter.layout_no_wrap(trigger.to_owned(), theme::semibold(12.8), c.danger_text);
        painter.galley(
            Pos2::new(tr.center().x - g.size().x * 0.5, tr.center().y - g.size().y * 0.5),
            g,
            c.danger_text,
        );
        cy += 34.0;
    }
    if let Some(g) = note_galley {
        let gh = g.size().y;
        painter.galley(Pos2::new(cx, cy), g, c.fg2);
        let _ = gh;
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

fn short_date(lang: Language, date: NaiveDate) -> String {
    match lang {
        Language::En => format!(
            "{} {}, {}",
            i18n::month_name(lang, date.month()),
            date.day(),
            date.year()
        ),
        Language::Zh => format!("{}年{}月{}日", date.year(), date.month(), date.day()),
        _ => format!(
            "{} {} {}",
            date.day(),
            i18n::month_genitive(lang, date.month()),
            date.year()
        ),
    }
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
