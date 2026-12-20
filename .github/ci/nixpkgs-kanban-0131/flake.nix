# Reproduce the nixpkgs aarch64-darwin build of kanban 0.13.1 (PR #594918).
#
# We do what nixpkgs-review does: take nixpkgs' `pkgs.by-name.ka.kanban`
# function, apply the 0.9.0 -> 0.13.1 changes from the PR (version, src,
# cargoHash) inside the SAME `buildRustPackage` call — exactly as the nixpkgs
# auto-update PR does. We cannot use `overrideAttrs` here, because nixpkgs'
# `package.nix` sets `env.GIT_COMMIT_HASH = finalAttrs.src.rev`, and the
# `finalAttrs.src` in an `overrideAttrs` derivation is a lazy thunk, not the
# concrete `src` of the PR head — which nixpkgs' `make-derivation` asserts
# against (env values must be string/bool/int/derivation).
{
  inputs.nixpkgs.url = "github:NixOS/nixpkgs";

  outputs = { self, nixpkgs }:
  let
    pkgs = nixpkgs.legacyPackages."aarch64-darwin";

    # The 0.13.1 bump, applied inside the same `buildRustPackage` call, so
    # `finalAttrs.src.rev` is well-defined (the way nixpkgs' auto-update PR
    # actually does it).
    # https://github.com/NixOS/nixpkgs/pull/594918/files
    # https://github.com/r-ryantm/nixpkgs/2d19b0a28b545d659162a28fea72ac31ac19710f/pkgs/by-name/ka/kanban/package.nix
    # `doCheck` selects the variant: `true` reproduces nixpkgs' derivation
    # exactly (its kanban has doCheck on, so the full test suite runs — the
    # slow part), `false` keeps build+install only for the fast PR signal.
    mkKanban = doCheck: pkgs.rustPlatform.buildRustPackage (finalAttrs: {
      pname = "kanban";
      version = "0.13.1";

      src = pkgs.fetchFromGitHub {
        owner = "kanban-rs";
        repo = "kanban";
        tag = "v${finalAttrs.version}";
        hash = "sha256-DI1siH2NILXwhRqivYcsX1Lv4FUPOQQQfkJv3IibKSg=";
      };

      nativeBuildInputs = [ pkgs.pkg-config ];
      buildInputs = [ pkgs.sqlite ];

      env.GIT_COMMIT_HASH = finalAttrs.src.rev;

      cargoHash = "sha256-VwEGSk2WEWdaCbVia7KbnopJlByLkFGfVwDAK87ILfc=";

      # Experiment: the nixpkgs-standard escape hatch for test suites that
      # need loopback under the darwin sandbox. If this turns the sandboxed
      # repro green, the real fix is this attribute in nixpkgs' package.nix,
      # not a repo-side test refactor.
      __darwinAllowLocalNetworking = true;

      inherit doCheck;

      meta = {
        description = "Terminal-based project management solution";
        homepage = "https://kanban.rs";
        license = pkgs.lib.licenses.asl20;
        maintainers = [ pkgs.lib.maintainers.fulsomenko ];
        mainProgram = "kanban";
        platforms = pkgs.lib.platforms.all;
      };
    });
  in {
    packages."aarch64-darwin" = {
      # Full fidelity: nixpkgs' derivation verbatim, doCheck on (~40 min).
      default = mkKanban true;
      # Fast PR signal: same src/toolchain, build+install only, no test
      # suite (~5 min). The suite is also the flake source (the Dec 15
      # scheduled run hung on mockall in checkPhase until the 2h timeout).
      build-only = mkKanban false;
    };
  };
}
