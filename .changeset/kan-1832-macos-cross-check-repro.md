---
bump: patch
---

# KAN-1832 — ci: add a Darwin job that reproduces the nixpkgs `aarch64-darwin` build of kanban 0.13.1 (PR #594918)

## What
`macos-cross-check.yml` builds **nixpkgs' `pkgs.kanban`** (0.9.0 in nixpkgs master)
re-implemented with the 0.13.1 values from the nixpkgs auto-update PR #594918
(version, `src.hash`, `cargoHash`) inline in the same `buildRustPackage` call,
for `aarch64-darwin`. (`overrideAttrs` is not usable here: nixpkgs' `package.nix`
sets `env.GIT_COMMIT_HASH = finalAttrs.src.rev`, and under `overrideAttrs` that
src is a lazy thunk, which nixpkgs' `make-derivation` asserts against.) This is
the **exact** attribute nixpkgs CI is red on — same function (nixpkgs'
`rustPlatform.buildRustPackage`), same inputs (nixpkgs' `rustPlatform`/`sqlite`/
`pkg-config`), same target, nixpkgs-side.

A faithful reproduction of the *reported* nixpkgs failure, not just a build of
our own flake.

## Why
The goal of KAN-1832 is to reproduce the nixpkgs `aarch64-darwin` failure
(nixpkgs PR #594918, kanban 0.9.0 -> 0.13.1) so we can read the *actual* error
and learn whether it is our code or nixpkgs'. The previous job built our own
`flake.nix`/`default.nix`, which is a **different** toolchain (our rust, our
inputs) and does *not* reproduce the nixpkgs failure — it built green, which was
necessary but did not answer the question. Building nixpkgs' `package.nix`
function directly with nixpkgs' `rustPlatform` + `sqlite` is the reproduction
that isolates the failure.

## How
- `.github/ci/nixpkgs-kanban-0131/flake.nix`: a small flake with one input
  (`github:NixOS/nixpkgs`) and one package
  (`packages."aarch64-darwin".default`) that re-implements nixpkgs' `pkgs.kanban`
  `buildRustPackage` call with the 0.13.1 version/src/cargoHash inline.
- `.github/workflows/macos-cross-check.yml`: the `macos-cross-check` job, run on
  `macos-latest` (arm64 — present on this free org, and the correct host for
  `aarch64-darwin`, no cross-compile). Steps:
  1. `macos-latest` (arm64) host.
  2. `sudo dscl` cleanup of stale `_nixbld*` users/groups (reused GH runner).
  3. `cachix/install-nix-action@v27` with `install_url` overridden to **nix 2.31.0**
     — the 2.22.1 pinned by v27 trips `dscl -14135 (eDSRecordAlreadyExists)`
     (upstream defect, NixOS/nix#12140; 2.31.0 adds a `dscl_create()` retry).
  4. `nix build .github/ci/nixpkgs-kanban-0131#packages.aarch64-darwin.default`
     (directory ref — nix 2.31.0 rejects a single-file flake).
  5. Smoke-test `result/bin/kanban` if the build succeeded.

## Expected
One of:
- **red** with the *same* error nixpkgs CI emitted → we have reproduced the
  reported failure and can now read the actual error and fix it.
- **green** → the nixpkgs failure is a nixpkgs-side environment/sandbox issue,
  not our code.

## Status
- PR: https://github.com/kanban-rs/kanban/pull/989
- nixpkgs PR: https://github.com/NixOS/nixpkgs/pull/594918
- nixpkgs fail comment: https://github.com/NixOS/nixpkgs/pull/594918#issuecomment-7253878202
- The 0.13.1 bump diff: https://github.com/r-ryantm/nixpkgs/2d19b0a28b545d659162a28fea72ac31ac19710f/pkgs/by-name/ka/kanban/package.nix
