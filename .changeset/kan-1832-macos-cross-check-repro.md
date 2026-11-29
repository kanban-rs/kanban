---
bump: patch
---

Add a `macos-14` (M1/aarch64) GitHub Actions job that builds `.#packages.aarch64-darwin.default` — the exact source nixpkgs CI builds for kanban — with `--show-trace --print-build-logs`, so a red `aarch64-darwin` nixpkgs build can be reproduced from this repo without waiting on the nixpkgs-review bot (whose log lives in another owner's repo and returns 403).

The job runs on a real macOS runner because `kanban-tui`'s `arboard` clipboard dependency pulls in a macOS-native chain (`objc2`/`objc2-app-kit`/`core-graphics`) that must be built on the target platform; `nix build` from a Linux host refuses the derivation with a platform mismatch. The job triggers manually (`workflow_dispatch`) and on PRs to `develop`/`master` that touch the crate set, `Cargo.{toml,lock}`, or the flake/shell nix files.
