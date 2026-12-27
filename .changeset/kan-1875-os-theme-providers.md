---
bump: patch
---

Add Windows, macOS, and Linux theme providers behind the shared `ThemeProvider` trait, selected at runtime by the running OS. Windows reads `AppsUseLightTheme`, macOS reads `AppleInterfaceStyle`, Linux reads the GSettings `color-scheme` (best-effort). Each provider's parsing is a pure, unit-tested function; inconclusive values defer to the resolver's fallback.