---
bump: patch
---

Emit one debug-level event per request naming the resolved client contract
(legacy, or the parsed major.minor.patch for a versioned client), inside the
request's trace span, so the journal shows which client versions still call
the server and when the legacy contract can be dropped.