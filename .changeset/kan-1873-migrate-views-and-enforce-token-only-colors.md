---
bump: patch
---

Migrate the remaining views/stragglers (error_log, settings_view, sprint_detail, board_detail, banner, card_detail_sections, text_field, render_strategy, scroll_indicators, ui save-error bar) onto Theme tokens, and add `tests/theme_enforcement_guard.rs` so new raw `Color::` outside `theme/` fails CI.