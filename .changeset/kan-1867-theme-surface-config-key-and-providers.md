---
bump: patch
---

Add the theme mechanism: a `theme` config key (`dark`/`light`/`system`), a `ThemeProvider` abstraction with config and terminal providers, a priority resolver, and a `ThemeSurface` holding the resolved mode. `dark`/`light` pin the palette; `system` (default) defers to detection, falling back to dark.