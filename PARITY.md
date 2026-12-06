# Parity ledger

One row per behaviour of the original `shulkerboxtooltip-fabric-5.4.1+26.2.jar`,
and where the port stands. Statuses: **ported** (same behaviour, same values),
**approximated** (same intent, a known difference), **blocked** (Horizon cannot
express it yet), **out of scope** (belongs to the Java ecosystem, not the game).

| # | Original behaviour | Source | Status | Evidence / reason |
|---|---|---|---|---|
| 1 | Preview window on hover: compact grid of the container's contents | `ShulkerBoxTooltipClient`, `ModPreviewRenderer` | approximated | Grid size, slot offsets and hit-testing ported exactly (`logic::mod_window_size`, `logic::slot_at`, tested). The grid is emitted through `render_tooltip_gather_components` as a `TooltipImage`; that element's constructor is **unverified** (see "Verification"). |
| 2 | Full preview (27 slots, inactive slots dimmed) | `ModPreviewRenderer.drawInactiveSlots`, `BasePreviewRenderer` | approximated | Slot maths ported (`resolve_row_sizes`, `slot_at`) and tested; the inactive-slot fill colours (`0x40000000`, `0x70000000`) are in the renderer, drawing itself is the unverified part. |
| 3 | Vanilla theme (24 px slots, no background colour) | `VanillaPreviewRenderer` | approximated | `logic::vanilla_window_size` ported and tested. |
| 4 | Bundle preview, `themeBundle = VANILLA` by default | `BundlePreviewProvider` | ported | Provider rules ported (`preview_kind_of`, `bundle_max_row_size`, `bundle_window_color_key`, `bundle_theme`), tested. |
| 5 | Compact merging by item + component data, `SEPARATE` by default | `MergedItemStack`, `ItemKey` | ported | `logic::merge_inventory`, all three strategies, tested. |
| 6 | Compact order: `STACK_SIZE` (largest first, then first slot) | `CompactPreviewOrder` | ported | `Comparator.reverseOrder()` reproduced, tested against both orders. |
| 7 | Abbreviated item counts (`1.2k`, `9.9k`, `1.2M`, `1G`, `-2G`) | `ShulkerBoxTooltipUtil.abbreviateInteger` | ported | Exact port including the `log10` truncation quirk, tested. |
| 8 | Key hint lines: `Shift: view contents`, `Alt+Shift: view full contents`, gold prefix + white text | `ShulkerBoxTooltipClient.getPreviewKeyTooltipHint` | ported | `logic::preview_key_hint`, every branch tested; colours are `ChatFormatting.GOLD`/`WHITE`. |
| 9 | Lock key hint (`Ctrl: lock tooltip`) | `getLockKeyTooltipHint` | ported (text) | `logic::lock_key_hint`, tested. Tooltip locking itself is **blocked**: Horizon has no "pin the hovered slot" hook. |
| 10 | Preview mode resolution, `swapModes`, `alwaysOn`, no full mode | `getCurrentPreviewType` | ported | `logic::current_preview_type`, tested. |
| 11 | Tooltip line `Contains N stack(s)` / `Empty` | `BlockEntityPreviewProvider.getItemListTooltip` | ported | `logic::container_line`, tested. |
| 12 | `tooltip.type`: `VANILLA` (first 5 items), `MOD`, `NONE` | `Configuration.TooltipCategory`, `ShulkerBoxTooltipClient.modifyStackTooltip` | approximated | `VANILLA` line ported (`logic::vanilla_tooltip_line`); `VANILLA` also means "don't add the mod grid", which depends on the same unverified image element. |
| 13 | Loot table info (`HIDE`/`SIMPLE`/`ADVANCED`) | `BlockEntityPreviewProvider.addTooltip` | approximated | Setting kept with the original default and keys; reading `container_loot` from a stack needs the component accessor that is still unverified. |
| 14 | `container.shulkerbox.contains` / `.empty` translations | lang files (17) | ported | Keys come from the original's vanilla-keyed lang files, shipped verbatim. |
| 15 | Window colours: default `0xFFFFFF`, shulker `0x976B57`, bundle `0x844F2B`, 16 dyed colours clamped to 0.15 | `api/color/ColorKey`, `impl/color/*` | ported | `logic::default_color_rgb`, `shulker_window_color_key`, `bundle_window_color_key`, tested. |
| 16 | `coloredPreview` toggle | `ColorsCategory` | ported | Setting kept; the colour is chosen by `Config::use_colors()`. |
| 17 | Window position `INSIDE`/`OUTSIDE`/`OUTSIDE_TOP`/`OUTSIDE_BOTTOM` | `PreviewClientTooltipComponent.extractImage` | approximated | `logic::inside_size` and the offsets (`-4, +4` mod; `0, +8` vanilla) ported. Placing a window outside the tooltip needs a render hook Horizon has not exposed; inside works. |
| 18 | Key bindings: Left Shift (340), Left Alt (342), Left Ctrl (341) | `impl/util/Key` | approximated | Defaults ported exactly; registering rebindable keys is unverified (`Registrar::register` "keys"). |
| 19 | `preview.enable`, `swapModes`, `alwaysOn`, `defaultMaxRowSize`, `shortItemCounts`, `genericContainerPreview`, `theme`, `themeBundle`, `position` | `PreviewCategory` | ported | Every default matches `Configuration.PreviewCategory`; `config::tests::defaults_match_the_original`. |
| 20 | `tooltip.showKeyHints`, `type`, `lootTableInfoType`, `hideShulkerBoxLore` | `TooltipCategory` | ported (settings) | Defaults match. `hideShulkerBoxLore` needs to remove the lore lines in the tooltip hook: doable, not wired yet. |
| 21 | Hover explanation for every setting, in all 17 languages | lang files | ported | `config::SETTINGS` points at the original label key and `.tooltip` key of each option; all 17 lang files ship verbatim. |
| 22 | 17 languages, verbatim | `assets/shulkerboxtooltip/lang/*.json` | ported | Copied from the jar. |
| 23 | Preview window texture (nine-slice, 32×32, border 7) and mod icon | assets | ported | Copied from the jar (MIT). |
| 24 | Contents read from `minecraft:container` for block-entity items, 9/3/5/1-slot containers | `PreviewProviderRegistryImpl`, `FixedPreviewProviderRegistry` | approximated | The provider table is ported as ids (`logic`/`glue::preview_kind_of`); reading the component's 27 stacks is unverified. |
| 25 | Bundle contents and selected slot (`BundleContents`) | `BundlePreviewProvider` | approximated | Slot arithmetic ported; the bundle component's accessor is unverified. |
| 26 | Ender chest preview, server sync (`serverIntegration`, `clientIntegration`, `enderChestSyncType`) | `EnderChestPreviewProvider`, `impl/network/*` | blocked | Requires a server half and a custom packet channel. Horizon's mod networking is not available to wasm mods yet; the three settings had no effect without it, so they are not shipped. |
| 27 | Ender chest colour key (`0x0B4B41`) | `ColorKey.ENDER_CHEST` | out of scope | No ender chest preview (row 26). The constant is kept in `logic::default_color_rgb` for a future server companion. |
| 28 | Registry API for other mods (`ShulkerBoxTooltipApi`, custom providers, colour registration) | `api/*` | out of scope | Horizon has no cross-mod Rust API surface for this; the port is self-contained. |
| 29 | ModMenu / Cloth Config / Architectury integration, config file (Jankson) | `impl/ModMenuCompat`, `impl/config/ShulkerBoxTooltipConfigSerializer` | out of scope | Fabric-only. Settings live in Horizon's settings UI (`config::SETTINGS`). |
| 30 | Config GUI (categories, undo, reset, restart prompts) | `impl/config/gui/*` | out of scope | Horizon draws its own settings screen from `SettingSpec`s. All prompts' lang keys are still shipped. |
| 31 | `lootTableInfoType` advanced text, `Has loot table` hint | lang + provider | ported (text) | Keys shipped; the line is produced once the loot component read is available. |
| 32 | Bundle mouse actions (scroll to change the shown item) | `BundleMouseActionsMixin` | blocked | No scroll-over-tooltip hook. |
| 33 | `hideShulkerBoxLore` (`ItemStackMixin`) | mixin | approximated | Can be done in `item_tooltip` by dropping `minecraft:lore` lines for shulker boxes; not wired yet. |
| 34 | Preview key state read on every key press, and locks released when the tooltip closes | `KeyboardHandlerMixin`, `AbstractContainerScreenMixin` | approximated | Replaced by a live key read (`ClientHost::key_down`, unverified name). |

## Verification

- **Ported logic**: `cargo test` (17 tests, all passing) on `src/logic.rs` and
  `src/config.rs`, with values taken from the original's Java.
- **Glue**: `src/glue.rs` names its hooks from Horizon's own catalog
  (`item_tooltip`, `render_tooltip_gather_components`), but the SDK
  (`horizon-mod-api`) and `cargo horizon-mod` are not reachable from the machine
  this port was written on, so the glue has **never been compiled**. Every
  identifier it could not read from Horizon's published docs is marked
  `UNVERIFIED` in the source and listed below.
- **Not run**: the game. Nothing here was seen in Horizon.

### Unverified identifiers in `src/glue.rs`

`ItemStack::item_id`, `ItemStack` container-component access, `Text::append`,
`Text::with_color`, `ClientHost::translate`, `ClientHost::key_down`,
`ClientHost::set_lock_key_hints_enabled`, `TooltipImage::new`,
`TooltipImageSource::bundle_contents`, `TooltipElement::Image`, and the exact
field names of `ItemTooltipEvent` (`stack`, `lines`) and
`RenderTooltipGatherComponentsEvent` (`stack`, `elements`).
