---
bump: minor
---

Add a reset-all-colors facility: press `r` in the Settings view to clear the background highlight, text, and accent colours back to their built-in defaults in one step, instead of editing the config file by hand.

- New Settings action bound to `r`, listed in the Settings footer and the help popup; it resets the in-memory config and persists the result, confirming with a banner.
- Backed by `AppConfig::clear_all_colors` (kanban-core) and a TUI-free `reset_all_colors` service function (kanban-service), so a future CLI command can expose the same reset.