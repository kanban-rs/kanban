---
bump: minor
---

Add `GET /v1/cards?ids=` to fetch the full `CardResponse` for a batch of card ids in one request. Ids are comma-separated, capped at 100 (more is a 422). The array holds every id that exists, live or archived with `archived_at` set, in ascending id order; ids that do not exist are omitted, and a request with no ids returns an empty array.