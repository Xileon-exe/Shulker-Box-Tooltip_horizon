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
| Logic (merging, ordering, sizes, hints, colours, abbreviations) | **Ported and tested**: 17 `cargo test` cases with values taken from the original's Java |
| Settings, defaults, hover explanations, 17 languages | **Ported**: every default and every translation comes from the original |
| Horizon glue (`src/glue.rs`) | **Written, never compiled**: the SDK is not reachable from the machine this was written on |
| `.hmod` | **Not built**: no SDK, no `cargo horizon-mod` |
| In game | **Not run** |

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

Requires the SDK for the game build this mod targets. On a machine that can
reach the Horizon repository:

```sh
cargo install --locked --git https://github.com/horizon-rust/horizon cargo-horizon-mod
cargo horizon-mod new shulkerboxtooltip --template wasm   # gives .horizon/sdk
# replace the generated src/, assets/, horizon-mod.toml with this repository's
cargo horizon-mod build --wasm
```

`cargo horizon-mod build --wasm` compiles with the pinned toolchain, writes
`mod.wasm` beside the manifest, records it in `[wasm]` and packs
`target/horizon-mod/shulkerboxtooltip.hmod`.

Install: copy the `.hmod` into the game folder's `horizon-mods/` and add
`mod.shulkerboxtooltip:true` to `horizon-mods.txt` beside `options.txt`.

On a small build machine (~2 GiB of RAM) the release profile in `Cargo.toml`
keeps `codegen-units = 16`, `debug = false`, `incremental = false` and no LTO,
and the build should run with `CARGO_BUILD_JOBS=1`.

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
