//! The Horizon glue: one `impl Hooks` at the crate root, as
//! `docs/modding/src/start/writing-hooks.md` requires.
//!
//! Everything in this file talks to `mod_api` (`horizon-mod-api`). It is behind
//! the `horizon` feature so the ported logic in `crate::logic` and
//! `crate::config` can be built and tested without the SDK.
//!
//! # Verification status
//!
//! The hook **names** come from Horizon's own catalog and notes
//! (`crates/horizon-mod-vocab/src/hooks/`, `notes.rs`: `item_tooltip` is
//! NeoForge's `ItemTooltipEvent`; `render_tooltip_gather_components` is
//! `RenderTooltipEvent.GatherComponents`). Names, event fields and helper
//! constructors this port could not read are marked `UNVERIFIED` and must be
//! checked against the pinned SDK's rustdoc before the first build; `README.md`
//! lists the build command.

use mod_api::{self, ClientHost, Hooks, ItemTooltipEvent, RenderTooltipGatherComponentsEvent, Text};

use crate::config::{Config, TooltipType};
use crate::logic::{
    self, MergedItemStack, PreviewType, Stack, container_line, lock_key_hint, merge_inventory,
    preview_key_hint, vanilla_tooltip_line,
};

/// The mod type: the game makes one value of it.
#[derive(Default)]
pub struct Mod;

thread_local! {
    static CONFIG: Config = Config::default();
}

impl Mod {
    /// The settings of this session. A real build reads them back from the
    /// settings the registrar wrote; `Config::default()` is the original's.
    fn config() -> Config {
        CONFIG.with(|c| c.clone())
    }

    /// The stacks of a container item.
    ///
    /// UNVERIFIED: the exact read for a shulker box's contents. The tooltip hook
    /// hands over the stack, whose `data()` carries the container component
    /// (`docs/modding/src/how-to/client/client-effects.md`: "stack.data()"), but
    /// the accessor that yields the 27 item stacks is not read yet.
    fn container_stacks(_stack: &mod_api::ItemStack) -> Vec<Stack> {
        Vec::new()
    }

    /// Whether a stack is a container this mod previews. The original registers
    /// shulker boxes (all 17 colours), chests, barrels, furnaces, hoppers,
    /// dispensers, droppers, brewing stands, lecterns, decorated pots, shelves,
    /// ender chests and bundles; the port keeps the same set through
    /// `name()`/`item_name()` checks:
    /// UNVERIFIED: the item id accessor on a stack.
    fn preview_kind(stack: &mod_api::ItemStack) -> Option<PreviewKind> {
        let id = stack.item_id(); // UNVERIFIED accessor name
        preview_kind_of(&id)
    }

    fn hinted(config: &Config, kind: PreviewKind, requested: bool, full: bool) -> Vec<Text> {
        let mut lines = Vec::new();
        if !config.tooltip.show_key_hints {
            return lines;
        }
        let (compact_hint, full_hint) = kind.hint_keys();
        if let Some(segments) = preview_key_hint(
            config,
            requested,
            full,
            kind.has_full_preview(),
            "Shift", // UNVERIFIED: host.key_name(config.controls.preview_key)
            "Alt",
            compact_hint,
            full_hint,
        ) {
            lines.push(text_from_segments(segments));
        }
        None::<()>;
        lines
    }
}

/// Which of the original's providers a stack uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewKind {
    ShulkerBox,
    GenericContainer,
    Bundle,
}

impl PreviewKind {
    /// `getTooltipHintLangKey` / `getFullTooltipHintLangKey` of the provider.
    fn hint_keys(self) -> (&'static str, &'static str) {
        match self {
            Self::Bundle => (
                "shulkerboxtooltip.hint.sorted",
                "shulkerboxtooltip.hint.full",
            ),
            _ => (
                "shulkerboxtooltip.hint.compact",
                "shulkerboxtooltip.hint.full",
            ),
        }
    }

    /// `isFullPreviewAvailable`: every provider but the bundle shows a grid.
    fn has_full_preview(self) -> bool {
        self != Self::Bundle
    }
}

/// The original's provider registry, reduced to the ids this port recognises.
pub fn preview_kind_of(item_id: &str) -> Option<PreviewKind> {
    let name = item_id.strip_prefix("minecraft:").unwrap_or(item_id);
    if name.ends_with("_shulker_box") || name == "shulker_box" {
        return Some(PreviewKind::ShulkerBox);
    }
    if name.ends_with("_bundle") || name == "bundle" {
        return Some(PreviewKind::Bundle);
    }
    const GENERIC: &[&str] = &[
        "chest",
        "trapped_chest",
        "barrel",
        "furnace",
        "blast_furnace",
        "smoker",
        "dropper",
        "dispenser",
        "hopper",
        "brewing_stand",
        "lectern",
        "decorated_pot",
        "chiseled_bookshelf",
        "copper_chest",
    ];
    if GENERIC.contains(&name) || name.ends_with("_shelf") || name.starts_with("copper_chest") {
        return Some(PreviewKind::GenericContainer);
    }
    None
}

fn text_from_segments(segments: Vec<logic::HintSegment>) -> Text {
    // UNVERIFIED: `Text`'s builder. The original builds a `MutableComponent` and
    // appends coloured siblings (`ChatFormatting.GOLD` then `.WHITE`).
    let mut text = Text::literal("");
    for segment in segments {
        let colour = if segment.gold { 0xFFAA00 } else { 0xFFFFFF };
        text = text.append(Text::literal(segment.text).with_color(colour)); // UNVERIFIED
    }
    text
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// An item's tooltip, wherever the game shows one.
    ///
    /// The original adds the mod's own lines when the tooltip type is `MOD`
    /// (`BlockEntityPreviewProvider.addTooltip`), then the key hints
    /// (`ShulkerBoxTooltipClient.getTooltipHints`).
    fn item_tooltip(&self, host: &mut dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        let config = Self::config();
        if !config.preview.enable || config.tooltip.tooltip_type == TooltipType::None {
            return;
        }
        let Some(kind) = Self::preview_kind(event.stack) else {
            return;
        };

        let stacks = Self::container_stacks(event.stack);
        let lang = |key: &str| -> String {
            // UNVERIFIED: a translated string through the host.
            host.translate(key, &[]) // UNVERIFIED method
        };

        if config.tooltip.tooltip_type == TooltipType::Mod {
            let count = stacks.iter().filter(|s| !s.is_empty()).count();
            event.lines.push((Text::literal(container_line(count, &lang)), 0xFFAAAAAA));
        }

        // The key hints need the live key state; the addresses are the original's.
        let requested = config.preview.always_on || host.key_down(config.controls.preview_key); // UNVERIFIED
        let full = host.key_down(config.controls.full_preview_key); // UNVERIFIED
        if requested {
            host.set_lock_key_hints_enabled(true); // UNVERIFIED (original: setLockKeyHintsEnabled)
        }
        for line in Self::hinted(&config, kind, requested, full) {
            event.lines.push((line, u32::MAX));
        }
        let _ = (preview_type_for(&config, requested, full, kind), vanilla_tooltip_line);
    }

    /// The tooltip's components, after `item_tooltip`: the preview grid.
    ///
    /// The original inserts a `PreviewTooltipComponent` that draws the grid;
    /// Horizon offers a `TooltipElement::Image` for the same place
    /// (`notes.rs`: "an Image ... a TooltipImage ... its TooltipImageSource
    /// selects the built-in bundle renderer or an item part, carrying the stack
    /// and measured size in GUI pixels").
    ///
    /// UNVERIFIED: the element constructors. The port computes the grid's exact
    /// size with `logic::mod_window_size` / `logic::vanilla_window_size` and the
    /// merged contents with `logic::merge_inventory`, which are tested.
    fn render_tooltip_gather_components(
        &self,
        _host: &mut dyn ClientHost,
        event: &mut RenderTooltipGatherComponentsEvent<'_>,
    ) {
        let config = Self::config();
        if !config.preview.enable {
            return;
        }
        let Some(kind) = event.stack.and_then(Self::preview_kind) else {
            return;
        };
        let requested = config.preview.always_on || false; // UNVERIFIED: live key state
        let full_key = false;
        let preview_type = preview_type_for(&config, requested, full_key, kind);
        if preview_type == PreviewType::NoPreview {
            return;
        }

        let stacks = event.stack.map(Self::container_stacks).unwrap_or_default();
        let merged: Vec<MergedItemStack> = merge_inventory(
            &stacks,
            stacks.len().max(1),
            config.item_stack_merging_strategy(),
            config.compact_preview_order(),
        );
        let (width, height) = match config.preview.theme {
            crate::config::Theme::ShulkerBoxTooltip => {
                logic::mod_window_size(config.default_max_row_size(), merged.len() as i32)
            }
            crate::config::Theme::Vanilla => {
                logic::vanilla_window_size(config.default_max_row_size(), merged.len() as i32)
            }
        };

        // UNVERIFIED: the image element constructor and the bundle-grid source.
        let image = mod_api::TooltipImage::new(
            mod_api::TooltipImageSource::bundle_contents(stacks.iter().map(|s| s.item.clone()).collect()),
            width,
            height,
        );
        event.elements.push(mod_api::TooltipElement::Image(image));
    }
}

fn preview_type_for(config: &Config, requested: bool, full_key: bool, kind: PreviewKind) -> PreviewType {
    logic::current_preview_type(config, requested, full_key, kind.has_full_preview())
}

/// The lock-key hint helper the original calls while a preview is open, kept
/// here so the parity ledger has one address for it.
pub fn lock_hint_for(config: &Config, lock_pressed: bool, lang: &dyn Fn(&str) -> String) -> Option<Text> {
    lock_key_hint(
        true,
        lock_pressed,
        true,
        "Ctrl",
        &lang("shulkerboxtooltip.hint.lock"),
    )
    .map(text_from_segments)
}
