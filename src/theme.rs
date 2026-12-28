use eframe::egui::{
    self, Color32, FontData, FontDefinitions, FontFamily, FontId, Margin, Rounding, Stroke,
    TextStyle,
};

use crate::model::Theme;

#[derive(Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    pub page: Color32,
    pub sidebar: Color32,
    pub surface: Color32,
    pub surface_2: Color32,
    pub surface_3: Color32,
    pub field: Color32,
    pub line: Color32,
    pub line_strong: Color32,
    pub fg: Color32,
    pub fg2: Color32,
    pub fg3: Color32,
    pub fg_disabled: Color32,
    pub accent: Color32,
    pub accent_hi: Color32,
    pub accent_text: Color32,
    pub accent_wash: Color32,
    pub accent_line: Color32,
    pub on_accent: Color32,
    pub danger: Color32,
    pub danger_text: Color32,
    pub danger_wash: Color32,
}

impl Palette {
    pub fn for_theme(theme: Theme) -> Self {
        match theme {
            Theme::Dark => Self::dark(),
            Theme::Light => Self::light(),
        }
    }

    pub fn dark() -> Self {
        Self {
            dark: true,
            page: Color32::from_rgb(0x12, 0x11, 0x0F),
            sidebar: Color32::from_rgb(0x17, 0x16, 0x13),
            surface: Color32::from_rgb(0x1D, 0x1B, 0x18),
            surface_2: Color32::from_rgb(0x28, 0x25, 0x1F),
            surface_3: Color32::from_rgb(0x36, 0x32, 0x2A),
            field: Color32::from_rgb(0x16, 0x14, 0x11),
            line: Color32::from_rgb(0x2E, 0x2B, 0x24),
            line_strong: Color32::from_rgb(0x42, 0x3E, 0x35),
            fg: Color32::from_rgb(0xF2, 0xF1, 0xED),
            fg2: Color32::from_rgb(0xC4, 0xC2, 0xBB),
            fg3: Color32::from_rgb(0x8F, 0x8D, 0x85),
            fg_disabled: Color32::from_rgb(0x5E, 0x5C, 0x56),
            accent: Color32::from_rgb(0xF0, 0xB6, 0x5A),
            accent_hi: Color32::from_rgb(0xF8, 0xCE, 0x88),
            accent_text: Color32::from_rgb(0xF0, 0xB6, 0x5A),
            accent_wash: Color32::from_rgb(0x2D, 0x24, 0x14),
            accent_line: Color32::from_rgb(0x6A, 0x50, 0x25),
            on_accent: Color32::from_rgb(0x1C, 0x15, 0x08),
            danger: Color32::from_rgb(0xDE, 0x8A, 0x75),
            danger_text: Color32::from_rgb(0xE8, 0xA0, 0x90),
            danger_wash: Color32::from_rgb(0x2C, 0x1C, 0x18),
        }
    }

    pub fn light() -> Self {
        Self {
            dark: false,
            page: Color32::from_rgb(0xF7, 0xF4, 0xED),
            sidebar: Color32::from_rgb(0xF1, 0xED, 0xE4),
            surface: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            surface_2: Color32::from_rgb(0xEF, 0xEA, 0xE0),
            surface_3: Color32::from_rgb(0xE5, 0xDF, 0xD3),
            field: Color32::from_rgb(0xF7, 0xF3, 0xEB),
            line: Color32::from_rgb(0xE6, 0xE0, 0xD4),
            line_strong: Color32::from_rgb(0xCF, 0xC7, 0xB8),
            fg: Color32::from_rgb(0x1F, 0x1E, 0x1B),
            fg2: Color32::from_rgb(0x56, 0x53, 0x4C),
            fg3: Color32::from_rgb(0x81, 0x7D, 0x74),
            fg_disabled: Color32::from_rgb(0xB0, 0xAC, 0xA2),
            accent: Color32::from_rgb(0xE8, 0xB2, 0x5A),
            accent_hi: Color32::from_rgb(0xF0, 0xC2, 0x73),
            accent_text: Color32::from_rgb(0x8F, 0x5B, 0x10),
            accent_wash: Color32::from_rgb(0xF6, 0xE8, 0xCE),
            accent_line: Color32::from_rgb(0xD8, 0xB5, 0x78),
            on_accent: Color32::from_rgb(0x24, 0x1A, 0x08),
            danger: Color32::from_rgb(0xB9, 0x54, 0x3F),
            danger_text: Color32::from_rgb(0xA2, 0x45, 0x31),
            danger_wash: Color32::from_rgb(0xF8, 0xE4, 0xDD),
        }
    }

    pub fn ink_fill(&self) -> Color32 {
        self.fg
    }

    pub fn ink_text(&self) -> Color32 {
        if self.dark {
            self.page
        } else {
            Color32::WHITE
        }
    }
}

pub fn prop_family() -> FontFamily {
    FontFamily::Proportional
}

pub fn semibold_family() -> FontFamily {
    FontFamily::Name("semibold".into())
}

pub fn extrabold_family() -> FontFamily {
    FontFamily::Name("extrabold".into())
}

pub fn serif_family() -> FontFamily {
    FontFamily::Name("serif".into())
}

pub fn serif_italic_family() -> FontFamily {
    FontFamily::Name("serif-italic".into())
}

pub fn font(size: f32) -> FontId {
    FontId::new(size, prop_family())
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, semibold_family())
}

pub fn extrabold(size: f32) -> FontId {
    FontId::new(size, extrabold_family())
}

pub fn serif(size: f32) -> FontId {
    FontId::new(size, serif_family())
}

pub fn serif_italic(size: f32) -> FontId {
    FontId::new(size, serif_italic_family())
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let r = (a.r() as f32 * (1.0 - t) + b.r() as f32 * t).round() as u8;
    let g = (a.g() as f32 * (1.0 - t) + b.g() as f32 * t).round() as u8;
    let bl = (a.b() as f32 * (1.0 - t) + b.b() as f32 * t).round() as u8;
    Color32::from_rgb(r, g, bl)
}

pub fn with_alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    let files: [(&str, &[u8]); 9] = [
        (
            "golos-medium",
            include_bytes!("../assets/fonts/GolosText-Medium.ttf"),
        ),
        (
            "golos-semibold",
            include_bytes!("../assets/fonts/GolosText-SemiBold.ttf"),
        ),
        (
            "golos-extrabold",
            include_bytes!("../assets/fonts/GolosText-ExtraBold.ttf"),
        ),
        (
            "literata",
            include_bytes!("../assets/fonts/Literata-Regular.ttf"),
        ),
        (
            "literata-italic",
            include_bytes!("../assets/fonts/Literata-Italic.ttf"),
        ),
        (
            "literata-semibold",
            include_bytes!("../assets/fonts/Literata-SemiBold.ttf"),
        ),
        (
            "noto",
            include_bytes!("../assets/fonts/NotoSans-Regular.ttf"),
        ),
        (
            "armenian",
            include_bytes!("../assets/fonts/NotoSansArmenian-Regular.ttf"),
        ),
        (
            "cjk",
            include_bytes!("../assets/fonts/NotoSansSC-Subset.otf"),
        ),
    ];

    for (name, bytes) in files {
        fonts
            .font_data
            .insert(name.to_owned(), FontData::from_static(bytes));
    }

    let fallback = ["noto", "armenian", "cjk"];

    let mut base = vec!["golos-medium".to_owned()];
    base.extend(fallback.iter().map(|s| s.to_string()));
    fonts
        .families
        .insert(FontFamily::Proportional, base.clone());

    let mut mono = vec!["golos-medium".to_owned()];
    mono.extend(fallback.iter().map(|s| s.to_string()));
    fonts.families.insert(FontFamily::Monospace, mono);

    let named: [(&str, &str); 5] = [
        ("semibold", "golos-semibold"),
        ("extrabold", "golos-extrabold"),
        ("serif", "literata"),
        ("serif-italic", "literata-italic"),
        ("serif-semibold", "literata-semibold"),
    ];
    for (family, file) in named {
        let mut list = vec![file.to_owned()];
        list.extend(fallback.iter().map(|s| s.to_string()));
        fonts.families.insert(FontFamily::Name(family.into()), list);
    }

    ctx.set_fonts(fonts);
}

pub fn apply_style(ctx: &egui::Context, c: &Palette) {
    let mut style = (*ctx.style()).clone();

    style.text_styles = [
        (TextStyle::Heading, semibold(26.0)),
        (TextStyle::Body, font(15.0)),
        (TextStyle::Monospace, font(14.0)),
        (TextStyle::Button, semibold(15.0)),
        (TextStyle::Small, font(12.5)),
    ]
    .into();

    style.spacing.item_spacing = egui::vec2(10.0, 8.0);
    style.spacing.button_padding = egui::vec2(14.0, 8.0);
    style.spacing.interact_size = egui::vec2(40.0, 34.0);
    style.spacing.menu_margin = Margin::same(8.0);
    style.spacing.scroll = egui::style::ScrollStyle::thin();

    let mut v = if c.dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };

    v.override_text_color = Some(c.fg);
    v.panel_fill = c.page;
    v.window_fill = c.surface;
    v.window_stroke = Stroke::new(1.0, c.line);
    v.window_rounding = Rounding::same(14.0);
    v.menu_rounding = Rounding::same(12.0);
    v.faint_bg_color = c.surface_2;
    v.extreme_bg_color = c.field;
    v.code_bg_color = c.surface_2;
    v.selection.bg_fill = mix(c.accent_wash, c.accent, 0.12);
    v.selection.stroke = Stroke::new(1.0, c.accent_line);
    v.hyperlink_color = c.accent_text;

    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, c.fg);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, c.line);
    v.widgets.noninteractive.bg_fill = c.surface;

    v.widgets.inactive.fg_stroke = Stroke::new(1.0, c.fg);
    v.widgets.inactive.bg_fill = c.surface_2;
    v.widgets.inactive.weak_bg_fill = c.surface_2;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, c.line);

    v.widgets.hovered.fg_stroke = Stroke::new(1.0, c.fg);
    v.widgets.hovered.bg_fill = c.surface_3;
    v.widgets.hovered.weak_bg_fill = c.surface_3;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, c.line_strong);

    v.widgets.active.fg_stroke = Stroke::new(1.0, c.fg);
    v.widgets.active.bg_fill = c.surface_3;
    v.widgets.active.weak_bg_fill = c.surface_3;
    v.widgets.active.bg_stroke = Stroke::new(1.0, c.accent_line);

    v.widgets.open.fg_stroke = Stroke::new(1.0, c.fg);
    v.widgets.open.bg_fill = c.surface_2;
    v.widgets.open.weak_bg_fill = c.surface_2;
    v.widgets.open.bg_stroke = Stroke::new(1.0, c.line);

    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.rounding = Rounding::same(10.0);
    }

    style.visuals = v;
    ctx.set_style(style);
}
