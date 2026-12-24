<div align="center">

<img src="icon.png" width="96" alt="Shulker Box Tooltip icon">

# Shulker Box Tooltip

[![Horizon](https://img.shields.io/badge/Horizon-26.4.1-2cc4d6?style=flat-square)](https://github.com/horizon-rust/horizon)
[![Minecraft](https://img.shields.io/badge/Minecraft-Java%2026.4.1-62b47a?style=flat-square)](https://www.minecraft.net)
[![Nightly](https://img.shields.io/badge/nightly-2026--12--23%204d72ee1-8957e5?style=flat-square)](#install)
[![Version](https://img.shields.io/badge/version-1.0.3-2cc4d6?style=flat-square)](https://github.com/Xileon-exe/Shulker-Box-Tooltip_horizon/releases)
[![Licence](https://img.shields.io/badge/licence-MIT-blue?style=flat-square)](LICENSE)

**Shows what a shulker box, a bundle or another container holds, inside its tooltip.**
[What it is](#what-it-is) | [What it does](#what-it-does) | [Why this port](#why-this-port) | [Install](#install) | [Settings](#settings) | [Development](#development) | [Contributors](#contributors) | [Credits](#credits) | [Licence](#licence)

</div>

## What it is

Shulker Box Tooltip is a client mod for Horizon, the Minecraft: Java Edition 26.4.1 client written in Rust. It is a port of [Shulker Box Tooltip](https://github.com/MisterPeModder/ShulkerBoxTooltip) by MisterPeModder.

The game tells you what a filled shulker box holds with a line of text and "and N more". The mod draws the contents instead: the boxes, the colours and the layout the original uses. It is for players with a wall of shulkers who need to find the right one without placing it.

## What it does

### In the tooltip

Hover a shulker box, a bundle, a chest, a barrel, a furnace, a hopper, a dispenser, a dropper, a brewing stand, a decorated pot, a shelf, or any item with a `minecraft:container` component, and the mod draws its contents in a vanilla-style window inside the tooltip. The window is tinted in the box's dye colour, or in the item's own colour for the other containers.

### The two previews

Hold the preview key for the **compact preview**: every distinct item, counts merged, the largest stacks first, and large counts shortened (`1.2k`, `1M`). Hold the full-preview key for the **full preview**: every slot in the container's own grid, empty ones included, as the game draws them. The key hints are written in the tooltip, in gold for the key and white for the action.

### The tooltip type

**Vanilla** keeps the game's tooltip and its own contents preview and adds nothing of this mod. **Mod** draws only this mod's lines: the count line, the key hints and the window while a preview key is held, with the game's own contents list removed. The setting is read every frame, so it applies without a restart. A configuration saved with the old **None** value reads as **Vanilla**.

### The settings screen

Press the key that opens the mod's screen in a world (F8 by default) and its Preview, Controls, Tooltip and Colors tabs open, in the player's language, with the original's labels and hover explanations. Each tab is a list of collapsible sections, and the wheel, the arrow keys, Tab and Enter drive it as well as the mouse. The F8 key is a normal binding in **Options → Controls**, so it can be rebound or cleared like any other key, and the screen's title row shows the key as bound.

## Why this port

- **The original's behaviour, re-implemented.** Java mods do not run on Horizon, so this is not a conversion of the jar: the merge rules, ordering, sizes, colours, abbreviations and layout were re-implemented in Rust against the mod API, with their values taken from the original's Java.
- **The original's default for every setting.** Each of the 15 settings and the 35 window colours keeps the original's default and translation key, so all 17 packaged languages resolve. French and English labels and hover explanations were rewritten for this port's screen.
- **The game's own text, removed by what it says.** Horizon names a listed stack by its hover name, so the port reads that name and drops the game's container lines only while its own window is drawn.
- **The window texture is the original's.** It ships with the package under the same MIT licence, and when a client's atlas lacks the sprite, the port draws the slot cells itself.
- **Tested.** 33 unit tests cover the merging, the ordering, the sizes, the abbreviation, the colours and the layout; they need no game.

What the platform cannot do is written down in [`PARITY.md`](PARITY.md): model-data and entity previews, and the ender chest preview with its server half, are not shipped because they could not have an effect here.

## Install

1. Download `shulkerboxtooltip_hzn.hmod` from the [releases page](https://github.com/Xileon-exe/Shulker-Box-Tooltip_horizon/releases).
2. Put it in `%APPDATA%\horizon\horizon-mods\`.
3. Enable **Shulker Box Tooltip** in **Options → Mods** if it is not already on.
4. Press **Play**.

The package's id is `shulkerboxtooltip_hzn`, so its line in `horizon-mods.txt` is `mod.shulkerboxtooltip_hzn:true`. The id `shulkerboxtooltip` belongs to an archived registry entry of another project; the display name is still **Shulker Box Tooltip**. If an older `shulkerboxtooltip.hmod` is in the folder, delete it.

The package is compiled against the pinned Nightly, Horizon build `4d72ee1` (Nightly 2026-12-23). A package built for another build is refused at load time: install the version that names the build you play.

## Settings

Open **Options → Mods → Shulker Box Tooltip**, or the mod's own screen on F8.

| Setting | Default | What it does |
| --- | --- | --- |
| Enable Preview | On | Draws the contents window in the tooltip. |
| Always On | Off | Shows the preview without holding a key. |
| Swap Modes | Off | Swaps the compact and full previews between the two keys. |
| Compact Preview Item Order | Stack Size | Orders the compact preview by stack size, or by the original's preview order. |
| Compact Preview Item Components | Separate | Merges equal items only when their components match, or ignores the components. |
| Maximum Row Size | `9` | The widest row of the compact preview. |
| Abbreviate large item counts | On | Shortens large counts to `1.2k` and `1M`. |
| Open Stack Preview | Left Shift | The key of the compact preview. |
| Open Stack Full Preview | Left Alt | The key of the full preview. |
| Show Key Hints | On | Writes the key hints in the tooltip. |
| Tooltip Type | Modded | Vanilla keeps the game's tooltip and preview; Mod draws only this mod's lines. |
| Loot Table Info Type | Hide | What a container with a loot table shows. |
| Theme | ShulkerBoxTooltip | The window's look. |
| Theme (Bundle) | Vanilla | The bundle window's look. |
| Colored Preview Window | On | Tints the window in the box's dye colour. |
| 35 window colours | the item's own colour | One colour per shulker box colour, per bundle and for the generic container. |

## Development

```sh
cargo horizon-mod build --wasm
```

This writes `target/horizon-mod/shulkerboxtooltip_hzn.hmod`. `cargo horizon-mod check` builds it for the host and for `wasm32` and reports what it uses of the API. `cargo test` runs the 33 unit tests; they need no game and no host.

The build is pinned to Horizon `4d72ee1`. To follow a newer Nightly, update the SDK pin in `Cargo.toml` (`[package.metadata.horizon]`) and the `sha512` in `horizon-mod.toml` after the rebuild, then run `cargo horizon-mod check` again.

### Project layout

```text
src/glue.rs          the hooks: the tooltip lines, the settings and the key binding
src/logic.rs         pure rules: merging, ordering, sizes, the layout
src/config.rs        the settings table and the colour table
src/settings_screen.rs  the mod's own screen, its tabs and its keys
assets/shulkerboxtooltip/  the window texture, the icon and the language files (17)
horizon-mod.toml     mod manifest and the package pin
Cargo.toml           Rust crate and pinned SDK build
```

## Contributors

- **[Xileon-exe](https://github.com/Xileon-exe)**: the Horizon port, its settings, its screen and its documentation.
- **[MisterPeModder](https://github.com/MisterPeModder)** (Yanis Guaye): the original Shulker Box Tooltip.

## Credits

- **Original mod:** Shulker Box Tooltip by [MisterPeModder](https://github.com/MisterPeModder) (Yanis Guaye), [MisterPeModder/ShulkerBoxTooltip](https://github.com/MisterPeModder/ShulkerBoxTooltip), released under the **MIT License**. The port keeps the original's copyright line and licence text, ships the original's window texture and language files under that licence, and credits the original in `NOTICE.md`.

See [`NOTICE.md`](NOTICE.md) and [`PARITY.md`](PARITY.md) for the full attribution and the parity ledger.

## Licence

**MIT**. See [`LICENSE`](LICENSE).

Not affiliated with or endorsed by Mojang Studios, Microsoft, MisterPeModder or the Horizon team.
