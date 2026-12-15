---
bump: minor
---

Add a server-ordered card-listing tier to the domain `Model`: `CardListingKey`/`CardListingPage`/`CardListing` types, a `card_listings` tier with a `listing_card_index` reverse index, `card_by_id_state` listing fallback, and page folding semantics (page 1 replaces, aligned later pages append with dedup, complete unfiltered column listings promote into `cards_by_column`, stale listings retained out on filter/search change).
