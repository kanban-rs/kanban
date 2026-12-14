---
bump: minor
---

The server resolves each request's `X-Kanban-Client-Version` header once, in a middleware, into a `ClientContract::{Legacy, Versioned}` request extension, and maps it to named behaviours through a single resolver (`behaviour_for`) — the only place client versions are compared. An absent or malformed header means the legacy contract, which keeps today's full card lists; the header is unauthenticated and compatibility-only. The CORS allow-list and the server README gain the header (KAN-1740)