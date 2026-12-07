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
| Logic (merging, ordering, sizes, hints, colours, abbreviations, layout) | Ported and tested: 20 `cargo test` cases, values taken from the original's Java |
| Settings, defaults, hover explanations, 17 languages | Ported: 16 options, every default from the original |
| Horizon glue (`src/glue.rs`) | Compiles against the game checkout's own `horizon-mod-api` |
| `.hmod` | Built with `cargo horizon-mod build --wasm` against a Horizon checkout |
| In game | **Not run**: no Horizon client on the build machine |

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

Every option keeps the original's name, default value and translation keys, so
the labels and their hover explanations come from the original's own language
files.

| Setting | Default |
|---|---|
| Preview > Enable Preview | on |
| Preview > Swap Modes | off |
| Preview > Always On | off |
| Preview > Compact Preview Item Components | Separate |
| Preview > Compact Preview Item Order | Stack Size |
| Preview > Maximum Row Size | 9 |
| Preview > Theme | ShulkerBoxTooltip |
| Preview > Theme (Bundle) | Vanilla |
| Preview > Abbreviate large item counts | on |
| Tooltip > Show Key Hints | on |
| Tooltip > Tooltip Type | Modded |
| Tooltip > Loot Table Info Type | Hide |
| Colors > Colored Preview Window | on |
| Controls > Open Stack Preview | Left Shift |
| Controls > Open Stack Full Preview | Left Alt |
| Controls > Lock Tooltip | Left Ctrl |

The 34 window colours (17 shulker boxes, 17 bundles, plus the generic container)
are settings too, labelled with the game's own item names.

Options the original had that need a server half (ender chest preview and its
synchronisation), plus `preview.position`, `genericContainerPreview` and
`hideShulkerBoxLore`, are not shipped: on Horizon they could not have an effect.
`PARITY.md` says why for each.

## Build

The mod builds against a Horizon game checkout, the way the game's own wasm
examples do: `horizon-mod-api` is a path into that tree.

```sh
git clone https://gitlab.com/horizon-rust/horizon.git horizon
cd horizon
rustup toolchain install 1.99.1 --profile minimal --component rust-src
cargo install --locked --path crates/cargo-horizon-mod --root "$HOME/.cargo"

# this repository's sources, inside the checkout (the .git folder is not needed)
cp -r /path/to/Shulker-Box-Tooltip_horizon ./shulkerboxtooltip
cd shulkerboxtooltip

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

The logic and the settings table are plain Rust; they need the game checkout but
no game and no GPU:

```sh
cd horizon/shulkerboxtooltip
cargo test
```

## Licence

MIT, the original's licence. See `LICENSE`, `NOTICE.md` and `PARITY.md`.
