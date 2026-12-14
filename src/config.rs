//! The mod's settings, ported one for one from the original
//! `impl/config/Configuration.java` and `impl/config/ClientConfiguration.java`.
//!
//! Every field keeps the original's name, default value and lang keys: the
//! labels and the hover explanations are the original translation keys, so all
//! 17 languages the original ships are already translated.
//!
//! Settings the original has but this port cannot honour on Horizon are not
//! listed (they would have no effect): see `PARITY.md`, the rows on the server
//! category, the ender chest preview, `position`, `genericContainerPreview` and
//! `hideShulkerBoxLore`.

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

    /// The original's enum ordinal: the option's index in the settings row.
    pub fn index(self) -> usize {
        match self {
            Self::Hide => 0,
            Self::Simple => 1,
            Self::Advanced => 2,
        }
    }
}

/// `Configuration.ShulkerBoxTooltipType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TooltipType {
    Vanilla,
    Mod,
}

impl TooltipType {
    pub fn lang_key(self) -> &'static str {
        match self {
            Self::Vanilla => "shulkerboxtooltip.config.tooltip_type.vanilla",
            Self::Mod => "shulkerboxtooltip.config.tooltip_type.mod",
        }
    }

    /// The original's enum ordinal: the option's index in the settings row.
    pub fn index(self) -> usize {
        match self {
            Self::Vanilla => 0,
            Self::Mod => 1,
        }
    }

    /// The type a stored choice index names. The removed `none` option was
    /// index 2: a configuration saved with it falls back to `vanilla`.
    pub fn from_choice(index: usize) -> Self {
        match index {
            0 | 2 => Self::Vanilla,
            _ => Self::Mod,
        }
    }
}

/// `api/config/Theme`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    ShulkerBoxTooltip,
    Vanilla,
}

impl Theme {
    pub fn lang_key(self) -> &'static str {
        match self {
            Self::ShulkerBoxTooltip => "shulkerboxtooltip.config.theme.shulkerboxtooltip",
            Self::Vanilla => "shulkerboxtooltip.config.theme.vanilla",
        }
    }

    /// The original's enum ordinal: the option's index in the settings row.
    pub fn index(self) -> usize {
        match self {
            Self::ShulkerBoxTooltip => 0,
            Self::Vanilla => 1,
        }
    }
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

    /// The original's enum ordinal: the option's index in the settings row.
    pub fn index(self) -> usize {
        match self {
            Self::Vanilla => 0,
            Self::VanillaPlus => 1,
            Self::ShulkerBoxTooltip => 2,
        }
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

    /// The original's enum ordinal: the option's index in the settings row.
    pub fn index(self) -> usize {
        match self {
            Self::Ignore => 0,
            Self::FirstItem => 1,
            Self::Separate => 2,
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

    /// The original's enum ordinal: the option's index in the settings row.
    pub fn index(self) -> usize {
        match self {
            Self::StackSize => 0,
            Self::PreviewOrder => 1,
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
    /// `shortItemCounts = true`
    pub short_item_counts: bool,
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
            short_item_counts: true,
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
}

impl Default for TooltipCategory {
    fn default() -> Self {
        Self {
            show_key_hints: true,
            tooltip_type: TooltipType::Mod,
            loot_table_info_type: LootTableInfoType::Hide,
        }
    }
}

/// `ClientConfiguration.ColorsCategory`, minus the per-key colours (they are
/// read one by one, see `logic::WindowColorKey`).
#[derive(Clone, Debug)]
pub struct ColorsCategory {
    /// `coloredPreview = true`
    pub colored_preview: bool,
}

impl Default for ColorsCategory {
    fn default() -> Self {
        Self {
            colored_preview: true,
        }
    }
}

/// `ClientConfiguration.ControlsCategory`: the vanilla key names the game reads.
#[derive(Clone, Debug)]
pub struct ControlsCategory {
    /// `Key.defaultPreviewKey()`: `key.keyboard.left.shift`
    pub preview_key: String,
    /// `Key.defaultFullPreviewKey()`: `key.keyboard.left.alt`
    pub full_preview_key: String,
}

impl Default for ControlsCategory {
    fn default() -> Self {
        Self {
            preview_key: "key.keyboard.left.shift".to_owned(),
            full_preview_key: "key.keyboard.left.alt".to_owned(),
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
    Range {
        min: f64,
        max: f64,
    },
    /// A fixed list of options, each with its lang key.
    Choice(&'static [(&'static str, &'static str)]),
    /// A colour, `0xRRGGBB`.
    Color,
}

/// The keys a control can be bound to, as vanilla names them. Horizon's
/// settings have no key picker, so the port offers the original's defaults and
/// their right-hand twins as a fixed list.
pub const KEY_OPTIONS: [(&str, &str); 6] = [
    ("key.keyboard.left.shift", "key.keyboard.left.shift"),
    ("key.keyboard.left.alt", "key.keyboard.left.alt"),
    ("key.keyboard.left.control", "key.keyboard.left.control"),
    ("key.keyboard.right.shift", "key.keyboard.right.shift"),
    ("key.keyboard.right.alt", "key.keyboard.right.alt"),
    ("key.keyboard.right.control", "key.keyboard.right.control"),
];

/// The keys of `KEY_OPTIONS`, in the same order.
pub const KEY_OPTION_KEYS: [&str; 6] = [
    "key.keyboard.left.shift",
    "key.keyboard.left.alt",
    "key.keyboard.left.control",
    "key.keyboard.right.shift",
    "key.keyboard.right.alt",
    "key.keyboard.right.control",
];

/// Every setting of this port, in the order the game shows them.
///
/// Horizon draws a mod's page as one row per registered setting, in
/// registration order, and API 0.2 has no sub-heading, no group and no
/// collapsing (`SettingSpec` carries only a key, a label, a tooltip and a
/// kind; `NativePage` keeps the settings "in registration order"). The order
/// below therefore *is* the screen's structure: four runs, the ones a player
/// touches most first, the 35 window colours last.
///
/// The colour run starts with `colors.colored_preview`, the toggle that turns
/// every colour below it off, so the switch sits next to what it switches.
pub const SETTINGS: &[SettingSpec] = &[
    // --- Preview: what the window shows and how it lays out ---------------
    SettingSpec {
        id: "preview.enable",
        label_key: "shulkerboxtooltip.config.option.preview.enable",
        tooltip_key: "shulkerboxtooltip.config.option.preview.enable.tooltip",
        kind: SettingKind::Bool,
    },
    SettingSpec {
        id: "preview.always_on",
        label_key: "shulkerboxtooltip.config.option.preview.always_on",
        tooltip_key: "shulkerboxtooltip.config.option.preview.always_on.tooltip",
        kind: SettingKind::Bool,
    },
    SettingSpec {
        id: "preview.swap_modes",
        label_key: "shulkerboxtooltip.config.option.preview.swap_modes",
        tooltip_key: "shulkerboxtooltip.config.option.preview.swap_modes.tooltip",
        kind: SettingKind::Bool,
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
        id: "preview.default_max_row_size",
        label_key: "shulkerboxtooltip.config.option.preview.default_max_row_size",
        tooltip_key: "shulkerboxtooltip.config.option.preview.default_max_row_size.tooltip",
        kind: SettingKind::Range { min: 1.0, max: 9.0 },
    },
    SettingSpec {
        id: "preview.short_item_counts",
        label_key: "shulkerboxtooltip.config.option.preview.short_item_counts",
        tooltip_key: "shulkerboxtooltip.config.option.preview.short_item_counts.tooltip",
        kind: SettingKind::Bool,
    },
    // --- Keys: the three keys and whether their hints show -----------------
    SettingSpec {
        id: "controls.preview_key",
        label_key: "shulkerboxtooltip.config.option.controls.preview_key",
        tooltip_key: "shulkerboxtooltip.config.option.controls.preview_key.tooltip",
        kind: SettingKind::Choice(&KEY_OPTIONS),
    },
    SettingSpec {
        id: "controls.full_preview_key",
        label_key: "shulkerboxtooltip.config.option.controls.full_preview_key",
        tooltip_key: "shulkerboxtooltip.config.option.controls.full_preview_key.tooltip",
        kind: SettingKind::Choice(&KEY_OPTIONS),
    },
    SettingSpec {
        id: "tooltip.show_key_hints",
        label_key: "shulkerboxtooltip.config.option.tooltip.show_key_hints",
        tooltip_key: "shulkerboxtooltip.config.option.tooltip.show_key_hints.tooltip",
        kind: SettingKind::Bool,
    },
    // --- Tooltip and theme: what the window says and how it looks ----------
    SettingSpec {
        id: "tooltip.type",
        label_key: "shulkerboxtooltip.config.option.tooltip.type",
        tooltip_key: "shulkerboxtooltip.config.option.tooltip.type.tooltip",
        kind: SettingKind::Choice(&[
            ("vanilla", "shulkerboxtooltip.config.tooltip_type.vanilla"),
            ("mod", "shulkerboxtooltip.config.tooltip_type.mod"),
        ]),
    },
    SettingSpec {
        id: "tooltip.loot_table_info_type",
        label_key: "shulkerboxtooltip.config.option.tooltip.loot_table_info_type",
        tooltip_key: "shulkerboxtooltip.config.option.tooltip.loot_table_info_type.tooltip",
        kind: SettingKind::Choice(&[
            ("hide", "shulkerboxtooltip.config.loot_table_info_type.hide"),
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
    // --- Colours: the switch, then the 35 window colours (logic.rs) --------
    SettingSpec {
        id: "colors.colored_preview",
        label_key: "shulkerboxtooltip.config.option.colors.colored_preview",
        tooltip_key: "shulkerboxtooltip.config.option.colors.colored_preview.tooltip",
        kind: SettingKind::Bool,
    },
];

/// The default a control setting starts on, by `SETTINGS` id.
pub fn default_key_index(id: &str) -> usize {
    match id {
        "controls.preview_key" => 0,
        "controls.full_preview_key" => 1,
        _ => 0,
    }
}

/// The original's default for the `SettingKind::Bool` row `id`.
///
/// The game writes a mod's defaults into a fresh `.horizon-mod-data/<id>/config.toml`
/// from the `SettingSpec` each row is registered with, so this is what a new
/// installation starts on. A configuration file that already holds the key keeps
/// its own value: `glue::config` reads the stored settings over these defaults
/// whatever they are.
pub fn default_bool(id: &str) -> bool {
    let defaults = Config::default();
    match id {
        "preview.enable" => defaults.preview.enable,
        "preview.always_on" => defaults.preview.always_on,
        "preview.swap_modes" => defaults.preview.swap_modes,
        "preview.short_item_counts" => defaults.preview.short_item_counts,
        "tooltip.show_key_hints" => defaults.tooltip.show_key_hints,
        "colors.colored_preview" => defaults.colors.colored_preview,
        _ => false,
    }
}

/// The original's default for the `SettingKind::Range` row `id`.
pub fn default_range(id: &str) -> f64 {
    let defaults = Config::default();
    match id {
        "preview.default_max_row_size" => defaults.preview.default_max_row_size as f64,
        _ => 0.0,
    }
}

/// The original's default for the `SettingKind::Choice` row `id`: the index of
/// its option in `SETTINGS`'s list.
pub fn default_choice_index(id: &str) -> usize {
    let defaults = Config::default();
    match id {
        "preview.compact_preview_order" => defaults.preview.compact_preview_order.index(),
        "preview.compact_preview_nbt_behavior" => {
            defaults.preview.compact_preview_component_behavior.index()
        }
        "tooltip.type" => defaults.tooltip.tooltip_type.index(),
        "tooltip.loot_table_info_type" => defaults.tooltip.loot_table_info_type.index(),
        "preview.theme" => defaults.preview.theme.index(),
        "preview.theme_bundle" => defaults.preview.theme_bundle.index(),
        _ if id.starts_with("controls.") => default_key_index(id),
        _ => 0,
    }
}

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
        assert!(c.preview.short_item_counts);

        assert!(c.tooltip.show_key_hints);
        assert_eq!(c.tooltip.tooltip_type, TooltipType::Mod);
        assert_eq!(c.tooltip.loot_table_info_type, LootTableInfoType::Hide);

        assert!(c.colors.colored_preview);
        assert_eq!(c.controls.preview_key, "key.keyboard.left.shift");
        assert_eq!(c.controls.full_preview_key, "key.keyboard.left.alt");
    }

    #[test]
    fn every_setting_has_a_label_and_a_hover_explanation() {
        assert_eq!(SETTINGS.len(), 15);
        for s in SETTINGS {
            assert!(!s.label_key.is_empty(), "{}", s.id);
            assert!(
                s.tooltip_key.ends_with(".tooltip"),
                "{} needs a hover explanation",
                s.id
            );
        }
    }

    /// The game draws one row per setting, in registration order, and API 0.2
    /// offers no heading: this order is the screen's only structure. Four
    /// runs, the everyday settings first, the 35 colours last, and the colour
    /// toggle immediately before the colours it switches off.
    #[test]
    fn the_page_reads_in_four_runs() {
        let ids: Vec<&str> = SETTINGS.iter().map(|s| s.id).collect();
        assert_eq!(
            ids,
            [
                "preview.enable",
                "preview.always_on",
                "preview.swap_modes",
                "preview.compact_preview_order",
                "preview.compact_preview_nbt_behavior",
                "preview.default_max_row_size",
                "preview.short_item_counts",
                "controls.preview_key",
                "controls.full_preview_key",
                "tooltip.show_key_hints",
                "tooltip.type",
                "tooltip.loot_table_info_type",
                "preview.theme",
                "preview.theme_bundle",
                "colors.colored_preview",
            ]
        );
    }

    /// The row offers two types, and a configuration saved with the removed
    /// `none` option (index 2) falls back to `vanilla` instead of failing.
    #[test]
    fn the_tooltip_type_has_two_options_and_none_falls_back() {
        let row = SETTINGS
            .iter()
            .find(|s| s.id == "tooltip.type")
            .expect("the tooltip type row");
        let SettingKind::Choice(options) = &row.kind else {
            panic!("a choice row");
        };
        assert_eq!(options.len(), 2);
        assert_eq!(default_choice_index("tooltip.type"), 1);
        assert_eq!(TooltipType::from_choice(0), TooltipType::Vanilla);
        assert_eq!(TooltipType::from_choice(1), TooltipType::Mod);
        assert_eq!(TooltipType::from_choice(2), TooltipType::Vanilla);
        assert_eq!(TooltipType::from_choice(7), TooltipType::Mod);
    }

    #[test]
    fn control_defaults_are_the_original_keys() {
        assert_eq!(
            KEY_OPTION_KEYS[default_key_index("controls.preview_key")],
            "key.keyboard.left.shift"
        );
        assert_eq!(
            KEY_OPTION_KEYS[default_key_index("controls.full_preview_key")],
            "key.keyboard.left.alt"
        );
    }

    /// What a fresh installation starts on: the game writes these into the
    /// mod's `config.toml`, so they must be the original's own defaults --
    /// the preview on, compact mode (no `swap_modes`, not always on).
    #[test]
    fn registered_defaults_match_the_original() {
        assert_eq!(default_bool("preview.enable"), true);
        assert_eq!(default_bool("preview.always_on"), false);
        assert_eq!(default_bool("preview.swap_modes"), false);
        assert_eq!(default_bool("preview.short_item_counts"), true);
        assert_eq!(default_bool("tooltip.show_key_hints"), true);
        assert_eq!(default_bool("colors.colored_preview"), true);
        assert_eq!(default_range("preview.default_max_row_size"), 9.0);

        assert_eq!(default_choice_index("preview.compact_preview_order"), 0);
        assert_eq!(
            default_choice_index("preview.compact_preview_nbt_behavior"),
            2
        );
        assert_eq!(default_choice_index("tooltip.type"), 1);
        assert_eq!(default_choice_index("tooltip.loot_table_info_type"), 0);
        assert_eq!(default_choice_index("preview.theme"), 0);
        assert_eq!(default_choice_index("preview.theme_bundle"), 0);
        assert_eq!(default_choice_index("controls.preview_key"), 0);

        // Every `SETTINGS` row resolves to a default its own kind accepts.
        for setting in SETTINGS {
            match &setting.kind {
                SettingKind::Bool => {
                    let _ = default_bool(setting.id);
                }
                SettingKind::Range { min, max } => {
                    let value = default_range(setting.id);
                    assert!(value >= *min && value <= *max, "{}", setting.id);
                }
                SettingKind::Choice(options) => {
                    let index = default_choice_index(setting.id);
                    assert!(index < options.len(), "{}", setting.id);
                }
                SettingKind::Color => {}
            }
        }
    }
}
