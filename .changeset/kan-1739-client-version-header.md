---
bump: minor
---

`HttpBackend` now sends `X-Kanban-Client-Version: <KANBAN_VERSION>` as a default header on every request (probe, reads, writes, event stream), and `kanban-api` exposes the `CLIENT_VERSION_HEADER` wire-name constant beside `CLIENT_ID_HEADER`. The server uses the header to tell versioned clients from legacy ones; it is unauthenticated and compatibility-only (KAN-1739)