# Reproduce the nixpkgs aarch64-darwin build of kanban 0.13.1.
#
# This is the faithful reproduction of:
#   nixpkgs auto-update PR #594918 (kanban 0.9.0 -> 0.13.1)
#   https://github.com/NixOS/nixpkgs/pull/594918
# which is red on aarch64-darwin.
#
# We do what nixpkgs-review does: take nixpkgs' `pkgs.by-name.ka.kanban`
# (which currently pins 0.9.0), and override version/src/cargoHash to the
# 0.13.1 values from the PR head (r-ryantm/nixpkgs @2d19b0a), so we get
# the *exact* attribute nixpkgs CI failed to build — same function, same
# inputs (rustPlatform, sqlite), same target.
{
  inputs.nixpkgs.url = "github:NixOS/nixpkgs";

  outputs = { self, nixpkgs }:
  let
    pkgs = nixpkgs.legacyPackages."aarch64-darwin";

    # The 0.13.1 bump (from the PR head): version, src, cargoHash.
    # https://github.com/NixOS/nixpkgs/pull/594918/files
    # https://github.com/r-ryantm/nixpkgs/2d19b0a28b545d659162a28fea72ac31ac19710f
    kanban-0-13-1 = pkgs.kanban.overrideAttrs (final: prev: {
      version = "0.13.1";
      src = prev.src.override {
        rev = "v0.13.1";
        hash = "sha256-DI1siH2NILXwhRqivYcsX1Lv4FUPOQQQfkJv3IibKSg=";
      };
      cargoHash = "sha256-VwEGSk2WEWdaCbVia7KbnopJlByLkFGfVwDAK87ILfc=";
    });
  in {
    packages."aarch64-darwin".default = kanban-0-13-1;
  };
}
