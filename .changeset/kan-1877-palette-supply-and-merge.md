---
bump: patch
---

Add the palette-supply mechanism: a `theme_file` config key (a dedicated TOML/JSON theme file, auto-discovered next to the config file when unset) and an inline `[colors]` block of palette overrides. Colors are nested by group — `[colors.text] normal`, `[colors.borders] focused` — mapping to theme tokens via a group→token lookup. Theme files may `extends` other theme files (relative paths, circular chains detected and rejected). Colors deep-merge as built-in ← theme file ← inline `[colors]`, and resolve through `Theme::with_palette_overrides`.