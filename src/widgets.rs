use std::f32::consts::PI;

use eframe::egui::{
    self, Color32, CursorIcon, FontId, Galley, Margin, Pos2, Rect, Response, RichText, Rounding,
    Sense, Shape, Stroke, Ui, Vec2,
};
use std::sync::Arc;

use crate::theme::{self, with_alpha, Palette};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Calendar,
    LifeBuoy,
    Journal,
    Sliders,
    Lock,
    Flame,
    ChevronLeft,
    ChevronRight,
    ChevronDown,
    ChevronUp,
    Check,
    Plus,
    Close,
    Refresh,
    Shield,
    Moon,
    Sun,
    Pencil,
    Trash,
    Sparkle,
    ArrowRight,
    Play,
}

fn pt(rect: Rect, s: f32, ox: f32, oy: f32, x: f32, y: f32) -> Pos2 {
    Pos2::new(ox + x * s, oy + y * s)
}

fn polyline(painter: &egui::Painter, pts: &[Pos2], width: f32, color: Color32, closed: bool) {
    if pts.len() < 2 {
        return;
    }
    let stroke = Stroke::new(width, color);
    if closed {
        painter.add(Shape::closed_line(pts.to_vec(), stroke));
    } else {
        painter.add(Shape::line(pts.to_vec(), stroke));
        painter.circle_filled(pts[0], width * 0.5, color);
        painter.circle_filled(*pts.last().unwrap(), width * 0.5, color);
    }
}

fn arc_points(center: Pos2, r: f32, start_deg: f32, end_deg: f32, n: usize) -> Vec<Pos2> {
    (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let a = (start_deg + (end_deg - start_deg) * t).to_radians();
            Pos2::new(center.x + r * a.cos(), center.y + r * a.sin())
        })
        .collect()
}

pub fn flame_points(center: Pos2, width: f32, height: f32, n: usize) -> Vec<Pos2> {
    let mut pts = Vec::with_capacity(n * 2);
    let bez = |p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), p3: (f32, f32), steps: usize| {
        let mut out = Vec::new();
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let mt = 1.0 - t;
            let x = mt * mt * mt * p0.0
                + 3.0 * mt * mt * t * p1.0
                + 3.0 * mt * t * t * p2.0
                + t * t * t * p3.0;
            let y = mt * mt * mt * p0.1
                + 3.0 * mt * mt * t * p1.1
                + 3.0 * mt * t * t * p2.1
                + t * t * t * p3.1;
            out.push(Pos2::new(
                center.x + x * width,
                center.y - y * height,
            ));
        }
        out
    };
    // From rounded bottom up the left side to the tip.
    let left = bez((0.0, -0.42), (-0.56, -0.42), (-0.52, 0.06), (0.0, 0.5), n);
    // From the tip down the right side.
    let right = bez((0.0, 0.5), (0.52, 0.06), (0.56, -0.42), (0.0, -0.42), n);
    pts.extend(left);
    pts.extend(right.into_iter().skip(1));
    pts.pop();
    pts
}

pub fn paint_flame(painter: &egui::Painter, center: Pos2, width: f32, height: f32, color: Color32) {
    let pts = flame_points(center, width, height, 18);
    painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
}

pub fn paint_logo_mark(painter: &egui::Painter, rect: Rect, c: &Palette) {
    let radius = rect.width() * 0.29;
    painter.rect_filled(rect, Rounding::same(radius), c.accent);
    painter.rect_stroke(
        rect.shrink(0.75),
        Rounding::same(radius - 0.75),
        Stroke::new(1.0, with_alpha(Color32::WHITE, if c.dark { 40 } else { 80 })),
    );
    let center = rect.center();
    paint_flame(
        painter,
        Pos2::new(center.x, center.y + rect.height() * 0.025),
        rect.width() * 0.42,
        rect.height() * 0.56,
        c.on_accent,
    );
    paint_flame(
        painter,
        Pos2::new(center.x, center.y + rect.height() * 0.10),
        rect.width() * 0.19,
        rect.height() * 0.27,
        c.accent,
    );
}

/// Big, calm lantern composition for the unlock screen.
pub fn paint_lantern(painter: &egui::Painter, rect: Rect, c: &Palette) {
    let cx = rect.center().x;
    let base_y = rect.bottom() - 16.0;
    let s = rect.width().min(rect.height() * 1.05);

    // Halo: three quiet concentric rings, flat strokes rather than a blurred gradient.
    let halo_center = Pos2::new(cx, rect.top() + rect.height() * 0.44);
    painter.circle_stroke(
        halo_center,
        s * 0.46,
        Stroke::new(1.0, with_alpha(c.accent, 18)),
    );
    painter.circle_stroke(
        halo_center,
        s * 0.39,
        Stroke::new(1.0, with_alpha(c.accent, 30)),
    );
    painter.circle_stroke(
        halo_center,
        s * 0.32,
        Stroke::new(1.0, with_alpha(c.accent, 46)),
    );

    // Rays.
    for i in 0..9 {
        let angle = (-150.0 + i as f32 * 15.0).to_radians();
        let inner = s * 0.355;
        let outer = s * (if i == 4 { 0.50 } else if i % 2 == 0 { 0.445 } else { 0.42 });
        let a = halo_center + Vec2::new(angle.cos(), angle.sin()) * inner;
        let b = halo_center + Vec2::new(angle.cos(), angle.sin()) * outer;
        let col = if i == 4 {
            with_alpha(c.accent, 180)
        } else {
            with_alpha(c.accent, 70)
        };
        polyline(painter, &[a, b], 2.0, col, false);
    }

    // Handle: a smooth rounded arch.
    let handle_w = s * 0.20;
    let handle_top = rect.top() + rect.height() * 0.24;
    let handle_y = rect.top() + rect.height() * 0.44;
    let left_x = cx - handle_w * 0.55;
    let right_x = cx + handle_w * 0.55;
    let hr = handle_w * 0.42;
    let mut handle = vec![Pos2::new(left_x, handle_y)];
    handle.push(Pos2::new(left_x, handle_top + hr));
    let arc_l = arc_points(Pos2::new(left_x + hr, handle_top + hr), hr, 180.0, 270.0, 10);
    handle.extend(arc_l.into_iter().skip(1));
    let arc_r = arc_points(Pos2::new(right_x - hr, handle_top + hr), hr, 270.0, 360.0, 10);
    handle.extend(arc_r.into_iter().skip(1));
    handle.push(Pos2::new(right_x, handle_y));
    polyline(painter, &handle, 2.4, with_alpha(c.accent, 150), false);

    // Lantern body.
    let body_w = s * 0.36;
    let body_h = s * 0.37;
    let body = Rect::from_center_size(
        Pos2::new(cx, rect.top() + rect.height() * 0.61),
        Vec2::new(body_w, body_h),
    );
    let body_r = s * 0.085;
    painter.rect_filled(body, Rounding::same(body_r), c.accent_wash);
    painter.rect_stroke(
        body,
        Rounding::same(body_r),
        Stroke::new(2.0, with_alpha(c.accent, 190)),
    );

    // Inner arch outline.
    let arch = body.shrink(s * 0.045);
    painter.rect_stroke(
        arch,
        Rounding::same((body_r - s * 0.045).max(6.0)),
        Stroke::new(1.0, with_alpha(c.accent, 70)),
    );

    // Flame in the lantern.
    let flame_center = Pos2::new(cx, body.center().y + body_h * 0.02);
    paint_flame(painter, flame_center, body_w * 0.34, body_h * 0.66, c.accent);
    paint_flame(
        painter,
        Pos2::new(cx, body.center().y + body_h * 0.10),
        body_w * 0.13, body_h * 0.27,
        c.accent_hi,
    );

    // Base plinth.
    let base = Rect::from_center_size(
        Pos2::new(cx, base_y),
        Vec2::new(s * 0.50, s * 0.028),
    );
    painter.rect_filled(base, Rounding::same(s * 0.014), with_alpha(c.accent, 95));
    let base_hi = Rect::from_center_size(
        Pos2::new(cx, base_y - s * 0.036),
        Vec2::new(s * 0.30, s * 0.022),
    );
    painter.rect_filled(
        base_hi,
        Rounding::same(s * 0.011),
        with_alpha(c.accent, 150),
    );
}

pub fn paint_icon(
    painter: &egui::Painter,
    rect: Rect,
    icon: Icon,
    color: Color32,
    stroke_px: f32,
) {
    let s = rect.width().min(rect.height()) / 24.0;
    let ox = rect.center().x - 12.0 * s;
    let oy = rect.center().y - 12.0 * s;
    let p = |x: f32, y: f32| pt(rect, s, ox, oy, x, y);
    let w = stroke_px;

    match icon {
        Icon::Calendar => {
            let r = Rect::from_min_max(p(4.0, 5.4), p(20.0, 20.2));
            painter.rect_stroke(r, Rounding::same(3.2 * s), Stroke::new(w, color));
            polyline(painter, &[p(8.2, 3.4), p(8.2, 7.4)], w, color, false);
            polyline(painter, &[p(15.8, 3.4), p(15.8, 7.4)], w, color, false);
            polyline(painter, &[p(4.8, 10.2), p(19.2, 10.2)], w, color, false);
            for (x, y) in [(8.4, 13.8), (12.0, 13.8), (15.6, 13.8), (8.4, 17.0), (12.0, 17.0)] {
                painter.circle_filled(p(x, y), 1.05 * s, color);
            }
        }
        Icon::LifeBuoy => {
            let c = p(12.0, 12.0);
            painter.circle_stroke(c, 7.8 * s, Stroke::new(w, color));
            painter.circle_stroke(c, 3.2 * s, Stroke::new(w, color));
            for deg in [45.0_f32, 135.0, 225.0, 315.0] {
                let a = deg.to_radians();
                let dir = Vec2::new(a.cos(), a.sin());
                polyline(
                    painter,
                    &[c + dir * 4.3 * s, c + dir * 7.3 * s],
                    w,
                    color,
                    false,
                );
            }
        }
        Icon::Journal => {
            let r = Rect::from_min_max(p(5.0, 3.6), p(19.0, 20.4));
            painter.rect_stroke(r, Rounding::same(3.0 * s), Stroke::new(w, color));
            polyline(painter, &[p(9.2, 4.2), p(9.2, 19.8)], w, color, false);
            polyline(painter, &[p(12.3, 8.4), p(16.2, 8.4)], w, color, false);
            polyline(painter, &[p(12.3, 12.0), p(16.2, 12.0)], w, color, false);
            polyline(painter, &[p(12.3, 15.6), p(15.0, 15.6)], w, color, false);
        }
        Icon::Sliders => {
            let rows = [(7.0, 9.2), (12.0, 15.2), (17.0, 8.0)];
            for (y, knob) in rows {
                polyline(painter, &[p(4.0, y), p(knob - 2.6, y)], w, color, false);
                polyline(painter, &[p(knob + 2.6, y), p(20.0, y)], w, color, false);
                painter.circle_stroke(p(knob, y), 2.35 * s, Stroke::new(w, color));
            }
        }
        Icon::Lock => {
            let body = Rect::from_min_max(p(5.6, 10.4), p(18.4, 20.2));
            painter.rect_stroke(body, Rounding::same(3.0 * s), Stroke::new(w, color));
            let arc = arc_points(p(12.0, 10.6), 3.7 * s, 180.0, 360.0, 12);
            polyline(painter, &arc, w, color, false);
            polyline(painter, &[p(8.3, 10.6), p(8.3, 9.6)], w, color, false);
            polyline(painter, &[p(15.7, 10.6), p(15.7, 9.6)], w, color, false);
            painter.circle_filled(p(12.0, 14.6), 1.25 * s, color);
            polyline(painter, &[p(12.0, 15.4), p(12.0, 17.2)], w, color, false);
        }
        Icon::Flame => {
            let pts = flame_points(p(12.0, 12.6), 15.0 * s, 18.0 * s, 16);
            painter.add(Shape::closed_line(pts, Stroke::new(w, color)));
        }
        Icon::ChevronLeft => {
            polyline(painter, &[p(14.5, 5.8), p(8.3, 12.0), p(14.5, 18.2)], w, color, false);
        }
        Icon::ChevronRight => {
            polyline(painter, &[p(9.5, 5.8), p(15.7, 12.0), p(9.5, 18.2)], w, color, false);
        }
        Icon::ChevronDown => {
            polyline(painter, &[p(5.8, 9.0), p(12.0, 15.2), p(18.2, 9.0)], w, color, false);
        }
        Icon::ChevronUp => {
            polyline(painter, &[p(5.8, 15.0), p(12.0, 8.8), p(18.2, 15.0)], w, color, false);
        }
        Icon::Check => {
            polyline(painter, &[p(5.2, 12.6), p(9.8, 17.0), p(18.8, 7.4)], w, color, false);
        }
        Icon::Plus => {
            polyline(painter, &[p(12.0, 5.0), p(12.0, 19.0)], w, color, false);
            polyline(painter, &[p(5.0, 12.0), p(19.0, 12.0)], w, color, false);
        }
        Icon::Close => {
            polyline(painter, &[p(6.5, 6.5), p(17.5, 17.5)], w, color, false);
            polyline(painter, &[p(17.5, 6.5), p(6.5, 17.5)], w, color, false);
        }
        Icon::Refresh => {
            let arc = arc_points(p(12.0, 12.0), 7.2 * s, -50.0, 220.0, 22);
            polyline(painter, &arc, w, color, false);
            let end = *arc.last().unwrap();
            let c = p(12.0, 12.0);
            let dir = (end - c).normalized();
            let perp = Vec2::new(-dir.y, dir.x);
            polyline(
                painter,
                &[end - dir * 3.3 * s - perp * 2.6 * s, end, end - dir * 3.3 * s + perp * 2.6 * s],
                w,
                color,
                false,
            );
        }
        Icon::Shield => {
            let pts = [
                p(12.0, 3.2),
                p(19.2, 6.0),
                p(19.2, 11.4),
                p(16.6, 16.4),
                p(12.0, 20.8),
                p(7.4, 16.4),
                p(4.8, 11.4),
                p(4.8, 6.0),
            ];
            polyline(painter, &pts, w, color, true);
            polyline(painter, &[p(8.8, 12.0), p(11.2, 14.4), p(15.6, 9.6)], w, color, false);
        }
        Icon::Moon => {
            let c = p(12.0, 12.0);
            let r = 7.4 * s;
            let big = arc_points(c, r, 55.0, 305.0, 20);
            let inner_c = p(15.6, 10.0);
            let mut small = arc_points(inner_c, 6.3 * s, 305.0, 55.0, 20);
            let mut pts = big;
            pts.append(&mut small.drain(1..).collect::<Vec<_>>().into_iter().rev().collect());
            painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        Icon::Sun => {
            painter.circle_filled(p(12.0, 12.0), 4.0 * s, color);
            for i in 0..8 {
                let a = (i as f32 * 45.0).to_radians();
                let dir = Vec2::new(a.cos(), a.sin());
                let c = p(12.0, 12.0);
                polyline(
                    painter,
                    &[c + dir * 6.4 * s, c + dir * 9.0 * s],
                    w,
                    color,
                    false,
                );
            }
        }
        Icon::Pencil => {
            let pts = [p(4.4, 19.6), p(5.4, 15.4), p(15.8, 5.0), p(19.0, 8.2), p(8.6, 18.6)];
            polyline(painter, &pts, w, color, true);
            polyline(painter, &[p(14.0, 6.8), p(17.2, 10.0)], w, color, false);
            polyline(painter, &[p(5.4, 15.4), p(8.6, 18.6)], w, color, false);
        }
        Icon::Trash => {
            polyline(painter, &[p(4.6, 6.8), p(19.4, 6.8)], w, color, false);
            polyline(painter, &[p(9.4, 6.8), p(9.4, 4.8), p(14.6, 4.8), p(14.6, 6.8)], w, color, false);
            polyline(painter, &[p(6.6, 6.8), p(7.5, 20.0), p(16.5, 20.0), p(17.4, 6.8)], w, color, false);
            polyline(painter, &[p(10.2, 10.6), p(10.4, 16.4)], w, color, false);
            polyline(painter, &[p(13.8, 10.6), p(13.6, 16.4)], w, color, false);
        }
        Icon::Sparkle => {
            let pts = [
                p(12.0, 2.8),
                p(13.9, 10.1),
                p(21.2, 12.0),
                p(13.9, 13.9),
                p(12.0, 21.2),
                p(10.1, 13.9),
                p(2.8, 12.0),
                p(10.1, 10.1),
            ];
            painter.add(Shape::convex_polygon(pts.to_vec(), color, Stroke::NONE));
        }
        Icon::ArrowRight => {
            polyline(painter, &[p(4.2, 12.0), p(19.4, 12.0)], w, color, false);
            polyline(painter, &[p(13.6, 6.2), p(19.4, 12.0), p(13.6, 17.8)], w, color, false);
        }
        Icon::Play => {
            let pts = [p(8.0, 4.8), p(19.0, 12.0), p(8.0, 19.2)];
            painter.add(Shape::convex_polygon(pts.to_vec(), color, Stroke::NONE));
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BtnKind {
    Primary,
    Ink,
    Secondary,
    Outline,
    Ghost,
    AccentSoft,
    Danger,
    DangerOutline,
    DangerGhost,
}

fn btn_colors(kind: BtnKind, hovered: bool, c: &Palette) -> (Color32, Color32, Option<Stroke>) {
    match kind {
        BtnKind::Primary => (c.accent, c.on_accent, None),
        BtnKind::Ink => (
            if hovered {
                theme::mix(c.ink_fill(), c.page, if c.dark { 0.10 } else { 0.14 })
            } else {
                c.ink_fill()
            },
            c.ink_text(),
            None,
        ),
        BtnKind::Secondary => (
            if hovered { c.surface_3 } else { c.surface_2 },
            c.fg,
            None,
        ),
        BtnKind::Outline => (
            if hovered { c.surface_2 } else { Color32::TRANSPARENT },
            c.fg,
            Some(Stroke::new(1.0, c.line_strong)),
        ),
        BtnKind::Ghost => (
            if hovered { c.surface_2 } else { Color32::TRANSPARENT },
            if hovered { c.fg } else { c.fg2 },
            None,
        ),
        BtnKind::AccentSoft => (
            if hovered {
                theme::mix(c.accent_wash, c.accent, 0.10)
            } else {
                c.accent_wash
            },
            c.accent_text,
            None,
        ),
        BtnKind::Danger => (
            if hovered {
                theme::mix(c.danger_wash, c.danger, 0.12)
            } else {
                c.danger_wash
            },
            c.danger_text,
            None,
        ),
        BtnKind::DangerOutline => (
            if hovered { c.danger_wash } else { Color32::TRANSPARENT },
            c.danger_text,
            Some(Stroke::new(1.0, with_alpha(c.danger, 150))),
        ),
        BtnKind::DangerGhost => (
            if hovered { c.danger_wash } else { Color32::TRANSPARENT },
            c.danger_text,
            None,
        ),
    }
}

fn paint_button_impl(
    ui: &mut Ui,
    size: Vec2,
    label: &str,
    font: FontId,
    icon: Option<Icon>,
    kind: BtnKind,
    c: &Palette,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let painter = ui.painter();
    let hovered = resp.hovered();
    let pressed = resp.is_pointer_button_down_on();
    let radius = 12.0_f32.min(size.y * 0.5);

    if kind == BtnKind::Primary {
        // Soft lamp glow made of flat translucent halos.
        let (a1, a2, a3) = if c.dark { (10, 14, 10) } else { (5, 9, 5) };
        painter.rect_filled(rect.expand(9.0), Rounding::same(radius + 9.0), with_alpha(c.accent, a1));
        painter.rect_filled(rect.expand(5.0), Rounding::same(radius + 5.0), with_alpha(c.accent, a2));
        painter.rect_filled(rect.expand(2.0), Rounding::same(radius + 2.0), with_alpha(c.accent, a3));
    }

    let (mut fill, mut fg, stroke) = btn_colors(kind, hovered, c);
    if pressed {
        fill = match kind {
            BtnKind::Primary => theme::mix(c.accent, c.on_accent, 0.12),
            BtnKind::Ink => theme::mix(c.ink_fill(), c.page, 0.24),
            _ => theme::mix(fill, c.fg, 0.06),
        };
    }

    if fill != Color32::TRANSPARENT {
        painter.rect_filled(rect, Rounding::same(radius), fill);
    }
    if kind == BtnKind::Primary {
        painter.rect_stroke(
            rect.shrink(0.6),
            Rounding::same((radius - 0.6).max(0.0)),
            Stroke::new(
                1.0,
                with_alpha(Color32::WHITE, if c.dark { 26 } else { 68 }),
            ),
        );
    }
    if let Some(st) = stroke {
        painter.rect_stroke(rect, Rounding::same(radius), st);
    }

    let galley = painter.layout_no_wrap(label.to_owned(), font, fg);
    let icon_size = 18.0;
    let gap = if icon.is_some() { 7.0 } else { 0.0 };
    let total = galley.size().x + if icon.is_some() { icon_size + gap } else { 0.0 };
    let mut x = rect.center().x - total * 0.5;
    if let Some(ic) = icon {
        let irect = Rect::from_center_size(
            Pos2::new(x + icon_size * 0.5, rect.center().y),
            Vec2::splat(icon_size),
        );
        paint_icon(painter, irect, ic, fg, 1.65);
        x += icon_size + gap;
    }
    let text_pos = Pos2::new(x, rect.center().y - galley.size().y * 0.5);
    let fg2 = fg;
    painter.galley(text_pos, galley, fg2);

    resp.on_hover_cursor(CursorIcon::PointingHand)
}

pub fn button(
    ui: &mut Ui,
    size: Vec2,
    label: &str,
    icon: Option<Icon>,
    kind: BtnKind,
    c: &Palette,
) -> Response {
    paint_button_impl(ui, size, label, theme::semibold(14.5), icon, kind, c)
}

pub fn text_button(
    ui: &mut Ui,
    label: &str,
    icon: Option<Icon>,
    kind: BtnKind,
    c: &Palette,
) -> Response {
    let (fg, _) = (btn_colors(kind, false, c).1, 0);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), theme::semibold(14.0), fg);
    let icon_w = if icon.is_some() { 16.0 + 6.0 } else { 0.0 };
    let w = galley.size().x + icon_w + 22.0;
    paint_button_impl(ui, Vec2::new(w, 32.0), label, theme::semibold(14.0), icon, kind, c)
}

pub fn icon_button(
    ui: &mut Ui,
    size: f32,
    icon: Icon,
    tooltip: &str,
    active: bool,
    c: &Palette,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let painter = ui.painter();
    let hovered = resp.hovered();
    if active {
        painter.rect_filled(rect, Rounding::same(10.0), c.accent_wash);
    } else if hovered {
        painter.rect_filled(rect, Rounding::same(10.0), c.surface_2);
    }
    let color = if active {
        c.accent_text
    } else if hovered {
        c.fg
    } else {
        c.fg2
    };
    let isize = (size * 0.54).clamp(15.0, 20.0);
    let irect = Rect::from_center_size(rect.center(), Vec2::splat(isize));
    paint_icon(painter, irect, icon, color, 1.65);
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    if tooltip.is_empty() {
        resp
    } else {
        resp.on_hover_text(tooltip)
    }
}

pub fn chip(ui: &mut Ui, label: &str, selected: bool, c: &Palette) -> Response {
    let font = theme::font(13.2);
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font.clone(), if selected { c.accent_text } else { c.fg2 });
    let size = Vec2::new(galley.size().x + 24.0, 30.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let painter = ui.painter();
    let hovered = resp.hovered();
    let fill = if selected {
        if hovered {
            theme::mix(c.accent_wash, c.accent, 0.10)
        } else {
            c.accent_wash
        }
    } else if hovered {
        c.surface_3
    } else {
        c.surface_2
    };
    painter.rect_filled(rect, Rounding::same(15.0), fill);
    let col = if selected {
        c.accent_text
    } else if hovered {
        c.fg
    } else {
        c.fg2
    };
    let g = painter.layout_no_wrap(label.to_owned(), font, col);
    painter.galley(
        Pos2::new(
            rect.center().x - g.size().x * 0.5,
            rect.center().y - g.size().y * 0.5,
        ),
        g,
        col,
    );
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

pub fn card(ui: &mut Ui, rect: Rect, c: &Palette, radius: f32, pad: f32, add: impl FnOnce(&mut Ui)) {
    ui.painter().rect_filled(rect, Rounding::same(radius), c.surface);
    let inner = rect.shrink(pad);
    let clip = rect.intersect(ui.clip_rect());
    ui.allocate_ui_at_rect(inner, |ui| {
        ui.set_width(inner.width());
        ui.set_clip_rect(clip);
        add(ui);
    });
}

pub fn paragraph(
    ui: &mut Ui,
    text: &str,
    font: FontId,
    color: Color32,
    width: f32,
    line_height: Option<f32>,
) -> Response {
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = width;
    job.append(
        text,
        0.0,
        egui::text::TextFormat {
            font_id: font.clone(),
            color,
            line_height,
            ..Default::default()
        },
    );
    let galley = ui.painter().layout_job(job);
    let (rect, resp) = ui.allocate_exact_size(galley.size(), Sense::hover());
    ui.painter().galley(rect.min, galley, color);
    resp
}

pub fn measure_wrapped(
    ui: &Ui,
    text: &str,
    font: FontId,
    color: Color32,
    width: f32,
    line_height: Option<f32>,
) -> Arc<Galley> {
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = width;
    job.append(
        text,
        0.0,
        egui::text::TextFormat {
            font_id: font,
            color,
            line_height,
            ..Default::default()
        },
    );
    ui.painter().layout_job(job)
}

pub fn check_row(
    ui: &mut Ui,
    width: f32,
    text: &str,
    checked: bool,
    c: &Palette,
) -> Response {
    let text_w = width - 44.0;
    let color = if checked { c.fg3 } else { c.fg };
    let galley = ui
        .painter()
        .layout(text.to_owned(), theme::font(14.2), color, text_w);
    let h = (galley.size().y + 14.0).max(34.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, h), Sense::click());
    let painter = ui.painter();
    let hovered = resp.hovered();
    if hovered {
        painter.rect_filled(rect, Rounding::same(10.0), c.surface_2);
    }
    let box_rect = Rect::from_center_size(
        Pos2::new(rect.left() + 18.0, rect.center().y),
        Vec2::splat(19.0),
    );
    if checked {
        painter.rect_filled(box_rect, Rounding::same(6.0), c.accent);
        let tick = Rect::from_center_size(box_rect.center(), Vec2::splat(13.0));
        paint_icon(painter, tick, Icon::Check, c.on_accent, 2.0);
    } else {
        painter.rect_stroke(
            box_rect,
            Rounding::same(6.0),
            Stroke::new(1.3, if hovered { c.fg3 } else { c.line_strong }),
        );
    }
    let text_x = rect.left() + 38.0;
    let text_y = rect.center().y - galley.size().y * 0.5;
    let gcol = color;
    painter.galley(Pos2::new(text_x, text_y), galley, gcol);
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

pub fn accordion_row(
    ui: &mut Ui,
    width: f32,
    title: &str,
    open: bool,
    c: &Palette,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 38.0), Sense::click());
    let painter = ui.painter();
    let hovered = resp.hovered();
    if hovered && !open {
        painter.rect_filled(rect, Rounding::same(10.0), c.surface_2);
    }
    let col = if open || hovered { c.fg } else { c.fg2 };
    let galley = painter.layout_no_wrap(title.to_owned(), theme::font(14.8), col);
    painter.galley(
        Pos2::new(rect.left() + 4.0, rect.center().y - galley.size().y * 0.5),
        galley,
        col,
    );
    let icon = if open { Icon::ChevronUp } else { Icon::ChevronDown };
    let irect = Rect::from_center_size(
        Pos2::new(rect.right() - 14.0, rect.center().y),
        Vec2::splat(16.0),
    );
    paint_icon(painter, irect, icon, if open { c.accent_text } else { c.fg3 }, 1.6);
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

pub fn input(
    ui: &mut Ui,
    width: f32,
    value: &mut String,
    hint: &str,
    c: &Palette,
) -> Response {
    let inner = egui::Frame::none()
        .fill(c.field)
        .rounding(Rounding::same(12.0))
        .stroke(Stroke::new(1.0, c.line))
        .inner_margin(Margin::symmetric(14.0, 10.0))
        .show(ui, |ui| {
            ui.set_width((width - 28.0).max(10.0));
            ui.add(
                egui::TextEdit::singleline(value)
                    .frame(false)
                    .desired_width(f32::INFINITY)
                    .font(theme::font(15.0))
                    .text_color(c.fg)
                    .hint_text(
                        RichText::new(hint)
                            .font(theme::font(14.5))
                            .color(c.fg3),
                    ),
            )
        });
    if inner.inner.has_focus() {
        ui.painter().rect_stroke(
            inner.response.rect,
            Rounding::same(12.0),
            Stroke::new(1.5, c.accent_line),
        );
    }
    inner.inner
}

pub fn textarea(
    ui: &mut Ui,
    width: f32,
    rows: usize,
    value: &mut String,
    hint: &str,
    c: &Palette,
) -> Response {
    let inner = egui::Frame::none()
        .fill(c.field)
        .rounding(Rounding::same(12.0))
        .stroke(Stroke::new(1.0, c.line))
        .inner_margin(Margin::symmetric(14.0, 11.0))
        .show(ui, |ui| {
            ui.set_width((width - 28.0).max(10.0));
            ui.add(
                egui::TextEdit::multiline(value)
                    .frame(false)
                    .desired_width(f32::INFINITY)
                    .desired_rows(rows)
                    .font(theme::font(15.0))
                    .text_color(c.fg)
                    .hint_text(
                        RichText::new(hint)
                            .font(theme::font(14.5))
                            .color(c.fg3),
                    ),
            )
        });
    if inner.inner.has_focus() {
        ui.painter().rect_stroke(
            inner.response.rect,
            Rounding::same(12.0),
            Stroke::new(1.5, c.accent_line),
        );
    }
    inner.inner
}

pub fn segmented(
    ui: &mut Ui,
    item_width: f32,
    options: &[&str],
    selected: usize,
    c: &Palette,
) -> Option<usize> {
    let pad = 3.0;
    let h = 36.0;
    let total_w = options.len() as f32 * item_width + pad * 2.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(total_w, h), Sense::click());
    let painter = ui.painter();
    painter.rect_filled(rect, Rounding::same(h * 0.5), c.surface_2);
    let pointer = resp.hover_pos();
    let mut hover_idx: Option<usize> = None;
    for (i, label) in options.iter().enumerate() {
        let x = rect.left() + pad + i as f32 * item_width;
        let irect = Rect::from_min_size(Pos2::new(x, rect.top() + pad), Vec2::new(item_width, h - pad * 2.0));
        if pointer.map(|p| irect.contains(p)).unwrap_or(false) {
            hover_idx = Some(i);
        }
        let is_sel = i == selected;
        if is_sel {
            painter.rect_filled(
                irect,
                Rounding::same((h - pad * 2.0) * 0.5),
                c.surface_3,
            );
        }
        let col = if is_sel {
            c.fg
        } else if hover_idx == Some(i) {
            c.fg
        } else {
            c.fg3
        };
        let font = if is_sel {
            theme::semibold(13.5)
        } else {
            theme::font(13.5)
        };
        let g = painter.layout_no_wrap((*label).to_owned(), font, col);
        painter.galley(
            Pos2::new(
                irect.center().x - g.size().x * 0.5,
                irect.center().y - g.size().y * 0.5,
            ),
            g,
            col,
        );
    }
    if resp.clicked() {
        if let Some(i) = hover_idx {
            if i != selected {
                return Some(i);
            }
        }
    }
    None
}

pub fn keycap(ui: &mut Ui, key: &str, c: &Palette) -> Response {
    let font = theme::semibold(12.0);
    let galley = ui
        .painter()
        .layout_no_wrap(key.to_owned(), font.clone(), c.fg2);
    let w = (galley.size().x + 18.0).max(44.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 24.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, Rounding::same(7.0), c.surface_2);
    let g = painter.layout_no_wrap(key.to_owned(), font, c.fg2);
    painter.galley(
        Pos2::new(
            rect.center().x - g.size().x * 0.5,
            rect.center().y - g.size().y * 0.5,
        ),
        g,
        c.fg2,
    );
    resp
}
