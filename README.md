# Shulker Box Tooltip — Horizon port

**What's in my shulker box?**

A Horizon port of [Shulker Box Tooltip](https://github.com/MisterPeModder/ShulkerBoxTooltip)
by MisterPeModder: hover a shulker box, a bundle or another container in an
inventory and the mod shows its contents, with the same keys, colours, tooltips
and settings as the original.

Horizon is Minecraft: Java Edition in Rust. Java mods do not run on it, so this is
not a conversion of the jar: it is the original's behaviour, re-implemented in
Rust against Horizon's mod API and built to WebAssembly.

## Status

| Part | State |
|---|---|
| Logic (merging, ordering, sizes, hints, colours, abbreviations) | **Ported and tested**: 18 `cargo test` cases with values taken from the original's Java |
| Settings, defaults, hover explanations, 17 languages | **Ported**: 16 options, every default and translation from the original |
| Horizon glue (`src/glue.rs`) | **Compiled** against the game checkout's own `horizon-mod-api` |
| `.hmod` | **Built**: `cargo horizon-mod build --wasm` against the game tree |
| In game | **Not run**: no game client on the build machine |

`PARITY.md` is the ledger: one row per behaviour of the original 5.4.1 and where
this port stands. Read it before trusting a feature.

## Features, as in the original

- **Compact preview** while the preview key is held: every distinct item of the
  container, counts merged, largest stacks first, large counts abbreviated
  (`1.2k`, `9.9k`).
- **Full preview**: the whole container, inactive slots dimmed.
- **Key hints in the tooltip** (`Shift: view contents`, `Alt+Shift: view full
  contents`, `Ctrl: lock tooltip`), gold key, white text.
- **Coloured windows**: the shulker box's dye, or the bundle's, with per-key colours.
- **Vanilla theme** for bundles, and `SHULKERBOXTOOLTIP`'s own theme for the rest.
- Shulker boxes (all 17 colours), bundles, chests, barrels, furnaces, hoppers,
  dispensers, droppers, brewing stands, lecterns, decorated pots, shelves.

## Settings

Every option keeps the original's name, default value and translation keys, so
the labels and their hover explanations are already translated into all 17
languages the original ships.

| Setting | Default |
|---|---|
| Preview > Enable Preview | on |
| Preview > Swap Modes | off |
| Preview > Always On | off |
| Preview > Compact Preview Item Components | Separate Items |
| Preview > Compact Preview Item Order | Stack Size |
| Preview > Maximum Row Size | 9 |
| Preview > Theme | ShulkerBoxTooltip |
| Preview > Theme (Bundle) | Vanilla |
| Preview > Window Position | Inside |
| Preview > Abbreviate large item counts | on |
| Preview > Generic Container Preview | on |
| Tooltip > Show Key Hints | on |
| Tooltip > Tooltip Type | Modded |
| Tooltip > Loot Table Info Type | Hide |
| Tooltip > Hide Shulker Box Lore | off |
| Colors > Colored Preview Window | on |
| Controls > Open Stack Preview | Left Shift |
| Controls > Open Stack Full Preview | Left Alt |
| Controls > Lock Tooltip | Left Ctrl |

Settings the original had that need a server half (ender chest preview and its
sync options) are not shipped: without the networking they had no effect. See
`PARITY.md`, rows 26–27.

## Build

The mod builds against a Horizon game checkout, the way the game's own wasm
examples do: the `horizon-mod-api` dependency is a path into that tree, so no
signed SDK download is needed.

```sh
git clone https://gitlab.com/horizon-rust/horizon.git horizon
cd horizon
cargo install --locked --path crates/cargo-horizon-mod --root "$HOME/.cargo"
# put this repository's sources in a folder inside the checkout, e.g. shulkerboxtooltip/
cd shulkerboxtooltip
CARGO_BUILD_JOBS=1 CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_DEBUG=false CARGO_PROFILE_RELEASE_INCREMENTAL=false CARGO_PROFILE_RELEASE_LTO=false   cargo horizon-mod build --wasm
```

`Cargo.toml` ships the tool's own template form (`.horizon/sdk/api/crates/horizon-mod-api`
plus `[package.metadata.horizon] sdk`); in a game checkout, point the dependency at
`../crates/horizon-mod-api` instead and `cargo horizon-mod` builds against that tree.

The build writes `mod.wasm` beside the manifest, records it in `[wasm]` and packs
`target/horizon-mod/shulkerboxtooltip-5.4.1.hmod`.

Install: copy the `.hmod` into the game folder's `horizon-mods/` and add
`mod.shulkerboxtooltip:true` to `horizon-mods.txt` beside `options.txt`.

The build machine had ~2 GiB of free RAM, hence `CARGO_BUILD_JOBS=1`,
`codegen-units = 16`, `debug = false`, `incremental = false` and no LTO.

## Tests

The logic is plain Rust and needs no SDK:

```sh
cp Cargo.test.toml Cargo.toml     # drops the optional SDK dependency
cargo test
git checkout -- Cargo.toml        # or restore the real manifest
```

`Cargo.toml` is the real manifest: its `horizon-mod-api` dependency points into
`.horizon/sdk/`, which only the mod tool creates.

## Licence

MIT, the original's licence. `LICENSE`, `NOTICE.md` and `PARITY.md`.
