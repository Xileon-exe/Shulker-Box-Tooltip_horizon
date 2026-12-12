# Release notes

## 0.1.11

Language files completed. Shulker Box Tooltip 0.1.11 for Horizon build
`11cd443`.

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
