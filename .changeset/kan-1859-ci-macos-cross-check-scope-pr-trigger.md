---
bump: patch
---

Scope the macOS cross-check PR trigger to the job's own input files (.github/ci/** and the workflow), matching the push trigger. The job builds a pinned v0.13.1 tarball insensitive to PR source, so running it on every PR only exposed unrelated PRs to macOS-runner provisioning flakiness (jobs reaped at ~15 min with zero steps).
