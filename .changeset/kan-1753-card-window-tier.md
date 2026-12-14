---
bump: minor
---

Add a server-ordered card-window tier to the domain `Model`: `CardWindowKey`/`CardWindowPage`/`CardWindow` types, a `card_windows` tier with a `window_card_index` reverse index, `card_by_id_state` window fallback, and page folding semantics (page 1 replaces, aligned later pages append with dedup, complete unfiltered column windows promote into `cards_by_column`, stale windows retained out on filter/search change).
