# Release notes

## 1.0.7 — rebuilt for Horizon Nightly 2026-12-30

Rebuilt for Horizon Nightly 2026-12-30 (`66610a2`, Minecraft 26.4.1). No behaviour, setting or translation change since 1.0.6.

## 1.0.6 — rebuilt for Horizon Nightly 2026-12-28

Rebuilt for Horizon Nightly 2026-12-28 (`0ee5716`, Minecraft 26.4.1). No behaviour, setting or translation change since 1.0.5.

## 1.0.5 — rebuilt for Horizon Nightly 2026-12-27

Rebuilt for Horizon Nightly 2026-12-27 (`32847fd`, Minecraft 26.4.1). No behaviour, setting or translation change since 1.0.4.

## 1.0.4 — rebuilt for Horizon Nightly 2026-12-27

Rebuilt for Horizon Nightly 2026-12-27 (`050b304`, Minecraft 26.4.1). No behaviour, setting or translation change since 1.0.3.

## 1.0.2 — the settings screen opens again

The package id became `shulkerboxtooltip_hzn` in 1.0.1, but the mod kept its old id
`shulkerboxtooltip` for its own screen, its key binding and its setting writes. The host now
refuses a screen whose owner is not the calling mod, so the settings screen did not open on F8,
and its keys and saved settings no longer reached the mod. The mod now uses its package id
everywhere.

- F8 (or the key bound to **Open Settings**) opens the settings screen again.
- Its rows, scroll and mouse clicks work again, and changed settings are saved.
- Rebuilt for Horizon build `c666da0` (Nightly 2026-12-20).

## 1.0.0 — first stable release

The mod is finished. Nothing about the tooltip changed since 0.2.2; this release says the
feature set is complete and it is the version listed in the Horizon registry.

- The **Tooltip type** setting obeys itself: **Vanilla** keeps the game’s tooltip and its
  preview, **Mod** draws only this mod’s lines, and the old **None** value is gone (a saved
  configuration that used it reads as **Vanilla**).
- The game’s own preview image no longer stays over this mod’s window.
- Seventeen language files ship in the package.
- Built for Horizon build `7ec3f5b` (Nightly 2026-12-13), the first build that loads it.

## 0.2.1 — the tooltip type is obeyed

The **Tooltip type** setting now decides which preview shows, immediately, with no restart.

- **Vanilla** keeps the game’s tooltip and its preview; this mod’s window is no longer drawn
  over it. It reads the setting every frame instead of trusting the preview image the game had
  already placed in the tooltip’s element list, which is why the game’s preview used to stay in
  both types.
- **Mod** shows only this mod’s lines: its count line and the key hints, with the window while a
  preview key is held. The game’s own contents list is removed whether or not a key is held; it
  used to stay while no preview was requested, so the tooltip showed the game’s list and this
  mod’s line together.
- **None** did the same as **Vanilla**, so the option is gone; a configuration saved with it
  (the old index 2) reads as **Vanilla**.
- The hints were added in every type; they are this mod’s lines, so `vanilla` shows none of them.

The game writes its contents lines as plain text, not as translations, which is why the removal
by translation key never matched. The port now rebuilds the text the game prints and drops it.

The settings screen still opens on F8. Rebuilt for Horizon build `11cd443` (Nightly 2026-12-06).

## 0.2.0

Language files completed, and the version number corrected. Shulker Box Tooltip
0.2.0 for Horizon build `11cd443`.

The previous package was numbered 0.1.11, which the numbering rule does not
allow: a small change adds one to the last digit, and the tenth step moves to
the next digit (0.1.9, then 0.2.0). The change is in the number only: no line of
code, no setting, no colour and no translation differs from 0.1.11.

- The game's own preview no longer stays on screen beside the mod's window.
  `Hooks::render_tooltip_gather_components` removes the game's
  `item.container.*` lines, matched by translation key, and a bundle's built-in
  grid, while the mod's window is drawn.
- All 17 packaged languages have the same 118 keys as `en_us`.
- 352 missing translations added across 15 files: `de_de` 21, `en_gb` 6,
  `en_ud` 13, `es_ar` 13, `es_es` 21, `es_mx` 21, `it_it` 39, `ja_jp` 21,
  `ko_kr` 42, `pt_br` 42, `ru_ru` 21, `tr_tr` 21, `uk_ua` 42, `zh_cn` 21,
  `zh_tw` 21. `fr_fr` was already complete.
- Removed `modmenu.descriptionTranslation.shulkerboxtooltip` from `zh_cn`;
  the mod has no Mod Menu page on Horizon and `en_us` has no such key.
