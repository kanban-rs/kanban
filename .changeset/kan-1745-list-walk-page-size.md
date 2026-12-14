---
bump: patch
---

`HttpBackend` list reads now request `page_size=500` (the server maximum) on every page and fetch the pages after the first concurrently, so reading a large collection over HTTP costs far fewer round trips and less wall-clock time. The returned collection and its ordering are unchanged (KAN-1745)