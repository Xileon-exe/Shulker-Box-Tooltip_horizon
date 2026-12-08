//! In-game settings screen. The host owns the persisted settings; this module
//! only keeps the selected page while the screen is open.

use mod_api::{ClientHost, DrawContext, Text};

use crate::{config, logic};

pub const MOD_ID: &str = "shulkerboxtooltip";
const ROWS: usize = 7;
const FG: u32 = 0xFFE8_E8E8;
const MUTED: u32 = 0xFFAC_B7C7;
const ACCENT: u32 = 0xFF9E_B9E6;

#[derive(Default)]
pub struct ScreenState {
    page: usize,
    color_page: usize,
    size: [f32; 2],
}

fn translated(host: &dyn ClientHost, key: &str) -> String {
    host.translate(key).unwrap_or_else(|| key.to_owned())
}

fn colors() -> Vec<logic::WindowColorKey> {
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

fn group(setting: &config::SettingSpec) -> usize {
    if setting.id.starts_with("controls.") {
        1
    } else if setting.id.starts_with("tooltip.") || setting.id.starts_with("preview.theme") {
        2
    } else if setting.id.starts_with("colors.") {
        3
    } else {
        0
    }
}

fn rows(page: usize) -> Vec<&'static config::SettingSpec> {
    config::SETTINGS
        .iter()
        .filter(|setting| group(setting) == page)
        .collect()
}

fn inside(point: [f32; 2], rect: [f32; 4]) -> bool {
    point[0] >= rect[0]
        && point[0] < rect[0] + rect[2]
        && point[1] >= rect[1]
        && point[1] < rect[1] + rect[3]
}

fn panel(draw: &dyn DrawContext) -> [f32; 4] {
    let [width, height] = draw.size();
    let w = (width - 20.0).min(500.0);
    let h = 218.0_f32.min(height - 12.0);
    [(width - w) / 2.0, (height - h) / 2.0, w, h]
}

fn row_rect(panel: [f32; 4], index: usize) -> [f32; 4] {
    [
        panel[0] + 12.0,
        panel[1] + 48.0 + index as f32 * 21.0,
        panel[2] - 24.0,
        19.0,
    ]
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

impl ScreenState {
    pub fn draw(&mut self, host: &dyn ClientHost, draw: &mut dyn DrawContext, mouse: [f32; 2]) {
        self.size = draw.size();
        let p = panel(draw);
        draw.fill([0.0, 0.0, draw.size()[0], draw.size()[1]], 0xAA00_0000);
        draw.fill(p, 0xFF16_1D29);
        draw.fill([p[0], p[1], p[2], 2.0], ACCENT);
        draw.text(
            &translated(host, "shulkerboxtooltip.config.title"),
            [p[0] + 12.0, p[1] + 9.0],
            FG,
            true,
        );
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

        let mut hover = None;
        if self.page == 3 {
            let toggle = rows(3)[0];
            self.draw_row(
                host,
                draw,
                p,
                0,
                toggle.label_key,
                &current(host, toggle),
                mouse,
                &mut hover,
            );
            let keys = colors();
            for (i, key) in keys.iter().skip(self.color_page * 6).take(6).enumerate() {
                let id = key.setting_key();
                let color = host.setting_color(&id).unwrap_or(key.default_rgb() as u32);
                self.draw_row(
                    host,
                    draw,
                    p,
                    i + 1,
                    &key.label_key(),
                    &format!("#{color:06X}"),
                    mouse,
                    &mut hover,
                );
                let r = row_rect(p, i + 1);
                draw.fill(
                    [r[0] + r[2] - 74.0, r[1] + 4.0, 11.0, 11.0],
                    0xFF00_0000 | color,
                );
            }
            if inside(mouse, row_rect(p, 0)) {
                hover = Some(toggle.tooltip_key);
            } else if hover.is_some() {
                hover = Some("shulkerboxtooltip.config.option.colors.color.tooltip");
            }
        } else {
            for (i, setting) in rows(self.page).iter().enumerate().take(ROWS) {
                self.draw_row(
                    host,
                    draw,
                    p,
                    i,
                    setting.label_key,
                    &current(host, setting),
                    mouse,
                    &mut hover,
                );
                if inside(mouse, row_rect(p, i)) {
                    hover = Some(setting.tooltip_key);
                }
            }
        }

        if self.page == 3 {
            let page_text = format!(
                "◀  {} / {}  ▶",
                self.color_page + 1,
                colors().len().div_ceil(6)
            );
            draw.text(
                &page_text,
                [p[0] + p[2] - 100.0, p[1] + p[3] - 16.0],
                ACCENT,
                false,
            );
        }
        draw.text("F8", [p[0] + 12.0, p[1] + p[3] - 16.0], MUTED, false);
        if let Some(key) = hover {
            let lines: Vec<Text> = translated(host, key).lines().map(Text::literal).collect();
            let _ = draw.gui_tooltip(&lines, mouse);
        }
    }

    fn draw_row(
        &self,
        host: &dyn ClientHost,
        draw: &mut dyn DrawContext,
        panel: [f32; 4],
        index: usize,
        label: &str,
        value: &str,
        mouse: [f32; 2],
        hover: &mut Option<&'static str>,
    ) {
        let r = row_rect(panel, index);
        draw.fill(
            r,
            if inside(mouse, r) {
                0xFF39_4A60
            } else {
                0xFF25_3040
            },
        );
        let width = draw.text_width(value);
        let label_width = (r[2] - width - 22.0).max(20.0);
        let clipped = draw
            .push_clip([r[0] + 4.0, r[1], label_width, r[3]])
            .is_ok();
        draw.text(
            &translated(host, label),
            [r[0] + 5.0, r[1] + 5.0],
            FG,
            false,
        );
        if clipped {
            let _ = draw.pop_clip();
        }
        draw.text(
            value,
            [r[0] + r[2] - width - 6.0, r[1] + 5.0],
            ACCENT,
            false,
        );
        if inside(mouse, r) {
            *hover = Some("");
        }
    }

    pub fn click(&mut self, host: &dyn ClientHost, mouse: [f32; 2], button: i32) -> bool {
        if button != 0 && button != 1 {
            return false;
        }
        let [width, height] = self.size;
        let p = [
            (width - (width - 20.0).min(500.0)) / 2.0,
            (height - 218.0_f32.min(height - 12.0)) / 2.0,
            (width - 20.0).min(500.0),
            218.0_f32.min(height - 12.0),
        ];
        let tab_width = (p[2] - 24.0) / 4.0;
        for i in 0..4 {
            let rect = [
                p[0] + 12.0 + i as f32 * tab_width,
                p[1] + 25.0,
                tab_width - 3.0,
                18.0,
            ];
            if inside(mouse, rect) {
                self.page = i;
                return true;
            }
        }
        if self.page == 3 && mouse[1] >= p[1] + p[3] - 20.0 {
            if mouse[0] >= p[0] + p[2] - 105.0 {
                let count = colors().len().div_ceil(6);
                self.color_page = if mouse[0] < p[0] + p[2] - 55.0 {
                    (self.color_page + count - 1) % count
                } else {
                    (self.color_page + 1) % count
                };
                return true;
            }
        }
        for i in 0..ROWS {
            if !inside(mouse, row_rect(p, i)) {
                continue;
            }
            if self.page == 3 {
                if i == 0 {
                    change(host, rows(3)[0], button == 1);
                    return true;
                }
                if let Some(key) = colors().get(self.color_page * 6 + i - 1) {
                    change_color(host, *key, button == 1);
                    return true;
                }
            } else if let Some(setting) = rows(self.page).get(i) {
                change(host, setting, button == 1);
                return true;
            }
        }
        false
    }
}
