//! The original's pure logic, ported line for line from
//! Shulker Box Tooltip 5.4.1's own source (MIT), with the same constants, the
//! same comparison order and the same integer/float conversions.
//!
//! Sources:
//! - `impl/util/ShulkerBoxTooltipUtil.java` (`abbreviateInteger`, RGB helpers)
//! - `impl/util/MergedItemStack.java`, `impl/util/ItemKey.java`
//! - `impl/renderer/BasePreviewRenderer.java`, `ModPreviewRenderer.java`,
//!   `VanillaPreviewRenderer.java`
//! - `ShulkerBoxTooltipClient.java` (preview type, key hints)
//! - `impl/provider/*`, `api/provider/BlockEntityPreviewProvider.java`
//! - `api/color/ColorKey.java` (the default colours)

use crate::config::{
    BundleTheme, CompactPreviewOrder, Config, ItemStackMergingStrategy, Theme, TooltipType,
};

/// `PreviewType`: what the current hover shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewType {
    NoPreview,
    Compact,
    Full,
}

/// A stack seen through the port: what the original's `ItemKey` compares (the
/// item and its component data) plus a count.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stack {
    /// The item id, e.g. `minecraft:shulker_box`.
    pub item: String,
    /// The stack's component patch, rendered for comparison. Empty for none.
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

/// `ShulkerBoxTooltipUtil.componentsToRgb`. The original truncates with Java's
/// `(int)` cast; `as i32` does the same for these non-negative values.
pub fn components_to_rgb(c: [f32; 3]) -> i32 {
    let r = (255.0f32 * c[0]) as i32;
    let g = (255.0f32 * c[1]) as i32;
    let b = (255.0f32 * c[2]) as i32;
    (r << 16) | (g << 8) | b
}

/// `ColorKey.ofDye`: the dye's texture diffuse colour, each channel clamped up
/// to 0.15.
pub fn dye_color(rgb: i32) -> i32 {
    let c = [
        (((rgb >> 16) & 0xFF) as f32 / 255.0).max(0.15),
        (((rgb >> 8) & 0xFF) as f32 / 255.0).max(0.15),
        ((rgb & 0xFF) as f32 / 255.0).max(0.15),
    ];
    components_to_rgb(c)
}

/// Vanilla's `DyeColor.getTextureDiffuseColor()` for the 16 colours, in
/// `ColorCollection` order (white first).
pub const DYE_DIFFUSE_COLORS: [i32; 16] = [
    16_383_998, // white
    16_351_261, // orange
    13_061_821, // magenta
    3_847_130,  // light blue
    16_701_501, // yellow
    8_439_581,  // lime
    15_961_002, // pink
    4_673_362,  // gray
    10_329_495, // light gray
    1_481_884,  // cyan
    8_991_416,  // purple
    3_949_738,  // blue
    8_606_770,  // brown
    6_192_150,  // green
    11_546_150, // red
    1_908_001,  // black
];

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

/// `ColorKey.SHULKER_BOX` (`ofRgb(0x976797)`).
pub const SHULKER_BOX_COLOR: i32 = 0x97_67_97;
/// `ColorKey.BUNDLE` (`ofRgb(0x844b2b)`).
pub const BUNDLE_COLOR: i32 = 0x84_4B_2B;
/// `ColorKey.GENERIC_CONTAINER` (`ofRgb(0xffffff)`).
pub const GENERIC_CONTAINER_COLOR: i32 = 0xFF_FF_FF;

/// The colour a preview window uses for `item`, by the original's colour keys.
///
/// A dyed shulker box or bundle uses `ColorKey.ofDye` of its dye; the undyed
/// ones use their own constant; anything else is the default white.
pub fn window_color_key(item: &str) -> WindowColorKey {
    if let Some(name) = item.strip_prefix("minecraft:") {
        if let Some(color) = name.strip_suffix("_shulker_box") {
            if let Some(index) = dye_index(color) {
                return WindowColorKey::ShulkerDye(index);
            }
        }
        if name == "shulker_box" {
            return WindowColorKey::ShulkerBox;
        }
        if let Some(color) = name.strip_suffix("_bundle") {
            if let Some(index) = dye_index(color) {
                return WindowColorKey::BundleDye(index);
            }
        }
        if name == "bundle" {
            return WindowColorKey::Bundle;
        }
    }
    WindowColorKey::Generic
}

/// The 34 configurable colour keys of the original (`ShulkerBoxTooltip`'s
/// `registerColors`), in registration order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowColorKey {
    ShulkerBox,
    ShulkerDye(usize),
    Bundle,
    BundleDye(usize),
    Generic,
}

impl WindowColorKey {
    /// The setting key the original's colour registry entry has.
    pub fn setting_key(self) -> String {
        match self {
            Self::ShulkerBox => "colors.shulker_box".to_owned(),
            Self::ShulkerDye(index) => format!("colors.{}_shulker_box", DYE_NAMES[index]),
            Self::Bundle => "colors.bundle".to_owned(),
            Self::BundleDye(index) => format!("colors.{}_bundle", DYE_NAMES[index]),
            Self::Generic => "colors.generic_container".to_owned(),
        }
    }

    /// The label key: the block's or the item's own name, as the original's
    /// colour registry uses for its entries.
    pub fn label_key(self) -> String {
        match self {
            Self::ShulkerBox => "block.minecraft.shulker_box".to_owned(),
            Self::ShulkerDye(index) => format!("block.minecraft.{}_shulker_box", DYE_NAMES[index]),
            Self::Bundle => "item.minecraft.bundle".to_owned(),
            Self::BundleDye(index) => format!("item.minecraft.{}_bundle", DYE_NAMES[index]),
            Self::Generic => "shulkerboxtooltip.config.color.generic_container".to_owned(),
        }
    }

    /// `ColorKey.defaultRgb()` of this key.
    pub fn default_rgb(self) -> i32 {
        match self {
            Self::ShulkerBox => SHULKER_BOX_COLOR,
            Self::ShulkerDye(index) => dye_color(DYE_DIFFUSE_COLORS[index]),
            Self::Bundle => BUNDLE_COLOR,
            Self::BundleDye(index) => dye_color(DYE_DIFFUSE_COLORS[index]),
            Self::Generic => GENERIC_CONTAINER_COLOR,
        }
    }
}

/// `ShulkerBoxTooltipUtil.abbreviateInteger`, applied as the original's
/// `BasePreviewRenderer.drawItem` does: `""` for a count of one.
pub fn count_label(short: bool, count: i32) -> Option<String> {
    if count == 1 {
        None
    } else if short {
        Some(abbreviate_integer(count))
    } else {
        Some(count.to_string())
    }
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

    /// The stack drawn for this entry: the first one, grown by every later count.
    pub fn get(&self) -> &Stack {
        &self.merged
    }

    pub fn add(&mut self, stack: &Stack, slot: usize, strategy: ItemStackMergingStrategy) {
        if slot >= self.sub_items.len() {
            return;
        }
        self.sub_items[slot] = stack.clone();
        if (slot as i32) < self.first_slot {
            self.first_slot = slot as i32;
        }

        if self.merged.is_empty() {
            self.merged = if strategy == ItemStackMergingStrategy::Ignore {
                stack.without_components()
            } else {
                stack.clone()
            };
        } else {
            // `ItemStack.grow` is a plain int add in Java: wrap like it.
            self.merged.count = self.merged.count.wrapping_add(stack.count);
        }
    }

    /// `MergedItemStack.getSubStack`.
    pub fn get_sub_stack(&self, slot: i32) -> Stack {
        if slot >= 0 && (slot as usize) < self.sub_items.len() {
            self.sub_items[slot as usize].clone()
        } else {
            Stack::empty()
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
}

/// `ItemKey`'s equality: the same item, and the same components unless the
/// strategy ignores them.
#[derive(Clone, Debug, PartialEq, Eq)]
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
        CompactPreviewOrder::StackSize => items.sort_by(|a, b| b.compare_to(a)),
        // `Comparator.comparingInt(MergedItemStack::getFirstSlot)`.
        CompactPreviewOrder::PreviewOrder => items.sort_by_key(|m| m.first_slot()),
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

/// A piece of a tooltip hint line with the colour the original gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HintSegment {
    pub text: String,
    /// `true` for the original's `ChatFormatting.GOLD`, `false` for `WHITE`.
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
#[allow(clippy::too_many_arguments)]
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

    let showing_full = current_preview_type(
        config,
        preview_requested,
        full_preview_key_pressed,
        has_full_preview_mode,
    ) == PreviewType::NoPreview;
    let content = if showing_full {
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
    if !preview_requested || lock_preview_key_pressed || !lock_key_hints_enabled {
        return None;
    }
    Some(vec![
        HintSegment::gold(lock_key.to_owned()),
        HintSegment::gold(": ".to_owned()),
        HintSegment::white(lock_hint.to_owned()),
    ])
}

/// Whether the mod's own lines are added (`ShulkerBoxTooltipType.MOD`).
pub fn adds_mod_tooltip(config: &Config) -> bool {
    config.tooltip.tooltip_type == TooltipType::Mod
}

// --- providers --------------------------------------------------------------

/// Which provider previews an item, as the original's registry decides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// `ShulkerBoxPreviewProvider`: 27 slots, 9 columns.
    ShulkerBox,
    /// Another `InventoryAwarePreviewProvider` container.
    Inventory,
    /// `GenericContainerPreviewProvider`: any item with `minecraft:container`.
    Generic,
    /// `BundlePreviewProvider`: 64 slots, compact preview only.
    Bundle,
}

/// What the original's provider for an item answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProviderSpec {
    pub kind: Kind,
    /// `getInventoryMaxSize`.
    pub inv_size: i32,
    /// `getMaxRowSize`.
    pub row_size: i32,
    /// `getCompactMaxRowSize`.
    pub compact_row_size: i32,
    /// Whether this container may hold a loot table, which hides its preview.
    pub can_use_loot_tables: bool,
}

impl ProviderSpec {
    /// `isFullPreviewAvailable`: bundles have no full preview.
    pub fn has_full_preview(self) -> bool {
        self.kind != Kind::Bundle
    }
}

/// Every dyed and undyed shulker box.
pub const SHULKER_BOXES: [&str; 17] = [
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
];

/// `Items.BUNDLE` and `Items.DYED_BUNDLE`.
pub const BUNDLES: [&str; 17] = [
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
];

/// The `InventoryAwarePreviewProvider` registrations of `ShulkerBoxTooltip`,
/// in the original's order: the item, its container size and its row size.
const INVENTORY_PROVIDERS: &[(&str, i32, i32)] = &[
    // chests and barrels: 27 slots, 9 columns
    ("minecraft:chest", 27, 9),
    ("minecraft:oxidized_copper_chest", 27, 9),
    ("minecraft:weathered_copper_chest", 27, 9),
    ("minecraft:exposed_copper_chest", 27, 9),
    ("minecraft:copper_chest", 27, 9),
    ("minecraft:trapped_chest", 27, 9),
    ("minecraft:barrel", 27, 9),
    // furnaces and droppers: 3 slots, 3 columns
    ("minecraft:furnace", 3, 3),
    ("minecraft:blast_furnace", 3, 3),
    ("minecraft:smoker", 3, 3),
    ("minecraft:dropper", 3, 3),
    ("minecraft:dispenser", 3, 3),
    // 5 slots, 5 columns
    ("minecraft:hopper", 5, 5),
    ("minecraft:brewing_stand", 5, 5),
    // 6 slots, 3 columns
    ("minecraft:chiseled_bookshelf", 6, 3),
    // 1 slot, 1 column
    ("minecraft:decorated_pot", 1, 1),
    // shelves: 3 slots, 3 columns
    ("minecraft:acacia_shelf", 3, 3),
    ("minecraft:bamboo_shelf", 3, 3),
    ("minecraft:birch_shelf", 3, 3),
    ("minecraft:cherry_shelf", 3, 3),
    ("minecraft:crimson_shelf", 3, 3),
    ("minecraft:dark_oak_shelf", 3, 3),
    ("minecraft:jungle_shelf", 3, 3),
    ("minecraft:mangrove_shelf", 3, 3),
    ("minecraft:oak_shelf", 3, 3),
    ("minecraft:pale_oak_shelf", 3, 3),
    ("minecraft:spruce_shelf", 3, 3),
    ("minecraft:warped_shelf", 3, 3),
];

/// `PreviewProviderRegistryImpl.get`: the provider for an item, `None` for an
/// item the original does not preview.
///
/// `default_row` is the `defaultMaxRowSize` setting, which a bundle provider
/// reads (9 becomes 8).
pub fn provider_for(item: &str, default_row: i32) -> Option<ProviderSpec> {
    if SHULKER_BOXES.contains(&item) {
        return Some(ProviderSpec {
            kind: Kind::ShulkerBox,
            inv_size: 27,
            row_size: 9,
            compact_row_size: 9,
            can_use_loot_tables: true,
        });
    }
    if BUNDLES.contains(&item) {
        let row = bundle_max_row_size(default_row);
        return Some(ProviderSpec {
            kind: Kind::Bundle,
            inv_size: 64,
            row_size: row,
            compact_row_size: row,
            can_use_loot_tables: false,
        });
    }
    if let Some((_, inv_size, row)) = INVENTORY_PROVIDERS
        .iter()
        .find(|(id, _, _)| *id == item)
    {
        return Some(ProviderSpec {
            kind: Kind::Inventory,
            inv_size: *inv_size,
            row_size: *row,
            compact_row_size: *row,
            // The original asks whether the block entity is a
            // `RandomizableContainer`; these are the ones that are.
            can_use_loot_tables: *row != 5 && *inv_size != 6 && *inv_size != 1,
        });
    }
    None
}

/// The generic provider for an item with a container component but no provider
/// of its own: 27 slots, 9 columns, the default white window.
pub const GENERIC: ProviderSpec = ProviderSpec {
    kind: Kind::Generic,
    inv_size: 27,
    row_size: 9,
    compact_row_size: 9,
    can_use_loot_tables: true,
};

/// `BundlePreviewProvider.getMaxRowSize`: 8 when the default is 9.
pub fn bundle_max_row_size(default_row: i32) -> i32 {
    if default_row == 9 { 8 } else { default_row }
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

/// The theme a preview is drawn with: a bundle's own theme from `themeBundle`,
/// the configured theme for everything else.
pub fn theme_for(provider: ProviderSpec, config: &Config) -> Theme {
    match provider.kind {
        Kind::Bundle => match config.preview.theme_bundle {
            BundleTheme::ShulkerBoxTooltip => Theme::ShulkerBoxTooltip,
            BundleTheme::Vanilla | BundleTheme::VanillaPlus => Theme::Vanilla,
        },
        _ => config.preview.theme,
    }
}

/// `BasePreviewRenderer.getInvSize` of `ModPreviewRenderer`: the compact
/// entries, or every slot of the provider.
pub fn mod_inv_size(provider: ProviderSpec, preview_type: PreviewType, compact_entries: usize) -> i32 {
    if preview_type == PreviewType::Compact {
        (compact_entries as i32).max(1)
    } else {
        provider.inv_size
    }
}

/// `ModPreviewRenderer.getWidth`/`getHeight`.
pub fn mod_window_size(row_size: i32, inv_size: i32) -> (i32, i32) {
    let max_row = row_size.max(1);
    let columns = max_row.min(inv_size.max(1));
    let width = 14 + columns * 18;
    let rows = ((inv_size.max(1) as f64) / (max_row as f64)).ceil() as i32;
    (width, 14 + rows * 18)
}

/// `VanillaPreviewRenderer.getWidth`/`getHeight`, whose row size is itself
/// capped by the inventory size.
pub fn vanilla_window_size(row_size: i32, inv_size: i32) -> (i32, i32) {
    let row = row_size.max(1).min(inv_size.max(1));
    let width = row * 24;
    let rows = ((inv_size.max(1) as f64) / (row as f64)).ceil() as i32;
    (width, rows * 24)
}

/// The window one hover draws: its theme, its row size, how many slots it
/// shows, and its size in GUI pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    pub theme: Theme,
    /// The row size the renderer uses (`BasePreviewRenderer.getMaxRowSize`).
    pub row: i32,
    /// `getInvSize`: the slots the window has room for.
    pub inv_size: i32,
    /// `getWidth`/`getHeight`.
    pub size: (i32, i32),
}

/// `BasePreviewRenderer.setPreview`'s sizes, as the two renderers compute them.
///
/// `merged_len` is the compact preview's entry count and `last_non_empty` the
/// index of the container's last filled slot (nothing when it is empty).
pub fn layout(
    spec: ProviderSpec,
    config: &Config,
    preview_type: PreviewType,
    merged_len: usize,
    last_non_empty: Option<usize>,
) -> Layout {
    let theme = theme_for(spec, config);
    let (row_size, compact_row_size) =
        resolve_row_sizes(spec.row_size, spec.compact_row_size, config.default_max_row_size());
    let row_base = if preview_type == PreviewType::Compact {
        compact_row_size
    } else {
        row_size
    };
    match theme {
        Theme::ShulkerBoxTooltip => {
            let inv_size = mod_inv_size(spec, preview_type, merged_len);
            Layout {
                theme,
                row: row_base,
                inv_size,
                size: mod_window_size(row_base, inv_size),
            }
        }
        Theme::Vanilla => {
            // `VanillaPreviewRenderer.getInvSize`: the last filled slot in full
            // mode, the compact entries otherwise.
            let inv_size = if preview_type == PreviewType::Compact {
                (merged_len as i32).max(1)
            } else {
                last_non_empty.map_or(0, |slot| slot as i32 + 1)
            };
            // `getMaxRowSize` caps the row at the inventory size.
            let row = row_base.max(1).min(inv_size.max(1));
            Layout {
                theme,
                row,
                inv_size,
                size: vanilla_window_size(row, inv_size),
            }
        }
    }
}

/// `PreviewClientTooltipComponent.getHeight`: an inside window reserves its
/// height plus four pixels.
pub fn tooltip_component_size(size: (i32, i32)) -> [f32; 2] {
    [size.0 as f32, (size.1 + 4) as f32]
}

/// The tooltip line an inventory provider adds
/// (`BlockEntityPreviewProvider.getItemListTooltip`): the item count, or
/// `container.shulkerbox.empty`.
pub fn container_line_key(stack_count: usize) -> (&'static str, Option<i32>) {
    if stack_count > 0 {
        ("container.shulkerbox.contains", Some(stack_count as i32))
    } else {
        ("container.shulkerbox.empty", None)
    }
}

/// Java's `String.format` for the handful of patterns a translation uses: `%s`
/// takes the arguments in order, `%<n>$s` the n-th, `%%` is a per cent sign.
/// Vanilla builds its container lines with it.
pub fn java_format(pattern: &str, args: &[String]) -> String {
    let mut out = String::new();
    let mut next = 0usize;
    let mut chars = pattern.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        let mut digits = String::new();
        while let Some(&d) = chars.peek() {
            if d.is_ascii_digit() {
                digits.push(d);
                chars.next();
            } else {
                break;
            }
        }
        match chars.next() {
            Some('%') if digits.is_empty() => out.push('%'),
            Some('$') if !digits.is_empty() => {
                if chars.next() == Some('s') {
                    let index = digits.parse::<usize>().unwrap_or(1).saturating_sub(1);
                    out.push_str(args.get(index).map_or("", String::as_str));
                }
            }
            Some('s') if digits.is_empty() => {
                out.push_str(args.get(next).map_or("", String::as_str));
                next += 1;
            }
            _ => {}
        }
    }
    out
}

/// `ItemContainerContents.addToTooltip`: "count x name" for the first five
/// stacks in slot order, then how many more there are.
///
/// The original cancels these lines whenever its tooltip type is not VANILLA
/// (`ItemContainerContentsMixin`), because its preview lists the same items.
/// Horizon has no way to cancel one component's lines, so the port removes the
/// lines vanilla built, which are exactly these.
///
/// `slots` is the container's filled slots in slot order, `count_format` its
/// `item.container.item_count` translation and `more_format` its
/// `item.container.more_items`.
pub fn vanilla_container_lines(
    slots: &[(i32, String)],
    count_format: &str,
    more_format: &str,
) -> Vec<String> {
    let mut lines: Vec<String> = slots
        .iter()
        .take(5)
        .map(|(count, name)| java_format(count_format, &[count.to_string(), name.clone()]))
        .collect();
    if slots.len() > 5 {
        lines.push(java_format(more_format, &[(slots.len() - 5).to_string()]));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{CompactPreviewOrder, ItemStackMergingStrategy};

    #[test]
    fn abbreviate_integer_matches_the_original() {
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
    fn count_labels_leave_one_out() {
        assert_eq!(count_label(true, 1), None);
        assert_eq!(count_label(true, 1234), Some("1.2k".to_owned()));
        assert_eq!(count_label(false, 1234), Some("1234".to_owned()));
    }

    #[test]
    fn rgb_round_trip_and_truncation() {
        assert_eq!(rgb_to_components(16_777_215), [1.0, 1.0, 1.0]);
        assert_eq!(components_to_rgb([1.0, 1.0, 1.0]), 16_777_215);
        assert_eq!(components_to_rgb(rgb_to_components(740_161)), 740_161);
        // The original truncates: 0.5*255 = 127.5 -> 127.
        assert_eq!(components_to_rgb([0.5, 0.5, 0.5]), 0x7F7F7F);
    }

    #[test]
    fn default_colors_match_the_original_constants() {
        assert_eq!(WindowColorKey::ShulkerBox.default_rgb(), 0x97_67_97);
        assert_eq!(WindowColorKey::Bundle.default_rgb(), 0x84_4B_2B);
        assert_eq!(WindowColorKey::Generic.default_rgb(), 0xFF_FF_FF);
        // ofDye(WHITE): F9FFFE, every channel above 0.15, so it survives.
        assert_eq!(WindowColorKey::ShulkerDye(0).default_rgb(), 0xF9_FFFE);
        // BLACK 1D1D21 -> 29/255 = 0.114 -> clamped to 0.15 -> 38 (0x26).
        assert_eq!(WindowColorKey::ShulkerDye(15).default_rgb(), 0x26_26_26);
    }

    #[test]
    fn window_color_keys_follow_the_items() {
        assert_eq!(
            window_color_key("minecraft:red_shulker_box"),
            WindowColorKey::ShulkerDye(14)
        );
        assert_eq!(
            window_color_key("minecraft:shulker_box"),
            WindowColorKey::ShulkerBox
        );
        assert_eq!(
            window_color_key("minecraft:cyan_bundle"),
            WindowColorKey::BundleDye(9)
        );
        assert_eq!(window_color_key("minecraft:bundle"), WindowColorKey::Bundle);
        assert_eq!(window_color_key("minecraft:chest"), WindowColorKey::Generic);
    }

    fn inv() -> Vec<Stack> {
        vec![
            Stack::new("minecraft:stone", "", 64), // slot 0
            Stack::empty(),                        // slot 1
            Stack::new("minecraft:dirt", "", 3),   // slot 2
            Stack::new("minecraft:stone", "", 12), // slot 3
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

        assert!(preview_key_hint(&config, true, true, true, "S", "A", "c", "f").is_none());
        // No full preview available (a bundle) and compact already shown.
        assert!(preview_key_hint(&config, true, false, false, "S", "A", "c", "f").is_none());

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
        // Vanilla theme caps its row at the inventory size (a furnace: 3).
        assert_eq!(vanilla_window_size(9, 3), (72, 24));
        assert_eq!(tooltip_component_size((176, 68)), [176.0, 72.0]);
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
    fn providers_match_the_original_registry() {
        let shulker = provider_for("minecraft:shulker_box", 9).unwrap();
        assert_eq!(shulker.kind, Kind::ShulkerBox);
        assert_eq!((shulker.inv_size, shulker.row_size), (27, 9));
        assert!(shulker.can_use_loot_tables);

        let bundle = provider_for("minecraft:bundle", 9).unwrap();
        assert_eq!(bundle.kind, Kind::Bundle);
        assert_eq!((bundle.inv_size, bundle.row_size), (64, 8));
        assert!(!bundle.has_full_preview());
        // The bundle row follows the configured row.
        assert_eq!(provider_for("minecraft:bundle", 6).unwrap().row_size, 6);

        let chest = provider_for("minecraft:chest", 9).unwrap();
        assert_eq!((chest.inv_size, chest.row_size), (27, 9));
        let furnace = provider_for("minecraft:furnace", 9).unwrap();
        assert_eq!((furnace.inv_size, furnace.row_size), (3, 3));
        let hopper = provider_for("minecraft:hopper", 9).unwrap();
        assert_eq!((hopper.inv_size, hopper.row_size), (5, 5));
        let bookshelf = provider_for("minecraft:chiseled_bookshelf", 9).unwrap();
        assert_eq!((bookshelf.inv_size, bookshelf.row_size), (6, 3));
        assert!(!bookshelf.can_use_loot_tables);
        let pot = provider_for("minecraft:decorated_pot", 9).unwrap();
        assert_eq!((pot.inv_size, pot.row_size), (1, 1));
        assert_eq!(provider_for("minecraft:stone", 9), None);
    }

    #[test]
    fn bundle_theme_comes_from_theme_bundle() {
        let mut config = Config::default();
        let bundle = provider_for("minecraft:bundle", 9).unwrap();
        assert_eq!(theme_for(bundle, &config), Theme::Vanilla);
        config.preview.theme_bundle = BundleTheme::ShulkerBoxTooltip;
        assert_eq!(theme_for(bundle, &config), Theme::ShulkerBoxTooltip);
        config.preview.theme = Theme::Vanilla;
        let chest = provider_for("minecraft:chest", 9).unwrap();
        assert_eq!(theme_for(chest, &config), Theme::Vanilla);
    }


    #[test]
    fn layout_matches_both_renderers() {
        let config = Config::default();
        let shulker = provider_for("minecraft:shulker_box", 9).unwrap();
        // Full: every slot of the container (27), 9 per row.
        let full = layout(shulker, &config, PreviewType::Full, 2, Some(3));
        assert_eq!(full.theme, Theme::ShulkerBoxTooltip);
        assert_eq!((full.row, full.inv_size), (9, 27));
        assert_eq!(full.size, (176, 68));
        // Compact: one row of the two merged entries.
        let compact = layout(shulker, &config, PreviewType::Compact, 2, Some(3));
        assert_eq!((compact.row, compact.inv_size), (9, 2));
        assert_eq!(compact.size, (50, 32));

        // The vanilla theme only shows the filled slots in full mode, in 24 px
        // cells: three filled slots are three cells.
        let mut vanilla = Config::default();
        vanilla.preview.theme = Theme::Vanilla;
        let full = layout(shulker, &vanilla, PreviewType::Full, 2, Some(2));
        assert_eq!(full.theme, Theme::Vanilla);
        assert_eq!((full.row, full.inv_size), (3, 3));
        assert_eq!(full.size, (72, 24));

        // A furnace's 3 slots under the vanilla theme stay one row.
        let furnace = provider_for("minecraft:furnace", 9).unwrap();
        let full = layout(furnace, &vanilla, PreviewType::Full, 0, Some(2));
        assert_eq!(full.row, 3);
        assert_eq!(full.size, (72, 24));
    }

    #[test]
    fn container_lines_use_the_vanilla_keys() {
        assert_eq!(
            container_line_key(3),
            ("container.shulkerbox.contains", Some(3))
        );
        assert_eq!(container_line_key(0), ("container.shulkerbox.empty", None));
    }

    #[test]
    fn java_format_reads_ordered_and_indexed_arguments() {
        let args = ["64".to_owned(), "Bamboo Mosaic".to_owned()];
        assert_eq!(java_format("%s x %s", &args), "64 x Bamboo Mosaic");
        assert_eq!(java_format("%2$s× %1$s", &args), "Bamboo Mosaic× 64");
        assert_eq!(java_format("100%% plain", &args), "100% plain");
        assert_eq!(java_format("%s", &[]), "");
    }

    /// The lines Horizon builds from `minecraft:container`, which the port drops
    /// when its preview replaces the tooltip: five stacks, then "and N more...".
    #[test]
    fn vanilla_container_lines_list_five_then_the_rest() {
        let slots: Vec<(i32, String)> = (0..7)
            .map(|i| (i + 1, format!("Item {i}")))
            .collect();
        let lines = vanilla_container_lines(&slots, "%s x %s", "and %s more...");
        assert_eq!(
            lines,
            [
                "1 x Item 0",
                "2 x Item 1",
                "3 x Item 2",
                "4 x Item 3",
                "5 x Item 4",
                "and 2 more...",
            ]
        );

        let three = vanilla_container_lines(&slots[..3], "%s x %s", "and %s more...");
        assert_eq!(three, ["1 x Item 0", "2 x Item 1", "3 x Item 2"]);
        assert!(vanilla_container_lines(&[], "%s x %s", "and %s more...").is_empty());
    }
}
