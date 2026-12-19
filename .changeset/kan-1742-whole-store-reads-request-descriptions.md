---
bump: minor
---

`HttpBackend::list_all_cards` (the whole-store read behind export, transfer and seed-a-new-file) now requests `?include=description` on every card-list page, so whole-store copies keep every description once the server omits them for versioned clients. Display reads (`list_cards_by_column(s)`, `list_cards_by_sprint`) are unchanged and carry no opt-in. Adds the `CARD_LIST_INCLUDE_PARAM` / `CARD_LIST_INCLUDE_DESCRIPTION` wire constants to `kanban-api` (KAN-1742)