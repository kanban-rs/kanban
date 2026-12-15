---
bump: patch
---

Fix the card description editor seeding from the column-list copy, which over
HTTP carries no description. The editor now opens from the per-id card copy,
fetching it when the per-id tier has not loaded yet, and refuses to open with a
"has not loaded" banner when that read does not land, instead of opening an
empty editor whose save or quit would clear the real description.