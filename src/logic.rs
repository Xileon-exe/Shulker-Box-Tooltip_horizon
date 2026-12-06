//! The original's pure logic, ported line for line, with the same constants,
//! the same comparison order and the same integer/float conversions.
//!
//! Sources (decompiled from `shulkerboxtooltip-fabric-5.4.1+26.2.jar`):
//! - `impl/util/ShulkerBoxTooltipUtil.java` (`abbreviateInteger`, RGB helpers)
//! - `impl/util/MergedItemStack.java`, `impl/util/ItemKey.java`
//! - `api/config/CompactPreviewOrder.java`
//! - `impl/renderer/ModPreviewRenderer.java`, `impl/renderer/VanillaPreviewRenderer.java`
//! - `ShulkerBoxTooltipClient.java` (preview type, key hints)
//! - `api/color/ColorKey.java` (the default colours)

use crate::config::{
    CompactPreviewOrder, Config, ItemStackMergingStrategy, PreviewPosition, Theme, TooltipType,
};

/// `PreviewType`: what the current hover shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewType {
    NoPreview,
    Compact,
    Full,
}

/// A stack seen through the port: the three things the original's `ItemKey`
/// compares (item identity and its component data) plus a count.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stack {
    /// The item id, e.g. `minecraft:shulker_box`.
    pub item: String,
    /// The stack's component data, as a stable string. Empty for a plain stack.
    pub components: String,
    pub count: i32,
}

impl Stack {
    pub fn new(item: &str, components: &str, count: i32) -> Self {
        Self {
            item: item.to_owned(),
            components: components.to_owned(),
            count,
        }
    }

    /// A stack with no item: the original's `ItemStack.EMPTY`.
    pub fn empty() -> Self {
        Self {
            item: String::new(),
            components: String::new(),
            count: 0,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.item.is_empty()
    }

    /// `MergedItemStack.copyStackWithoutComponents`: the item and its count only.
    fn without_components(&self) -> Self {
        Self {
            item: self.item.clone(),
            components: String::new(),
            count: self.count,
        }
    }

    /// `ItemStack.copy()`.
    fn copied(&self) -> Self {
        self.clone()
    }
}

/// `impl/util/ShulkerBoxTooltipUtil.abbreviateInteger`, exactly.
pub fn abbreviate_integer(count: i32) -> String {
    if count == i32::MIN {
        return "-2G".to_owned();
    }
    if count > -1000 && count < 1000 {
        return count.to_string();
    }

    let mut str = String::new();
    let mut count = count;
    if count < 0 {
        str.push('-');
        count = -count;
    }

    let decimal;
    let unit;
    let integral;
    match (count as f64).log10() as i32 {
        3 => {
            integral = count / 1000;
            decimal = count % 1000 / 100;
            unit = 'k';
        }
        4 | 5 => {
            integral = count / 1000;
            decimal = 0;
            unit = 'k';
        }
        6 => {
            integral = count / 1_000_000;
            decimal = count % 1_000_000 / 100_000;
            unit = 'M';
        }
        7 | 8 => {
            integral = count / 1_000_000;
            decimal = 0;
            unit = 'M';
        }
        _ => {
            integral = count / 1_000_000_000;
            decimal = count % 1_000_000_000 / 100_000_000;
            unit = 'G';
        }
    }

    str.push_str(&integral.to_string());
    if decimal > 0 {
        str.push('.');
        str.push_str(&decimal.to_string());
    }
    str.push(unit);
    str
}

/// `ShulkerBoxTooltipUtil.rgbToComponents`.
pub fn rgb_to_components(rgb: i32) -> [f32; 3] {
    let r = (rgb >> 16) & 0xFF;
    let g = (rgb >> 8) & 0xFF;
    let b = rgb & 0xFF;
    [r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0]
}

/// `ShulkerBoxTooltipUtil.componentsToRgb`. The original truncates with a C cast;
/// `as i32` on a float does the same for these non-negative values.
pub fn components_to_rgb(c: [f32; 3]) -> i32 {
    let r = (255.0f32 * c[0]) as i32;
    let g = (255.0f32 * c[1]) as i32;
    let b = (255.0f32 * c[2]) as i32;
    (r << 16) | (g << 8) | b
}

/// `ColorKey.ofDye`: the dye's diffuse colour, each channel clamped to 0.15.
fn dye_components(rgb: i32) -> [f32; 3] {
    let r = ((rgb >> 16) & 0xFF) as f32 / 255.0;
    let g = ((rgb >> 8) & 0xFF) as f32 / 255.0;
    let b = (rgb & 0xFF) as f32 / 255.0;
    [r.max(0.15), g.max(0.15), b.max(0.15)]
}

/// Vanilla's `DyeColor.getTextureDiffuseColor()` for the 16 colours, in the
/// original's `ColorCollection` order (white first).
pub const DYE_DIFFUSE_COLORS: [i32; 16] = [
    16_383_998,  // white
    16_351_261,  // orange
    13_061_821,  // magenta
    3_847_130,   // light blue
    16_701_501,  // yellow
    8_439_581,   // lime
    15_961_002,  // pink
    4_673_362,   // gray
    10_329_495,  // light gray
    1_481_884,   // cyan
    8_991_416,   // purple
    3_949_738,   // blue
    8_606_770,   // brown
    6_192_150,   // green
    11_546_150,  // red
    1_908_001,   // black
];

/// The original's default colour for a colour key, as `ColorKey.rgb()` returns
/// it (0xRRGGBB).
pub fn default_color_rgb(key: &str) -> i32 {
    match key {
        // `ColorKey.DEFAULT = ofRgb(16777215)`
        "default" => 16_777_215,
        // `ColorKey.ENDER_CHEST = ofRgb(740161)`
        "ender_chest" => 740_161,
        // `ColorKey.GENERIC_CONTAINER = ofRgb(16777215)`
        "generic_container" => 16_777_215,
        // `ColorKey.SHULKER_BOX = ofRgb(9922455)`
        "shulker_box" => 9_922_455,
        // `ColorKey.BUNDLE = ofRgb(8669995)`
        "bundle" => 8_669_995,
        other => {
            // `<colour>_shulker_box` and `<colour>_bundle` are `ofDye(...)`.
            if let Some(name) = other.strip_suffix("_shulker_box").or_else(|| {
                other.strip_suffix("_bundle")
            }) {
                if let Some(index) = dye_index(name) {
                    return components_to_rgb(dye_components(DYE_DIFFUSE_COLORS[index]));
                }
            }
            16_777_215
        }
    }
}

/// The `ColorCollection` order used for dye names.
pub const DYE_NAMES: [&str; 16] = [
    "white",
    "orange",
    "magenta",
    "light_blue",
    "yellow",
    "lime",
    "pink",
    "gray",
    "light_gray",
    "cyan",
    "purple",
    "blue",
    "brown",
    "green",
    "red",
    "black",
];

pub fn dye_index(name: &str) -> Option<usize> {
    DYE_NAMES.iter().position(|n| *n == name)
}

/// `ShulkerBoxPreviewProvider.getWindowColorKey`: the dye of the shulker box,
/// else the plain shulker box colour.
pub fn shulker_window_color_key(item: &str) -> String {
    if let Some(name) = item.strip_prefix("minecraft:") {
        if let Some(color) = name.strip_suffix("_shulker_box") {
            if dye_index(color).is_some() {
                return format!("{color}_shulker_box");
            }
        }
        // `minecraft:shulker_box` (no dye) and everything else.
        if name == "shulker_box" {
            return "shulker_box".to_owned();
        }
    }
    "shulker_box".to_owned()
}

/// `BundlePreviewProvider.getWindowColorKey`.
pub fn bundle_window_color_key(item: &str) -> String {
    if let Some(name) = item.strip_prefix("minecraft:") {
        if let Some(color) = name.strip_suffix("_bundle") {
            if dye_index(color).is_some() {
                return format!("{color}_bundle");
            }
        }
    }
    "bundle".to_owned()
}

/// One entry of a compact preview: several stacks of the same item merged, with
/// their slots kept (`impl/util/MergedItemStack.java`).
#[derive(Clone, Debug)]
pub struct MergedItemStack {
    merged: Stack,
    sub_items: Vec<Stack>,
    first_slot: i32,
}

impl MergedItemStack {
    fn new(slot_count: usize) -> Self {
        Self {
            merged: Stack::empty(),
            sub_items: vec![Stack::empty(); slot_count],
            first_slot: i32::MAX,
        }
    }

    /// The stack drawn for this entry: the first one, grown by every later count
    /// (`MergedItemStack.add`).
    pub fn get(&self) -> &Stack {
        &self.merged
    }

    pub fn add(&mut self, stack: &Stack, slot: usize, strategy: ItemStackMergingStrategy) {
        if slot < self.sub_items.len() {
            self.sub_items[slot] = stack.copied();
            if (slot as i32) < self.first_slot {
                self.first_slot = slot as i32;
            }

            if self.merged.is_empty() {
                self.merged = if strategy == ItemStackMergingStrategy::Ignore {
                    stack.without_components()
                } else {
                    stack.copied()
                };
            } else {
                // `ItemStack.grow` is a plain int add in Java: wrap like it.
                self.merged.count = self.merged.count.wrapping_add(stack.count);
            }
        }
    }

    pub fn get_sub_stack(&self, slot: i32) -> &Stack {
        if slot >= 0 && (slot as usize) < self.sub_items.len() {
            &self.sub_items[slot as usize]
        } else {
            &self.sub_items[0..0].first().unwrap_or(&EMPTY_STACK)
        }
    }

    pub fn first_slot(&self) -> i32 {
        self.first_slot
    }

    /// `MergedItemStack.compareTo`: ascending count, then descending first slot.
    fn compare_to(&self, other: &Self) -> std::cmp::Ordering {
        let ret = self.merged.count.wrapping_sub(other.merged.count);
        if ret != 0 {
            ret.cmp(&0)
        } else {
            other.first_slot.cmp(&self.first_slot)
        }
    }

    /// `getFirstSlot` as a comparator key.
    fn first_slot_key(&self) -> i32 {
        self.first_slot
    }
}

static EMPTY_STACK: Stack = Stack {
    item: String::new(),
    components: String::new(),
    count: 0,
};

/// `ItemKey`'s equality: the same item, and the same components unless the
/// strategy ignores them.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct ItemKey {
    item: String,
    components: String,
}

impl ItemKey {
    fn new(stack: &Stack, ignore_components: bool) -> Self {
        Self {
            item: stack.item.clone(),
            components: if ignore_components {
                String::new()
            } else {
                stack.components.clone()
            },
        }
    }
}

/// `MergedItemStack.mergeInventory`: merge the non-empty stacks of an inventory
/// by item (and components), then sort.
pub fn merge_inventory(
    inventory: &[Stack],
    max_size: usize,
    strategy: ItemStackMergingStrategy,
    order: CompactPreviewOrder,
) -> Vec<MergedItemStack> {
    let mut items = Vec::new();
    if inventory.is_empty() {
        return items;
    }

    let mut merged: Vec<(ItemKey, MergedItemStack)> = Vec::new();
    for (i, stack) in inventory.iter().enumerate() {
        if stack.is_empty() {
            continue;
        }
        let key = ItemKey::new(stack, strategy != ItemStackMergingStrategy::Separate);
        let index = match merged.iter().position(|(k, _)| *k == key) {
            Some(index) => index,
            None => {
                merged.push((key, MergedItemStack::new(max_size)));
                merged.len() - 1
            }
        };
        merged[index].1.add(stack, i, strategy);
    }

    items.extend(merged.into_iter().map(|(_, merged)| merged));
    match order {
        // `Comparator.reverseOrder()`.
        CompactPreviewOrder::StackSize => {
            items.sort_by(|a, b| b.compare_to(a));
        }
        // `Comparator.comparingInt(MergedItemStack::getFirstSlot)`.
        CompactPreviewOrder::PreviewOrder => {
            items.sort_by_key(|m| m.first_slot_key());
        }
    }
    items
}

/// `ShulkerBoxTooltipClient.getCurrentPreviewType`, exactly.
pub fn current_preview_type(
    config: &Config,
    preview_requested: bool,
    full_preview_key_pressed: bool,
    has_full_preview_mode: bool,
) -> PreviewType {
    if preview_requested && !has_full_preview_mode {
        return PreviewType::Compact;
    }
    if config.preview.swap_modes {
        if preview_requested {
            return if full_preview_key_pressed {
                PreviewType::Compact
            } else {
                PreviewType::Full
            };
        }
    } else if preview_requested {
        return if full_preview_key_pressed {
            PreviewType::Full
        } else {
            PreviewType::Compact
        };
    }
    PreviewType::NoPreview
}

/// `PreviewType`'s translation key (`api/PreviewType.java`).
pub fn preview_type_lang_key(preview_type: PreviewType) -> &'static str {
    match preview_type {
        PreviewType::NoPreview => "shulkerboxtooltip.preview_type.no_preview",
        PreviewType::Compact => "shulkerboxtooltip.preview_type.compact",
        PreviewType::Full => "shulkerboxtooltip.preview_type.full",
    }
}

/// A piece of a tooltip hint line with the colour the original gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HintSegment {
    pub text: String,
    /// `true` for the original's `ChatFormatting.GOLD` prefix, `false` for its
    /// `ChatFormatting.WHITE` text.
    pub gold: bool,
}

impl HintSegment {
    fn gold(text: String) -> Self {
        Self { text, gold: true }
    }

    fn white(text: String) -> Self {
        Self { text, gold: false }
    }
}

/// The preview key hint: `ShulkerBoxTooltipClient.getPreviewKeyTooltipHint`.
///
/// `preview_key` and `full_preview_key` are the bound keys' display names.
pub fn preview_key_hint(
    config: &Config,
    preview_requested: bool,
    full_preview_key_pressed: bool,
    has_full_preview_mode: bool,
    preview_key: &str,
    full_preview_key: &str,
    compact_hint: &str,
    full_hint: &str,
) -> Option<Vec<HintSegment>> {
    if preview_requested && full_preview_key_pressed {
        return None;
    }
    if !has_full_preview_mode && preview_requested {
        return None;
    }

    let mut segments = Vec::new();
    if preview_requested {
        segments.push(HintSegment::gold(full_preview_key.to_owned()));
        if !config.preview.always_on {
            segments.push(HintSegment::gold(format!("+{preview_key}")));
        }
    } else {
        segments.push(HintSegment::gold(preview_key.to_owned()));
    }
    segments.push(HintSegment::gold(": ".to_owned()));

    let content = if current_preview_type(
        config,
        preview_requested,
        full_preview_key_pressed,
        has_full_preview_mode,
    ) == PreviewType::NoPreview
    {
        if config.preview.swap_modes {
            full_hint
        } else {
            compact_hint
        }
    } else if config.preview.swap_modes {
        compact_hint
    } else {
        full_hint
    };
    segments.push(HintSegment::white(content.to_owned()));
    Some(segments)
}

/// The lock key hint: `ShulkerBoxTooltipClient.getLockKeyTooltipHint`.
pub fn lock_key_hint(
    preview_requested: bool,
    lock_preview_key_pressed: bool,
    lock_key_hints_enabled: bool,
    lock_key: &str,
    lock_hint: &str,
) -> Option<Vec<HintSegment>> {
    if preview_requested && !lock_preview_key_pressed && lock_key_hints_enabled {
        return Some(vec![
            HintSegment::gold(lock_key.to_owned()),
            HintSegment::gold(": ".to_owned()),
            HintSegment::white(lock_hint.to_owned()),
        ]);
    }
    None
}

/// The two lines the original's tooltip adds for a container
/// (`BlockEntityPreviewProvider.getItemListTooltip`).
pub fn container_line(stack_count: usize, lang: &dyn Fn(&str) -> String) -> String {
    if stack_count > 0 {
        lang("container.shulkerbox.contains").replace("%s", &stack_count.to_string())
    } else {
        lang("container.shulkerbox.empty")
    }
}

/// The original's `ShulkerBoxTooltipType.VANILLA` tooltip: the first five items.
pub fn vanilla_tooltip_line(items: &[Stack], name: &dyn Fn(&str) -> String) -> String {
    let mut line = String::new();
    for stack in items.iter().take(5) {
        if !stack.is_empty() {
            if !line.is_empty() {
                line.push_str(", ");
            }
            line.push_str(&name(&stack.item));
        }
    }
    line
}

/// The preview grid's size in GUI pixels
/// (`ModPreviewRenderer.getWidth`/`getHeight`).
pub fn mod_window_size(max_row_size: i32, inv_size: i32) -> (i32, i32) {
    let columns = max_row_size.min(inv_size.max(1));
    let width = 14 + columns * 18;
    let rows = ((inv_size.max(1) as f64) / (max_row_size.max(1) as f64)).ceil() as i32;
    let height = 14 + rows * 18;
    (width, height)
}

/// `VanillaPreviewRenderer.getWidth`/`getHeight`.
pub fn vanilla_window_size(row_size: i32, inv_size: i32) -> (i32, i32) {
    let row_size = row_size.min(inv_size.max(1)).max(1);
    let width = row_size * 24;
    let rows = ((inv_size.max(1) as f64) / (row_size as f64)).ceil() as i32;
    (width, rows * 24)
}

/// `BasePreviewRenderer.getSlotAt`: the slot under a point inside the window.
pub fn slot_at(
    x: i32,
    y: i32,
    slot_x_offset: i32,
    slot_y_offset: i32,
    slot_width: i32,
    slot_height: i32,
    max_row_size: i32,
) -> i32 {
    let mut slot = -1;
    if x + 1 >= slot_x_offset && y + 1 >= slot_y_offset {
        let slot_x = (x + 1 - slot_x_offset) / slot_width;
        let slot_y = (y + 1 - slot_y_offset) / slot_height;
        if slot_x < max_row_size {
            slot = slot_x + slot_y * max_row_size;
        }
    }
    slot
}

/// `BasePreviewRenderer.setPreview`'s row-size resolution: the provider's row
/// size, else the configured default, else 9.
pub fn resolve_row_sizes(provider_max_row: i32, provider_compact_row: i32, default_row: i32) -> (i32, i32) {
    let mut compact = provider_compact_row;
    if compact <= 0 {
        compact = default_row;
    }
    if compact <= 0 {
        compact = 9;
    }
    let mut row = provider_max_row;
    if row <= 0 {
        row = compact;
    }
    (row, compact)
}

/// `BundlePreviewProvider.getMaxRowSize`: 8 when the default is 9.
pub fn bundle_max_row_size(default_row: i32) -> i32 {
    if default_row == 9 { 8 } else { default_row }
}

/// `PreviewClientTooltipComponent.getWidth`/`getHeight`: the grid is part of the
/// tooltip box only when the window sits inside it.
pub fn inside_size(size: (i32, i32), position: PreviewPosition) -> (i32, i32) {
    if position == PreviewPosition::Inside {
        size
    } else {
        (0, 0)
    }
}

/// The theme a bundle preview uses (`BundlePreviewProvider.getTheme`).
pub fn bundle_theme(theme: Theme, bundle: crate::config::BundleTheme) -> Theme {
    match bundle {
        crate::config::BundleTheme::ShulkerBoxTooltip => theme,
        crate::config::BundleTheme::Vanilla | crate::config::BundleTheme::VanillaPlus => {
            Theme::Vanilla
        }
    }
}

/// Whether the mod's own tooltip lines are added (`ShulkerBoxTooltipType.MOD`).
pub fn adds_mod_tooltip(config: &Config) -> bool {
    config.tooltip.tooltip_type == TooltipType::Mod
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{BundleTheme, CompactPreviewOrder, ItemStackMergingStrategy, PreviewPosition};

    #[test]
    fn abbreviate_integer_matches_the_original() {
        // The original's own branches, including the awkward ones.
        assert_eq!(abbreviate_integer(i32::MIN), "-2G");
        assert_eq!(abbreviate_integer(0), "0");
        assert_eq!(abbreviate_integer(999), "999");
        assert_eq!(abbreviate_integer(-999), "-999");
        assert_eq!(abbreviate_integer(1000), "1k");
        assert_eq!(abbreviate_integer(1234), "1.2k");
        // log10(9999) = 3.999… truncates to 3, so the original reads the
        // hundreds digit: 9.9k, not 9k.
        assert_eq!(abbreviate_integer(9999), "9.9k");
        assert_eq!(abbreviate_integer(10_000), "10k");
        assert_eq!(abbreviate_integer(123_456), "123k");
        assert_eq!(abbreviate_integer(1_000_000), "1M");
        assert_eq!(abbreviate_integer(1_234_567), "1.2M");
        assert_eq!(abbreviate_integer(12_345_678), "12M");
        assert_eq!(abbreviate_integer(1_000_000_000), "1G");
        assert_eq!(abbreviate_integer(-1000), "-1k");
    }

    #[test]
    fn rgb_round_trip_and_truncation() {
        assert_eq!(rgb_to_components(16_777_215), [1.0, 1.0, 1.0]);
        assert_eq!(components_to_rgb([1.0, 1.0, 1.0]), 16_777_215);
        // 740161 = 0x0B4B41
        assert_eq!(components_to_rgb(rgb_to_components(740_161)), 740_161);
        // The original truncates: 0.5*255 = 127.5 -> 127.
        assert_eq!(components_to_rgb([0.5, 0.5, 0.5]), 0x7F7F7F);
    }

    #[test]
    fn default_colors_match_the_original_constants() {
        assert_eq!(default_color_rgb("default"), 16_777_215);
        assert_eq!(default_color_rgb("shulker_box"), 9_922_455);
        assert_eq!(default_color_rgb("bundle"), 8_669_995);
        assert_eq!(default_color_rgb("ender_chest"), 740_161);
        // ofDye(WHITE) clamps to 0.15 minimum: 16383998 -> 0x253233-ish? No:
        // white is F9FFFE, every channel above 0.15, so it survives as itself.
        assert_eq!(default_color_rgb("white_shulker_box"), 0xF9_FFFE);
        // BLACK 1D1D21 -> 29/255 = 0.114 -> clamped to 0.15 -> 38 (0x26).
        assert_eq!(default_color_rgb("black_shulker_box"), 0x26_26_26);
    }

    fn inv() -> Vec<Stack> {
        vec![
            Stack::new("minecraft:stone", "", 64),   // slot 0
            Stack::empty(),                          // slot 1
            Stack::new("minecraft:dirt", "", 3),     // slot 2
            Stack::new("minecraft:stone", "", 12),   // slot 3
        ]
    }

    #[test]
    fn compact_merge_sums_counts_and_keeps_sub_stacks() {
        let merged = merge_inventory(
            &inv(),
            27,
            ItemStackMergingStrategy::Separate,
            CompactPreviewOrder::StackSize,
        );
        assert_eq!(merged.len(), 2);
        // Largest first: stone 64+12, then dirt 3.
        assert_eq!(merged[0].get().item, "minecraft:stone");
        assert_eq!(merged[0].get().count, 76);
        assert_eq!(merged[0].first_slot(), 0);
        assert_eq!(merged[1].get().item, "minecraft:dirt");
        assert_eq!(merged[1].get().count, 3);
        // The sub stack at the merged slot is the original stack.
        assert_eq!(merged[0].get_sub_stack(3).count, 12);
        assert!(merged[0].get_sub_stack(1).is_empty());
    }

    #[test]
    fn compact_order_preview_order_uses_the_first_slot() {
        let mut inventory = vec![
            Stack::new("minecraft:dirt", "", 1),
            Stack::new("minecraft:stone", "", 1),
        ];
        let merged = merge_inventory(
            &inventory,
            27,
            ItemStackMergingStrategy::Separate,
            CompactPreviewOrder::PreviewOrder,
        );
        assert_eq!(merged[0].get().item, "minecraft:dirt");
        assert_eq!(merged[1].get().item, "minecraft:stone");

        inventory.reverse();
        let merged = merge_inventory(
            &inventory,
            27,
            ItemStackMergingStrategy::Separate,
            CompactPreviewOrder::PreviewOrder,
        );
        assert_eq!(merged[0].get().item, "minecraft:stone");
    }

    #[test]
    fn merging_strategies_split_or_merge_component_data() {
        let inventory = vec![
            Stack::new("minecraft:potion", "healing", 1),
            Stack::new("minecraft:potion", "swiftness", 1),
        ];
        let separate = merge_inventory(
            &inventory,
            27,
            ItemStackMergingStrategy::Separate,
            CompactPreviewOrder::StackSize,
        );
        assert_eq!(separate.len(), 2);

        let ignored = merge_inventory(
            &inventory,
            27,
            ItemStackMergingStrategy::Ignore,
            CompactPreviewOrder::StackSize,
        );
        assert_eq!(ignored.len(), 1);
        assert_eq!(ignored[0].get().count, 2);
        // IGNORE copies the first stack without its components.
        assert_eq!(ignored[0].get().components, "");
    }

    #[test]
    fn preview_type_follows_swap_modes() {
        let mut config = Config::default();
        assert_eq!(
            current_preview_type(&config, false, false, true),
            PreviewType::NoPreview
        );
        assert_eq!(
            current_preview_type(&config, true, false, true),
            PreviewType::Compact
        );
        assert_eq!(
            current_preview_type(&config, true, true, true),
            PreviewType::Full
        );
        // No full mode available: always compact.
        assert_eq!(
            current_preview_type(&config, true, true, false),
            PreviewType::Compact
        );

        config.preview.swap_modes = true;
        assert_eq!(
            current_preview_type(&config, true, false, true),
            PreviewType::Full
        );
        assert_eq!(
            current_preview_type(&config, true, true, true),
            PreviewType::Compact
        );
        assert_eq!(
            current_preview_type(&config, false, false, true),
            PreviewType::NoPreview
        );
    }

    #[test]
    fn key_hints_follow_the_original_branches() {
        let config = Config::default();
        // Not pressed: "Shift: view contents".
        let hint = preview_key_hint(
            &config,
            false,
            false,
            true,
            "Left Shift",
            "Left Alt",
            "view contents",
            "view full contents",
        )
        .unwrap();
        assert_eq!(
            hint,
            vec![
                HintSegment::gold("Left Shift".into()),
                HintSegment::gold(": ".into()),
                HintSegment::white("view contents".into()),
            ]
        );

        // Compact shown: "Left Alt+Left Shift: view full contents".
        let hint = preview_key_hint(
            &config,
            true,
            false,
            true,
            "Left Shift",
            "Left Alt",
            "view contents",
            "view full contents",
        )
        .unwrap();
        assert_eq!(
            hint,
            vec![
                HintSegment::gold("Left Alt".into()),
                HintSegment::gold("+Left Shift".into()),
                HintSegment::gold(": ".into()),
                HintSegment::white("view full contents".into()),
            ]
        );

        // Full already shown: no hint.
        assert!(
            preview_key_hint(&config, true, true, true, "S", "A", "c", "f").is_none()
        );

        // Swap modes flips which hint names the next mode.
        let mut swapped = Config::default();
        swapped.preview.swap_modes = true;
        let hint = preview_key_hint(&swapped, true, false, true, "S", "A", "c", "f").unwrap();
        assert_eq!(hint.last().unwrap().text, "c");
    }

    #[test]
    fn lock_hint_needs_the_preview_and_the_lock_key_released() {
        assert_eq!(
            lock_key_hint(true, false, true, "Left Control", "lock tooltip"),
            Some(vec![
                HintSegment::gold("Left Control".into()),
                HintSegment::gold(": ".into()),
                HintSegment::white("lock tooltip".into()),
            ])
        );
        assert!(lock_key_hint(false, false, true, "C", "l").is_none());
        assert!(lock_key_hint(true, true, true, "C", "l").is_none());
        assert!(lock_key_hint(true, false, false, "C", "l").is_none());
    }

    #[test]
    fn window_sizes_match_the_renderers() {
        // 27 slots, 9 per row: 14 + 9*18 = 176 wide, 14 + 3*18 = 68 tall.
        assert_eq!(mod_window_size(9, 27), (176, 68));
        // Compact with 2 entries: one row of 2.
        assert_eq!(mod_window_size(9, 2), (50, 32));
        // Vanilla theme: 9*24 wide, 3 rows of 24.
        assert_eq!(vanilla_window_size(9, 27), (216, 72));
        assert_eq!(vanilla_window_size(9, 0), (24, 24));
    }

    #[test]
    fn slot_hit_testing_matches_the_original() {
        // Mod theme: slots start at (8, 8) and are 18x18; the original's +1
        // makes the one pixel left of a slot belong to it too.
        assert_eq!(slot_at(7, 8, 8, 8, 18, 18, 9), 0);
        assert_eq!(slot_at(6, 8, 8, 8, 18, 18, 9), -1);
        assert_eq!(slot_at(8, 8, 8, 8, 18, 18, 9), 0);
        assert_eq!(slot_at(26, 8, 8, 8, 18, 18, 9), 1);
        assert_eq!(slot_at(8, 26, 8, 8, 18, 18, 9), 9);
        // Past the last column: no slot.
        assert_eq!(slot_at(8 + 9 * 18, 8, 8, 8, 18, 18, 9), -1);
    }

    #[test]
    fn row_sizes_and_bundle_row_size() {
        assert_eq!(resolve_row_sizes(0, 0, 9), (9, 9));
        assert_eq!(resolve_row_sizes(5, 3, 9), (5, 3));
        assert_eq!(resolve_row_sizes(0, 0, 0), (9, 9));
        assert_eq!(bundle_max_row_size(9), 8);
        assert_eq!(bundle_max_row_size(6), 6);
    }

    #[test]
    fn inside_only_sizes_when_the_window_is_inside_the_tooltip() {
        assert_eq!(inside_size((176, 68), PreviewPosition::Inside), (176, 68));
        assert_eq!(inside_size((176, 68), PreviewPosition::Outside), (0, 0));
    }

    #[test]
    fn bundle_theme_and_window_colors() {
        assert_eq!(
            bundle_theme(Theme::ShulkerBoxTooltip, BundleTheme::Vanilla),
            Theme::Vanilla
        );
        assert_eq!(
            bundle_theme(Theme::ShulkerBoxTooltip, BundleTheme::VanillaPlus),
            Theme::Vanilla
        );
        assert_eq!(
            bundle_theme(Theme::ShulkerBoxTooltip, BundleTheme::ShulkerBoxTooltip),
            Theme::ShulkerBoxTooltip
        );
        assert_eq!(shulker_window_color_key("minecraft:red_shulker_box"), "red_shulker_box");
        assert_eq!(shulker_window_color_key("minecraft:shulker_box"), "shulker_box");
        assert_eq!(bundle_window_color_key("minecraft:cyan_bundle"), "cyan_bundle");
        assert_eq!(bundle_window_color_key("minecraft:bundle"), "bundle");
    }

    #[test]
    fn container_lines_use_the_vanilla_keys() {
        let lang = |key: &str| -> String {
            match key {
                "container.shulkerbox.contains" => "Contains %s stack(s)".to_owned(),
                "container.shulkerbox.empty" => "Empty".to_owned(),
                _ => key.to_owned(),
            }
        };
        assert_eq!(container_line(3, &lang), "Contains 3 stack(s)");
        assert_eq!(container_line(0, &lang), "Empty");
        let items = vec![
            Stack::new("minecraft:stone", "", 1),
            Stack::new("minecraft:dirt", "", 1),
        ];
        let name = |id: &str| id.to_owned();
        assert_eq!(
            vanilla_tooltip_line(&items, &name),
            "minecraft:stone, minecraft:dirt"
        );
    }
}

/// Which provider previews an item, as the original's provider registry decides
/// (`ShulkerBoxTooltip`'s `BlockEntityPreviewProvider` and `BundlePreviewProvider`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewKind {
    /// A shulker box: 9 columns, compact and full previews.
    ShulkerBox,
    /// A bundle: 8 columns, compact preview only.
    Bundle,
    /// Another container (chests, furnaces, hoppers...): its own row size.
    Generic(i32),
}

impl PreviewKind {
    /// Whether the full (slot-exact) preview exists for this kind.
    pub fn has_full_preview(self) -> bool {
        !matches!(self, PreviewKind::Bundle)
    }

    /// The provider's `getMaxRowSize`.
    pub fn max_row(self) -> i32 {
        match self {
            PreviewKind::ShulkerBox => 9,
            PreviewKind::Bundle => 8,
            PreviewKind::Generic(row) => row,
        }
    }
}

/// The provider an item id goes to, or `None` for an item with no preview.
pub fn preview_kind(item: &str) -> Option<PreviewKind> {
    if item.contains("shulker_box") {
        return Some(PreviewKind::ShulkerBox);
    }
    if item.contains("bundle") {
        return Some(PreviewKind::Bundle);
    }
    let row = match item {
        "minecraft:chest" | "minecraft:trapped_chest" | "minecraft:barrel" => 9,
        "minecraft:hopper" => 5,
        "minecraft:dispenser" | "minecraft:dropper" => 3,
        "minecraft:furnace" | "minecraft:blast_furnace" | "minecraft:smoker" => 3,
        "minecraft:brewing_stand" => 3,
        "minecraft:lectern" => 1,
        "minecraft:decorated_pot" => 1,
        "minecraft:chiseled_bookshelf" => 6,
        _ => return None,
    };
    Some(PreviewKind::Generic(row))
}

#[cfg(test)]
mod preview_kind_tests {
    use super::*;

    #[test]
    fn providers_match_the_original() {
        assert_eq!(preview_kind("minecraft:shulker_box"), Some(PreviewKind::ShulkerBox));
        assert_eq!(preview_kind("minecraft:red_shulker_box"), Some(PreviewKind::ShulkerBox));
        assert_eq!(preview_kind("minecraft:bundle"), Some(PreviewKind::Bundle));
        assert_eq!(preview_kind("minecraft:chest"), Some(PreviewKind::Generic(9)));
        assert_eq!(preview_kind("minecraft:hopper"), Some(PreviewKind::Generic(5)));
        assert_eq!(preview_kind("minecraft:furnace"), Some(PreviewKind::Generic(3)));
        assert_eq!(preview_kind("minecraft:stone"), None);
        assert!(!PreviewKind::Bundle.has_full_preview());
        assert!(PreviewKind::ShulkerBox.has_full_preview());
    }
}
