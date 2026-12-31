---
bump: patch
---

Add the light-terminal palette: `Theme::light()` (and `Theme::for_mode`) resolve every token to a light-background-appropriate value — dark ink for text roles, dark RGB tones for accents, light fills for selection and popup backgrounds, and unchanged self-contained pairs (save-error bar, flashes). The dark palette is untouched.