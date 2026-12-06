//! The Horizon glue: one `impl Hooks` and one `ItemPart` for container items.
//!
//! A WebAssembly guest cannot read the world, so the preview reads the item's
//! own component patch (`minecraft:container`, `minecraft:bundle_contents`)
//! and rebuilds each child stack with `ItemStack::from_nbt`. The window uses
//! the original's sizes, nine-slice background, colours and item decorations.

use mod_api::{
    self, ClientHost, Compound, HookId, Hooks, ItemPart, ItemStack, ItemTooltipEvent,
    RegistrationContext, Registrar, SettingSpec, Tag, Text, TooltipComponentDrawEvent,
    TooltipComponentEvent,
};
use mod_api::text::TextStyle;

use crate::config::{
    self, BundleTheme, CompactPreviewOrder, Config, ItemStackMergingStrategy, PreviewPosition,
    Theme, TooltipType,
};
use crate::logic::{self, PreviewKind, PreviewType, Stack};

pub const MOD_ID: &str = "shulkerboxtooltip";

/// The original's default keys: Left Shift, Left Alt, Left Control.
const PREVIEW_KEY: &str = "key.keyboard.left.shift";
const FULL_PREVIEW_KEY: &str = "key.keyboard.left.alt";
const LOCK_KEY: &str = "key.keyboard.left.control";

/// `ChatFormatting.GRAY`, as `rgba` packs it (ARGB).
const GRAY: u32 = 0xFFAA_AAAA;

/// Every item the original previews.
pub const CONTAINER_ITEMS: &[&str] = &[
    "minecraft:shulker_box",
    "minecraft:white_shulker_box",
    "minecraft:orange_shulker_box",
    "minecraft:magenta_shulker_box",
    "minecraft:light_blue_shulker_box",
    "minecraft:yellow_shulker_box",
    "minecraft:lime_shulker_box",
    "minecraft:pink_shulker_box",
    "minecraft:gray_shulker_box",
    "minecraft:light_gray_shulker_box",
    "minecraft:cyan_shulker_box",
    "minecraft:purple_shulker_box",
    "minecraft:blue_shulker_box",
    "minecraft:brown_shulker_box",
    "minecraft:green_shulker_box",
    "minecraft:red_shulker_box",
    "minecraft:black_shulker_box",
    "minecraft:bundle",
    "minecraft:white_bundle",
    "minecraft:orange_bundle",
    "minecraft:magenta_bundle",
    "minecraft:light_blue_bundle",
    "minecraft:yellow_bundle",
    "minecraft:lime_bundle",
    "minecraft:pink_bundle",
    "minecraft:gray_bundle",
    "minecraft:light_gray_bundle",
    "minecraft:cyan_bundle",
    "minecraft:purple_bundle",
    "minecraft:blue_bundle",
    "minecraft:brown_bundle",
    "minecraft:green_bundle",
    "minecraft:red_bundle",
    "minecraft:black_bundle",
    "minecraft:chest",
    "minecraft:trapped_chest",
    "minecraft:barrel",
    "minecraft:furnace",
    "minecraft:blast_furnace",
    "minecraft:smoker",
    "minecraft:dropper",
    "minecraft:dispenser",
    "minecraft:hopper",
    "minecraft:brewing_stand",
    "minecraft:lectern",
    "minecraft:decorated_pot",
    "minecraft:chiseled_bookshelf",
];

/// The mod.
#[derive(Default)]
pub struct Mod;

/// The part attached to every container item; it knows its own item id.
struct ContainerPart {
    item: &'static str,
}

/// One slot of a container, as the preview draws it.
struct SlotItem {
    id: String,
    stack: ItemStack,
}

// --- settings ---------------------------------------------------------------

fn toggle(read: &dyn Fn(&str) -> Option<String>, key: &str, default: bool) -> bool {
    match read(key).as_deref() {
        Some("true") => true,
        Some("false") => false,
        _ => default,
    }
}

fn choice(read: &dyn Fn(&str) -> Option<String>, key: &str, default: usize) -> usize {
    read(key)
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(default)
}

fn number(read: &dyn Fn(&str) -> Option<String>, key: &str, default: f64) -> f64 {
    read(key)
        .and_then(|value| value.parse::<f64>().ok())
        .unwrap_or(default)
}

fn described(mut setting: SettingSpec, key: &str) -> SettingSpec {
    setting.tooltip = Some(format!("shulkerboxtooltip.config.option.{key}.tooltip"));
    setting
}

fn label(key: &str) -> String {
    format!("shulkerboxtooltip.config.option.{key}")
}

fn toggle_setting(key: &str, default: bool) -> SettingSpec {
    described(SettingSpec::toggle(key, label(key), default), key)
}

fn choice_setting<S: Into<String>>(
    key: &str,
    options: impl IntoIterator<Item = S>,
    default: usize,
) -> SettingSpec {
    described(SettingSpec::choice(key, label(key), options, default), key)
}

fn range_setting(key: &str, min: f64, max: f64, default: f64) -> SettingSpec {
    described(
        SettingSpec::range(key, label(key), min, max, 1.0, default),
        key,
    )
}

// --- the container ----------------------------------------------------------

/// The item id and count of one stack, from its NBT form.
fn id_and_count(item: &Compound) -> Option<(String, i32)> {
    let tag = Tag::Compound(item.clone());
    let Tag::String(id) = tag.get("id")? else {
        return None;
    };
    let count = match tag.get("count") {
        Some(Tag::Int(count)) => *count,
        Some(Tag::Byte(count)) => i32::from(*count),
        _ => 1,
    };
    Some((id.to_string_lossy(), count))
}

/// The filled slots of `stack`, in slot order: `minecraft:container` for
/// container items, `minecraft:bundle_contents` for bundles.
fn slots(host: &dyn ClientHost, stack: &ItemStack) -> Vec<Option<SlotItem>> {
    let Some(components) = stack.components() else {
        return Vec::new();
    };
    let patch = Tag::Compound(components.as_nbt().clone());

    if let Some(Tag::List(items)) = patch.get("minecraft:container") {
        let mut slots: Vec<Option<SlotItem>> = (0..64).map(|_| None).collect();
        for entry in items {
            let Tag::Compound(entry_map) = entry else {
                continue;
            };
            let entry = Tag::Compound(entry_map.clone());
            let index = match entry.get("slot") {
                Some(Tag::Int(index)) => *index,
                Some(Tag::Byte(index)) => i32::from(*index),
                _ => continue,
            };
            let Some(Tag::Compound(item)) = entry.get("item") else {
                continue;
            };
            let Some((id, _)) = id_and_count(item) else {
                continue;
            };
            let Some(stack) = ItemStack::from_nbt(host, item) else {
                continue;
            };
            if let Some(slot) = slots.get_mut(index as usize) {
                *slot = Some(SlotItem { id, stack });
            }
        }
        return slots;
    }

    if let Some(Tag::List(items)) = patch.get("minecraft:bundle_contents") {
        let mut slots = Vec::new();
        for entry in items {
            let Tag::Compound(item) = entry else {
                continue;
            };
            let Some((id, _)) = id_and_count(item) else {
                continue;
            };
            let Some(stack) = ItemStack::from_nbt(host, item) else {
                continue;
            };
            slots.push(Some(SlotItem { id, stack }));
        }
        return slots;
    }

    Vec::new()
}

fn described_slots(slots: &[Option<SlotItem>]) -> Vec<Stack> {
    slots
        .iter()
        .map(|slot| match slot {
            Some(item) => Stack::new(&item.id, "", item.stack.count() as i32),
            None => Stack::empty(),
        })
        .collect()
}

// --- state ------------------------------------------------------------------

impl Mod {
    /// The settings of this session, as `register` declared them.
    fn config(host: &dyn ClientHost) -> Config {
        let mut config = Config::default();
        let read = |key: &str| host.setting(MOD_ID, key);

        config.preview.enable = toggle(&read, "preview.enable", config.preview.enable);
        config.preview.swap_modes = toggle(&read, "preview.swap_modes", config.preview.swap_modes);
        config.preview.always_on = toggle(&read, "preview.always_on", config.preview.always_on);
        config.preview.compact_preview_component_behavior =
            match choice(&read, "preview.compact_preview_nbt_behavior", 2) {
                0 => ItemStackMergingStrategy::Ignore,
                1 => ItemStackMergingStrategy::FirstItem,
                _ => ItemStackMergingStrategy::Separate,
            };
        config.preview.compact_preview_order =
            match choice(&read, "preview.compact_preview_order", 0) {
                1 => CompactPreviewOrder::PreviewOrder,
                _ => CompactPreviewOrder::StackSize,
            };
        config.preview.default_max_row_size =
            number(&read, "preview.default_max_row_size", 9.0) as i32;
        config.preview.theme = match choice(&read, "preview.theme", 0) {
            1 => Theme::Vanilla,
            _ => Theme::ShulkerBoxTooltip,
        };
        config.preview.theme_bundle = match choice(&read, "preview.theme_bundle", 0) {
            1 => BundleTheme::VanillaPlus,
            2 => BundleTheme::ShulkerBoxTooltip,
            _ => BundleTheme::Vanilla,
        };
        config.preview.position = match choice(&read, "preview.position", 0) {
            1 => PreviewPosition::Outside,
            2 => PreviewPosition::OutsideTop,
            3 => PreviewPosition::OutsideBottom,
            _ => PreviewPosition::Inside,
        };
        config.preview.short_item_counts =
            toggle(&read, "preview.short_item_counts", config.preview.short_item_counts);
        config.preview.generic_container_preview = toggle(
            &read,
            "preview.generic_container_preview",
            config.preview.generic_container_preview,
        );
        config.tooltip.show_key_hints =
            toggle(&read, "tooltip.show_key_hints", config.tooltip.show_key_hints);
        config.tooltip.tooltip_type = match choice(&read, "tooltip.type", 1) {
            0 => TooltipType::Vanilla,
            2 => TooltipType::None,
            _ => TooltipType::Mod,
        };
        config.tooltip.loot_table_info_type =
            match choice(&read, "tooltip.loot_table_info_type", 0) {
                1 => config::LootTableInfoType::Simple,
                2 => config::LootTableInfoType::Advanced,
                _ => config::LootTableInfoType::Hide,
            };
        config.tooltip.hide_shulker_box_lore = toggle(&read, "hide_shulker_box_lore", false);
        config.colors.colored_preview =
            toggle(&read, "colors.colored_preview", config.colors.colored_preview);
        config
    }

    fn preview_type(host: &dyn ClientHost, config: &Config, kind: PreviewKind) -> PreviewType {
        let requested = config.preview.always_on || host.is_key_down(PREVIEW_KEY);
        let full = host.is_key_down(FULL_PREVIEW_KEY);
        logic::current_preview_type(config, requested, full, kind.has_full_preview())
    }

    /// `ShulkerBoxTooltipClient.getTooltip`'s key hints, as tooltip lines.
    fn hint_lines(host: &dyn ClientHost, config: &Config, kind: PreviewKind) -> Vec<Text> {
        let requested = config.preview.always_on || host.is_key_down(PREVIEW_KEY);
        let full = host.is_key_down(FULL_PREVIEW_KEY);
        let lang = |key: &str| host.translate(key).unwrap_or_else(|| key.to_owned());
        let mut lines = Vec::new();

        if let Some(segments) = logic::preview_key_hint(
            config,
            requested,
            full,
            kind.has_full_preview(),
            "Shift",
            "Alt",
            &lang("shulkerboxtooltip.hint.compact"),
            &lang("shulkerboxtooltip.hint.full"),
        ) {
            lines.push(segments_to_text(segments));
        }
        if let Some(segments) = logic::lock_key_hint(
            requested,
            host.is_key_down(LOCK_KEY),
            true,
            "Ctrl",
            &lang("shulkerboxtooltip.hint.lock"),
        ) {
            lines.push(segments_to_text(segments));
        }
        lines
    }
}

/// The original's gold keys and white text, as one styled line.
fn segments_to_text(segments: Vec<logic::HintSegment>) -> Text {
    let mut text = Text::literal("");
    for segment in segments {
        let colour = if segment.gold { "gold" } else { "white" };
        let mut style = TextStyle::default();
        style.color = Some(colour.to_owned());
        text = text.append(Text::literal(segment.text).with_style(style));
    }
    text
}

// --- the preview ------------------------------------------------------------

fn window_color(id: &str, kind: PreviewKind, config: &Config) -> u32 {
    if !config.colors.colored_preview {
        return 0xFFFF_FFFF;
    }
    let key = match kind {
        PreviewKind::Bundle => logic::bundle_window_color_key(id),
        _ => logic::shulker_window_color_key(id),
    };
    0xFF00_0000 | logic::default_color_rgb(&key) as u32
}

fn count_label(short: bool, count: i32) -> Option<String> {
    if count == 1 {
        None
    } else if short {
        Some(logic::abbreviate_integer(count))
    } else {
        Some(count.to_string())
    }
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        let _ = r.register_setting(toggle_setting("preview.enable", true));
        let _ = r.register_setting(toggle_setting("preview.swap_modes", false));
        let _ = r.register_setting(toggle_setting("preview.always_on", false));
        let _ = r.register_setting(choice_setting(
            "preview.compact_preview_nbt_behavior",
            [
                "shulkerboxtooltip.config.item_stack_merging_strategy.ignore",
                "shulkerboxtooltip.config.item_stack_merging_strategy.first_item",
                "shulkerboxtooltip.config.item_stack_merging_strategy.separate",
            ],
            2,
        ));
        let _ = r.register_setting(choice_setting(
            "preview.compact_preview_order",
            [
                "shulkerboxtooltip.config.compact_preview_order.stack_size",
                "shulkerboxtooltip.config.compact_preview_order.preview_order",
            ],
            0,
        ));
        let _ = r.register_setting(range_setting("preview.default_max_row_size", 1.0, 9.0, 9.0));
        let _ = r.register_setting(choice_setting(
            "preview.theme",
            [
                config::theme_lang_key(Theme::ShulkerBoxTooltip),
                config::theme_lang_key(Theme::Vanilla),
            ],
            0,
        ));
        let _ = r.register_setting(choice_setting(
            "preview.theme_bundle",
            [
                BundleTheme::Vanilla.lang_key(),
                BundleTheme::VanillaPlus.lang_key(),
                BundleTheme::ShulkerBoxTooltip.lang_key(),
            ],
            0,
        ));
        let _ = r.register_setting(choice_setting(
            "preview.position",
            [
                PreviewPosition::Inside.lang_key(),
                PreviewPosition::Outside.lang_key(),
                PreviewPosition::OutsideTop.lang_key(),
                PreviewPosition::OutsideBottom.lang_key(),
            ],
            0,
        ));
        let _ = r.register_setting(toggle_setting("preview.short_item_counts", true));
        let _ = r.register_setting(toggle_setting("preview.generic_container_preview", true));
        let _ = r.register_setting(toggle_setting("tooltip.show_key_hints", true));
        let _ = r.register_setting(choice_setting(
            "tooltip.type",
            [
                TooltipType::Vanilla.lang_key(),
                TooltipType::Mod.lang_key(),
                TooltipType::None.lang_key(),
            ],
            1,
        ));
        let _ = r.register_setting(choice_setting(
            "tooltip.loot_table_info_type",
            [
                config::LootTableInfoType::Hide.lang_key(),
                config::LootTableInfoType::Simple.lang_key(),
                config::LootTableInfoType::Advanced.lang_key(),
            ],
            0,
        ));
        let _ = r.register_setting(toggle_setting("hide_shulker_box_lore", false));
        let _ = r.register_setting(toggle_setting("colors.colored_preview", true));

        for item in CONTAINER_ITEMS {
            let key = r.item_key(item);
            r.item_part(key, ContainerPart { item });
        }
    }

    /// The original's own tooltip line, then its key hints.
    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        let config = Self::config(host);
        if !config.preview.enable || config.tooltip.tooltip_type == TooltipType::None {
            return;
        }
        let slots = slots(host, event.stack);
        if slots.is_empty() {
            return;
        }
        let inventory = described_slots(&slots);
        let kind = if inventory.iter().any(|stack| stack.item.contains("bundle")) {
            Some(PreviewKind::Bundle)
        } else if slots.iter().any(Option::is_some) {
            Some(PreviewKind::ShulkerBox)
        } else {
            None
        };

        if config.tooltip.tooltip_type == TooltipType::Mod {
            let count = inventory.iter().filter(|stack| !stack.is_empty()).count();
            let lang = |key: &str| host.translate(key).unwrap_or_else(|| key.to_owned());
            event
                .lines
                .push((Text::literal(logic::container_line(count, &lang)), GRAY));
        }
        if config.tooltip.show_key_hints
            && let Some(kind) = kind
        {
            for line in Self::hint_lines(host, &config, kind) {
                event.lines.push((line, u32::MAX));
            }
        }
    }
}

impl ItemPart for ContainerPart {
    fn item_subscribed(&self) -> &'static [Option<HookId>] {
        &[]
    }

    /// The preview window's size, or `None` while no preview is shown.
    fn tooltip_component(
        &self,
        host: &dyn ClientHost,
        event: &mut TooltipComponentEvent<'_>,
    ) -> Option<[f32; 2]> {
        let config = Mod::config(host);
        if !config.preview.enable {
            return None;
        }
        let kind = logic::preview_kind(self.item)?;
        if kind == PreviewKind::Bundle && config.preview.theme_bundle == BundleTheme::Vanilla {
            return None;
        }
        let preview_type = Mod::preview_type(host, &config, kind);
        if preview_type == PreviewType::NoPreview {
            return None;
        }
        let slots = slots(host, event.stack);
        if slots.is_empty() {
            return None;
        }
        let inventory = described_slots(&slots);
        let (row, compact_row) = logic::resolve_row_sizes(
            kind.max_row(),
            0,
            config.preview.default_max_row_size,
        );
        let count = if preview_type == PreviewType::Full {
            inventory.len() as i32
        } else {
            logic::merge_inventory(
                &inventory,
                inventory.len().max(1),
                config.preview.compact_preview_component_behavior,
                config.preview.compact_preview_order,
            )
            .len() as i32
        };
        let (width, height) = match config.preview.theme {
            Theme::ShulkerBoxTooltip => logic::mod_window_size(row, count),
            Theme::Vanilla => logic::vanilla_window_size(compact_row, count),
        };
        let (width, height) = logic::inside_size((width, height), config.preview.position);
        Some([width as f32, height as f32])
    }

    /// The preview window, drawn where the tooltip put it.
    fn tooltip_component_draw(
        &self,
        host: &dyn ClientHost,
        event: &mut TooltipComponentDrawEvent<'_>,
    ) {
        let config = Mod::config(host);
        let Some(kind) = logic::preview_kind(self.item) else {
            return;
        };
        let slots = slots(host, event.stack);
        if slots.is_empty() {
            return;
        }
        let inventory = described_slots(&slots);
        let (row, compact_row) = logic::resolve_row_sizes(
            kind.max_row(),
            0,
            config.preview.default_max_row_size,
        );
        let preview_type = Mod::preview_type(host, &config, kind);
        let [x, y] = event.origin;
        let [width, height] = event.size;

        if config.preview.theme == Theme::ShulkerBoxTooltip {
            event.draw.gui_nine_slice(
                "shulkerboxtooltip:shulker_box_tooltip",
                [x, y, width, height],
                window_color(self.item, kind, &config),
            );
        }

        let short = config.preview.short_item_counts;
        match config.preview.theme {
            Theme::ShulkerBoxTooltip => {
                if preview_type == PreviewType::Full {
                    for (slot, item) in slots.iter().enumerate() {
                        let Some(item) = item else { continue };
                        let sx = x + 8.0 + (slot as i32 % row) as f32 * 18.0;
                        let sy = y + 8.0 + (slot as i32 / row) as f32 * 18.0;
                        event.draw.gui_draw_item_with(&item.stack, [sx, sy], None);
                    }
                } else {
                    let merged = logic::merge_inventory(
                        &inventory,
                        row as usize,
                        config.preview.compact_preview_component_behavior,
                        config.preview.compact_preview_order,
                    );
                    for (index, merged) in merged.iter().enumerate() {
                        let slot = merged.first_slot();
                        let Some(Some(item)) = slots.get(slot as usize) else {
                            continue;
                        };
                        let sx = x + 8.0 + (index as i32 % row) as f32 * 18.0;
                        let sy = y + 8.0 + (index as i32 / row) as f32 * 18.0;
                        event.draw.gui_draw_item_with(
                            &item.stack,
                            [sx, sy],
                            count_label(short, merged.get().count).as_deref(),
                        );
                    }
                }
            }
            Theme::Vanilla => {
                for (slot, item) in slots.iter().enumerate() {
                    let Some(item) = item else { continue };
                    let sx = x + (slot as i32 % compact_row) as f32 * 24.0;
                    let sy = y + (slot as i32 / compact_row) as f32 * 24.0;
                    event.draw.gui_draw_item_with(
                        &item.stack,
                        [sx + 4.0, sy + 4.0],
                        count_label(short, item.stack.count() as i32).as_deref(),
                    );
                }
            }
        }
    }
}
