---
bump: patch
---

`HttpBackend` board-scoped list reads no longer pre-fetch the parent board. The column and archived-card reads drop that request, and an unknown board reads as an empty collection from the list route's own not-found 404. The sprint read still needs the board for its sprint-name pool, so it fetches the board and the sprint list concurrently instead of one after the other. The returned collections and their ordering are unchanged (KAN-1746)