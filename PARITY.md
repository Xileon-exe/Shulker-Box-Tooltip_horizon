# Parity ledger

One row per behaviour of the original `shulkerboxtooltip-fabric-5.4.1+26.2.jar`,
and where the port stands. Statuses: **ported** (same behaviour, same values),
**approximated** (same intent, a known difference), **blocked** (Horizon cannot
express it), **out of scope** (belongs to the Java ecosystem, not the game).

| # | Original behaviour | Source | Status | Evidence / reason |
|---|---|---|---|---|
| 1 | Preview window on hover: a grid of the container's contents | `ShulkerBoxTooltipClient`, `ModPreviewRenderer` | ported | An `ItemPart` registered for each container item answers `tooltip_component` (size) and `tooltip_component_draw` (draw). Width `14 + cols*18`, height `14 + rows*18`, slots at `8 + n*18`, nine-slice background, item decorations: the original's values (`logic::mod_window_size`, `logic::layout`). Since 0.1.3 the window's texture really is drawn: the `.hmod`'s `assets/` never reach the GUI atlas, so the PNG is embedded and registered with `register_runtime_sprites`, and `glue::draw_window` nine-slices it by hand (32×32, border 7) with the item's tint — 0.1.2 called `gui_nine_slice` on a sprite no atlas had, so the grid floated on the tooltip's own text. Every item also sits in a slot cell: the texture's centre is one 18 px slot and the nine-slice tiles it once per cell (row 35). 0.1.6 shipped that PNG as a 14-byte 404 page, so the sprite never loaded and the cells were missing; 0.1.7 restores the real PNG. |
| 2 | Full preview (the whole container, empty slots shown as empty slots) | `ModPreviewRenderer`, `BasePreviewRenderer` | ported | `logic::layout`: full mode uses the provider's inventory size (27 for a shulker box, 9 for a furnace, …), compact mode the number of merged entries. |
| 3 | Inactive-slot fills (`drawInactiveSlots`) | `ModPreviewRenderer` | ported | The loop runs from the provider's active slots to the display slots. Every provider's capacity is an exact multiple of its row (27/9, 9/3, 5/5, 6/3, 1/1), so the original draws nothing either; the port keeps the same arithmetic. |
| 4 | Vanilla theme (24 px slots, 16 px item at +4, slot background) | `VanillaPreviewRenderer` | ported | `logic::layout` caps the row at the inventory size and shows only the filled slots (`last_non_empty`), `24 px` pitch, `gui_draw_item_with` at `+4,+4`, slot background blitted with `tiled_sprite` (and a flat fill if the sprite is missing). |
| 5 | Bundle preview, `themeBundle = VANILLA` by default | `BundlePreviewProvider` | approximated | Row size 8, 64 slots, colour key, compact only: `logic::provider_for`/`resolve_row_sizes`. The original pushes bundle items to the bottom-right of the last row; the port fills from slot 0. |
| 6 | Compact merging by item + component data, `SEPARATE` by default | `MergedItemStack`, `ItemKey` | ported | `logic::merge_inventory` with all three strategies (`IGNORE`, `FIRST_ITEM`, `SEPARATE`), tested. |
| 7 | Compact order `STACK_SIZE` (largest first, then preview order) and `PREVIEW_ORDER` | `CompactPreviewOrder` | ported | `logic::merge_inventory`, both orders tested. |
| 8 | Abbreviated item counts (`1.2k`, `9.9k`, `1M`, `1G`) | `ShulkerBoxTooltipUtil.abbreviateInteger` | ported | Exact port including the truncation quirk, tested. |
| 9 | Key hints: `Shift: view contents`, `Alt+Shift: view full contents` | `PreviewProvider.getTooltipHintLangKey`, `ShulkerBoxTooltipClient` | ported | `logic::preview_key_hint`, every branch tested; gold key and white text as one `Text` with `gold`/`white` styles. Bundles use the original's own `shulkerboxtooltip.hint.sorted` text. |
| 10 | Lock key hint (`Ctrl: lock tooltip`) | `getLockKeyTooltipHint` | approximated | Hint logic ported and tested (`logic::lock_key_hint`). The lock itself (keeping the tooltip open) has no Horizon hook, so holding Ctrl only hides the hint. |
| 11 | Preview mode resolution: `swapModes`, `alwaysOn`, providers without a full mode | `getCurrentPreviewType` | ported | `logic::current_preview_type`, tested. |
| 12 | Tooltip line `Contains N stack(s)` / `Empty` | `BlockEntityPreviewProvider.getItemListTooltip` | ported | `logic::container_line_key` with the game's own `container.shulkerbox.contains`/`.empty` keys; shown when the preview is not in full mode, as in the original. |
| 13 | `tooltip.type`: `VANILLA`, `MOD` | `TooltipCategory` | ported | Each type shows exactly its own lines. `MOD` adds the count line and the key hints and drops the game's contents list, whether or not the preview keys are held (0.2.1 kept that list while no preview was requested, so both lists showed). `VANILLA` leaves the game's tooltip whole and adds nothing, hints included. The original's `NONE` added nothing at all and let the game's list stay (its `ItemContainerContentsMixin` cancels it, but the port does not), so it showed exactly what `VANILLA` shows: it is dropped, and a saved index 2 reads as `VANILLA`. The window is drawn in `MOD` only, as in 0.2.1. Horizon lets a mod remove elements from the built tooltip, but the game writes its container lines as plain text, not as translations: 0.2.1 matched them by translation key in `Hooks::render_tooltip_gather_components`, which never matched, so the list stayed. `glue::vanilla_container_texts` rebuilds the very text the game prints, and `Hooks::item_tooltip` and the gather hook both drop those lines (`ClientHost::hover_name` names each stack, as `addToTooltip` does), plus a bundle's built-in grid while this mod's window replaces it. |
| 14 | Loot table info `HIDE`/`SIMPLE`/`ADVANCED` | `ShulkerBoxPreviewProvider.addTooltip` | ported | `minecraft:container_loot` is read from the component patch: `HIDE` restores vanilla's `???????` for shulker boxes, `SIMPLE` adds the `Has loot table` line, `ADVANCED` adds the loot table id. |
| 15 | Window colours: shulker `0x976797`, bundle `0x844B2B`, generic `0xFFFFFF`, dyed boxes from the dye colour clamped to 0.15 | `api/color/ColorKey`, `impl/color/*` | ported | `logic::{SHULKER_BOX_COLOR, BUNDLE_COLOR, GENERIC_CONTAINER_COLOR, dye_color}`, tested against the Java constants. |
| 16 | `coloredPreview` toggle | `ColorsCategory` | ported | Off draws a white window, on picks the item's colour key (`Mod::window_color`). |
| 17 | Window position `INSIDE`/`OUTSIDE`/`OUTSIDE_TOP`/`OUTSIDE_BOTTOM` | `PreviewClientTooltipComponent.extractImage` | blocked | Horizon's image component always sits inside the tooltip, so the setting is not shipped. |
| 18 | Key bindings: Left Shift, Left Alt, Left Ctrl | `impl/util/Key` | approximated | Horizon settings have no key picker; the three keys are `Choice` settings over the six vanilla Shift/Alt/Ctrl keys, defaulting to the original's left-hand keys, and read live with `ClientHost::is_key_down`. |
| 19 | Preview options and their defaults | `Configuration.PreviewCategory` | ported | 10 of 12 shipped (`position` and `genericContainerPreview` cannot have an effect, rows 17 and 24). `config::tests::defaults_match_the_original`. Since 0.1.3 the defaults a new installation starts on are the original's own: 0.1.2 registered every boolean as `true`, so a fresh `config.toml` had `swapModes = true` and `alwaysOn = true` — a full preview with no key held. `config::default_bool`/`default_range`/`default_choice_index` now read `Config::default()`, and `config::tests::registered_defaults_match_the_original` locks them (preview on, compact). No key was renamed or removed, and `glue::config` still reads the stored settings over the defaults, so an existing file keeps its values. |
| 20 | Tooltip options and their defaults | `Configuration.TooltipCategory` | approximated | `showKeyHints`, `type`, `lootTableInfoType` ported; `hideShulkerBoxLore` is not shipped (row 30). |
| 21 | Hover explanation for every setting, in all 17 languages | lang files | ported | Each `SettingSpec` uses the original's label key and `.tooltip` key. Two keys were added for the colour rows (`config.color.generic_container`, `config.option.colors.color.tooltip`), translated in all 17 files. 0.1.2 rewrote the French and English labels and hover texts (the French file lacked `preview.compact_preview_order` and described the row size as columns); the other 15 files are untouched. |
| 22 | 17 languages | `assets/shulkerboxtooltip/lang/*.json` | ported | Copied from the jar; edits are the two colour keys and the 0.1.2 French/English copy (`en_gb` also gains `Compact Preview Item Order`). A key a language lacks falls back to `en_us`, which Horizon layers under every language. |
| 23 | Preview window texture (nine-slice, 32×32, border 7) and mod icon | assets | ported | Copied from the jar (MIT). Embedded with `include_bytes!`, registered as the runtime sprite `shulkerboxtooltip:gui/shulker_box_tooltip` and drawn by `glue::draw_window`: seven-pixel corners, the edges and centre stretched over the window, tinted with the colour key's RGB at full alpha as `blitSprite(…, color)` does. A missing sprite falls back to vanilla's tooltip fills plus a tinted border, so the window is never invisible. The file shipped in 0.1.6 was a 14-byte 404 page, so that fallback was all a player ever saw; 0.1.7 restores the original's 7093-byte PNG and its `.mcmeta`. |
| 24 | `genericContainerPreview`: any item with container data shows a shulker-box-like preview | `GenericContainerPreviewProvider` | blocked | A wasm mod has to subscribe an `ItemPart` to each item id; an arbitrary item cannot be matched. Items with `minecraft:container` that are in the port's own list do preview (chests, furnaces, shelves, …). |
| 25 | Contents read from the block entity / `minecraft:container` | `PreviewProviderRegistryImpl` | approximated | A wasm mod cannot read the world, so the port reads the item's own component patch (`minecraft:container`, up to 64 entries by slot index) and rebuilds each stack with `ItemStack::from_nbt`. A stack without that component shows no preview or a `???????` lore line, as a server-side preview would. |
| 26 | Bundle contents and the selected slot | `BundlePreviewProvider`, `BundleMouseActionsMixin` | approximated | Read from `minecraft:bundle_contents` in slot order. The selected slot's highlight and the scroll-over-tooltip action need pointer events Horizon does not give a wasm mod (row 32). |
| 27 | Ender chest preview and its sync options (`serverIntegration`, `clientIntegration`, `enderChestSyncType`) | `EnderChestPreviewProvider`, `impl/network/*` | blocked | Needs a server half and a packet channel, which wasm mods do not get. Without it the three settings had no effect, so they are not shipped. The ender chest colour `0x0B4B41` stays in `logic` for a future companion. |
| 28 | Registry API for other mods (`ShulkerBoxTooltipApi`, providers, colours) | `api/*` | out of scope | Horizon has no cross-mod Rust API for this; the port is self-contained. |
| 29 | ModMenu / Cloth Config / Architectury, Jankson config file | `impl/ModMenuCompat`, `impl/config/*Serializer` | out of scope | Fabric-only. Settings live in Horizon's own settings screen. |
| 30 | `hideShulkerBoxLore` (`ItemStackMixin`) | mixin | blocked | Tooltip lines the game already added cannot be told apart from lore in Horizon's tooltip event, so the option is not shipped. |
| 31 | Config GUI (categories, colour picker, undo, reset, restart prompts) | `impl/config/gui/*` | blocked | Horizon draws a mod's page from its `SettingSpec`s: the widgets, the labels and the hover text come from the game, and API 0.2 has no category, sub-heading, group, collapsing or explicit order — only registration order. The port's four runs are therefore just the order of `config::SETTINGS`. The colour button cycles the 16 dye colours; there is no RGB picker, undo or reset. |
| 32 | Bundle mouse actions (scroll to change the shown item) | `BundleMouseActionsMixin` | blocked | No scroll-over-tooltip hook. |
| 33 | Preview key state, tooltip lock state, listeners on every key press | `KeyboardHandlerMixin`, `AbstractContainerScreenMixin` | approximated | Replaced by a live key read (`ClientHost::is_key_down`) at tooltip time; the lock is not reproduced (row 10). |
| 34 | The settings screen's own key (F8) | port-only (0.1.4 hard-coded it) | ported | Since 0.1.6 a real binding registered with `Registrar::register_key_mapping`, listed on Options > Controls as "Shulker Box Tooltip: open settings" with F8 as its default, rebindable and conflict-checked by the game, read back with `ClientHost::mod_key` and opened with `ClientHost::consume_click`. See "The settings key (0.1.6)". |
| 35 | Slot cell behind every preview item | `ModPreviewRenderer`, assets | ported | `glue::draw_window` tiles the texture's 18 px centre once per cell from the inner edge (`7 + n*18`), so each item at `8 + n*18` sits centred in a container slot (`#8B8B8B`, `#373737` shadow, white highlight). Full preview draws a cell for every container slot, empty ones included; compact one per merged entry. When the atlas lacks the sprite, `glue::draw_slot_cell` draws the same cell from five fills. `glue::tests::slot_cells_line_up_and_fill_each_cell` locks the geometry and the colours, and `the_window_texture_is_the_original_png` locks the 32×32 PNG embedded in the build. |

## In-game fixes (0.1.3)

Three defects seen in game with 0.1.2, and where they stand:

1. **No background behind the grid.** The window's nine-slice calls found no
   sprite, because a wasm mod's packaged textures are not stitched into the GUI
   atlas. The PNG is now embedded in the binary, registered with
   `register_runtime_sprites` and drawn region by region with the item's tint
   (row 1, row 23). The grid keeps the original's geometry — slots at `8 + n*18`
   inside a window `14 + cols*18` wide — so a nearly full box draws its last
   column eight pixels inside the border, as the original does.
2. **Compact was not the default.** Every boolean was registered as `true`, so a
   fresh `config.toml` swapped the modes (full preview with no key held) and
   kept the preview always on. The registered defaults are now `Config::default()`'s
   (row 19).
3. **The vanilla tooltip stayed under the preview.** The item list vanilla
   builds from `minecraft:container` duplicated the window's contents. The port
   now drops those lines while its preview replaces the tooltip (row 13), and
   leaves every line alone for an ordinary item, for `tooltip.type = VANILLA`
   and while no preview is shown.

0.1.5 corrects item 3. The drop compared vanilla's lines with names the port
built from `item.<id>` alone, but a block item's name key is `block.<id>`: a box
of blocks kept its list. It now names each stack with `ClientHost::hover_name`
(the stack's `getHoverName`, which is the custom name when it has one) and only
drops anything while a preview is shown for the hovered stack (`should_display`
and the preview type, as `tooltip_component` asks them).

## The slot cells (0.1.7)

`shulker_box_tooltip.png` is 32 by 32 with a seven-pixel border, so its centre
is one 18 by 18 slot: the fill `#8B8B8B`, a `#373737` shadow on the top and
left, a white highlight on the bottom and right. `glue::draw_window` tiles that
centre once per cell from the inner edge (`7 + n*18`), and the items sit at
`8 + n*18`, one pixel inside a cell. Every item has a box, the cells of a row
line up, a 16 px icon is centred, and a 65 stack's count is drawn over its own
cell as before.

0.1.6 shipped that PNG as a 14-byte `404: Not Found` text, so `sprite` found no
sprite, the nine-slice fell back to its flat fill and the grid had no cells at
all. 0.1.7 puts the original's PNG back (SHA-256
`25c53d6d239aa0ed24fec7a5dc7eacea32060ea4acac9ca9f6ea1a7ae8570281`) with its
`.mcmeta`, and `draw_window` now answers whether the sprite drew: when it did
not, `glue::draw_slot_cell` draws the same 18 px cell from five fills for every
shown cell, so the fallback has boxes too. Full preview shows a cell for every
slot of the container, empty ones included; compact shows one per merged
entry, so a last row shorter than the width has no stray box and no missing
one.

## The settings key (0.1.6)

Horizon's mod API does let a client mod register a real key binding, so the
port now uses one instead of the `key.keyboard.f8` test that 0.1.4 and 0.1.5
had in `Hooks::input_key`. SDK commit `f1bb66f`, the files and symbols:

| What | Where |
|---|---|
| The registration | `Registrar::register_key_mapping(KeyRegistration)`, declared by `trait KeyMappingsRegistrar` in `crates/horizon-mod-vocab/src/parts/key_mappings.rs` and implemented on `PartRegistrar` in `crates/horizon-mod-api/src/parts/key_mappings.rs`; `fn key_mappings()` returns the retained declarations for the client's Controls page |
| The entry | `struct KeyRegistration` (`id`, `label`, `key`, `modifiers`, `category`, `context`), `crates/horizon-mod-vocab/src/client/key_mapping.rs`, re-exported at `mod_api::KeyRegistration` by `crates/horizon-mod-vocab/src/exports/key_mapping.rs` |
| Conflicts | `enum KeyConflictContext { Universal, InGame, Gui }` and `KeyConflictContext::conflicts`, same file: the game compares vanilla and mod bindings by context and modifiers, excluding unbound and both-default pairs |
| Reading it back | `ClientHost::mod_key(mod_id, id) -> Option<(String, ClientModifiers)>` and `ClientHost::consume_click(mod_id, id) -> bool` (`ClientInputClientHost`), `crates/horizon-mod-vocab/src/host/client_input.rs` |
| The press | `crates/horizon-client/src/game/modding/native_key_mappings.rs`: a mod mapping is a plain `KeyMapping` bound from the player's saved binding in `horizon-mods.txt`, and `Game::key_input` counts the press (`KeyMapping.set`/`click`) **before** `input_key` fires, which is why the port polls `consume_click` there |
| The docs | `crates/horizon-mod-vocab/src/hooks/notes.rs`, the bullet on `RegisterKeyMappingsEvent` (`Registrar::register_key_mapping(KeyRegistration::new("zoom", "key.keyboard.z")…)`), and `crates/horizon-mod-vocab/src/client/key_mapping.rs`'s own doc comment |

The manifest needs no new capability: `horizon-mod.toml` keeps
`capabilities = ["registries"]`, and the key tables are `parts`, not
capabilities. `crates/horizon-mod-vocab/src/hooks/input_key.rs` and
`key_mapping_pre.rs` stay the raw-input and pre-gameplay hooks; they are not
how a rebindable action is declared.

The port registers `KeyRegistration::new("open_settings", "key.keyboard.f8")`,
labelled `key.shulkerboxtooltip.open_settings` ("Shulker Box Tooltip: open
settings", French "Shulker Box Tooltip : ouvrir les réglages") with
`KeyConflictContext::InGame`, opens the screen on `consume_click`, and shows
`mod_key`'s answer in the screen's title row. If the API had offered no such
registration, the only real alternative would have been the old raw `input_key`
test on a fixed key — no Controls entry, no rebind, no conflict check.

## Settings screen (0.1.4, reworked in 0.1.6)

Horizon's own page keeps a mod's settings "in registration order"
(`NativePage`), so `config::SETTINGS` is ordered in runs: preview, keys,
tooltip and theme, then the `Colored Preview Window` switch before the 35
colour rows. `config::tests::the_page_reads_in_four_runs` locks that order, and
that page is still available.

The mod's own screen (`src/settings_screen.rs`) draws four tabs over the same
*registered* settings, not copies: every row writes through
`ClientHost::set_setting`, so both pages agree. Since 0.1.6 each tab is a list
of collapsible sections (`settings_screen::SECTIONS`): the first starts open,
the others closed. A title is a header row with ▶/▼ and toggles on click,
Left/Right, Enter or Space; the wheel and Up/Down scroll, Tab jumps to the next
title, and the focused row is marked. A section's rows are the settings it
names, in `config::SETTINGS` order, then the colours it owns (0..17 the shulker
box and its 16 dyes, 17..34 the bundle and its 16 dyes, 34..35 the generic
container), so folding a section hides rows without moving a setting, without
changing one, and without dropping a colour. `settings_screen::tests` check
that every setting and all 35 colours are on exactly one section, and that only
a tab's first section starts open.

No shipped row was removed: the 15 named settings are each read in
`src/glue.rs`, and each of the 35 colours is read by `Mod::window_color` for its
own item class (`logic::window_color_key`), whatever the defaults. The
README's "16 options" was a miscount; the table there lists 15. A row the
original had but this port cannot honour stays unshipped instead (rows 17, 24,
27 and 30), so nothing on the page is inert.

## The game's own preview (0.2.0)

Two things drew beside the window: the game's `item.container.item_count` lines,
`item.container.more_items` past five, and a bundle's built-in grid
(`TooltipImageSource::Bundle`), which is an image element, not a line.

0.1.3 dropped the lines from `Hooks::item_tooltip`, by comparing their rendered
text with the text `logic::vanilla_container_lines` rebuilds from the component
patch. `item_tooltip` sees lines only, so the grid was never removed, and a line
whose text differed — a language that pluralizes the key its own way, a custom
name, a name the port cannot rebuild — stayed under the preview.

Horizon's `Hooks::render_tooltip_gather_components` receives the whole element
list (`TooltipElement::Text` or `TooltipElement::Image`) and may change it. The
hook now reads the translation key of each line (`glue::is_vanilla_container_line`:
`item.container.item_count`, `item.container.more_items`, with or without the
`minecraft:` prefix) and removes a `TooltipImageSource::Bundle` element, but only
when the list already holds the image this mod's own `tooltip_component` answered
for the same stack (`glue::draws_own_preview`, an `ItemPart` image equal to the
hovered stack). The window is then the only preview. The name, the mod's
`container.shulkerbox.contains` line and its hints stay, an item the mod does not
preview keeps its whole tooltip, grid included, and `tooltip.type = VANILLA` or a
hidden preview keeps the game's preview, as the original's mixin does.

## Verification

- **Ported logic**: `cargo test` in the game checkout, 32 cases on `src/logic.rs`,
  `src/config.rs`, `src/settings_screen.rs` and the name lookup in `src/glue.rs`,
  with the values taken from the original's Java (0.1.3 adds `java_format`,
  `vanilla_container_lines` and the registered-defaults case; 0.1.5 adds the
  block-key name case; 0.1.6 adds the four section cases that hold every setting
  and all 35 colours to exactly one section and only a tab's first one open;
  0.1.7 adds the slot-cell geometry and colours, and the embedded-PNG case;
  0.2.0 adds the two vanilla-preview cases, the key match and the element drop).
  `cargo fmt --check` passes.
- **Glue**: `src/glue.rs` compiles against the checkout's `horizon-mod-api`,
  `cargo horizon-mod build --wasm` packs
  `target/horizon-mod/shulkerboxtooltip.hmod`, and 0.1.7 ran
  `cargo horizon-mod check shulkerboxtooltip-0.1.7.hmod` on it:
  `shulkerboxtooltip 0.1.7 (mod, API 0.2, client)`, 3012976 bytes, SHA-256
  `e4143f345d2736c54197f531831761e1202f77a2c33b358d6e18f13ab62019f8`,
  unsigned, reported as WebAssembly code. The argument-less form of the command
  fetches the signed SDK release of the pinned build, which does not exist for
  this nightly (HTTP 404, as for 0.1.2); the file form runs the same registry
  checks without it.
- **Not run**: the game. No Horizon client on the build machine, so nothing here
  was seen in game, before or after 0.1.3. First things to look at in game: the
  nine-slice window texture and its tint, item decorations over the window, the
  tooltip component's origin, and the absence of vanilla's container list under
  a preview.
