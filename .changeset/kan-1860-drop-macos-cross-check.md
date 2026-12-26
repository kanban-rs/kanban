---
bump: patch
---

Drop the macOS Cross-Check workflow and its `.github/ci/nixpkgs-kanban-0131` flake. It reproduced the nixpkgs kanban 0.13.1 aarch64-darwin build failure (NixOS/nixpkgs#594918, closed unmerged), which NixOS/nixpkgs#607238 fixed via `__darwinAllowLocalNetworking = true`; nixpkgs master now carries kanban 0.14.0 with the fix, so the repro target no longer exists.