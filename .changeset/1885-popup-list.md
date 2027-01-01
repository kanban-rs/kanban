---
bump: patch
---

Extracted the relationship popup's paged card list into a reusable, noun-agnostic popup-list component (`render_popup_list` with `PopupListConfig`) that owns item-count resync, selection-preserving paging, scroll indicators, the empty-state message, and the hint line. The relationship popup now delegates its list, indicators, and hint to the shared component, and its hand-rolled `fit_popup_selection_into_view`, row-rendering, and instruction helpers are removed. No behavior changes — the relationship-popup suite plus a new characterization safety-net pin the output — and the component is ready for the KAN-1886 `selection_dialog`/`label_manager` migrations.