//! The Horizon glue: one `ItemPart` per container item, with the original's
//! preview window, tooltip lines and key hints.
//!
//! A WebAssembly mod cannot read the world, so the preview reads the stack's
//! own component patch (`minecraft:container`, `minecraft:bundle_contents`)
//! and rebuilds each child stack with `ItemStack::from_nbt`. Sizes, colours,
//! merging, ordering and the text are the original's, from `crate::logic`.

use mod_api::text::TextStyle;
use mod_api::{
    self, ClientHost, Compound, DrawContext, Flow, Hooks, Identifier, ItemPart, ItemStack,
    ItemTooltipEvent, RegisterRuntimeSpritesEvent, Registrar, RegistrationContext,
    RenderTooltipGatherComponentsEvent, RuntimeSprite, SettingSpec, Text, TextureAtlas,
    TooltipComponentDrawEvent, TooltipComponentEvent, TooltipElement, TooltipEvent,
    TooltipImageSource,
};

use crate::config::{
    self, BundleTheme, CompactPreviewOrder, Config, ItemStackMergingStrategy, KEY_OPTION_KEYS,
    LootTableInfoType, Theme, TooltipType,
};
use crate::logic::{self, Kind, PreviewType, ProviderSpec, Stack};

/// `ChatFormatting.GRAY`, as `rgba` packs it.
const GRAY: u32 = 0xFFAA_AAAA;
/// `u32::MAX` keeps a text's own colour.
const OWN_COLOR: u32 = u32::MAX;
/// `GuiGraphics.blitSprite` fallback when the vanilla slot sprite is missing.
const VANILLA_SLOT_FALLBACK: u32 = 0x8B8B8B8B;
/// One cell of a slot grid: 18 GUI pixels, the size of a game slot.
/// The colours are a container slot's (`generic_54.png`): `#8B8B8B` fill, a
/// `#373737` shadow on the top and left, a white highlight on the bottom and
/// right.
const SLOT_CELL: f32 = 18.0;
const SLOT_FILL: u32 = 0xFF8B_8B8B;
const SLOT_SHADOW: u32 = 0xFF37_3737;
const SLOT_HIGHLIGHT: u32 = 0xFFFF_FFFF;

/// The preview window's nine-slice texture, from the original's assets.
///
/// A `.hmod`'s own `assets/` never reach the GUI atlas, so the texture is
/// embedded in the mod and registered as a runtime sprite under the name the
/// renderer draws it by (`ModPreviewRenderer.DEFAULT_TEXTURE_LIGHT`).
const WINDOW_TEXTURE: &str = "shulkerboxtooltip:gui/shulker_box_tooltip";
const WINDOW_TEXTURE_PNG: &[u8] =
    include_bytes!("../assets/shulkerboxtooltip/textures/gui/sprites/shulker_box_tooltip.png");
/// `shulker_box_tooltip.png` is 32 by 32 with a seven-pixel border, as its
/// `.mcmeta`'s `gui.scaling` says (`border`: 7, `stretch_inner`: false).
const WINDOW_TEXTURE_SIZE: f32 = 32.0;
const WINDOW_BORDER: f32 = 7.0;
/// The vanilla tooltip's own fill, for the window when the sprite is missing.
const WINDOW_FALLBACK_BACKGROUND: u32 = 0xF010_0010;
/// The vanilla bundle preview sprites the original's vanilla theme draws.
const VANILLA_SLOT_SPRITE: &str = "minecraft:container/bundle/slot_background";

/// The mod.
#[derive(Default)]
pub struct Mod {
    screen: std::sync::Mutex<crate::settings_screen::ScreenState>,
}

/// The part attached to one container item; it knows its own item id.
#[derive(Clone)]
struct ContainerPart {
    item: &'static str,
}

/// One slot of a container, as the preview draws it.
struct Slot {
    id: String,
    components: String,
    count: i32,
    stack: ItemStack,
}

/// A container's contents, read once per hook call.
struct Contents {
    slots: Vec<Option<Slot>>,
    non_empty: usize,
    has_container_component: bool,
    has_loot_table: bool,
}

impl Contents {
    fn inventory(&self) -> Vec<Stack> {
        self.slots
            .iter()
            .map(|slot| match slot {
                Some(slot) => Stack::new(&slot.id, &slot.components, slot.count),
                None => Stack::empty(),
            })
            .collect()
    }
}

// --- settings ---------------------------------------------------------------

fn config(host: &dyn ClientHost) -> Config {
    let mut config = Config::default();

    let toggle = |key: &str, default: bool| host.setting_bool(key).unwrap_or(default);
    let choice = |key: &str, default: usize| {
        host.setting_choice(key)
            .map(|index| index as usize)
            .unwrap_or(default)
    };
    let key_of = |key: &str, default: usize| {
        let index = host
            .setting_choice(key)
            .map(|index| index as usize)
            .unwrap_or(default);
        KEY_OPTION_KEYS
            .get(index)
            .copied()
            .unwrap_or(KEY_OPTION_KEYS[default])
            .to_owned()
    };

    config.preview.enable = toggle("preview.enable", config.preview.enable);
    config.preview.swap_modes = toggle("preview.swap_modes", config.preview.swap_modes);
    config.preview.always_on = toggle("preview.always_on", config.preview.always_on);
    config.preview.compact_preview_component_behavior =
        match choice("preview.compact_preview_nbt_behavior", 2) {
            0 => ItemStackMergingStrategy::Ignore,
            1 => ItemStackMergingStrategy::FirstItem,
            _ => ItemStackMergingStrategy::Separate,
        };
    config.preview.compact_preview_order = match choice("preview.compact_preview_order", 0) {
        1 => CompactPreviewOrder::PreviewOrder,
        _ => CompactPreviewOrder::StackSize,
    };
    config.preview.default_max_row_size = host
        .setting_f64("preview.default_max_row_size")
        .map(|value| value as i32)
        .unwrap_or(config.preview.default_max_row_size);
    config.preview.theme = match choice("preview.theme", 0) {
        1 => Theme::Vanilla,
        _ => Theme::ShulkerBoxTooltip,
    };
    config.preview.theme_bundle = match choice("preview.theme_bundle", 0) {
        1 => BundleTheme::VanillaPlus,
        2 => BundleTheme::ShulkerBoxTooltip,
        _ => BundleTheme::Vanilla,
    };
    config.preview.short_item_counts = toggle(
        "preview.short_item_counts",
        config.preview.short_item_counts,
    );
    config.tooltip.show_key_hints = toggle("tooltip.show_key_hints", config.tooltip.show_key_hints);
    config.tooltip.tooltip_type = match choice("tooltip.type", 1) {
        0 => TooltipType::Vanilla,
        2 => TooltipType::None,
        _ => TooltipType::Mod,
    };
    config.tooltip.loot_table_info_type = match choice("tooltip.loot_table_info_type", 0) {
        1 => LootTableInfoType::Simple,
        2 => LootTableInfoType::Advanced,
        _ => LootTableInfoType::Hide,
    };
    config.colors.colored_preview = toggle("colors.colored_preview", config.colors.colored_preview);
    config.controls.preview_key = key_of("controls.preview_key", 0);
    config.controls.full_preview_key = key_of("controls.full_preview_key", 1);

    // The original's `GreaterThanZero` guard on the row size.
    if config.preview.default_max_row_size < 1 {
        config.preview.default_max_row_size = 1;
    }
    config
}

fn label(key: &str) -> String {
    format!("shulkerboxtooltip.config.option.{key}")
}

fn described(mut setting: SettingSpec, key: &str) -> SettingSpec {
    setting.tooltip = Some(format!("{}.tooltip", label(key)));
    setting
}

// --- reading the container --------------------------------------------------

/// The item id and count of a stack in NBT form, without rebuilding it.
fn id_and_count(item: &Compound) -> Option<(String, i32)> {
    let id = match nbt_get(item, "id") {
        Some(mod_api::Tag::String(id)) => id.to_string_lossy(),
        _ => return None,
    };
    let count = match nbt_get(item, "count") {
        Some(mod_api::Tag::Int(count)) => *count,
        Some(mod_api::Tag::Byte(count)) => i32::from(*count),
        _ => 1,
    };
    Some((id, count))
}

/// The stack's component data as a comparison key: the original's `ItemKey`
/// holds the component map, which the NBT form carries beside `id` and
/// `count`, so `count` is left out (two counts of one stack are one entry).
fn components_key(item: &Compound) -> String {
    let mut parts = Vec::new();
    for (key, value) in item {
        let key = key.to_string_lossy();
        if key == "count" || key == "id" {
            continue;
        }
        parts.push(format!("{key}={value:?}"));
    }
    parts.join("\u{1f}")
}

fn slot_from_nbt(host: &dyn ClientHost, item: &Compound) -> Option<Slot> {
    let (id, count) = id_and_count(item)?;
    let stack = ItemStack::from_nbt(host, item)?;
    Some(Slot {
        components: components_key(item),
        id,
        count,
        stack,
    })
}

/// One entry of an NBT compound, by name.
fn nbt_get<'a>(map: &'a Compound, key: &str) -> Option<&'a mod_api::Tag> {
    for (name, value) in map {
        if name.to_string_lossy() == key {
            return Some(value);
        }
    }
    None
}

/// The compounds of the list `key` holds.
fn stack_list<'a>(map: &'a Compound, key: &str) -> Option<Vec<&'a Compound>> {
    let mod_api::Tag::List(list) = nbt_get(map, key)? else {
        return None;
    };
    Some(
        list.iter()
            .filter_map(|entry| match entry {
                mod_api::Tag::Compound(item) => Some(item),
                _ => None,
            })
            .collect(),
    )
}

/// `BlockEntityPreviewProvider.getInventory` for the item's own component: the
/// slots, empty ones included, padded to the provider's size.
fn container_slots(
    host: &dyn ClientHost,
    stack: &ItemStack,
    size: usize,
) -> Option<Vec<Option<Slot>>> {
    let components = stack.components()?;
    let patch = components.as_nbt();
    let mut slots: Vec<Option<Slot>> = (0..size).map(|_| None).collect();

    // `minecraft:container` is a list of `{slot, item}`, possibly wrapped in an
    // `items` compound by a serializer.
    let entries = stack_list(patch, "minecraft:container").or_else(|| {
        let mod_api::Tag::Compound(wrapper) = nbt_get(patch, "minecraft:container")? else {
            return None;
        };
        stack_list(wrapper, "items")
    })?;

    for entry in entries {
        let index = match nbt_get(entry, "slot") {
            Some(mod_api::Tag::Int(index)) => *index,
            Some(mod_api::Tag::Byte(index)) => i32::from(*index),
            _ => continue,
        };
        let Some(mod_api::Tag::Compound(item)) = nbt_get(entry, "item") else {
            continue;
        };
        let Some(slot) = slot_from_nbt(host, item) else {
            continue;
        };
        if let Some(cell) = slots.get_mut(index.max(0) as usize) {
            *cell = Some(slot);
        }
    }
    Some(slots)
}

/// `BundlePreviewProvider.getInventory`: the items pushed to the bottom right
/// of the bundle's 64 slots.
fn bundle_slots(host: &dyn ClientHost, stack: &ItemStack) -> Option<Vec<Option<Slot>>> {
    let components = stack.components()?;
    let entries = stack_list(components.as_nbt(), "minecraft:bundle_contents")?;

    let mut items = Vec::new();
    for item in entries {
        if let Some(slot) = slot_from_nbt(host, item) {
            items.push(slot);
        }
    }
    let active = bundle_active_slots(&items);
    let start = active.saturating_sub(items.len());
    let mut slots: Vec<Option<Slot>> = (0..64).map(|_| None).collect();
    for (offset, slot) in items.into_iter().enumerate() {
        if let Some(cell) = slots.get_mut(start + offset) {
            *cell = Some(slot);
        }
    }
    Some(slots)
}

/// `BundleContents.size()`: the bundle's occupancy, which the original's
/// layout reads. Horizon answers the entries, not the occupancy, so this is the
/// item count, capped by the bundle's capacity.
fn bundle_active_slots(items: &[Slot]) -> usize {
    let total: i32 = items.iter().map(|slot| slot.count.max(1)).sum();
    (total.max(items.len() as i32) as usize).min(64)
}

fn contents(host: &dyn ClientHost, stack: &ItemStack, spec: ProviderSpec) -> Contents {
    let (slots, has_container_component) = match spec.kind {
        Kind::Bundle => (bundle_slots(host, stack), stack.components().is_some()),
        _ => {
            let has = stack.components().is_some_and(|components| {
                nbt_get(components.as_nbt(), "minecraft:container").is_some()
            });
            (
                container_slots(host, stack, spec.inv_size.max(1) as usize),
                has,
            )
        }
    };
    let slots = slots.unwrap_or_default();
    let non_empty = slots.iter().filter(|slot| slot.is_some()).count();
    let has_loot_table = stack.components().is_some_and(|components| {
        nbt_get(components.as_nbt(), "minecraft:container_loot").is_some()
    });
    Contents {
        slots,
        non_empty,
        has_container_component,
        has_loot_table,
    }
}

// --- state ------------------------------------------------------------------

impl Mod {
    /// The preview requested right now, as the original's key state decides it.
    fn preview_type(host: &dyn ClientHost, config: &Config, spec: ProviderSpec) -> PreviewType {
        let requested = config.preview.always_on || host.is_key_down(&config.controls.preview_key);
        let full = host.is_key_down(&config.controls.full_preview_key);
        logic::current_preview_type(config, requested, full, spec.has_full_preview())
    }

    /// `PreviewProvider.shouldDisplay`, for this provider.
    fn should_display(config: &Config, spec: ProviderSpec, contents: &Contents) -> bool {
        if spec.kind == Kind::Bundle {
            return config.preview.theme_bundle != BundleTheme::Vanilla && contents.non_empty > 0;
        }
        if spec.can_use_loot_tables && contents.has_loot_table {
            return false;
        }
        contents.non_empty > 0
    }

    /// The key names the original shows, in the client's language.
    fn key_name(host: &dyn ClientHost, key: &str) -> String {
        host.translate(key).unwrap_or_else(|| key.to_owned())
    }

    fn segments_line(segments: Vec<logic::HintSegment>) -> Text {
        let mut text = Text::literal("");
        for segment in segments {
            let colour = if segment.gold { "gold" } else { "white" };
            let mut style = TextStyle::default();
            style.color = Some(colour.to_owned());
            text = text.append(Text::literal(segment.text).with_style(style));
        }
        text
    }

    /// `ShulkerBoxTooltipClient.getTooltipHints`, as tooltip lines.
    fn hint_lines(host: &dyn ClientHost, config: &Config, spec: ProviderSpec) -> Vec<Text> {
        let requested = config.preview.always_on || host.is_key_down(&config.controls.preview_key);
        let full = host.is_key_down(&config.controls.full_preview_key);
        let lang = |key: &str| host.translate(key).unwrap_or_else(|| key.to_owned());
        let preview_key = Self::key_name(host, &config.controls.preview_key);
        let full_key = Self::key_name(host, &config.controls.full_preview_key);

        let mut lines = Vec::new();
        if let Some(segments) = logic::preview_key_hint(
            config,
            requested,
            full,
            spec.has_full_preview(),
            &preview_key,
            &full_key,
            &lang(match spec.kind {
                Kind::Bundle => "shulkerboxtooltip.hint.sorted",
                _ => "shulkerboxtooltip.hint.compact",
            }),
            &lang("shulkerboxtooltip.hint.full"),
        ) {
            lines.push(Self::segments_line(segments));
        }
        lines
    }

    /// The window's fill: the item's colour key, or white when colours are off.
    fn window_color(host: &dyn ClientHost, config: &Config, item: &str) -> u32 {
        if !config.colors.colored_preview {
            return 0xFFFF_FFFF;
        }
        let key = logic::window_color_key(item);
        let rgb = host
            .setting_color(&key.setting_key())
            .unwrap_or(key.default_rgb() as u32);
        0xFF00_0000 | (rgb & 0x00FF_FFFF)
    }
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// The registered Controls binding, not a fixed key: `consume_click` reads
    /// whatever the player bound to it, so a rebound key opens the screen and
    /// F8 stops doing so. The game counts the click before this hook fires.
    fn input_key(&self, host: &mut dyn ClientHost, event: &mut mod_api::InputKeyEvent<'_>) {
        if event.action == mod_api::KeyAction::Release || !host.playing() {
            return;
        }
        if host.consume_click(
            crate::settings_screen::MOD_ID,
            crate::settings_screen::KEY_OPEN,
        ) {
            *self.screen.lock().unwrap() = Default::default();
            host.mod_screen_open(crate::settings_screen::MOD_ID);
        }
    }

    /// The wheel over the settings screen scrolls its rows.
    fn screen_mouse_scrolled_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenMouseScrolledPreEvent<'_>,
    ) -> mod_api::Flow {
        if host.mod_screen() != Some(crate::settings_screen::MOD_ID) {
            return mod_api::Flow::Continue;
        }
        let moved = self.screen.lock().unwrap().wheel(event.scroll[1] as f32);
        if moved {
            mod_api::Flow::Cancel
        } else {
            mod_api::Flow::Continue
        }
    }

    /// Up, Down, Tab, Left, Right, Enter and Space act on the focused row;
    /// Escape is left to the game, which closes the screen.
    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenKeyPressedPreEvent<'_>,
    ) -> mod_api::Flow {
        if host.mod_screen() != Some(crate::settings_screen::MOD_ID) {
            return mod_api::Flow::Continue;
        }
        let handled = self.screen.lock().unwrap().key(host, event.key);
        if handled {
            mod_api::Flow::Cancel
        } else {
            mod_api::Flow::Continue
        }
    }

    fn screen_render_post(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenRenderPostEvent<'_>,
    ) {
        if host.mod_screen() == Some(crate::settings_screen::MOD_ID) {
            self.screen
                .lock()
                .unwrap()
                .draw(host, event.draw, event.screen.mouse);
        }
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut mod_api::ScreenMouseButtonPressedPreEvent<'_>,
    ) -> mod_api::Flow {
        if host.mod_screen() != Some(crate::settings_screen::MOD_ID) {
            return mod_api::Flow::Continue;
        }
        let handled = self
            .screen
            .lock()
            .unwrap()
            .click(host, event.screen.mouse, event.button);
        if handled {
            mod_api::Flow::Cancel
        } else {
            mod_api::Flow::Continue
        }
    }

    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        // The screen's own key, registered like the game's: Options > Controls
        // lists it under this mod's name and keeps the player's binding and
        // reset by mod id, with the same conflict checks as every other key.
        r.register_key_mapping(
            mod_api::KeyRegistration::new(
                crate::settings_screen::KEY_OPEN,
                crate::settings_screen::KEY_OPEN_DEFAULT,
            )
            .label("key.shulkerboxtooltip.open_settings")
            .context(mod_api::KeyConflictContext::InGame),
        );

        for setting in config::SETTINGS {
            // Every default is the original's own (`Configuration`), because the
            // game writes these into a fresh installation's config file.
            let spec = match &setting.kind {
                config::SettingKind::Bool => SettingSpec::toggle(
                    setting.id,
                    setting.label_key,
                    config::default_bool(setting.id),
                ),
                config::SettingKind::Range { min, max } => SettingSpec::range(
                    setting.id,
                    setting.label_key,
                    *min,
                    *max,
                    1.0,
                    config::default_range(setting.id),
                ),
                config::SettingKind::Choice(options) => SettingSpec::choice(
                    setting.id,
                    setting.label_key,
                    options.iter().map(|(_, lang)| *lang).collect::<Vec<_>>(),
                    config::default_choice_index(setting.id),
                ),
                config::SettingKind::Color => continue,
            };
            let _ = r.register_setting(described(spec, setting.id));
        }

        // The original's per-colour registry, one row each: the label is the
        // block's or the item's own name, so the game already translates it.
        let mut keys: Vec<logic::WindowColorKey> = vec![logic::WindowColorKey::ShulkerBox];
        for index in 0..16 {
            keys.push(logic::WindowColorKey::ShulkerDye(index));
        }
        keys.push(logic::WindowColorKey::Bundle);
        for index in 0..16 {
            keys.push(logic::WindowColorKey::BundleDye(index));
        }
        keys.push(logic::WindowColorKey::Generic);
        for key in keys {
            let setting =
                SettingSpec::color(key.setting_key(), key.label_key(), key.default_rgb() as u32)
                    .tooltip("shulkerboxtooltip.config.option.colors.color.tooltip");
            let _ = r.register_setting(setting);
        }

        for item in logic::SHULKER_BOXES
            .iter()
            .chain(logic::BUNDLES.iter())
            .chain(INVENTORY_ITEMS.iter())
        {
            let key = r.item_key(item);
            r.item_part(key, ContainerPart { item });
        }
    }

    /// The preview window's texture, so `gui_nine_slice` and `sprite` find it: a
    /// mod's packaged assets are not stitched into the GUI atlas.
    fn register_runtime_sprites(
        &self,
        _cx: &RegistrationContext,
        event: &mut RegisterRuntimeSpritesEvent<'_>,
    ) {
        let Ok(id) = Identifier::parse(WINDOW_TEXTURE) else {
            return;
        };
        event.sprites.push(RuntimeSprite {
            atlas: TextureAtlas::Gui,
            id,
            png: WINDOW_TEXTURE_PNG.to_vec(),
        });
    }

    /// `ItemTooltipEvent`, where the original cancels vanilla's container list
    /// (`ItemContainerContentsMixin`) because its own line replaces it.
    ///
    /// Horizon cannot cancel one component's lines, so the port removes exactly
    /// the lines `ItemContainerContents.addToTooltip` builds. It does so for the
    /// `mod` tooltip type alone: `vanilla` keeps the game's tooltip whole and
    /// `none` adds nothing at all. The mod's count line is added whatever the
    /// preview keys say, so the game's list goes then too; it used to stay while
    /// no preview was requested, and the tooltip showed both lists.
    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        let config = config(host);
        if config.tooltip.tooltip_type != TooltipType::Mod || !config.preview.enable {
            return;
        }
        // Only the items this mod draws a preview for: another item keeps every line
        // the game gives it.
        let item = event.stack.item().id(host);
        if logic::provider_for(&item, config.preview.default_max_row_size).is_none() {
            return;
        }
        let Some(lines) = vanilla_container_texts(host, event.stack) else {
            return;
        };
        event
            .lines
            .retain(|(text, _)| literal_line(text).is_none_or(|line| !lines.contains(&line)));
    }

    /// `RenderTooltipEvent.GatherComponents`: the game's own preview of a container
    /// is removed, so this mod's lines and window are the only ones.
    ///
    /// Vanilla lists a container's stacks as `item.container.item_count` lines, plus
    /// `item.container.more_items` past five, as plain text, and draws a bundle's
    /// contents as its own grid (`TooltipImageSource::Bundle`). The lines are matched
    /// by the text this stack's contents build, and by their translation key for a
    /// line the game leaves as a translation; the grid goes only while this mod's own
    /// window replaces it. `item_tooltip` does the same pass earlier; this hook also
    /// sees an element that was not there yet, and the images.
    ///
    /// The `mod` tooltip type alone removes anything, so `vanilla` keeps the game's
    /// preview and `none` keeps the game's tooltip whole.
    fn render_tooltip_gather_components(
        &self,
        host: &dyn ClientHost,
        event: &mut RenderTooltipGatherComponentsEvent<'_>,
    ) -> Flow {
        let config = config(host);
        if config.tooltip.tooltip_type != TooltipType::Mod || !config.preview.enable {
            return Flow::Continue;
        }
        let item = event.stack.item().id(host);
        if logic::provider_for(&item, config.preview.default_max_row_size).is_none() {
            return Flow::Continue;
        }
        let texts = vanilla_container_texts(host, event.stack).unwrap_or_default();
        // A bundle's grid is the game's preview of it: it goes only while this mod's
        // own window is drawn, so a bundle with no preview keeps the game's.
        let window = Mod::preview(host, event.stack, &item).is_some();
        event
            .elements
            .retain(|element| !is_vanilla_preview(element, &texts, window));
        Flow::Continue
    }
}

/// The text of every line the game prints for `stack`'s container contents
/// (`ItemContainerContents.addToTooltip`), in the client's language: None when the stack
/// carries no contents, or when the game's two translations are missing.
///
/// The game builds these lines as plain text, so the port compares against this text
/// rather than against a translation key it would never see.
fn vanilla_container_texts(host: &dyn ClientHost, stack: &ItemStack) -> Option<Vec<String>> {
    let entries = container_entries(host, stack)?;
    if entries.is_empty() {
        return None;
    }
    let count_format = host.translate("item.container.item_count")?;
    let more_format = host.translate("item.container.more_items")?;
    let slots: Vec<(i32, String)> = entries
        .iter()
        .map(|entry| (entry.count, entry_name(host, entry)))
        .collect();
    Some(logic::vanilla_container_lines(
        &slots,
        &count_format,
        &more_format,
    ))
}

/// True for one of the elements the game adds to show a container's contents itself: a
/// line `ItemContainerContents.addToTooltip` built, or a bundle's built-in grid.
///
/// `texts` is `vanilla_container_texts` of the same stack, and `window` whether this
/// mod's own window is drawn for it.
fn is_vanilla_preview(element: &TooltipElement, texts: &[String], window: bool) -> bool {
    match element {
        TooltipElement::Text(text, _) => {
            is_vanilla_container_line(text)
                || literal_line(text).is_some_and(|line| texts.contains(&line))
        }
        TooltipElement::Image(image) => {
            window && matches!(image.source, TooltipImageSource::Bundle(_))
        }
    }
}

/// True for a line the game builds from its container translations.
///
/// The translation key is read, not the rendered text: a language that pluralizes
/// `item.container.item_count` its own way, or an entry name the port cannot rebuild, no
/// longer leaves the line on screen. The mod's own count line is
/// `container.shulkerbox.contains`, its own key, and stays.
fn is_vanilla_container_line(text: &Text) -> bool {
    const KEYS: [&str; 2] = ["item.container.item_count", "item.container.more_items"];
    let mod_api::text::TextContent::Translatable { key, .. } = &text.content else {
        return false;
    };
    let key = key.strip_prefix("minecraft:").unwrap_or(key);
    KEYS.contains(&key)
}

/// One filled slot of `minecraft:container`, as vanilla lists it.
struct ContainerEntry {
    count: i32,
    id: String,
    /// The stack rebuilt with `ItemStack::from_nbt`, for its hover name.
    stack: Option<ItemStack>,
}

/// `ItemContainerContents`' slots, in slot order. `None` for a stack that
/// carries no `minecraft:container`.
fn container_entries(host: &dyn ClientHost, stack: &ItemStack) -> Option<Vec<ContainerEntry>> {
    let components = stack.components()?;
    let patch = components.as_nbt();
    let entries = stack_list(patch, "minecraft:container").or_else(|| {
        let mod_api::Tag::Compound(wrapper) = nbt_get(patch, "minecraft:container")? else {
            return None;
        };
        stack_list(wrapper, "items")
    })?;
    let mut slots = Vec::new();
    for entry in entries {
        let index = match nbt_get(entry, "slot") {
            Some(mod_api::Tag::Int(index)) => *index,
            Some(mod_api::Tag::Byte(index)) => i32::from(*index),
            _ => continue,
        };
        let Some(mod_api::Tag::Compound(item)) = nbt_get(entry, "item") else {
            continue;
        };
        let Some((id, count)) = id_and_count(item) else {
            continue;
        };
        slots.push((
            index,
            ContainerEntry {
                count,
                id,
                stack: ItemStack::from_nbt(host, item),
            },
        ));
    }
    slots.sort_by_key(|(index, _)| *index);
    Some(slots.into_iter().map(|(_, entry)| entry).collect())
}

/// The name `ItemContainerContents.addToTooltip` lists a stack by: its hover
/// name (`getHoverName`), which is the custom name when it has one and the
/// item's name in the client's language otherwise.
///
/// The port read the key `item.<id>` alone, which misses every block item: a
/// block's name key is `block.<id>`, so no line matched and vanilla's list
/// stayed on screen below the window.
fn entry_name(host: &dyn ClientHost, entry: &ContainerEntry) -> String {
    if let Some(stack) = &entry.stack {
        let name = host.hover_name(stack);
        if !name.is_empty() {
            return name;
        }
    }
    item_names(host, &entry.id)
}

/// The hover name's own lookup, for an entry the port could not rebuild: the
/// item's `item.<id>` key, then the block's `block.<id>` key, as the game does.
fn item_names(host: &dyn ClientHost, id: &str) -> String {
    item_names_with(&|key| host.translate(key), id)
}

/// [`item_names`] against any key lookup, so the block key can be tested
/// without a host.
fn item_names_with(lookup: &dyn Fn(&str) -> Option<String>, id: &str) -> String {
    let path = id.replace(':', ".");
    for prefix in ["item", "block"] {
        if let Some(name) = lookup(&format!("{prefix}.{path}")) {
            return name;
        }
    }
    id.rsplit(':').next().unwrap_or(id).to_owned()
}

/// The text of a line made of plain literals, as vanilla builds its container
/// lines; `None` for a translation, which is not one of them.
fn literal_line(text: &Text) -> Option<String> {
    fn walk(text: &Text, out: &mut String) -> bool {
        match &text.content {
            mod_api::text::TextContent::Literal(value) => out.push_str(value),
            _ => return false,
        }
        text.children.iter().all(|child| walk(child, out))
    }
    let mut out = String::new();
    walk(text, &mut out).then_some(out)
}

/// The original's window, nine-sliced over `rect` and tinted with the item's
/// colour (`ModPreviewRenderer.drawBackground`: a `blitSprite` of the 32 by 32
/// texture with a seven-pixel border).
///
/// The sprite is drawn in nine regions by hand: the GUI atlas has no nine-slice
/// metadata for a runtime sprite, and a one-pixel border would not look like the
/// original's. Every region is scaled identically (the texture's centre is 18 by
/// 18, the size of a slot), so stretching and tiling agree.
///
/// True when the sprite was drawn, false when the atlas lacks it and the flat
/// fallback ran: the caller then draws the slot cells itself.
fn draw_window(draw: &mut dyn DrawContext, origin: [f32; 2], rect: (i32, i32), color: u32) -> bool {
    let [x, y] = origin;
    let (w, h) = (rect.0 as f32, rect.1 as f32);
    let tex = WINDOW_TEXTURE_SIZE;
    let border = WINDOW_BORDER;
    let inner = tex - 2.0 * border;
    let tint = Some(color);

    // A window narrower than its own border, which no preview is, is drawn whole.
    if w < 2.0 * border || h < 2.0 * border {
        return draw.sprite(WINDOW_TEXTURE, [0.0, 0.0, tex, tex], [x, y, w, h], tint);
    }

    let iw = w - 2.0 * border;
    let ih = h - 2.0 * border;
    let first = draw.sprite(
        WINDOW_TEXTURE,
        [0.0, 0.0, border, border],
        [x, y, border, border],
        tint,
    );
    if !first {
        // No texture in the atlas: the same window as vanilla's own fills, so
        // the grid never floats on the tooltip's text.
        draw.fill([x, y, w, h], WINDOW_FALLBACK_BACKGROUND);
        let edge = (color & 0x00FF_FFFF) | 0x5000_0000;
        draw.fill([x, y, w, 1.0], edge);
        draw.fill([x, y + h - 1.0, w, 1.0], edge);
        draw.fill([x, y, 1.0, h], edge);
        draw.fill([x + w - 1.0, y, 1.0, h], edge);
        return false;
    }

    // The other three corners.
    draw.sprite(
        WINDOW_TEXTURE,
        [tex - border, 0.0, border, border],
        [x + w - border, y, border, border],
        tint,
    );
    draw.sprite(
        WINDOW_TEXTURE,
        [0.0, tex - border, border, border],
        [x, y + h - border, border, border],
        tint,
    );
    draw.sprite(
        WINDOW_TEXTURE,
        [tex - border, tex - border, border, border],
        [x + w - border, y + h - border, border, border],
        tint,
    );

    // `stretch_inner` is false: the edges and the centre repeat their 18 px
    // tile, the last row and column cut.
    tile_sprite(
        draw,
        [border, 0.0, inner, border],
        [x + border, y, iw, border],
        tint,
    );
    tile_sprite(
        draw,
        [border, tex - border, inner, border],
        [x + border, y + h - border, iw, border],
        tint,
    );
    tile_sprite(
        draw,
        [0.0, border, border, inner],
        [x, y + border, border, ih],
        tint,
    );
    tile_sprite(
        draw,
        [tex - border, border, border, inner],
        [x + w - border, y + border, border, ih],
        tint,
    );
    tile_sprite(
        draw,
        [border, border, inner, inner],
        [x + border, y + border, iw, ih],
        tint,
    );
    true
}

/// One slot cell at `at`, drawn by hand: a container slot's fill and border.
/// The window texture draws these itself when the atlas has it; this is what a
/// client without the sprite gets, so the items still sit in a box.
fn draw_slot_cell(draw: &mut dyn DrawContext, at: [f32; 2]) {
    let [x, y] = at;
    let size = SLOT_CELL;
    draw.fill([x, y, size, size], SLOT_FILL);
    draw.fill([x, y, size, 1.0], SLOT_SHADOW);
    draw.fill([x, y, 1.0, size], SLOT_SHADOW);
    draw.fill([x, y + size - 1.0, size, 1.0], SLOT_HIGHLIGHT);
    draw.fill([x + size - 1.0, y, 1.0, size], SLOT_HIGHLIGHT);
}

/// Where cell `index` sits in a window at `origin`: the first cell starts on the
/// nine-slice's inner edge, seven pixels in, then one 18 px cell per slot. An
/// item is drawn one pixel into its cell, so a 16 px icon is centred.
fn slot_cell_origin(origin: [f32; 2], index: i32, columns: i32) -> [f32; 2] {
    let columns = columns.max(1);
    [
        origin[0] + WINDOW_BORDER + (index % columns) as f32 * SLOT_CELL,
        origin[1] + WINDOW_BORDER + (index / columns) as f32 * SLOT_CELL,
    ]
}

/// `blitTiledSprite`: the region `src` of the window texture, in its own
/// pixels, repeated across `dst` from its top left.
fn tile_sprite(draw: &mut dyn DrawContext, src: [f32; 4], dst: [f32; 4], tint: Option<u32>) {
    let [sx, sy, sw, sh] = src;
    let [dx, dy, dw, dh] = dst;
    if sw <= 0.0 || sh <= 0.0 || dw <= 0.0 || dh <= 0.0 {
        return;
    }
    let mut y = 0.0;
    while y < dh {
        let h = sh.min(dh - y);
        let mut x = 0.0;
        while x < dw {
            let w = sw.min(dw - x);
            draw.sprite(WINDOW_TEXTURE, [sx, sy, w, h], [dx + x, dy + y, w, h], tint);
            x += sw;
        }
        y += sh;
    }
}

/// Every `InventoryAwarePreviewProvider` item of the original's registry.
const INVENTORY_ITEMS: [&str; 28] = [
    "minecraft:chest",
    "minecraft:oxidized_copper_chest",
    "minecraft:weathered_copper_chest",
    "minecraft:exposed_copper_chest",
    "minecraft:copper_chest",
    "minecraft:trapped_chest",
    "minecraft:barrel",
    "minecraft:furnace",
    "minecraft:blast_furnace",
    "minecraft:smoker",
    "minecraft:dropper",
    "minecraft:dispenser",
    "minecraft:hopper",
    "minecraft:brewing_stand",
    "minecraft:chiseled_bookshelf",
    "minecraft:decorated_pot",
    "minecraft:acacia_shelf",
    "minecraft:bamboo_shelf",
    "minecraft:birch_shelf",
    "minecraft:cherry_shelf",
    "minecraft:crimson_shelf",
    "minecraft:dark_oak_shelf",
    "minecraft:jungle_shelf",
    "minecraft:mangrove_shelf",
    "minecraft:oak_shelf",
    "minecraft:pale_oak_shelf",
    "minecraft:spruce_shelf",
    "minecraft:warped_shelf",
];

/// The tooltip lines of one container item: the original's own lines, then its
/// key hints (`ShulkerBoxTooltipClient.modifyStackTooltip`).
fn add_tooltip_lines(part: &ContainerPart, host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
    let config = config(host);
    let Some(spec) = logic::provider_for(part.item, config.preview.default_max_row_size) else {
        return;
    };
    let contents = contents(host, event.stack, spec);
    let should_display = Mod::should_display(&config, spec, &contents);
    let lang = |key: &str| host.translate(key).unwrap_or_else(|| key.to_owned());

    if config.tooltip.tooltip_type == TooltipType::Mod {
        // `showTooltipHints` decides whether the provider adds its own lines.
        let lines_enabled = match spec.kind {
            Kind::ShulkerBox => true,
            Kind::Generic => contents.has_container_component,
            Kind::Inventory => should_display,
            Kind::Bundle => false,
        };
        if lines_enabled {
            if spec.can_use_loot_tables && contents.has_loot_table {
                match config.tooltip.loot_table_info_type {
                    // `ShulkerBoxPreviewProvider` restores vanilla's question marks.
                    LootTableInfoType::Hide if spec.kind == Kind::ShulkerBox => {
                        event
                            .lines
                            .push((Text::literal("???????").with_style(gray()), GRAY));
                    }
                    LootTableInfoType::Hide => {}
                    LootTableInfoType::Simple => event.lines.push((
                        Text::translate("shulkerboxtooltip.hint.loot_table", Vec::new())
                            .with_style(gray()),
                        GRAY,
                    )),
                    LootTableInfoType::Advanced => {
                        event.lines.push((
                            Text::translate(
                                "shulkerboxtooltip.hint.loot_table.advanced",
                                Vec::new(),
                            )
                            .append(Text::literal(": ")),
                            OWN_COLOR,
                        ));
                        let loot = loot_table_id(event.stack).unwrap_or_default();
                        event
                            .lines
                            .push((Text::literal(format!(" {loot}")).with_style(gray()), GRAY));
                    }
                }
            } else {
                let full = Mod::preview_type(host, &config, spec) == PreviewType::Full;
                if !full {
                    let (key, count) = logic::container_line_key(contents.non_empty);
                    let text = match count {
                        Some(count) => Text::translate(key, vec![Text::literal(count.to_string())]),
                        None => Text::translate(key, Vec::new()),
                    };
                    event.lines.push((text.with_style(gray()), GRAY));
                }
            }
        }
    }

    let _ = &lang;
    // The hints are this mod's lines too: `vanilla` and `none` show none of them.
    if config.tooltip.tooltip_type == TooltipType::Mod
        && config.tooltip.show_key_hints
        && config.preview.enable
        && should_display
    {
        for line in Mod::hint_lines(host, &config, spec) {
            event.lines.push((line, OWN_COLOR));
        }
    }
}

fn gray() -> TextStyle {
    let mut style = TextStyle::default();
    style.color = Some("gray".to_owned());
    style
}

/// `container_loot`'s table id, for the advanced loot line.
fn loot_table_id(stack: &ItemStack) -> Option<String> {
    let components = stack.components()?;
    let mod_api::Tag::Compound(loot) = nbt_get(components.as_nbt(), "minecraft:container_loot")?
    else {
        return None;
    };
    match nbt_get(loot, "loot_table").or_else(|| nbt_get(loot, "lootTable")) {
        Some(mod_api::Tag::String(id)) => Some(id.to_string_lossy()),
        _ => None,
    }
}

#[mod_api::horizon_part]
impl ItemPart for ContainerPart {
    /// The preview window's size, or `None` while no preview is shown
    /// (`PreviewClientTooltipComponent.getWidth`/`getHeight`).
    fn tooltip_component(
        &self,
        host: &dyn ClientHost,
        event: &mut TooltipComponentEvent<'_>,
    ) -> Option<[f32; 2]> {
        let preview = Mod::preview(host, event.stack, self.item)?;
        Some(logic::tooltip_component_size(preview.layout.size))
    }

    /// The preview window, drawn where the tooltip put it.
    fn tooltip_component_draw(
        &self,
        host: &dyn ClientHost,
        event: &mut TooltipComponentDrawEvent<'_>,
    ) {
        let Some(preview) = Mod::preview(host, event.stack, self.item) else {
            return;
        };
        let config = config(host);
        let logic::Layout {
            theme,
            row,
            inv_size,
            size,
        } = preview.layout;
        let Preview {
            contents, merged, ..
        } = &preview;
        let [x, y] = event.origin;
        let short = config.short_item_counts();

        match theme {
            Theme::ShulkerBoxTooltip => {
                let (width, height) = size;
                let textured = draw_window(
                    &mut *event.draw,
                    [x, y],
                    (width, height),
                    Mod::window_color(host, &config, self.item),
                );
                let columns = row.max(1).min(inv_size.max(1));
                // The texture's centre is one slot, tiled once per cell, so the
                // real texture draws the boxes. Without it, draw them here.
                if !textured {
                    let cells = match preview.preview_type {
                        PreviewType::Full => inv_size,
                        _ => merged.len() as i32,
                    };
                    for index in 0..cells {
                        draw_slot_cell(&mut *event.draw, slot_cell_origin([x, y], index, columns));
                    }
                }
                if preview.preview_type == PreviewType::Full {
                    for (slot, entry) in contents.slots.iter().enumerate() {
                        let Some(entry) = entry else { continue };
                        let sx = x + 8.0 + (slot as i32 % columns) as f32 * 18.0;
                        let sy = y + 8.0 + (slot as i32 / columns) as f32 * 18.0;
                        event.draw.gui_draw_item_with(&entry.stack, [sx, sy], None);
                    }
                } else {
                    for (index, entry) in merged.iter().enumerate() {
                        let slot = entry.first_slot();
                        let Some(Some(item)) = contents.slots.get(slot.max(0) as usize) else {
                            continue;
                        };
                        let sx = x + 8.0 + (index as i32 % columns) as f32 * 18.0;
                        let sy = y + 8.0 + (index as i32 / columns) as f32 * 18.0;
                        event.draw.gui_draw_item_with(
                            &item.stack,
                            [sx, sy],
                            logic::count_label(short, entry.get().count).as_deref(),
                        );
                    }
                }
            }
            Theme::Vanilla => {
                let columns = row.max(1).min(inv_size.max(1));
                // The original's vanilla theme draws the slot background under
                // every shown slot, then the items inset by 4
                // (`VanillaPreviewRenderer`).
                let shown = match preview.preview_type {
                    PreviewType::Full => inv_size,
                    _ => merged.len() as i32,
                };
                for slot in 0..shown {
                    let sx = x + (slot % columns) as f32 * 24.0;
                    let sy = y + (slot / columns) as f32 * 24.0;
                    if event.draw.tiled_sprite(
                        VANILLA_SLOT_SPRITE,
                        [sx, sy, 24.0, 24.0],
                        24.0,
                        0xFFFF_FFFF,
                    ) {
                        continue;
                    }
                    // No slot texture: the same effect with a flat fill.
                    event.draw.fill([sx, sy, 24.0, 24.0], VANILLA_SLOT_FALLBACK);
                }
                match preview.preview_type {
                    PreviewType::Full => {
                        for (slot, entry) in contents.slots.iter().enumerate() {
                            let Some(entry) = entry else { continue };
                            let sx = x + (slot as i32 % columns) as f32 * 24.0 + 4.0;
                            let sy = y + (slot as i32 / columns) as f32 * 24.0 + 4.0;
                            event.draw.gui_draw_item_with(&entry.stack, [sx, sy], None);
                        }
                    }
                    _ => {
                        for (index, entry) in merged.iter().enumerate() {
                            let slot = entry.first_slot();
                            let Some(Some(item)) = contents.slots.get(slot.max(0) as usize) else {
                                continue;
                            };
                            let sx = x + (index as i32 % columns) as f32 * 24.0 + 4.0;
                            let sy = y + (index as i32 / columns) as f32 * 24.0 + 4.0;
                            event.draw.gui_draw_item_with(
                                &item.stack,
                                [sx, sy],
                                logic::count_label(short, entry.get().count).as_deref(),
                            );
                        }
                    }
                }
            }
        }
    }

    fn tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        add_tooltip_lines(self, host, event);
    }
}

/// What one hover shows: the window's layout and the stacks to draw in it.
struct Preview {
    layout: logic::Layout,
    contents: Contents,
    merged: Vec<logic::MergedItemStack>,
    preview_type: PreviewType,
}

impl Mod {
    /// Everything the two component hooks need, or `None` when the original
    /// shows no preview for this stack.
    fn preview(host: &dyn ClientHost, stack: &ItemStack, item: &str) -> Option<Preview> {
        let config = config(host);
        // The vanilla tooltip type shows the game's tooltip alone: no window of this
        // mod's is drawn beside it, and the component reserves no room.
        if !config.preview.enable || config.tooltip.tooltip_type != TooltipType::Mod {
            return None;
        }
        let spec = logic::provider_for(item, config.preview.default_max_row_size)?;
        let contents = contents(host, stack, spec);
        if !Mod::should_display(&config, spec, &contents) {
            return None;
        }
        let preview_type = Mod::preview_type(host, &config, spec);
        if preview_type == PreviewType::NoPreview {
            return None;
        }
        let inventory = contents.inventory();
        let merged = logic::merge_inventory(
            &inventory,
            spec.inv_size.max(1) as usize,
            config.item_stack_merging_strategy(),
            config.compact_preview_order(),
        );
        let last_non_empty = contents.slots.iter().rposition(Option::is_some);
        // A vanilla full window only spans its filled slots: with none, the
        // original never reaches the renderer (`shouldDisplay` is false).
        if preview_type == PreviewType::Full && last_non_empty.is_none() {
            return None;
        }
        let layout = logic::layout(spec, &config, preview_type, merged.len(), last_non_empty);
        Some(Preview {
            layout,
            contents,
            merged,
            preview_type,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A canvas that records what `fill` draws.
    struct Fills(Vec<([f32; 4], u32)>);

    impl DrawContext for Fills {
        fn size(&self) -> [f32; 2] {
            [320.0, 240.0]
        }

        fn fill(&mut self, rect: [f32; 4], argb: u32) {
            self.0.push((rect, argb));
        }
    }

    /// The cells of a grid line up: 18 pixels apart, the first on the window's
    /// inner edge, so the last cell of a row ends where the right border starts.
    #[test]
    fn slot_cells_line_up_and_fill_each_cell() {
        let origin = [10.0, 20.0];
        // Seven pixels in, then one cell per column.
        assert_eq!(slot_cell_origin(origin, 0, 9), [17.0, 27.0]);
        assert_eq!(slot_cell_origin(origin, 8, 9), [161.0, 27.0]);
        // A short last row restarts at the first column, one row lower.
        assert_eq!(slot_cell_origin(origin, 27, 9), [17.0, 81.0]);
        // Nine cells of 18 px end on the inner edge of the 176 px window.
        assert_eq!(slot_cell_origin(origin, 8, 9)[0] + SLOT_CELL, 179.0);

        let mut canvas = Fills(Vec::new());
        draw_slot_cell(&mut canvas, slot_cell_origin(origin, 0, 9));
        assert_eq!(canvas.0.len(), 5);
        assert_eq!(canvas.0[0], ([17.0, 27.0, 18.0, 18.0], SLOT_FILL));
        // Shadow on the top and left, highlight on the bottom and right.
        assert_eq!(canvas.0[1], ([17.0, 27.0, 18.0, 1.0], SLOT_SHADOW));
        assert_eq!(canvas.0[2], ([17.0, 27.0, 1.0, 18.0], SLOT_SHADOW));
        assert_eq!(canvas.0[3], ([17.0, 44.0, 18.0, 1.0], SLOT_HIGHLIGHT));
        assert_eq!(canvas.0[4], ([34.0, 27.0, 1.0, 18.0], SLOT_HIGHLIGHT));
    }

    /// The embedded window texture is the original's PNG, not an error page:
    /// its 18 by 18 centre is what gives every item a slot cell.
    #[test]
    fn the_window_texture_is_the_original_png() {
        assert!(WINDOW_TEXTURE_PNG.starts_with(b"\x89PNG\r\n\x1a\n"));
        let width = u32::from_be_bytes([
            WINDOW_TEXTURE_PNG[16],
            WINDOW_TEXTURE_PNG[17],
            WINDOW_TEXTURE_PNG[18],
            WINDOW_TEXTURE_PNG[19],
        ]);
        let height = u32::from_be_bytes([
            WINDOW_TEXTURE_PNG[20],
            WINDOW_TEXTURE_PNG[21],
            WINDOW_TEXTURE_PNG[22],
            WINDOW_TEXTURE_PNG[23],
        ]);
        assert_eq!((width, height), (WINDOW_TEXTURE_SIZE as u32, 32));
        assert!(WINDOW_TEXTURE_PNG.len() > 1000);
    }

    /// A block item's name key is `block.<id>`, not `item.<id>`: the lookup that
    /// read `item.<id>` alone is what left vanilla's list on screen below the
    /// window.
    #[test]
    fn a_block_items_name_is_read_from_its_block_key() {
        let lookup = |key: &str| match key {
            "block.minecraft.stone" => Some("Stone".to_owned()),
            "item.minecraft.diamond_sword" => Some("Diamond Sword".to_owned()),
            _ => None,
        };
        assert_eq!(item_names_with(&lookup, "minecraft:stone"), "Stone");
        assert_eq!(
            item_names_with(&lookup, "minecraft:diamond_sword"),
            "Diamond Sword"
        );
        // Neither key: the path, as before.
        assert_eq!(item_names_with(&lookup, "mod:widget"), "widget");
    }

    /// A line the game builds for a container is recognised by its key, whatever the
    /// language renders for it, and the mod's own lines are never taken for one.
    #[test]
    fn the_games_own_container_lines_are_recognised_by_key() {
        assert!(is_vanilla_container_line(&Text::translate(
            "item.container.item_count",
            vec![Text::literal("64"), Text::literal("Diamond Sword")],
        )));
        assert!(is_vanilla_container_line(&Text::translate(
            "minecraft:item.container.more_items",
            vec![Text::literal("6")],
        )));
        assert!(!is_vanilla_container_line(&Text::translate(
            "container.shulkerbox.contains",
            vec![Text::literal("11")],
        )));
        assert!(!is_vanilla_container_line(&Text::literal(
            "64 Diamond Sword"
        )));
    }

    /// The window replaces the game's preview: its own container lines leave the
    /// element list, and the name, the mod's count line and its hints stay.
    #[test]
    fn only_the_games_preview_lines_leave_the_tooltip() {
        let texts = vec!["64 x Diamond Sword".to_owned()];
        let mut elements: Vec<TooltipElement> = vec![
            TooltipElement::Text(
                Text::translate("item.minecraft.shulker_box", Vec::new()),
                OWN_COLOR,
            ),
            TooltipElement::Text(
                Text::translate(
                    "item.container.item_count",
                    vec![Text::literal("64"), Text::literal("Diamond Sword")],
                ),
                OWN_COLOR,
            ),
            TooltipElement::Text(
                Text::translate("item.container.more_items", vec![Text::literal("6")]),
                GRAY,
            ),
            // The game's line as it really builds it: plain text, no key.
            TooltipElement::Text(Text::literal("64 x Diamond Sword"), GRAY),
            TooltipElement::Text(
                Text::translate("container.shulkerbox.contains", vec![Text::literal("11")]),
                GRAY,
            ),
            TooltipElement::Text(
                Text::translate("shulkerboxtooltip.hint.loot_table", Vec::new()),
                OWN_COLOR,
            ),
        ];
        elements.retain(|element| !is_vanilla_preview(element, &texts, true));
        let keys: Vec<String> = elements
            .iter()
            .filter_map(|element| match element {
                TooltipElement::Text(text, _) => match &text.content {
                    mod_api::text::TextContent::Translatable { key, .. } => Some(key.clone()),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        assert_eq!(
            keys,
            [
                "item.minecraft.shulker_box",
                "container.shulkerbox.contains",
                "shulkerboxtooltip.hint.loot_table"
            ]
        );
    }
}
