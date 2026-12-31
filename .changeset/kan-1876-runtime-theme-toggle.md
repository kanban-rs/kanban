---
bump: patch
---

Add a runtime dark/light toggle. Pressing `t` in Settings flips the `ThemeSurface` session override and the whole palette — tokens, text/accent styles, highlight — updates on the next frame with no restart. The toggle is session-only and never writes the config file. `App::theme()` now resolves the palette for the active mode and applies the cached theme-file / inline `[colors]` overrides, so the theme file is read once at startup (and on config change) rather than every frame. The toggle is listed in the Settings help popup and footer.