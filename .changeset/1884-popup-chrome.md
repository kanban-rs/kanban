---
bump: patch
---

Unified popup chrome: `render_input_popup` and the previously hand-rolled component popups (relationship, conflict, selection, confirm, help, filter) now delegate their outer chrome to `render_popup_with_block`, while the absolute-geometry card/column/board/label dialogs pin the same focused-accent border and `popup_bg()` in place — every modal popup draws them consistently; no hardcoded `Color::Black` remains outside `theme/colors.rs`