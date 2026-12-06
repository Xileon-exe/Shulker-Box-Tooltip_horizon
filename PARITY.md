# Parity ledger

One row per behaviour of the original `shulkerboxtooltip-fabric-5.4.1+26.2.jar`,
and where the port stands. Statuses: **ported** (same behaviour, same values),
**approximated** (same intent, a known difference), **blocked** (Horizon cannot
express it yet), **out of scope** (belongs to the Java ecosystem, not the game).

| # | Original behaviour | Source | Status | Evidence / reason |
|---|---|---|---|---|
| 1 | Preview window on hover: grid of the container's contents | `ShulkerBoxTooltipClient`, `ModPreviewRenderer` | ported | An `ItemPart` on each container item answers `tooltip_component` (size) and `tooltip_component_draw` (draw), the SDK's own image-component hooks. Window size, slot offsets `8 + n*18`, nine-slice background and item decorations use the original's values (`logic::mod_window_size`, `glue::ContainerPart`). |
| 2 | Full preview (every slot, empty slots shown as slots) | `ModPreviewRenderer.drawInactiveSlots`, `BasePreviewRenderer` | approximated | Every slot keeps its position and the full layout is drawn. The original's dark fill behind inactive slots (`0x40000000`, `0x70000000`) is not drawn: the nine-slice background stands in for it. |
| 3 | Vanilla theme (24 px slots, no mod background) | `VanillaPreviewRenderer` | ported | `logic::vanilla_window_size`, 24 px pitch, 16 px item at +4,+4, no background. |
| 4 | Bundle preview, `themeBundle = VANILLA` by default | `BundlePreviewProvider` | ported | Bundle rule (`themeBundle == VANILLA` means no preview, as the original's provider returns nothing), 8-column row, bundle colour key. |
| 5 | Compact merging by item + component data, `SEPARATE` by default | `MergedItemStack`, `ItemKey` | ported | `logic::merge_inventory` with all three strategies, tested. |
| 6 | Compact order: `STACK_SIZE` (largest first, then first slot) | `CompactPreviewOrder` | ported | `Comparator.reverseOrder()` reproduced, tested against both orders. |
| 7 | Abbreviated item counts (`1.2k`, `9.9k`, `1.2M`, `1G`, `-2G`) | `ShulkerBoxTooltipUtil.abbreviateInteger` | ported | Exact port including the `log10` truncation quirk, tested. |
| 8 | Key hints: `Shift: view contents`, `Alt+Shift: view full contents`, gold key + white text | `ShulkerBoxTooltipClient.getPreviewKeyTooltipHint` | ported | `logic::preview_key_hint`, every branch tested; drawn as one `Text` with `gold`/`white` styles, which is `ChatFormatting.GOLD`/`WHITE`. |
| 9 | Lock key hint (`Ctrl: lock tooltip`) | `getLockKeyTooltipHint` | approximated | Hint logic ported and tested (`logic::lock_key_hint`); the lock itself is not implemented, so holding Ctrl only hides the hint. Horizon has no "pin the hovered slot" hook. |
| 10 | Preview mode resolution, `swapModes`, `alwaysOn`, no full mode | `getCurrentPreviewType` | ported | `logic::current_preview_type`, tested. |
| 11 | Tooltip line `Contains N stack(s)` / `Empty` | `BlockEntityPreviewProvider.getItemListTooltip` | ported | `logic::container_line`, translated with the game's own `container.shulkerbox.contains`/`.empty` keys, tested. |
| 12 | `tooltip.type`: `VANILLA` (first items as text), `MOD`, `NONE` | `Configuration.TooltipCategory` | approximated | `MOD` adds the line, `NONE` adds nothing. `VANILLA` is treated like `MOD`: the original also suppresses its own preview window there, the port does not. |
| 13 | Loot table info (`HIDE`/`SIMPLE`/`ADVANCED`) | `BlockEntityPreviewProvider.addTooltip` | approximated | Setting kept with the original default (`HIDE`) and label keys; the loot line itself is not produced, so the other two values change nothing today. |
| 14 | `container.shulkerbox.contains` / `.empty` translations | lang files (17) | ported | Keys come from the original's vanilla-keyed lang files, shipped verbatim. |
| 15 | Window colours: default `0xFFFFFF`, shulker `0x976B57`, bundle `0x844F2B`, 16 dyed colours clamped to 0.15 | `api/color/ColorKey`, `impl/color/*` | ported | `logic::default_color_rgb`, `shulker_window_color_key`, `bundle_window_color_key`, tested. |
| 16 | `coloredPreview` toggle | `ColorsCategory` | ported | Off means the white window; on picks the item's colour key. |
| 17 | Window position `INSIDE`/`OUTSIDE`/`OUTSIDE_TOP`/`OUTSIDE_BOTTOM` | `PreviewClientTooltipComponent.extractImage` | approximated | The setting and the original's size maths are ported; the window is always drawn in the tooltip's own image slot (`INSIDE`). Horizon's image component has no outside placement. |
| 18 | Key bindings: Left Shift, Left Alt, Left Ctrl | `impl/util/Key` | approximated | Keys are read live with `ClientHost::is_key_down` using the original's defaults. Horizon's settings have no key-picker, so they are not rebindable. |
| 19 | `preview.enable`, `swapModes`, `alwaysOn`, `defaultMaxRowSize`, `shortItemCounts`, `genericContainerPreview`, `theme`, `themeBundle`, `position` | `PreviewCategory` | ported | Every default matches `Configuration.PreviewCategory`; `config::tests::defaults_match_the_original`. |
| 20 | `tooltip.showKeyHints`, `type`, `lootTableInfoType`, `hideShulkerBoxLore` | `TooltipCategory` | approximated | Defaults and labels match. `hideShulkerBoxLore` is registered but not applied: the lore lines are not removed yet. |
| 21 | Hover explanation for every setting, in all 17 languages | lang files | ported | Each `SettingSpec` uses the original label key and its `.tooltip` key, and all 17 lang files ship verbatim. |
| 22 | 17 languages, verbatim | `assets/shulkerboxtooltip/lang/*.json` | ported | Copied from the jar. |
| 23 | Preview window texture (nine-slice, 32×32, border 7) and mod icon | assets | ported | Copied from the jar (MIT); drawn with `DrawContext::gui_nine_slice("shulkerboxtooltip:shulker_box_tooltip")`. |
| 24 | Contents read from `minecraft:container` | `PreviewProviderRegistryImpl`, `FixedPreviewProviderRegistry` | approximated | A wasm mod cannot read the world, so the port reads the item's own component patch (`minecraft:container`, up to 64 entries by slot index) and rebuilds each stack with `ItemStack::from_nbt`. Items without that component show no preview. |
| 25 | Bundle contents and selected slot (`BundleContents`) | `BundlePreviewProvider` | approximated | Read from `minecraft:bundle_contents` in slot order; the original's selected-slot handling is not reproduced. |
| 26 | Ender chest preview, server sync (`serverIntegration`, `clientIntegration`, `enderChestSyncType`) | `EnderChestPreviewProvider`, `impl/network/*` | blocked | Needs a server half and a custom packet channel, which wasm mods do not get. The three settings had no effect without it, so they are not shipped. |
| 27 | Ender chest colour key (`0x0B4B41`) | `ColorKey.ENDER_CHEST` | out of scope | No ender chest preview (row 26). The constant stays in `logic::default_color_rgb` for a future server companion. |
| 28 | Registry API for other mods (`ShulkerBoxTooltipApi`, providers, colours) | `api/*` | out of scope | Horizon has no cross-mod Rust API for this; the port is self-contained. |
| 29 | ModMenu / Cloth Config / Architectury, Jankson config file | `impl/ModMenuCompat`, `impl/config/*Serializer` | out of scope | Fabric-only. Settings live in Horizon's own settings screen. |
| 30 | Config GUI (categories, undo, reset, restart prompts) | `impl/config/gui/*` | out of scope | Horizon draws its settings screen from `SettingSpec`s. |
| 31 | `lootTableInfoType` advanced text, `Has loot table` hint | lang + provider | blocked | Needs `container_loot`; the port does not read it (row 13). |
| 32 | Bundle mouse actions (scroll to change the shown item) | `BundleMouseActionsMixin` | blocked | No scroll-over-tooltip hook. |
| 33 | `hideShulkerBoxLore` (`ItemStackMixin`) | mixin | blocked | Would need to remove tooltip lines the game added before the port can see them. |
| 34 | Preview key state read on every key press, locks released when the tooltip closes | `KeyboardHandlerMixin`, `AbstractContainerScreenMixin` | approximated | Replaced by a live key read (`ClientHost::is_key_down`) at tooltip time. |

## Verification

- **Ported logic**: `cargo test` on `src/logic.rs` and `src/config.rs`, values
  taken from the original's Java (18 tests, including the new provider test).
- **Glue**: `src/glue.rs` compiles against the game checkout's `horizon-mod-api`
  (`cargo check --target wasm32-unknown-unknown` clean, no warnings) and the
  `.hmod` is built by `cargo horizon-mod build --wasm` from that tree. Every hook,
  host method and draw call used here was read from the SDK's generated traits:
  `Hooks::{register, item_tooltip}`, `ItemPart::{item_subscribed, tooltip_component,
  tooltip_component_draw}`, `TooltipComponentEvent`, `TooltipComponentDrawEvent`,
  `ClientHost::{setting, translate, is_key_down}`, `Registrar::{item_key, item_part,
  register_setting}`, `SettingSpec::{toggle, choice, range}`,
  `DrawContext::{gui_nine_slice, gui_draw_item_with}`, `ItemStack::from_nbt`,
  `Text::{literal, append, with_style}`.
- **Not run**: the game. No Horizon client on the build machine, so nothing here
  was seen in game; the items, keys and draw calls are the part to check first.
