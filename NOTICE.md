# NOTICE

This is a Horizon (WebAssembly) port of **Shulker Box Tooltip**, a Minecraft:
Java Edition mod by MisterPeModder.

## Original work

- Mod: Shulker Box Tooltip
- Author: **MisterPeModder**
- Source: https://github.com/MisterPeModder/ShulkerBoxTooltip
- Modrinth: https://modrinth.com/mod/shulkerboxtooltip
- CurseForge: https://minecraft.curseforge.com/projects/shulkerboxtooltip
- Licence: **MIT** (declared in the mod's `fabric.mod.json`)
- Ported version: `shulkerboxtooltip-fabric-5.4.1+26.2.jar`
  (422 638 bytes, sha512
  `0375548213be97fb7143408a5b18ca34df1f26f10eaeba4c4c0b948eb3b1870b8b086c67b3a766b7be957e17bc6cafa9d97ad0d41ef167d31bfc9330015425e5`)

Original contributors, as credited in the mod's metadata: Samekichi, disguys,
Felix14-v2, egeesin, gbl, gyular, notlin4, JustEmo, ReneMuetti, yichifauzi,
Alexander317, TheLegendofSaram, yumunet, Texaliuz, pilahito, mpustovoi,
camdencove, WyattMarks, lishhhhmm, Fhilips613.

## Port

- Author: **Léo (Xileon-exe)**
- Target: Horizon, the Rust rewrite of Minecraft: Java Edition
- Licence: **MIT**, unchanged from the original

## Reused from the original (MIT)

- `assets/shulkerboxtooltip/lang/*.json`: the 17 language files, verbatim, so the
  port speaks every language the original does.
- `assets/shulkerboxtooltip/textures/gui/sprites/shulker_box_tooltip.png` and its
  `.mcmeta`: the preview window's nine-slice background.
- `assets/shulkerboxtooltip/icon.png`: the mod icon.
- The settings' label and hover-explanation translation keys, which are the
  original's own keys (`shulkerboxtooltip.config.option.*`).
- The algorithms in `src/logic.rs` are line-for-line ports of the original's
  Java (`impl/util/ShulkerBoxTooltipUtil.java`, `impl/util/MergedItemStack.java`,
  `impl/util/ItemKey.java`, `impl/renderer/*.java`, `ShulkerBoxTooltipClient.java`,
  `api/color/ColorKey.java`).

## Not from the original

No Minecraft code, assets or data is included. Horizon needs the player's own
copy of the game. The original's Java code is not included: only its behaviour,
re-implemented in Rust against Horizon's mod API.
