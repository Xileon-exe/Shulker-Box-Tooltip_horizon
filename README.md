# Shulker Box Tooltip — Horizon port

**What's in my shulker box?**

A Horizon port of [Shulker Box Tooltip](https://github.com/MisterPeModder/ShulkerBoxTooltip)
by MisterPeModder: hover a shulker box, a bundle or another container in an
inventory and the mod shows its contents, with the same keys, colours, tooltips
and settings as the original.

Horizon is Minecraft: Java Edition in Rust. Java mods do not run on it, so this is
not a conversion of the jar: the original's behaviour is re-implemented in Rust
against Horizon's mod API and built to WebAssembly.

## Status

| Part | State |
|---|---|
| Logic (merging, ordering, sizes, hints, colours, abbreviations, layout) | Ported and tested: 24 `cargo test` cases, values taken from the original's Java |
| Settings, defaults, hover explanations, 17 languages | Ported: 15 options and the 35 window colours, every default from the original |
| Horizon glue (`src/glue.rs`) | Compiles against the game checkout's own `horizon-mod-api` |
| `.hmod` | Built with `cargo horizon-mod build --wasm` against a Horizon checkout |
| In game | **Not run**: no Horizon client on the build machine. 0.1.3 fixes the three defects reported from the game (missing window background, non-compact defaults, vanilla container list under the preview), and 0.1.5 finishes the third: the drop now names each stack as the game does, so a box of blocks no longer keeps its vanilla list; see `PARITY.md`, "In-game fixes" |

`PARITY.md` is the ledger: one row per behaviour of the original 5.4.1 and where
this port stands. Read it before trusting a feature.

## Features, as in the original

- **Compact preview** while the preview key is held: every distinct item of the
  container, counts merged, largest stacks first, large counts abbreviated
  (`1.2k`, `1M`).
- **Full preview**: the whole container in the original's grid.
- **Key hints in the tooltip** (`Shift: view contents`, `Alt+Shift: view full
  contents`, `Ctrl: lock tooltip`), gold key, white text.
- **Coloured windows**: the shulker box's dye, the bundle's, or a per-item colour.
- **Themes**: ShulkerBoxTooltip's own window, or the vanilla bundle look (24 px
  slots), chosen separately for containers and for bundles.
- Shulker boxes (all 17 colours), bundles, chests, barrels, furnaces, hoppers,
  dispensers, droppers, brewing stands, decorated pots, shelves, and any item with
  a `minecraft:container` component.

## Settings

Press the **open key in a world** (F8 by default) to open the mod's settings
screen. Its Preview, Controls, Tooltip and Colors tabs use the original
translations in all 17 packaged languages. Each tab is a list of sections; the
first one starts open and the others closed, and a click on a title (or Enter
on it) folds or unfolds it. The wheel scrolls a tab, and the keyboard drives it
too: Up and Down move the focus, Tab jumps to the next section title, Left and
Right change the focused row, Enter and Space act on it. The key that opens the
screen is written in the title row, as bound.

Hover over a row for its explanation. Left click moves forward through a
choice, right click moves backward; the colours cycle through the 16 dye
colours the same way. Escape closes the screen. Changes use the same registered
settings and take effect immediately. The original Options > Mods page remains
available, including its full colour picker.

The screen's own key is a registered binding: Options > Controls lists
**"Shulker Box Tooltip: open settings"** under the mod's name, with F8 as its
default, and the player can rebind or clear it there like any other key, with
the game's own conflict checks. `ClientHost::mod_key` reads that binding back,
so the title row always names the key the player actually has (see
`PARITY.md`, "The settings key").

| Run | Setting | Default |
|---|---|---|
| Preview | Enable Preview | on |
| Preview | Always On | off |
| Preview | Swap Modes | off |
| Preview | Compact Preview Item Order | Stack Size |
| Preview | Compact Preview Item Components | Separate |
| Preview | Maximum Row Size | 9 |
| Preview | Abbreviate large item counts | on |
| Keys | Open Stack Preview | Left Shift |
| Keys | Open Stack Full Preview | Left Alt |
| Keys | Show Key Hints | on |
| Tooltip | Tooltip Type | Modded |
| Tooltip | Loot Table Info Type | Hide |
| Tooltip | Theme | ShulkerBoxTooltip |
| Tooltip | Theme (Bundle) | Vanilla |
| Colors | Colored Preview Window | on |
| Colors | 17 shulker boxes, 17 bundles, generic container | the item's own colour |

Every option keeps the original's default value and translation key, so all 17
languages resolve; French and English labels and hover explanations were
rewritten for this port's screen (the French file was missing "Compact Preview
Item Order" and called the row size a number of columns). The 35 colour rows
are labelled with the game's own item names and all of them are read by the
port: none could be dropped without losing a window's tint.

Options the original had that need a server half (ender chest preview and its
synchronisation), plus `preview.position`, `genericContainerPreview` and
`hideShulkerBoxLore`, are not shipped: on Horizon they could not have an effect.
`PARITY.md` says why for each.

## Build

The mod builds against the SDK of the game build it pins (`11cd443`), which
`cargo horizon-mod` fetches into `.horizon/sdk/`: `horizon-mod-api` is a path into
that folder, and the tool verifies every file against the build's signed
`SHA256SUMS`.

```sh
# from a checkout of this repository
rustup toolchain install 1.99.1 --profile minimal --component rust-src
cargo install --locked --path crates/cargo-horizon-mod # from the Horizon tree

cargo horizon-mod check # fetches the pinned SDK into .horizon/sdk/

CARGO_BUILD_JOBS=1 \
CARGO_PROFILE_HORIZON_WASM_CODEGEN_UNITS=16 \
CARGO_PROFILE_HORIZON_WASM_DEBUG=false \
CARGO_PROFILE_HORIZON_WASM_INCREMENTAL=false \
CARGO_PROFILE_HORIZON_WASM_LTO=false \
cargo horizon-mod build --wasm
```

The build writes `shulkerboxtooltip.hmod` to `target/horizon-mod/`. `mod.wasm`
beside the manifest is the same code unpacked.

One job, no debug info, no incremental compilation, no LTO: the variables are
needed because `cargo horizon-mod` builds the mod in its own group workspace,
whose `horizon-wasm` profile wins over this crate's `[profile.*]` sections.

`codegen-units` is the one setting the tool keeps for itself: it passes
`--config profile.horizon-wasm.codegen-units=1` on the `cargo` command line, and a
command-line config wins over these variables, so the wasm is built with one code
unit. That is the tool's requirement for a mod that ends up in a shared group
member, not something this repository can change; `16` was tried and had no
effect.

Install: copy the `.hmod` into the game folder's `horizon-mods/` and add
`mod.shulkerboxtooltip:true` to `horizon-mods.txt` beside `options.txt`.

## Tests

The logic and the settings table are plain Rust; they need the pinned SDK (the
first `cargo horizon-mod check` fetches it) but no game and no GPU:

```sh
cargo test
```

## Changelog

### 0.2.1

The tooltip type is obeyed: **Vanilla** leaves the game’s tooltip and preview alone and adds
nothing, **Mod** draws the window and adds this mod’s lines while the game’s contents list goes.
**None** did the same as **Vanilla**, so it is gone; a configuration saved with it reads as
**Vanilla**. Read every frame, so the choice applies without a restart. Opens on F8.

### 0.2.0

- The game's own preview no longer stays on screen beside the window. Horizon
  removes elements from a tooltip (`Hooks::render_tooltip_gather_components`),
  so the port drops the game's `item.container.item_count` and
  `item.container.more_items` lines, by translation key rather than by rendered
  text, and a bundle's built-in grid (`TooltipImageSource::Bundle`) while its
  own window is drawn. Before this, a line whose text did not match the port's
  rebuilt text (a plural, a translated or custom name) stayed under the window,
  and a bundle's grid could not be removed at all.
- Every language file now carries the same 118 keys as `en_us`. Fifteen
  files were short by 6 to 42 keys (the compact preview order, the generic
  container preview, the settings section titles and, in the smaller files,
  the save and quit dialogs); each missing key has its own translation, in
  the file's existing vocabulary, with no English fallback.
- The stray `modmenu.descriptionTranslation.shulkerboxtooltip` key is gone
  from `zh_cn`: the mod has no Mod Menu page on Horizon.
- The version number is corrected from 0.1.11 to 0.2.0, as the numbering rule
  says: a small change adds one to the last digit, and a tenth step moves to
  the next digit. No code change; the `.hmod` is rebuilt only for the version.

### 0.1.10

- Rebuilt for Horizon Nightly 2026-12-06 · `11cd443`.
- The 14 translations lost in 0.1.9 are back: `de_de`, `en_ud`, `es_ar`,
  `es_es`, `es_mx`, `it_it`, `ja_jp`, `ko_kr`, `pt_br`, `ru_ru`, `tr_tr`,
  `uk_ua`, `zh_cn` and `zh_tw`. The package holds all 17 languages again.
- The mod icon is a clean PNG: the file carried a corrupt `iCCP` (colour
  profile) chunk that a strict decoder refuses. The 128 by 128 image is the
  same.

### 0.1.9

- Rebuilt against Horizon build `11cd443` (Nightly 2026-12-06). The game
  changed the host signature of `Backend::level_datapack_read`, so the 0.1.8
  package was refused at load time. The mod's own code did not change: the
  same sources compiled against the new API, and the `.hmod` is new only
  because the host bindings it links to are.

### 0.1.8

- The settings screen and the tooltip are fully in French. Six keys had no
  `fr_fr` entry and fell back to English ("Stack Size" among them): the
  compact preview order, the generic container preview, the bundles colour and
  the generic container colour now have their French text.
- The container line uses a real plural: "Contient 11 objets" and "Contient 1
  objet", instead of "objet(s)". English keeps its own forms ("Contains 11
  stacks", "Contains 1 stack"). The line's format, colour and place are the
  same.
- Some French text is corrected ("the serveur", "Une redémarrage",
  "vérouiller", the missing accents). No behaviour changes.

### 0.1.7

- Every item of the preview grid now sits in its own slot cell, with the
  game's container slot colours (`#8B8B8B` fill, `#373737` shadow, white
  highlight). The window texture's 18 by 18 centre is one slot and the
  nine-slice tiles it once per cell, so the cells line up with the items and
  with the window's 7 pixel frame.
- 0.1.6 shipped a 14-byte `404: Not Found` text in place of that texture, so
  the sprite never loaded: the window fell back to a flat fill and the items
  floated on the tooltip. The original's PNG (32 by 32, border 7, MIT) is back
  and embedded again. When a client's atlas still lacks the sprite, the port
  draws the 18 pixel cells itself.
- Full preview shows a cell for every slot, empty ones included, as the game
  does; the compact preview shows one per merged entry.

### 0.1.6

- The key that opens the settings screen is a real binding on Options >
  Controls ("Shulker Box Tooltip: open settings", F8 by default), not a key
  hard-coded in the mod: `Registrar::register_key_mapping` with a
  `KeyRegistration` entry, read back with `ClientHost::mod_key` and opened
  through `ClientHost::consume_click`. A rebind or a conflict is handled by the
  game exactly as for the vanilla keys.
- Each tab is a list of collapsible sections, closed by default except the
  first, so the screen no longer shows everything at once. Sections work with
  the mouse, the wheel and the keyboard, and folding one hides rows only: no
  setting moves and no colour is lost.
- The screen's title row shows the key that opens it, as actually bound.
- The README's option count is corrected: 15 settings and 35 window colours.

### 0.1.5

- The vanilla container list no longer stays on screen under the preview. Horizon
  names a listed stack by its hover name (`block.<id>` for a block item); the port
  looked `item.<id>` up alone, so no line matched and the list stayed. It now reads
  `ClientHost::hover_name` and drops the lines only while a window is shown (a
  container with something in it, no loot table), for every container the mod
  previews.
- A stack inside a box with its own custom name has its line dropped too, since
  the hover name is the custom name.

### 0.1.4

- In-game settings screen on F8 (Preview, Controls, Tooltip, Colors) over the
  existing registered settings and all 17 languages.

### 0.1.3

- Nine-slice window texture embedded in the package, the original's defaults,
  and the vanilla container list dropped under the preview.

## Licence

MIT, the original's licence. See `LICENSE`, `NOTICE.md` and `PARITY.md`.
