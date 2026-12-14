---
bump: patch
---

`TestServer` gains a `start_recording_requests` / `start_recording_requests_on` recording mode that keeps each request's query string and headers (`RecordedRequest`, `RequestRecord`), so wire tests can assert what an HTTP client actually sent instead of only counting requests (KAN-1738)