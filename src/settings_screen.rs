//! In-game settings screen. The host owns the persisted settings; this module
//! keeps the page, the open sections, the scroll and the keyboard focus while
//! the screen is open.
//!
//! Each tab is a list of collapsible sections (`SectionSpec`): the first one
//! starts open, the others closed, so the screen shows a few rows at a time
//! instead of everything at once. A section's rows are the settings it names,
//! in `config::SETTINGS` order, then the window colours it owns, so folding a
//! section only hides rows: no setting changes value and none is dropped.

use core::ops::Range;

use mod_api::{ClientHost, ClientModifiers, DrawContext, Text};

use crate::{config, logic};

pub const MOD_ID: &str = "shulkerboxtooltip_hzn";
/// The Controls binding that opens this screen, registered in `Mod::register`.
pub const KEY_OPEN: &str = "open_settings";
/// Its default, the key the screen used before the binding existed.
pub const KEY_OPEN_DEFAULT: &str = "key.keyboard.f8";

const FG: u32 = 0xFFE8_E8E8;
const MUTED: u32 = 0xFFAC_B7C7;
const ACCENT: u32 = 0xFF9E_B9E6;
const SECTION_BG: u32 = 0xFF2A_3443;
const SECTION_OPEN_BG: u32 = 0xFF31_3E4F;
const ROW_BG: u32 = 0xFF25_3040;
const ROW_HOVER: u32 = 0xFF39_4A60;
const ROW_FOCUS: u32 = 0xFF46_5C78;
/// A section title's row.
const SECTION_H: f32 = 18.0;
/// A setting or colour row, as before.
const ROW_H: f32 = 20.0;
/// One wheel notch: one row.
const WHEEL_STEP: f32 = ROW_H;
/// The most sections one tab has; the open state is a fixed array.
pub const SECTION_SLOTS: usize = 4;

const NO_SETTINGS: &[&str] = &[];
const NO_COLORS: Range<usize> = 0..0;

/// One collapsible section of one tab.
pub struct SectionSpec {
    /// The translation key of its title.
    pub title_key: &'static str,
    /// The title in English, for a language that has no entry for the key.
    pub title: &'static str,
    /// The settings it holds, by `config::SETTINGS` id.
    pub settings: &'static [&'static str],
    /// The window colours it holds, by index into [`colors`].
    pub colors: Range<usize>,
}

/// Every tab's sections, in the order the screen draws them.
pub const SECTIONS: [&[SectionSpec]; 4] = [
    &[
        SectionSpec {
            title_key: "shulkerboxtooltip.config.section.preview.display",
            title: "Display",
            settings: &["preview.enable", "preview.always_on", "preview.swap_modes"],
            colors: NO_COLORS,
        },
        SectionSpec {
            title_key: "shulkerboxtooltip.config.section.preview.layout",
            title: "Compact layout",
            settings: &[
                "preview.compact_preview_order",
                "preview.compact_preview_nbt_behavior",
                "preview.default_max_row_size",
                "preview.short_item_counts",
            ],
            colors: NO_COLORS,
        },
    ],
    &[
        SectionSpec {
            title_key: "shulkerboxtooltip.config.section.controls.keys",
            title: "Preview keys",
            settings: &["controls.preview_key", "controls.full_preview_key"],
            colors: NO_COLORS,
        },
        SectionSpec {
            title_key: "shulkerboxtooltip.config.section.controls.hints",
            title: "Key hints",
            settings: &["tooltip.show_key_hints"],
            colors: NO_COLORS,
        },
    ],
    &[
        SectionSpec {
            title_key: "shulkerboxtooltip.config.section.tooltip.content",
            title: "Tooltip content",
            settings: &["tooltip.type", "tooltip.loot_table_info_type"],
            colors: NO_COLORS,
        },
        SectionSpec {
            title_key: "shulkerboxtooltip.config.section.tooltip.look",
            title: "Window and themes",
            settings: &["preview.theme", "preview.theme_bundle"],
            colors: NO_COLORS,
        },
    ],
    &[
        SectionSpec {
            title_key: "shulkerboxtooltip.config.section.colors.window",
            title: "Coloured window",
            settings: &["colors.colored_preview"],
            colors: NO_COLORS,
        },
        SectionSpec {
            title_key: "shulkerboxtooltip.config.section.colors.shulker",
            title: "Shulker boxes",
            settings: NO_SETTINGS,
            colors: 0..17,
        },
        SectionSpec {
            title_key: "shulkerboxtooltip.config.section.colors.bundle",
            title: "Bundles",
            settings: NO_SETTINGS,
            colors: 17..34,
        },
        SectionSpec {
            title_key: "shulkerboxtooltip.config.section.colors.other",
            title: "Other containers",
            settings: NO_SETTINGS,
            colors: 34..35,
        },
    ],
];

/// One drawn row of the open page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    /// A section title, by section index in its tab.
    Section(usize),
    /// A setting, by index in `config::SETTINGS`.
    Setting(usize),
    /// A window colour, by index in [`colors`].
    Color(usize),
}

pub struct ScreenState {
    page: usize,
    /// The scroll of each tab, in GUI pixels.
    scroll: [f32; 4],
    /// Which sections of each tab are open; the first one starts open.
    open: [[bool; SECTION_SLOTS]; 4],
    /// The row the keyboard acts on, by index in the open page's rows.
    focus: Option<usize>,
    size: [f32; 2],
}

impl Default for ScreenState {
    fn default() -> Self {
        let mut open = [[false; SECTION_SLOTS]; 4];
        for page in &mut open {
            page[0] = true;
        }
        Self {
            page: 0,
            scroll: [0.0; 4],
            open,
            focus: None,
            size: [0.0, 0.0],
        }
    }
}

fn translated(host: &dyn ClientHost, key: &str) -> String {
    host.translate(key).unwrap_or_else(|| key.to_owned())
}

fn translated_or(host: &dyn ClientHost, key: &str, fallback: &str) -> String {
    host.translate(key)
        .filter(|text| !text.is_empty() && text != key)
        .unwrap_or_else(|| fallback.to_owned())
}

/// The 35 window colours: the shulker box's own, its 16 dyes, the bundle's
/// own, its 16 dyes, then the generic container's.
pub fn colors() -> Vec<logic::WindowColorKey> {
    let mut keys = vec![logic::WindowColorKey::ShulkerBox];
    for index in 0..16 {
        keys.push(logic::WindowColorKey::ShulkerDye(index));
    }
    keys.push(logic::WindowColorKey::Bundle);
    for index in 0..16 {
        keys.push(logic::WindowColorKey::BundleDye(index));
    }
    keys.push(logic::WindowColorKey::Generic);
    keys
}

/// The index in `config::SETTINGS` of the setting `id`.
fn setting_index(id: &str) -> Option<usize> {
    config::SETTINGS.iter().position(|setting| setting.id == id)
}

fn inside(point: [f32; 2], rect: [f32; 4]) -> bool {
    point[0] >= rect[0]
        && point[0] < rect[0] + rect[2]
        && point[1] >= rect[1]
        && point[1] < rect[1] + rect[3]
}

fn panel(size: [f32; 2]) -> [f32; 4] {
    let [width, height] = size;
    let w = (width - 20.0).min(500.0);
    let h = 218.0_f32.min(height - 12.0);
    [(width - w) / 2.0, (height - h) / 2.0, w, h]
}

/// Where the rows are drawn: under the tabs, above the bottom margin.
fn content(p: [f32; 4]) -> [f32; 4] {
    [p[0] + 8.0, p[1] + 48.0, p[2] - 16.0, p[3] - 48.0 - 18.0]
}

fn current(host: &dyn ClientHost, setting: &config::SettingSpec) -> String {
    match &setting.kind {
        config::SettingKind::Bool => {
            let on = host
                .setting_bool(setting.id)
                .unwrap_or(config::default_bool(setting.id));
            translated(host, if on { "options.on" } else { "options.off" })
        }
        config::SettingKind::Choice(options) => {
            let index = host
                .setting_choice(setting.id)
                .map(|v| v as usize)
                .unwrap_or(config::default_choice_index(setting.id));
            options
                .get(index)
                .map(|(_, key)| translated(host, key))
                .unwrap_or_default()
        }
        config::SettingKind::Range { .. } => {
            let value = host
                .setting_f64(setting.id)
                .unwrap_or(config::default_range(setting.id));
            format!("{}", value as i32)
        }
        config::SettingKind::Color => String::new(),
    }
}

fn change(host: &dyn ClientHost, setting: &config::SettingSpec, backwards: bool) {
    let value = match &setting.kind {
        config::SettingKind::Bool => (!host
            .setting_bool(setting.id)
            .unwrap_or(config::default_bool(setting.id)))
        .to_string(),
        config::SettingKind::Choice(options) => {
            let index = host
                .setting_choice(setting.id)
                .map(|v| v as usize)
                .unwrap_or(config::default_choice_index(setting.id));
            let next = if backwards {
                (index + options.len() - 1) % options.len()
            } else {
                (index + 1) % options.len()
            };
            next.to_string()
        }
        config::SettingKind::Range { min, max } => {
            let value = host
                .setting_f64(setting.id)
                .unwrap_or(config::default_range(setting.id));
            let next = if backwards {
                if value <= *min { *max } else { value - 1.0 }
            } else if value >= *max {
                *min
            } else {
                value + 1.0
            };
            next.to_string()
        }
        config::SettingKind::Color => return,
    };
    // This is the same registered key the game writes from Options > Mods.
    // set_setting invalidates its typed cache, so the preview reads it at once.
    host.set_setting(MOD_ID, setting.id, &value);
}

fn change_color(host: &dyn ClientHost, key: logic::WindowColorKey, backwards: bool) {
    let id = key.setting_key();
    let palette: Vec<u32> = (0..16)
        .map(|i| logic::WindowColorKey::ShulkerDye(i).default_rgb() as u32)
        .collect();
    let current = host.setting_color(&id).unwrap_or(key.default_rgb() as u32);
    let index = palette.iter().position(|&color| color == current);
    let next = match (index, backwards) {
        (Some(0), true) => 15,
        (Some(i), true) => i - 1,
        (Some(i), false) => (i + 1) % 16,
        (None, true) => 15,
        (None, false) => 0,
    };
    host.set_setting(MOD_ID, &id, &format!("#{:06x}", palette[next]));
}

/// The key that opens this screen, as Controls shows it, with its modifiers.
pub fn open_key(host: &dyn ClientHost) -> String {
    let (key, modifiers) = host
        .mod_key(MOD_ID, KEY_OPEN)
        .unwrap_or_else(|| (KEY_OPEN_DEFAULT.to_owned(), ClientModifiers::default()));
    let mut name = String::new();
    for (bit, label) in [(1u32, "Shift"), (2, "Ctrl"), (4, "Alt"), (8, "Super")] {
        if modifiers.bits & bit != 0 {
            name.push_str(label);
            name.push('+');
        }
    }
    let described = host
        .translate(&key)
        .filter(|text| !text.is_empty() && text != &key)
        .or_else(|| {
            key.strip_prefix("key.keyboard.")
                .map(|rest| rest.replace('.', " ").to_uppercase())
        })
        .unwrap_or_else(|| key.clone());
    name.push_str(&described);
    name
}

impl ScreenState {
    /// The rows of the open page: each section's title, then its rows when it
    /// is open.
    pub fn rows(&self) -> Vec<Row> {
        let mut rows = Vec::new();
        for (section, spec) in SECTIONS[self.page].iter().enumerate() {
            rows.push(Row::Section(section));
            if !self.open[self.page][section] {
                continue;
            }
            for id in spec.settings {
                if let Some(index) = setting_index(id) {
                    rows.push(Row::Setting(index));
                }
            }
            for color in spec.colors.clone() {
                rows.push(Row::Color(color));
            }
        }
        rows
    }

    fn row_height(row: Row) -> f32 {
        match row {
            Row::Section(_) => SECTION_H,
            _ => ROW_H,
        }
    }

    fn rows_height(&self) -> f32 {
        self.rows().iter().map(|row| Self::row_height(*row)).sum()
    }

    fn view_height(&self) -> f32 {
        content(panel(self.size))[3].max(0.0)
    }

    fn max_scroll(&self) -> f32 {
        (self.rows_height() - self.view_height()).max(0.0)
    }

    fn clamp_scroll(&mut self) {
        let max = self.max_scroll();
        self.scroll[self.page] = self.scroll[self.page].clamp(0.0, max);
    }

    /// One row per drawn row, with where it is; the same list the click reads.
    fn row_rects(&self) -> Vec<(Row, [f32; 4])> {
        let c = content(panel(self.size));
        let mut y = c[1] - self.scroll[self.page];
        let mut rects = Vec::new();
        for row in self.rows() {
            let h = Self::row_height(row);
            rects.push((row, [c[0], y, c[2], h]));
            y += h;
        }
        rects
    }

    /// Opens or closes `section` of the open page and keeps the keyboard focus
    /// on its title.
    fn toggle(&mut self, section: usize) {
        if section >= SECTIONS[self.page].len() {
            return;
        }
        self.open[self.page][section] = !self.open[self.page][section];
        self.clamp_scroll();
        self.focus = self
            .rows()
            .iter()
            .position(|row| *row == Row::Section(section));
    }

    fn scroll_to(&mut self, index: usize) {
        let c = content(panel(self.size));
        let mut y = 0.0;
        let mut top = 0.0;
        for (i, row) in self.rows().iter().enumerate() {
            if i == index {
                top = y;
                break;
            }
            y += Self::row_height(*row);
        }
        let height = self
            .rows()
            .get(index)
            .map_or(ROW_H, |row| Self::row_height(*row));
        let view = c[3];
        if top < self.scroll[self.page] {
            self.scroll[self.page] = top;
        } else if top + height > self.scroll[self.page] + view {
            self.scroll[self.page] = top + height - view;
        }
        self.clamp_scroll();
    }

    /// The wheel over the screen: `amount` is the game's scroll in y, a notch
    /// being ±1. True when the page moved.
    pub fn wheel(&mut self, amount: f32) -> bool {
        if self.max_scroll() <= 0.0 || amount == 0.0 {
            return false;
        }
        self.scroll[self.page] =
            (self.scroll[self.page] - amount * WHEEL_STEP).clamp(0.0, self.max_scroll());
        true
    }

    /// A key press on the screen. True when the screen took it, so the game
    /// does nothing else with it; Escape is left to the game, which closes it.
    pub fn key(&mut self, host: &dyn ClientHost, key: &str) -> bool {
        let rows = self.rows();
        if rows.is_empty() {
            return false;
        }
        match key {
            "key.keyboard.up" | "key.keyboard.down" => {
                let step: isize = if key == "key.keyboard.up" { -1 } else { 1 };
                let count = rows.len() as isize;
                let next = match self.focus {
                    Some(index) => (index as isize + step).rem_euclid(count),
                    None if step < 0 => count - 1,
                    None => 0,
                } as usize;
                self.focus = Some(next);
                self.scroll_to(next);
                true
            }
            "key.keyboard.tab" => {
                // The next section title: the quickest way to fold one.
                let next = rows
                    .iter()
                    .enumerate()
                    .skip(self.focus.map_or(0, |index| index + 1))
                    .find(|(_, row)| matches!(row, Row::Section(_)))
                    .or_else(|| {
                        rows.iter()
                            .enumerate()
                            .find(|(_, row)| matches!(row, Row::Section(_)))
                    })
                    .map(|(index, _)| index);
                match next {
                    Some(index) => {
                        self.focus = Some(index);
                        self.scroll_to(index);
                        true
                    }
                    None => false,
                }
            }
            "key.keyboard.left" | "key.keyboard.right" => {
                let Some(index) = self.focus else {
                    return false;
                };
                let Some(row) = rows.get(index).copied() else {
                    return false;
                };
                match row {
                    Row::Section(section) => {
                        self.toggle(section);
                        true
                    }
                    Row::Setting(setting) => {
                        change(host, &config::SETTINGS[setting], key == "key.keyboard.left");
                        true
                    }
                    Row::Color(color) => {
                        if let Some(colour) = colors().get(color) {
                            change_color(host, *colour, key == "key.keyboard.left");
                        }
                        true
                    }
                }
            }
            "key.keyboard.enter" | "key.keyboard.keypad.enter" | "key.keyboard.space" => {
                let Some(index) = self.focus else {
                    return false;
                };
                let Some(row) = rows.get(index).copied() else {
                    return false;
                };
                match row {
                    Row::Section(section) => self.toggle(section),
                    Row::Setting(setting) => change(host, &config::SETTINGS[setting], false),
                    Row::Color(color) => {
                        if let Some(colour) = colors().get(color) {
                            change_color(host, *colour, false);
                        }
                    }
                }
                true
            }
            _ => false,
        }
    }

    pub fn draw(&mut self, host: &dyn ClientHost, draw: &mut dyn DrawContext, mouse: [f32; 2]) {
        self.size = draw.size();
        let p = panel(self.size);
        let c = content(p);
        draw.fill([0.0, 0.0, draw.size()[0], draw.size()[1]], 0xAA00_0000);
        draw.fill(p, 0xFF16_1D29);
        draw.fill([p[0], p[1], p[2], 2.0], ACCENT);
        draw.text(
            &translated(host, "shulkerboxtooltip.config.title"),
            [p[0] + 12.0, p[1] + 9.0],
            FG,
            true,
        );

        // The key that opens this screen, where it is read at once: the title
        // row, on the right, as the player's own binding, not a fixed F8.
        let opening = format!(
            "{} {}",
            translated_or(host, "shulkerboxtooltip.config.open_key", "Open:"),
            open_key(host)
        );
        let opening_width = draw.text_width(&opening);
        if opening_width < p[2] - 130.0 {
            draw.text(
                &opening,
                [p[0] + p[2] - opening_width - 12.0, p[1] + 9.0],
                MUTED,
                false,
            );
        }

        let tabs = ["preview", "controls", "tooltip", "colors"];
        let tab_width = (p[2] - 24.0) / 4.0;
        for (i, tab) in tabs.iter().enumerate() {
            let rect = [
                p[0] + 12.0 + i as f32 * tab_width,
                p[1] + 25.0,
                tab_width - 3.0,
                18.0,
            ];
            draw.fill(
                rect,
                if i == self.page {
                    0xFF36_526F
                } else {
                    0xFF2A_3443
                },
            );
            draw.text(
                &translated(host, &format!("shulkerboxtooltip.config.category.{tab}")),
                [rect[0] + 5.0, rect[1] + 5.0],
                FG,
                false,
            );
        }

        self.clamp_scroll();
        let rects = self.row_rects();
        let clipped = draw.push_clip(c).is_ok();
        let mut hover = None;
        for (index, (row, rect)) in rects.iter().enumerate() {
            if rect[1] + rect[3] <= c[1] || rect[1] >= c[1] + c[3] {
                continue;
            }
            match *row {
                Row::Section(section) => {
                    let open = self.open[self.page][section];
                    let pointed = inside(mouse, *rect);
                    draw.fill(
                        *rect,
                        if pointed {
                            ROW_HOVER
                        } else if open {
                            SECTION_OPEN_BG
                        } else {
                            SECTION_BG
                        },
                    );
                    draw.text(
                        if open { "▼" } else { "▶" },
                        [rect[0] + 4.0, rect[1] + 4.0],
                        ACCENT,
                        false,
                    );
                    let spec = &SECTIONS[self.page][section];
                    draw.text(
                        &translated_or(host, spec.title_key, spec.title),
                        [rect[0] + 16.0, rect[1] + 4.0],
                        FG,
                        false,
                    );
                    if self.focus == Some(index) {
                        draw.fill([rect[0], rect[1], 2.0, rect[3]], ACCENT);
                    }
                }
                Row::Setting(setting) => {
                    let setting = &config::SETTINGS[setting];
                    self.draw_row(
                        host,
                        draw,
                        *rect,
                        setting.label_key,
                        &current(host, setting),
                        mouse,
                        self.focus == Some(index),
                    );
                    if inside(mouse, *rect) {
                        hover = Some(setting.tooltip_key);
                    }
                }
                Row::Color(color) => {
                    let keys = colors();
                    let Some(key) = keys.get(color) else {
                        continue;
                    };
                    let id = key.setting_key();
                    let rgb = host.setting_color(&id).unwrap_or(key.default_rgb() as u32);
                    self.draw_row(
                        host,
                        draw,
                        *rect,
                        &key.label_key(),
                        &format!("#{rgb:06X}"),
                        mouse,
                        self.focus == Some(index),
                    );
                    draw.fill(
                        [rect[0] + rect[2] - 74.0, rect[1] + 4.0, 11.0, 11.0],
                        0xFF00_0000 | rgb,
                    );
                    if inside(mouse, *rect) {
                        hover = Some("shulkerboxtooltip.config.option.colors.color.tooltip");
                    }
                }
            }
        }
        if clipped {
            let _ = draw.pop_clip();
        }

        // A thin bar on the right when the tab is longer than its window.
        let max = self.max_scroll();
        if max > 0.0 {
            let track = [c[0] + c[2] + 4.0, c[1], 2.0, c[3]];
            draw.fill(track, 0xFF2A_3443);
            let span = (c[3] * (c[3] / (c[3] + max))).max(6.0);
            let y = c[1] + (c[3] - span) * (self.scroll[self.page] / max);
            draw.fill([track[0], y, track[2], span], ACCENT);
        }

        if let Some(key) = hover {
            let lines: Vec<Text> = translated(host, key).lines().map(Text::literal).collect();
            let _ = draw.gui_tooltip(&lines, mouse);
        }
    }

    fn draw_row(
        &self,
        host: &dyn ClientHost,
        draw: &mut dyn DrawContext,
        r: [f32; 4],
        label: &str,
        value: &str,
        mouse: [f32; 2],
        focused: bool,
    ) {
        draw.fill(
            r,
            if inside(mouse, r) {
                ROW_HOVER
            } else if focused {
                ROW_FOCUS
            } else {
                ROW_BG
            },
        );
        if focused {
            draw.fill([r[0], r[1], 2.0, r[3]], ACCENT);
        }
        let width = draw.text_width(value);
        let label_width = (r[2] - width - 22.0).max(20.0);
        let clipped = draw
            .push_clip([r[0] + 4.0, r[1], label_width, r[3]])
            .is_ok();
        draw.text(
            &translated(host, label),
            [r[0] + 5.0, r[1] + 4.0],
            FG,
            false,
        );
        if clipped {
            let _ = draw.pop_clip();
        }
        draw.text(
            value,
            [r[0] + r[2] - width - 6.0, r[1] + 4.0],
            ACCENT,
            false,
        );
    }

    pub fn click(&mut self, host: &dyn ClientHost, mouse: [f32; 2], button: i32) -> bool {
        if button != 0 && button != 1 {
            return false;
        }
        let p = panel(self.size);
        let tab_width = (p[2] - 24.0) / 4.0;
        for i in 0..4 {
            let rect = [
                p[0] + 12.0 + i as f32 * tab_width,
                p[1] + 25.0,
                tab_width - 3.0,
                18.0,
            ];
            if inside(mouse, rect) {
                if self.page != i {
                    self.page = i;
                    self.focus = None;
                    self.clamp_scroll();
                }
                return true;
            }
        }
        let c = content(p);
        if !inside(mouse, c) {
            return false;
        }
        for (index, (row, rect)) in self.row_rects().iter().enumerate() {
            if !inside(mouse, *rect) {
                continue;
            }
            self.focus = Some(index);
            match *row {
                Row::Section(section) => self.toggle(section),
                Row::Setting(setting) => change(host, &config::SETTINGS[setting], button == 1),
                Row::Color(color) => {
                    if let Some(key) = colors().get(color) {
                        change_color(host, *key, button == 1);
                    }
                }
            }
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every registered setting is in exactly one section: folding a section
    /// hides rows, it never drops a setting.
    #[test]
    fn every_setting_is_in_exactly_one_section() {
        for id in ["preview.enable", "colors.colored_preview"] {
            assert!(setting_index(id).is_some(), "{id}");
        }
        let mut seen = vec![0usize; config::SETTINGS.len()];
        for tab in SECTIONS {
            for section in tab {
                for id in section.settings {
                    let index = setting_index(id).unwrap_or_else(|| panic!("{id} is unknown"));
                    seen[index] += 1;
                }
            }
        }
        for (index, setting) in config::SETTINGS.iter().enumerate() {
            assert_eq!(seen[index], 1, "{} is on no section or on two", setting.id);
        }
        assert_eq!(seen.iter().sum::<usize>(), config::SETTINGS.len());
    }

    /// The 35 colours are all on a section, each once: folding hides them, it
    /// never loses one.
    #[test]
    fn every_colour_is_in_exactly_one_section() {
        let keys = colors();
        assert_eq!(keys.len(), 35);
        let mut seen = vec![0usize; keys.len()];
        for section in SECTIONS[3] {
            for index in section.colors.clone() {
                seen[index] += 1;
            }
        }
        assert!(seen.iter().all(|count| *count == 1), "{seen:?}");
    }

    /// The screen starts on the first section of each tab, the others closed,
    /// and every tab has at least one section.
    #[test]
    fn the_first_section_starts_open_and_the_others_closed() {
        let state = ScreenState::default();
        for (page, tab) in SECTIONS.iter().enumerate() {
            assert!(!tab.is_empty(), "tab {page} needs a section");
            assert!(
                tab.len() <= SECTION_SLOTS,
                "tab {page} has too many sections"
            );
            for (section, _) in tab.iter().enumerate() {
                assert_eq!(state.open[page][section], section == 0, "{page}/{section}");
            }
        }
    }

    /// A closed section draws its title only; an open one draws its rows, so
    /// toggling changes what is drawn, not what is stored.
    #[test]
    fn a_closed_section_shows_its_title_only() {
        let mut state = ScreenState::default();
        state.page = 0;
        assert_eq!(
            state.rows(),
            [
                Row::Section(0),
                Row::Setting(0),
                Row::Setting(1),
                Row::Setting(2),
                Row::Section(1),
            ]
        );
        state.toggle(0);
        assert_eq!(state.rows(), [Row::Section(0), Row::Section(1)]);
        state.toggle(1);
        assert_eq!(
            state.rows(),
            [
                Row::Section(0),
                Row::Section(1),
                Row::Setting(3),
                Row::Setting(4),
                Row::Setting(5),
                Row::Setting(6),
            ]
        );
    }
}
