//! The mod's settings, ported one for one from the original
//! `impl/config/Configuration.java` and `impl/config/ClientConfiguration.java`.
//!
//! Every field keeps the original name, default value and lang keys: the labels
//! and the hover explanations are the original translation keys, so all 17
//! languages the original ships are already translated.
//!
//! Settings the original has but this port cannot honour on Horizon are not
//! listed here (they had no real effect): see `PARITY.md`, rows
//! `preview.serverIntegration`, `server.*` and the ender chest preview.

/// `Configuration.LootTableInfoType`: what the tooltip says about `container_loot`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LootTableInfoType {
    Hide,
    Simple,
    Advanced,
}

impl LootTableInfoType {
    pub fn lang_key(self) -> &'static str {
        match self {
            Self::Hide => "shulkerboxtooltip.config.loot_table_info_type.hide",
            Self::Simple => "shulkerboxtooltip.config.loot_table_info_type.simple",
            Self::Advanced => "shulkerboxtooltip.config.loot_table_info_type.advanced",
        }
    }
}

/// `Configuration.ShulkerBoxTooltipType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TooltipType {
    Vanilla,
    Mod,
    None,
}

impl TooltipType {
    pub fn lang_key(self) -> &'static str {
        match self {
            Self::Vanilla => "shulkerboxtooltip.config.tooltip_type.vanilla",
            Self::Mod => "shulkerboxtooltip.config.tooltip_type.mod",
            Self::None => "shulkerboxtooltip.config.tooltip_type.none",
        }
    }
}

/// `Configuration.PreviewPosition`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewPosition {
    Inside,
    Outside,
    OutsideTop,
    OutsideBottom,
}

impl PreviewPosition {
    pub fn lang_key(self) -> &'static str {
        match self {
            Self::Inside => "shulkerboxtooltip.config.preview_position.inside",
            Self::Outside => "shulkerboxtooltip.config.preview_position.outside",
            Self::OutsideTop => "shulkerboxtooltip.config.preview_position.outside_top",
            Self::OutsideBottom => "shulkerboxtooltip.config.preview_position.outside_bottom",
        }
    }
}

/// `api/config/Theme`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    ShulkerBoxTooltip,
    Vanilla,
}

/// `impl/config/BundleTheme`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BundleTheme {
    Vanilla,
    VanillaPlus,
    ShulkerBoxTooltip,
}

impl BundleTheme {
    pub fn lang_key(self) -> &'static str {
        match self {
            Self::Vanilla => "shulkerboxtooltip.config.theme.vanilla",
            Self::VanillaPlus => "shulkerboxtooltip.config.theme.vanilla_plus",
            Self::ShulkerBoxTooltip => "shulkerboxtooltip.config.theme.shulkerboxtooltip",
        }
    }
}

/// `api/config/Theme`'s lang keys.
pub fn theme_lang_key(theme: Theme) -> &'static str {
    match theme {
        Theme::ShulkerBoxTooltip => "shulkerboxtooltip.config.theme.shulkerboxtooltip",
        Theme::Vanilla => "shulkerboxtooltip.config.theme.vanilla",
    }
}

/// `api/config/ItemStackMergingStrategy`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemStackMergingStrategy {
    Ignore,
    FirstItem,
    Separate,
}

impl ItemStackMergingStrategy {
    pub fn lang_key(self) -> &'static str {
        match self {
            Self::Ignore => "shulkerboxtooltip.config.item_stack_merging_strategy.ignore",
            Self::FirstItem => "shulkerboxtooltip.config.item_stack_merging_strategy.first_item",
            Self::Separate => "shulkerboxtooltip.config.item_stack_merging_strategy.separate",
        }
    }
}

/// `api/config/CompactPreviewOrder`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompactPreviewOrder {
    StackSize,
    PreviewOrder,
}

impl CompactPreviewOrder {
    pub fn lang_key(self) -> &'static str {
        match self {
            Self::StackSize => "shulkerboxtooltip.config.compact_preview_order.stack_size",
            Self::PreviewOrder => "shulkerboxtooltip.config.compact_preview_order.preview_order",
        }
    }
}

/// `Configuration.PreviewCategory`, defaults included.
#[derive(Clone, Debug)]
pub struct PreviewCategory {
    /// `enable = true`
    pub enable: bool,
    /// `swapModes = false`
    pub swap_modes: bool,
    /// `alwaysOn = false`
    pub always_on: bool,
    /// `compactPreviewNbtBehavior = SEPARATE`
    pub compact_preview_component_behavior: ItemStackMergingStrategy,
    /// `compactPreviewOrder = STACK_SIZE`
    pub compact_preview_order: CompactPreviewOrder,
    /// `defaultMaxRowSize = 9`
    pub default_max_row_size: i32,
    /// `theme = SHULKERBOXTOOLTIP`
    pub theme: Theme,
    /// `themeBundle = VANILLA` (the original's default: bundles untouched)
    pub theme_bundle: BundleTheme,
    /// `position = INSIDE`
    pub position: PreviewPosition,
    /// `shortItemCounts = true`
    pub short_item_counts: bool,
    /// `genericContainerPreview = true`
    pub generic_container_preview: bool,
}

impl Default for PreviewCategory {
    fn default() -> Self {
        Self {
            enable: true,
            swap_modes: false,
            always_on: false,
            compact_preview_component_behavior: ItemStackMergingStrategy::Separate,
            compact_preview_order: CompactPreviewOrder::StackSize,
            default_max_row_size: 9,
            theme: Theme::ShulkerBoxTooltip,
            theme_bundle: BundleTheme::Vanilla,
            position: PreviewPosition::Inside,
            short_item_counts: true,
            generic_container_preview: true,
        }
    }
}

/// `Configuration.TooltipCategory`, defaults included.
#[derive(Clone, Debug)]
pub struct TooltipCategory {
    /// `showKeyHints = true`
    pub show_key_hints: bool,
    /// `type = MOD`
    pub tooltip_type: TooltipType,
    /// `lootTableInfoType = HIDE`
    pub loot_table_info_type: LootTableInfoType,
    /// `hideShulkerBoxLore = false`
    pub hide_shulker_box_lore: bool,
}

impl Default for TooltipCategory {
    fn default() -> Self {
        Self {
            show_key_hints: true,
            tooltip_type: TooltipType::Mod,
            loot_table_info_type: LootTableInfoType::Hide,
            hide_shulker_box_lore: false,
        }
    }
}

/// `ClientConfiguration.ColorsCategory`.
#[derive(Clone, Debug)]
pub struct ColorsCategory {
    /// `coloredPreview = true`
    pub colored_preview: bool,
    /// Per colour key overrides, by `ColorRegistry` id (`default`, `shulker_box`,
    /// `orange_shulker_box`, `bundle`…). Absent means the original default.
    pub colors: Vec<(String, i32)>,
}

impl Default for ColorsCategory {
    fn default() -> Self {
        Self {
            colored_preview: true,
            colors: Vec::new(),
        }
    }
}

/// `ClientConfiguration.ControlsCategory`. Key numbers are vanilla's
/// `InputConstants` key codes, as in `impl/util/Key.java`.
#[derive(Clone, Debug)]
pub struct ControlsCategory {
    /// `defaultPreviewKey()`: key.keyboard.left.shift (340)
    pub preview_key: i32,
    /// `defaultFullPreviewKey()`: key.keyboard.left.alt (342)
    pub full_preview_key: i32,
    /// `defaultLockTooltipKey()`: key.keyboard.left.control (341)
    pub lock_tooltip_key: i32,
}

impl Default for ControlsCategory {
    fn default() -> Self {
        Self {
            preview_key: 340,
            full_preview_key: 342,
            lock_tooltip_key: 341,
        }
    }
}

/// The whole client configuration.
#[derive(Clone, Debug, Default)]
pub struct Config {
    pub preview: PreviewCategory,
    pub tooltip: TooltipCategory,
    pub colors: ColorsCategory,
    pub controls: ControlsCategory,
}

/// The configuration surface the preview renderer reads
/// (`api/config/PreviewConfiguration`).
impl Config {
    pub fn item_stack_merging_strategy(&self) -> ItemStackMergingStrategy {
        self.preview.compact_preview_component_behavior
    }

    pub fn compact_preview_order(&self) -> CompactPreviewOrder {
        self.preview.compact_preview_order
    }

    pub fn default_max_row_size(&self) -> i32 {
        self.preview.default_max_row_size
    }

    pub fn short_item_counts(&self) -> bool {
        self.preview.short_item_counts
    }

    pub fn use_colors(&self) -> bool {
        self.colors.colored_preview
    }
}

/// One settings-screen row: the original's label and hover explanation keys.
pub struct SettingSpec {
    /// Stable id, e.g. `preview.enable`.
    pub id: &'static str,
    /// `shulkerboxtooltip.config.option.<id>` in every original language.
    pub label_key: &'static str,
    /// `…<id>.tooltip`, the short explanation shown on hover.
    pub tooltip_key: &'static str,
    pub kind: SettingKind,
}

pub enum SettingKind {
    Bool,
    Int { min: i32, max: i32 },
    /// A fixed list of options, each with its lang key.
    Choice(&'static [(&'static str, &'static str)]),
    Key,
}

/// Every setting of this port, in the original's category order, with the
/// original's label and hover explanation translation keys.
pub const SETTINGS: &[SettingSpec] = &[
    SettingSpec {
        id: "preview.enable",
        label_key: "shulkerboxtooltip.config.option.preview.enable",
        tooltip_key: "shulkerboxtooltip.config.option.preview.enable.tooltip",
        kind: SettingKind::Bool,
    },
    SettingSpec {
        id: "preview.swap_modes",
        label_key: "shulkerboxtooltip.config.option.preview.swap_modes",
        tooltip_key: "shulkerboxtooltip.config.option.preview.swap_modes.tooltip",
        kind: SettingKind::Bool,
    },
    SettingSpec {
        id: "preview.always_on",
        label_key: "shulkerboxtooltip.config.option.preview.always_on",
        tooltip_key: "shulkerboxtooltip.config.option.preview.always_on.tooltip",
        kind: SettingKind::Bool,
    },
    SettingSpec {
        id: "preview.compact_preview_nbt_behavior",
        label_key: "shulkerboxtooltip.config.option.preview.compact_preview_nbt_behavior",
        tooltip_key: "shulkerboxtooltip.config.option.preview.compact_preview_nbt_behavior.tooltip",
        kind: SettingKind::Choice(&[
            (
                "ignore",
                "shulkerboxtooltip.config.item_stack_merging_strategy.ignore",
            ),
            (
                "first_item",
                "shulkerboxtooltip.config.item_stack_merging_strategy.first_item",
            ),
            (
                "separate",
                "shulkerboxtooltip.config.item_stack_merging_strategy.separate",
            ),
        ]),
    },
    SettingSpec {
        id: "preview.compact_preview_order",
        label_key: "shulkerboxtooltip.config.option.preview.compact_preview_order",
        tooltip_key: "shulkerboxtooltip.config.option.preview.compact_preview_order.tooltip",
        kind: SettingKind::Choice(&[
            (
                "stack_size",
                "shulkerboxtooltip.config.compact_preview_order.stack_size",
            ),
            (
                "preview_order",
                "shulkerboxtooltip.config.compact_preview_order.preview_order",
            ),
        ]),
    },
    SettingSpec {
        id: "preview.default_max_row_size",
        label_key: "shulkerboxtooltip.config.option.preview.default_max_row_size",
        tooltip_key: "shulkerboxtooltip.config.option.preview.default_max_row_size.tooltip",
        kind: SettingKind::Int { min: 1, max: 9 },
    },
    SettingSpec {
        id: "preview.theme",
        label_key: "shulkerboxtooltip.config.option.preview.theme",
        tooltip_key: "shulkerboxtooltip.config.option.preview.theme.tooltip",
        kind: SettingKind::Choice(&[
            (
                "shulkerboxtooltip",
                "shulkerboxtooltip.config.theme.shulkerboxtooltip",
            ),
            ("vanilla", "shulkerboxtooltip.config.theme.vanilla"),
        ]),
    },
    SettingSpec {
        id: "preview.theme_bundle",
        label_key: "shulkerboxtooltip.config.option.preview.theme_bundle",
        tooltip_key: "shulkerboxtooltip.config.option.preview.theme_bundle.tooltip",
        kind: SettingKind::Choice(&[
            ("vanilla", "shulkerboxtooltip.config.theme.vanilla"),
            (
                "vanilla_plus",
                "shulkerboxtooltip.config.theme.vanilla_plus",
            ),
            (
                "shulkerboxtooltip",
                "shulkerboxtooltip.config.theme.shulkerboxtooltip",
            ),
        ]),
    },
    SettingSpec {
        id: "preview.position",
        label_key: "shulkerboxtooltip.config.option.preview.position",
        tooltip_key: "shulkerboxtooltip.config.option.preview.position.tooltip",
        kind: SettingKind::Choice(&[
            (
                "inside",
                "shulkerboxtooltip.config.preview_position.inside",
            ),
            (
                "outside",
                "shulkerboxtooltip.config.preview_position.outside",
            ),
            (
                "outside_top",
                "shulkerboxtooltip.config.preview_position.outside_top",
            ),
            (
                "outside_bottom",
                "shulkerboxtooltip.config.preview_position.outside_bottom",
            ),
        ]),
    },
    SettingSpec {
        id: "preview.short_item_counts",
        label_key: "shulkerboxtooltip.config.option.preview.short_item_counts",
        tooltip_key: "shulkerboxtooltip.config.option.preview.short_item_counts.tooltip",
        kind: SettingKind::Bool,
    },
    SettingSpec {
        id: "preview.generic_container_preview",
        label_key: "shulkerboxtooltip.config.option.preview.generic_container_preview",
        tooltip_key: "shulkerboxtooltip.config.option.preview.generic_container_preview.tooltip",
        kind: SettingKind::Bool,
    },
    SettingSpec {
        id: "tooltip.show_key_hints",
        label_key: "shulkerboxtooltip.config.option.tooltip.show_key_hints",
        tooltip_key: "shulkerboxtooltip.config.option.tooltip.show_key_hints.tooltip",
        kind: SettingKind::Bool,
    },
    SettingSpec {
        id: "tooltip.type",
        label_key: "shulkerboxtooltip.config.option.tooltip.type",
        tooltip_key: "shulkerboxtooltip.config.option.tooltip.type.tooltip",
        kind: SettingKind::Choice(&[
            ("vanilla", "shulkerboxtooltip.config.tooltip_type.vanilla"),
            ("mod", "shulkerboxtooltip.config.tooltip_type.mod"),
            ("none", "shulkerboxtooltip.config.tooltip_type.none"),
        ]),
    },
    SettingSpec {
        id: "tooltip.loot_table_info_type",
        label_key: "shulkerboxtooltip.config.option.tooltip.loot_table_info_type",
        tooltip_key: "shulkerboxtooltip.config.option.tooltip.loot_table_info_type.tooltip",
        kind: SettingKind::Choice(&[
            (
                "hide",
                "shulkerboxtooltip.config.loot_table_info_type.hide",
            ),
            (
                "simple",
                "shulkerboxtooltip.config.loot_table_info_type.simple",
            ),
            (
                "advanced",
                "shulkerboxtooltip.config.loot_table_info_type.advanced",
            ),
        ]),
    },
    SettingSpec {
        id: "tooltip.hide_shulker_box_lore",
        label_key: "shulkerboxtooltip.config.option.tooltip.hide_shulker_box_lore",
        tooltip_key: "shulkerboxtooltip.config.option.tooltip.hide_shulker_box_lore.tooltip",
        kind: SettingKind::Bool,
    },
    SettingSpec {
        id: "colors.colored_preview",
        label_key: "shulkerboxtooltip.config.option.colors.colored_preview",
        tooltip_key: "shulkerboxtooltip.config.option.colors.colored_preview.tooltip",
        kind: SettingKind::Bool,
    },
    SettingSpec {
        id: "controls.preview_key",
        label_key: "shulkerboxtooltip.config.option.controls.preview_key",
        tooltip_key: "shulkerboxtooltip.config.option.controls.preview_key.tooltip",
        kind: SettingKind::Key,
    },
    SettingSpec {
        id: "controls.full_preview_key",
        label_key: "shulkerboxtooltip.config.option.controls.full_preview_key",
        tooltip_key: "shulkerboxtooltip.config.option.controls.full_preview_key.tooltip",
        kind: SettingKind::Key,
    },
    SettingSpec {
        id: "controls.lock_tooltip_key",
        label_key: "shulkerboxtooltip.config.option.controls.lock_tooltip_key",
        tooltip_key: "shulkerboxtooltip.config.option.controls.lock_tooltip_key.tooltip",
        kind: SettingKind::Key,
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_original() {
        let c = Config::default();
        assert!(c.preview.enable);
        assert!(!c.preview.swap_modes);
        assert!(!c.preview.always_on);
        assert_eq!(
            c.preview.compact_preview_component_behavior,
            ItemStackMergingStrategy::Separate
        );
        assert_eq!(
            c.preview.compact_preview_order,
            CompactPreviewOrder::StackSize
        );
        assert_eq!(c.preview.default_max_row_size, 9);
        assert_eq!(c.preview.theme, Theme::ShulkerBoxTooltip);
        assert_eq!(c.preview.theme_bundle, BundleTheme::Vanilla);
        assert_eq!(c.preview.position, PreviewPosition::Inside);
        assert!(c.preview.short_item_counts);
        assert!(c.preview.generic_container_preview);

        assert!(c.tooltip.show_key_hints);
        assert_eq!(c.tooltip.tooltip_type, TooltipType::Mod);
        assert_eq!(c.tooltip.loot_table_info_type, LootTableInfoType::Hide);
        assert!(!c.tooltip.hide_shulker_box_lore);

        assert!(c.colors.colored_preview);
        assert_eq!(c.controls.preview_key, 340);
        assert_eq!(c.controls.full_preview_key, 342);
        assert_eq!(c.controls.lock_tooltip_key, 341);
    }

    #[test]
    fn every_setting_has_a_label_and_a_hover_explanation() {
        assert_eq!(SETTINGS.len(), 19);
        for s in SETTINGS {
            assert!(!s.label_key.is_empty(), "{}", s.id);
            assert!(
                s.tooltip_key.ends_with(".tooltip"),
                "{} needs a hover explanation",
                s.id
            );
        }
    }
}
