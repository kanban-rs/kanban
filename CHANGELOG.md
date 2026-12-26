# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.14.1] - 2026-12-26 ([#1016](https://github.com/kanban-rs/kanban/pull/1016))

### KAN-1854 Feat Tui Configurable Text Colors Via Config File Gh 1010 (2026-12-26)

Style TUI text through the new `primary_text_color` and `secondary_text_color` config keys; invalid values warn at startup and fall back to defaults

### KAN-1856 Feat Tui Configurable Accent Colors For Box Borders And Titles Via Config File (2026-12-26)

Style panel borders and titles through the new `focused_accent_color` and `accent_color` config keys, with the same startup validation as the text colors

### KAN-1857 Feat Reset All Colors Facility And Settings Action (2026-12-26)

Add a reset-all-colors Settings action bound to `r` that clears background, text, and accent colors back to the built-in defaults in one step

### KAN-1860 Drop Macos Cross Check (2026-12-26)

Drop the macOS Cross-Check workflow and its `.github/ci/nixpkgs-kanban-0131` flake. It reproduced the nixpkgs kanban 0.13.1 aarch64-darwin build failure (NixOS/nixpkgs#594918, closed unmerged), which NixOS/nixpkgs#607238 fixed via `__darwinAllowLocalNetworking = true`; nixpkgs master now carries kanban 0.14.0 with the fix, so the repro target no longer exists.

### KAN-1861 Demo Configurable Colors (2026-12-26)

Add a VHS feature demo for the configurable text/accent colors (`demo/colors.tape` + `demo/colors.gif`) and document it in `demo/README.md`

### KAN-1863 Rename Unfocused Accent Color To Accent Color (2026-12-26)

Rename the `unfocused_accent_color` config key to `accent_color` and group all colour options together at the top of the settings editor


## [0.14.0] - 2026-12-15 ([#1006](https://github.com/kanban-rs/kanban/pull/1006))

### KAN-1738 Testserver Request Record (2026-12-15)

`TestServer` gains a `start_recording_requests` / `start_recording_requests_on` recording mode that keeps each request's query string and headers (`RecordedRequest`, `RequestRecord`), so wire tests can assert what an HTTP client actually sent instead of only counting requests (KAN-1738)

### KAN-1743 Description Editor Per Id (2026-12-15)

Fix the card description editor seeding from the column-list copy, which over
HTTP carries no description. The editor now opens from the per-id card copy,
fetching it when the per-id tier has not loaded yet, and refuses to open with a
"has not loaded" banner when that read does not land, instead of opening an
empty editor whose save or quit would clear the real description.

### KAN-1753 Card Listing Tier (2026-12-15)

Add a server-ordered card-listing tier to the domain `Model`: `CardListingKey`/`CardListingPage`/`CardListing` types, a `card_listings` tier with a `listing_card_index` reverse index, `card_by_id_state` listing fallback, and page folding semantics (page 1 replaces, aligned later pages append with dedup, complete unfiltered column listings promote into `cards_by_column`, stale listings retained out on filter/search change).

### KAN-1785 Sprint Assign Hints (2026-12-15)

The assign-to-sprint dialogs (single card and bulk) now show a `Space: select | Enter: assign | Esc: cancel` hint line, so the outcome of each key is discoverable instead of trial-and-error (KAN-1785)

### KAN-1790 Sprint Filter Order (2026-12-15)

The filter dialog's sprint list now uses the same order as the assign-to-sprint dialog: Active/Planning sprints first, then Completed/Ended, each by sprint number descending, with Cancelled sprints omitted; the key handler toggles the sprint shown on each row (KAN-1790)

### KAN-1798 Labels Docs (2026-12-15)

Card labels are now documented: the README Features section gains a labels bullet (per-card labels at create/update, `--clear-labels`, the repeatable AND-semantics `kanban card list --labels` filter, and the global `kanban label` registry), and the MCP README tool reference gains a Labels (6 tools) section with the corrected 53-tool count and the `labels` params on the card tools (KAN-1798)

### KAN-1801 Column Focus Wrap (2026-12-15)

In board detail, pressing Up from the Name section now wraps into the Columns section on the last column instead of the first, mirroring the other up-navigation boundaries (KAN-1801)

### KAN-1809 Block On Error (2026-12-15)

`HttpBackend::block_on` returns a `KanbanError` instead of panicking when called under a `current_thread` ambient runtime

- The runtime-flavor guard now returns `KanbanError::Internal` naming the required "multi-threaded Tokio runtime" instead of panicking, so binaries built with `#[tokio::main(flavor = "current_thread")]` get a recoverable error on every sync DataStore call (KAN-1809)
- `block_on`'s signature is now `KanbanResult<F::Output>`; all call sites thread the new error with `?` — never `unwrap`
- The `should_panic` flavor test is replaced by `test_block_on_inside_current_thread_runtime_returns_an_error_naming_the_flavor`, which passes in dev and release

### KAN-1822 Card Detail Keybindings (2026-12-15)

The Card Detail keybinding help no longer shows duplicate `r`/`R` rows on the Parents/Children focus, and now lists `p` (set points) and `P` (set priority), which the view binds but never advertised (KAN-1822)

### KAN-1848 Fix Tui Handle Terminal Resize Events So The Ui Redraws On Window Resize (2026-12-15)

Handle terminal resize events so the TUI redraws on window resize


## [0.13.2] - 2026-12-13 ([#979](https://github.com/kanban-rs/kanban/pull/979))

### KAN-1813 Rework The Landing Page And Correct Its Claims (2026-12-13)

Rework the landing page and correct its claims

- Rebuild the hero with the four-interface list
- Restructure the Storage and Interfaces cards and add a shared card-list style
- Unify card spacing
- Rename the install section to "Installation"
- Drop over-claiming wording (Offline-first, Pure keyboard flow, 40 tools)

### KAN-1823 Card Detail Keybinding Annotations (2026-12-13)

Card Detail: d help row now reads 'Archive'(not 'Delete')

### KAN-1832 Macos Cross Check Repro (2026-12-13)

#### KAN-1832 — ci: add a Darwin job that reproduces the nixpkgs `aarch64-darwin` build of kanban 0.13.1 (PR #594918)

#### What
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

#### Why
The goal of KAN-1832 is to reproduce the nixpkgs `aarch64-darwin` failure
(nixpkgs PR #594918, kanban 0.9.0 -> 0.13.1) so we can read the *actual* error
and learn whether it is our code or nixpkgs'. The previous job built our own
`flake.nix`/`default.nix`, which is a **different** toolchain (our rust, our
inputs) and does *not* reproduce the nixpkgs failure — it built green, which was
necessary but did not answer the question. Building nixpkgs' `package.nix`
function directly with nixpkgs' `rustPlatform` + `sqlite` is the reproduction
that isolates the failure.

#### How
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

#### Expected
One of:
- **red** with the *same* error nixpkgs CI emitted → we have reproduced the
  reported failure and can now read the actual error and fix it.
- **green** → the nixpkgs failure is a nixpkgs-side environment/sandbox issue,
  not our code.

#### Status
- PR: https://github.com/kanban-rs/kanban/pull/989
- nixpkgs PR: https://github.com/NixOS/nixpkgs/pull/594918
- nixpkgs fail comment: https://github.com/NixOS/nixpkgs/pull/594918#issuecomment-7253878202
- The 0.13.1 bump diff: https://github.com/r-ryantm/nixpkgs/2d19b0a28b545d659162a28fea72ac31ac19710f/pkgs/by-name/ka/kanban/package.nix


## [0.13.1] - 2026-11-23 ([#975](https://github.com/kanban-rs/kanban/pull/975))

### Other Changes (2026-11-23)

ci: the winget submission now opens its PR from the `kanban-rs/winget-pkgs` org fork instead of the personal `fulsomenko/winget-pkgs` fork, and the packaging README documents that `WINGET_TOKEN` must be a classic PAT with `public_repo` and `workflow` scopes. The package identifier changes from `fulsomenko.kanban` to `kanban-rs.kanban`; the first `kanban-rs.kanban` version is submitted manually (see the README) and `fulsomenko.kanban` is retired upstream once it lands.

### KAN-1799 Manage Labels Drop The Selection Highlight From The New Label Input Row (2026-11-23)

The New-label input in the Manage Labels dialog no longer renders the selection background, so typing a new label stays visually distinguishable from the selected row.

### KAN-1800 Don T Skip The Sprints Section When A Board Has No Sprints (2026-11-23)

In board detail, pressing Up from the first row of the Columns section on a board with no sprints now focuses the Sprints section instead of skipping past it to Settings, so the empty Sprints section and its "n" hint are reachable by section navigation.

### KAN-1810 Make The Block On Runtime Flavor Guard Work In Release Builds (2026-11-23)

HttpBackend now raises its intended "HttpBackend requires a multi-threaded Tokio runtime" message when used under a current_thread runtime in all build profiles, instead of the generic tokio panic message release builds previously produced

### KAN-1811 Sync The Winget Reference Manifests To The Accepted Manifestversion 1 28 0 (2026-11-23)

chore: sync the winget reference manifests to ManifestVersion 1.28.0 (the version winget-pkgs accepts and kanban-rs.kanban 0.12.2 ships) and document in packaging/winget/README.md that the version header tracks the latest accepted manifest version


## [0.13.0] - 2026-11-18 ([#968](https://github.com/kanban-rs/kanban/pull/968))

### KAN-1791 Card Labels (2026-11-18)

Cards now support a free-form list of labels on create and update, queryable through the MCP `list_cards` labels filter and the `kanban card list --labels` CLI flag. A global label registry is also added: each label has a unique, case-sensitive name plus optional color and description; `kanban label list|get|upsert|delete` and the MCP tools `list_labels`, `get_label`, `upsert_label`, `delete_label` manage it end to end. SQLite database schema is bumped to v15, adding a `labels` table and a `card_labels` join table (both with cascade-delete foreign keys).

Breaking: `Snapshot` gains a `labels: Vec<Label>` field, so all external full-struct literal initializers must be updated; `KanbanOperations` gains six label methods (`list_labels`, `get_label`, `upsert_label`, `delete_label`, `assign_label_to_cards`, `remove_label_from_cards`) and `DataStore` gains matching trait methods — downstream implementors of either trait need to add them.


## [0.12.2] - 2026-10-18 ([#964](https://github.com/kanban-rs/kanban/pull/964))

### KAN-1781 Does Not Let You Scroll To The Last Element Of The Sprint List From Below (2026-10-18)

Select the last sprint item when navigating up from the Date Range section into the Sprints list in the Filter Options dialog, so the cursor lands closest to where the user came from.

### KAN-1782 Column Selector In Create New Task Dialog Is Void (2026-10-18)

The Column selector in the create new task dialog did nothing. The dialog now shows the target column instead, so you always know where the new card will land.

- Show the target column read-only in the dialog
- Create new cards in the column of the card you are looking at when opened from the board view
- Keep the target column visible when the board has no sprints
- Render the column name in a readable colour


## [0.12.1] - 2026-10-17 ([#961](https://github.com/kanban-rs/kanban/pull/961))

### Other Changes (2026-10-17)

Fix the wording of the header used in the sprint assignment dialog to better reflect that this section can shows both active and in planning sprints.

- Renamed ACTIVE_PLANNED_HEADER constant to ACTIVE_PLANNING_HEADER
- Changed value from "Planned" to "Active / Planning" to more accurately represent that the section contains both active and planned sprints


## [0.12.0] - 2026-10-16 ([#960](https://github.com/kanban-rs/kanban/pull/960))

### Other Changes (2026-10-16)

backend-http: the write-parity tests close the seeded SQLite store before copying it, so the copy no longer races a live WAL that Windows keeps locked (an intermittent Test (Windows) failure that also hid later crates' Windows tests).

### KAN-1656 Decline Migrate Sprint Logs Remote (2026-10-16)

service,tui: against a remote kanban server, sprint-log migration now declines immediately with KanbanError::unsupported("migrate_sprint_logs") instead of pulling every card, sprint and board over the wire to compute a backfill that only the store owner should run. The TUI log line for a declined migration no longer claims the decline was a read.

### KAN-1713 Tolerate Older Server Write Responses (2026-10-16)

api,backend-http: a write that an older kanban server commits is now reported as success with Invalidation::All when the server answers with a bare entity or 204 No Content, instead of a serialization error after the commit. Adds kanban_server::test_helpers::StubServer for old-server tests.

### KAN-1714 Unsupported By Server (2026-10-16)

backend-http,domain,api: a write the kanban server has no route for (404 or 405 without an error envelope) now fails with KanbanError::UnsupportedByServer, naming the route and asking for a server upgrade, instead of "internal error: HTTP 404 Not Found". is_unsupported() is true for it. Adds KanbanError::UnsupportedByServer and KanbanError::unsupported_by_server.

### KAN-1715 Warn On Older Server (2026-10-16)

backend-http,backend,domain,api: a client no longer refuses an older kanban server or one that reports no version; HttpBackend::probe() logs a one-time compatibility warning (CLI/MCP stderr, TUI F12 log) and opens, and writes degrade per operation. Breaking: KanbanError::UnsupportedServerVersion is removed. Adds kanban_backend::CompatibilityNotice and KanbanBackend::compatibility_notice().

### KAN-1721 Background Highlight Config Key (2026-10-16)

core: adds HexColor (#RRGGBB only, either case, displayed uppercase) and the background_highlight config key with AppConfig::background_highlight_color(). Breaking (library API): AppConfig gains a public field; external exhaustive struct literals must add it.

### KAN-1722 Persist Background Highlight (2026-10-16)

service: adds config::save_background_highlight (writes one key, refuses to overwrite an unparseable file) and counts background_highlight as a non-default value.

### KAN-1723 Card List Background Highlight (2026-10-16)

tui: the selected task row uses background_highlight from the config file (#RRGGBB); unset keeps the terminal's blue. Breaking (kanban-tui library API): CardListItemConfig gains a highlight_bg field.

### KAN-1724 List Item Background Highlight (2026-10-16)

tui: the projects list, help popup, parents/children boxes, import list and sort pickers use background_highlight. Breaking (kanban-tui library API): ListItemConfig gains a public highlight_bg field and ListItemConfig::new takes the highlight colour, Default and theme::selected_item are removed, render_relationship_section and render_selection_popup_with_lines take a highlight_bg parameter.

### KAN-1725 Panels Background Highlight (2026-10-16)

tui: settings rows, the export button and board-detail sprint/column lists use background_highlight. Breaking (kanban-tui library API): metadata_line_selectable takes a highlight_bg parameter.

### KAN-1726 Pickers Background Highlight (2026-10-16)

tui: sprint pickers, the carry-over dialog and the parents/children popup use background_highlight; a source guard forbids hard-coded selection backgrounds. Breaking (kanban-tui library API): render_entry_line, SprintPickerView::render/render_with_cursor and SprintPicker::render take a highlight_bg parameter.

### KAN-1727 Settings Background Highlight Row (2026-10-16)

tui: the settings page shows a Background Highlight row in the Configuration pane (`#RRGGBB`, or `default` when unset or invalid) with a preview swatch drawing sample text on the effective highlight colour, so its contrast can be checked.

### KAN-1728 Edit Background Highlight (2026-10-16)

tui: edit Background Highlight inline on the settings page with a live preview; Enter applies and saves, Esc cancels, empty resets (GH #918). Breaking (kanban-tui library API): DialogMode gains an EditBackgroundHighlight variant; external exhaustive matches must handle it.

### KAN-1776 External Editor Background Highlight (2026-10-16)

service,tui: the in-app configuration editor shows and edits background_highlight (#RRGGBB, or empty for the default); an invalid value is rejected with an error and nothing is saved, and a valid one applies as soon as the editor closes (GH #918). Breaking (kanban-service library API): AppConfigDto gains a background_highlight field. Adds App::config_editor_buffer and App::finish_config_edit.

### KAN-1777 Default Highlight Hex (2026-10-16)

tui: show the default background highlight hex (#0000FF) in the settings row as `default (#0000FF)` and as the placeholder in the empty inline edit field; no API or config change.

### KAN-1778 Editor Default Highlight Hex (2026-10-16)

tui: the external config editor shows the default background highlight hex (#0000FF) when the colour is unset, and saving that field only ever persists valid #RRGGBB values (invalid input is rejected or dropped, never stored)


## [0.11.0] - 2026-10-03 ([#920](https://github.com/kanban-rs/kanban/pull/920))

### Other Changes (2026-10-03)

Run CI on pushes to master so the README CI badge reflects the actual state of the default branch. The badge previously showed the latest run whose head branch was master, which was a failed develop-sync PR from the v0.8.0 era; with syncs now done by direct push, no newer run ever replaced it and the badge stayed red permanently. A concurrency group cancels the superseded run when the release pipeline pushes master twice in quick succession (release commit, then the AUR bump).

docs: the README's nixpkgs stable and unstable badges read the packaged version straight from `pkgs/by-name/ka/kanban/package.nix` on the `nixos-26.05` and `nixos-unstable` branches through a shields.io regex badge, instead of from Repology, whose domain is suspended and no longer resolves, leaving both badges as unstyled alt text.

### KAN-1616 Divert Card Move And Sprint Assign (2026-10-03)

backend-http,server: `RemoteCardWrites` grows three required methods (`move_card`, `assign_card_to_sprint`, `unassign_card_from_sprint`), and `HttpBackend` diverts card move and sprint assign/unassign to the new `POST /v1/cards/{id}/move`, `POST /v1/cards/{id}/assign-sprint` and `POST /v1/cards/{id}/unassign-sprint` routes instead of the local command-execute-then-log path. Breaking for any external `RemoteCardWrites` implementor; additive server API surface. Parity tests prove the diverted ops leave the store graph identical to a local run on both the JSON and SQLite backends.

### KAN-1625 Sprint Read Board Refetch (2026-10-03)

backend-http: `list_all_sprints` no longer refetches a live board's body per id for its `sprint_names`; live boards' bodies are already in hand from the single `GET /v1/boards` call. Archived boards keep their per-id refetch, since their bodies aren't returned by that route. Same sprints, resolved names and order as before, fewer requests.

### KAN-1632 If Match Unknown Id 404 (2026-10-03)

server: `PATCH`/`DELETE /v1/boards/{id}` resolve existence before evaluating `If-Match`, so an unknown board id answers `404` instead of `412` regardless of the header (RFC 9110 §13.2.1).

### KAN-1637 Detach Children Request Dto (2026-10-03)

api: add `DetachChildrenRequest`, the wire DTO for the upcoming batch child-detach route. Additive only; nothing consumes it yet.

### KAN-1638 Graph Post Routes (2026-10-03)

server: the three graph POST routes (`attach_children`, `add_block`, `add_related`) now return `MutationResponse<CardGraphResponse>`, carrying the mutation's `invalidation` instead of discarding it. Responses still deserialize as a bare `CardGraphResponse` (the wrap is additive via `#[serde(flatten)]`), so existing clients are unaffected. Also adds `POST /v1/cards/{id}/children/detach`, which runs `detach_children_impl`'s single transaction so a batch detach removes every edge or none.

### KAN-1639 Graph Delete Routes 200 (2026-10-03)

server: the three graph edge DELETE routes (`DELETE /v1/cards/{id}/children/{child_id}`, `DELETE /v1/cards/{id}/blocks/{blocked_id}`, `DELETE /v1/cards/{id}/related/{other_id}`) now return `200 OK` with a `DeleteResponse` body carrying the mutation's `invalidation`, instead of `204 No Content` with an empty body. This matches the other five graph write routes and the existing flat card delete, and is a breaking change for any client that expected `204`.

### KAN-1640 Remote Graph Writes (2026-10-03)

backend,backend-http: `RemoteGraphWrites` grows six required methods (`attach_children`, `detach_children`, `block`, `unblock`, `relate`, `dissociate`), and `HttpBackend` implements them against the graph mutation routes, turning on the `remote_graph_writes()` accessor. Breaking: `RemoteGraphWrites` gains six required methods, so any external `impl RemoteGraphWrites for X {}` stops compiling. No in-tree backend implemented it before.

### KAN-1641 Service Divert Graph (2026-10-03)

service: the six graph mutators (`attach_children_impl`, `detach_children_impl`, `block_impl`, `unblock_impl`, `relate_impl`, `dissociate_impl`) now divert to `KanbanBackend::remote_graph_writes()` as their first statement, before `require_card_exists`/`edge_born_archived` run any client read. Over `HttpBackend` each graph op is now one request instead of up to `2 + 3N` client reads followed by the blanket fence.

### KAN-1642 Graph Parity Closer (2026-10-03)

backend-http: `write_parity.rs`'s `GraphSnapshot` now compares each spawns/blocks/relates edge's archival state, not just its endpoints, and adds `test_remote_graph_mutations_leave_graph_equal_to_local_{json,sqlite}` (the six graph edge mutations over HTTP, whole-store parity against a local run) and `test_attach_no_children_over_http_returns_the_same_invalidation_as_local` (an empty `attach_children` invalidates the same thing over HTTP as it does locally, since the server is the reference). Test-only; no src item changes shape.

### KAN-1643 Import Route Invalidation (2026-10-03)

server: `POST /v1/import` now returns a `MutationResponse<BoardResponse>`, carrying the import's own `invalidation` alongside the board. The response still deserializes as a bare `BoardResponse` (the wrap is additive via `#[serde(flatten)]`), so existing clients are unaffected.

### KAN-1658 Entity Ids Card Columns (2026-10-03)

domain,api: `EntityIds`/`EntityIdsDto` gain `card_columns` (per-card set of invalidated `cards_by_column` scopes) and `archival_changed` (reserved, unset in this slice). Additive only: `merge` unions `card_columns`, `is_empty` is unaffected, and both new fields default to empty/false so existing producers and older wire peers are unchanged.

### KAN-1659 Invalidate Narrowing (2026-10-03)

domain: `Model::invalidate` now narrows a `cards` invalidation to just the affected `cards_by_column`/`scoped_card_index` scopes when `EntityIds::card_columns` names every touched card's columns, falling back to today's whole-tier drop otherwise. The four `archived_*` tiers still drop on every card invalidation. Takes effect in this release through KAN-1660, which makes card moves, creates and column-setting updates name their columns.

### KAN-1660 Fold Forward Batch (2026-10-03)

domain, service: `MoveCard` and `CreateCard` now name their column in `EntityIds::card_columns`, and a forward mutation's `Invalidation` folds the forward batch's column hints into the inverse's (`kanban_domain::invalidation_from_batch`), so a card move invalidates only its source and destination column scopes instead of every column. `UpdateCard` names its own column too whenever its update sets `column_id`, so a batch that resolves a card into a column through a plain update rather than a chained move still drops that column's cached scope.

### KAN-1663 Testserver Recording (2026-10-03)

server: add `TestServer::start_recording`, a `test-helpers` constructor that returns a `RequestLog` of every `(method, path)` the router received in arrival order, including requests answered 404 by the router's fallback. Additive only; the existing five constructors are unchanged.

### KAN-1665 Flat If Match 404 (2026-10-03)

server: the four flat card/column write routes (`PATCH`/`DELETE /v1/cards/{id}` and `PATCH`/`DELETE /v1/columns/{id}`) now resolve existence before evaluating `If-Match`. An unknown id now answers `404` regardless of whether an `If-Match` header is present, matching RFC 9110 §13.2.1 and the nested board-scoped routes for the same entities.

### KAN-1667 Op Parity Harness (2026-10-03)

backend-http: add the `seed_graph`/`op_parity` write-parity test harness that every remote-write slice proves itself against. Test-only, no runtime change.

### KAN-1668 Flat Card Routes (2026-10-03)

server: add flat `POST /v1/cards/{id}/move`, `/assign-sprint` and `/unassign-sprint` routes that run the service's `move_card_impl`, `assign_card_to_sprint_impl` and `unassign_card_from_sprint_impl` and return the mutation's invalidation, so a remote client can move a card (server-side append position and status chaining) and bind or unbind a sprint (sprint log written server-side) without the PATCH shortcut that skips both.

### KAN-1669 Remote Card Writes Move Sprint (2026-10-03)

backend,backend-http: `RemoteCardWrites` grows three required methods (`move_card`, `assign_card_to_sprint`, `unassign_card_from_sprint`), and `HttpBackend` implements them against the card move and sprint assignment routes. Breaking: `RemoteCardWrites` gains three required methods, so any external `impl RemoteCardWrites for X {}` stops compiling.

### KAN-1670 Service Divert Card Move (2026-10-03)

service,backend-http: `move_card_impl`, `assign_card_to_sprint_impl` and `unassign_card_from_sprint_impl` now divert to `KanbanBackend::remote_card_writes()` as their first statement, before any local read (column count, sprint batch delegation). Over `HttpBackend` each op is now one request and zero client reads, returning the server's `Invalidation` verbatim.

### KAN-1672 Batch Response Invalidation (2026-10-03)

api,server: `BatchOperationResponse` now carries the mutation's `invalidation` on the wire (required on `new`, defaulting to `all` when absent on deserialize), and every `/v1/cards/batch/*` route forwards the exact invalidation it computed instead of discarding it after the broadcast.

### KAN-1673 Remote Batch Writes Trait (2026-10-03)

backend: `RemoteBatchWrites` gains four required methods (`archive_cards`, `move_cards`, `assign_cards_to_sprint`, `update_cards`) and a new `RemoteBatchOutcome` struct carrying per-id success/failure results. No in-tree type implements the trait yet, so nothing breaks, but any external implementor must add these methods.

### KAN-1674 Http Batch Writes (2026-10-03)

backend-http: `HttpBackend` implements `RemoteBatchWrites`, sending
`archive_cards`, `move_cards`, `assign_cards_to_sprint` and `update_cards`
to the existing `/v1/cards/batch/*` routes and mapping the response into
`RemoteBatchOutcome`. Additive; no route or DTO changes.

### KAN-1675 Service Divert Batch (2026-10-03)

service: `archive_cards`, `move_cards`, `assign_cards_to_sprint` and `update_cards` divert to `RemoteBatchWrites` as their first statement when a backend declares it, returning the server's count and invalidation verbatim. Falls back to the existing local command-execute-then-log path otherwise. Additive: `MockBackend` gains an optional batch-writes field alongside its existing per-family mocks.

### KAN-1676 Divert Detailed Batch Card Ops (2026-10-03)

service: `archive_cards_detailed`, `move_cards_detailed` and `assign_cards_to_sprint_detailed` divert to `RemoteBatchWrites` when the backend has one, matching the non-detailed batch ops. A batch write transport error, or a remote backend with no batch-write support, now fails every input id with the per-op message instead of falling through to the local command path.

### KAN-1677 Batch Parity Closer (2026-10-03)

backend-http: add HTTP-backed behavioural and parity coverage for the four card batch mutations (`archive_cards`, `move_cards`, `assign_cards_to_sprint`, `update_cards`) against a real `kanban-server`, pinning that the server's `Invalidation` (scoped `Entities` for move, `All` for archive and for a no-op reassign) is carried through verbatim, and that the local-vs-server divergences (an unknown id moves the rest instead of failing the whole batch; a card already on the target sprint still counts as succeeded) hold end to end. Docs-only otherwise: the server and backend-http READMEs now list the four `/v1/cards/batch/*` routes among the write routes that return the mutation's `Invalidation`.

### KAN-1678 Sprint Update Dates (2026-10-03)

api: `PATCH /v1/sprints/{id}` (nested and flat routes) now accepts `start_date` and `end_date` as `Patch<DateTime<Utc>>`, so callers can set or clear a sprint's dates instead of only leaving them unchanged. `status` and `name_index` stay off the wire.

### KAN-1679 Sprint Mutation Responses (2026-10-03)

server: `POST /v1/boards/{board_id}/sprints` and `PATCH /v1/sprints/{id}` now return their body wrapped in a `MutationResponse` carrying the mutation's `invalidation` (the entity fields stay readable as the bare `SprintResponse`), and `DELETE /v1/sprints/{id}` now returns `200 OK` with a `DeleteResponse` body instead of `204 No Content`. The nested `PUT`/`PATCH`/`DELETE /v1/boards/{board_id}/sprints/{id}` routes are unchanged (`DELETE` still answers `204`).

### KAN-1680 Remote Sprint Writes Trait (2026-10-03)

backend: `RemoteSprintWrites` grows three required methods (`create_sprint`, `update_sprint`, `delete_sprint`). No in-tree implementor exists yet, so this is additive in practice; breaking for any external implementor of the trait.

### KAN-1681 Http Sprint Writes (2026-10-03)

backend-http: `HttpBackend` implements `RemoteSprintWrites` (`create_sprint`, `update_sprint`, `delete_sprint`) over `POST /v1/boards/{board_id}/sprints`, `PATCH /v1/sprints/{id}` and `DELETE /v1/sprints/{id}`, and `remote_sprint_writes()` now returns `Some(self)`. `update_sprint` declines `name_index` and `status` as server-managed fields. `get_sprint` now shares the board-pool lookup with the new `sprint_with_pool` helper instead of duplicating it.

### KAN-1682 Sprint Create Divert (2026-10-03)

service: `create_sprint_from_spec` diverts to `RemoteSprintWrites::create_sprint` before the board FK read when the backend exposes sprint writes, so sprint creation over the HTTP backend no longer hits the local fence. `auto_consume_name` with no explicit name declines loudly (`create_sprint.auto_consume_name over HTTP`) instead of silently changing which pooled name gets consumed.

### KAN-1683 Divert Sprint Update Delete (2026-10-03)

service: `update_sprint_impl` and `delete_sprint_impl` divert to `RemoteSprintWrites` when the backend supports it, matching the diversion already in place for sprint create. The diverted update returns the server's `Sprint` directly rather than re-reading it locally.

### KAN-1684 Sprint Crud Parity Closer (2026-10-03)

backend-http: adds behavioural and parity coverage for the sprint create/update/delete mutations `RemoteSprintWrites` already diverts to the server. `test_create_sprint_over_http_hits_the_sprint_route_and_returns_a_named_sprint` pins that the returned `Sprint` resolves its name against the board's `sprint_names` pool rather than an empty one; `test_update_sprint_over_http_sets_dates` and `test_delete_sprint_over_http_returns_the_server_invalidation` round out the family, and `test_remote_sprint_crud_leaves_graph_equal_to_local_{json,sqlite}` prove the counters and name pool match a local run on both backends. Test and docs only; `RemoteSprintWrites` and the flat sprint `DELETE` route landed in earlier children of KAN-1618.

### KAN-1685 Sprint Lifecycle Mutation Response (2026-10-03)

server: the four nested sprint lifecycle routes (`activate`, `complete`, `cancel`, `carry-over`) now wrap their response body in `MutationResponse<T>`, carrying the mutation's `Invalidation` alongside the entity fields. Non-breaking: the flattened body still deserializes as the bare `SprintResponse`/`CarryOverResponse`. The four handlers share one write-lock/persist/broadcast helper instead of four near-identical blocks.

### KAN-1686 Flat Lifecycle Routes (2026-10-03)

server: add `POST /v1/sprints/{id}/{activate,complete,cancel,carry-over}`, flat aliases for the board-scoped sprint lifecycle routes so a client holding only a sprint id can drive the lifecycle in one request. Additive only; the nested routes are unchanged.

### KAN-1687 Sprint Lifecycle Remote Writes (2026-10-03)

backend,backend-http: `RemoteSprintWrites` grows four required methods (`activate_sprint`, `complete_sprint`, `cancel_sprint`, `carry_over_sprint_cards`), and `HttpBackend` implements them against the flat `POST /v1/sprints/{id}/activate|complete|cancel|carry-over` routes added alongside the nested ones. `duration_days` travels through untouched as `Option<i32>` so the wire never claims a default the caller didn't ask for; the server still applies its own default of 14 when absent. Breaking for any external `RemoteSprintWrites` implementor.

### KAN-1688 Divert Sprint Lifecycle (2026-10-03)

service: `activate_sprint_impl`, `complete_sprint_impl`, `cancel_sprint_impl` and `carry_over_sprint_cards_impl` divert to `RemoteSprintWrites` as their first statement when the backend supports it, and decline with a per-op `unsupported` error over `HttpBackend` without one. `carry_over_sprint_cards_impl` now issues a single request over HTTP instead of two sprint reads plus a full live-card walk.

### KAN-1689 Pin Sprint Lifecycle Over Http (2026-10-03)

backend-http: add HTTP behavioural, request-shape and JSON/SQLite parity coverage for the sprint lifecycle ops (`activate_sprint`, `complete_sprint`, `cancel_sprint`, `carry_over_sprint_cards`) that `RemoteSprintWrites` already diverts to the server, pinning that each returned `Sprint` resolves its name and that carry-over is one request. Docs: the README now lists carry-over as diverted and no longer says the lifecycle writes decline. Test and docs only.

### KAN-1693 Server Version Handshake (2026-10-03)

server,backend-http: `GET /health` now reports the server's kanban version, and `HttpBackend` checks it when it opens. A client refuses to open a server older than its own minor release (or one that reports no version) with an error naming the server's version (or that it reports none), this client's version and the URL, instead of committing writes it then cannot decode. Upgrade `kanban-server` before upgrading its clients; a client containing this check refuses every server that predates it. Adds `KanbanError::UnsupportedServerVersion` and the shared `kanban_api::HealthResponse` DTO.

### KAN-1694 Remote Sprint Write Name Fallback (2026-10-03)

backend-http: a sprint create/update/activate/complete/cancel that the server committed no longer reports an error when the follow-up board read fails; the sprint is returned unnamed with a warning, and its invalidation is kept.

### KAN-1695 Batch Rearchive Idempotent (2026-10-03)

Re-archiving an already-archived card in a batch (CLI `card archive`, `POST /v1/cards/batch/archive`, and MCP `archive_cards` and the TUI over HTTP) now reports it as archived instead of not found. In the CLI and the server batch routes (the detailed batch paths), a failed remote batch (`archive_cards`, `move_cards`, `assign_cards_to_sprint`) now invalidates the whole client cache instead of nothing, since the server may have applied the batch before the connection dropped.

### KAN-1696 Batch Failure Error Code (2026-10-03)

batch failures on `/v1/cards/batch/*` carry an `ErrorCode` and a client-safe message; server faults in a batch are no longer echoed to clients. `BatchOperationFailure` gains an `api_error` field (not serialized).

### KAN-1697 Remote Typed Dependency Errors (2026-10-03)

api: against a remote server, cycle / self-reference / duplicate-edge / missing-edge rejections now come back as the typed `DependencyError`, so `relation add`/`remove` (CLI) and the card-parent MCP tools show the same card-naming hints as locally.

### KAN-1698 Op Parity Return Values (2026-10-03)

backend-http: `op_parity` now compares each op's returned value and `Invalidation` between the HTTP and local runs, the parity seed gains a second board and a blocks and relates edge, the `*_detailed` batch ops get parity coverage including archived and unknown ids, and three batch count divergences are pinned and documented. Test and docs only, no runtime change.

### KAN-1699 Exact Invalidation Fail Safe (2026-10-03)

domain: `Model::invalidate`'s exact card branch now also drops the column a card is currently cached in, so a producer that names only a move's destination cannot leave a stale copy in the source column; the four archived-card tiers now drop on every card invalidation, and `EntityIds::archival_changed` is documented as unread. Takes effect in this release through KAN-1660, which makes card moves, creates and column-setting updates name their columns.

### KAN-1700 Bind Addr Windows Flake (2026-10-03)

server (tests only): the bind_addr integration tests re-probe a fresh port and retry up to three times when the spawned server fails to report its address, and include the server's stderr in the failure message.

### KAN-1701 Require Ci On Master (2026-10-03)

ci: every pull request into `master` (release and hotfix PRs) now requires Format Check, Lint, Test, Test (Windows), Build, Build (no-tui), Release Validation and Changeset Check to pass before it can merge. Documented in CONTRIBUTING.md.

### KAN-1702 Undo Archive Batch Prearchived (2026-10-03)

undoing a batch archive (MCP `archive_cards`/`archive_card`, TUI) no longer un-archives cards that were already archived before it, and a batch that names the same card twice can be undone.

### KAN-1703 Refuse Cross Board Sprint Binding (2026-10-03)

domain,service,server: binding a card to a sprint on a different board is now refused. Assigning (single, batch, detailed batch), carrying over, and setting `sprint_id` through a card update now fail with `SprintBoardMismatch` (`422 SPRINT_BOARD_MISMATCH` over HTTP) on every backend, so the flat `POST /v1/sprints/{id}/carry-over` refuses a target sprint on another board instead of accepting it; the nested route still answers 404. The detailed batch assign fails only the cards on another board. Undoing a sprint delete or a card update now restores the card's sprint binding and sprint log exactly. Existing cross-board bindings are not migrated and keep reading; import still restores them, and carry-over skips such cards, leaving them on the source sprint. A card update naming a sprint that does not exist now fails with `NotFound` (`404` over HTTP) instead of storing a dangling id on the JSON and in-memory backends. The `SprintBoardMismatch` message now reads "...but the card is on board ..." instead of "...but card is being created on board ...". Breaking for callers that relied on cross-board binding.

### KAN-1704 Detach Sprint On Cross Board Move (2026-10-03)

domain: moving a card to a column on another board (single move, batch move, a card update that changes only `column_id`, or a restore redirected to another board's column) now drops its sprint binding, closing the sprint log entry, unless the sprint lives on the destination board. Undoing the move restores the binding and log exactly, and undoing a restore that was redirected to another board's column now restores the card's original column, board, position, sprint binding, and sprint log exactly too, instead of leaving the binding permanently lost. Breaking for callers that expected a moved card to keep its old board's sprint; a card update that moves a card to another board while resubmitting its current sprint is now refused with `SPRINT_BOARD_MISMATCH`.

### KAN-1705 Sprint Board Mismatch Entry Points (2026-10-03)

server,backend-http,mcp,cli: pin the `SPRINT_BOARD_MISMATCH` refusal at every entry point (tests only).

### KAN-1706 Batch Errors From Api Error (2026-10-03)

remote batch failures are rebuilt through `From<ApiError>`: a server fault in a batch over HTTP surfaces as an internal error instead of a validation error. A client error in an all-failed remote batch now carries its code, e.g. `validation error: NOT_FOUND: Card <id> not found`. `RemoteBatchOutcome.failed` is now `Vec<(Uuid, ApiError)>`, and `kanban-backend` depends on `kanban-api`.

### KAN-1707 Cli Mcp Committed Sprint Name Fallback (2026-10-03)

cli,mcp,service: a sprint create/update/activate/complete/cancel that committed no longer reports an error when the follow-up name lookup fails. A sprint returned unnamed is re-read once so it keeps its name; only if that also fails is it reported with a null name and a warning on stderr. Adds `kanban_service::resolve_committed_sprint_name`.

### KAN-1708 Multi Scope Invalidate (2026-10-03)

domain: `Model::invalidate`'s exact card branch now drops every cached column scope that holds an invalidated card, not just the one the scoped card index points at, so a stale copy left in a moved card's old column cannot keep rendering after a narrowed invalidation. Takes effect in this release through KAN-1660, which makes card moves, creates and column-setting updates name their columns.

### KAN-1709 Archive Board Already Archived (2026-10-03)

Archiving a board that is already archived (MCP `archive_board`, CLI `board archive`, `POST /v1/boards/{id}/archive`) no longer resets its `archived_at`, and undoing it no longer un-archives the board and its contents.

### KAN-1711 Move On Status And Column Update (2026-10-03)

service: a card update that sets both `status` and `column_id` (`PATCH /v1/cards/{id}`, `PATCH /v1/boards/{board_id}/cards/{id}`, `POST /v1/cards/batch/update`) now moves the card like a column-only update: it appends to the destination column (or takes an explicit `position`), follows it onto the destination board, drops a sprint not on that board, and enforces the destination's WIP limit (409 `WIP_LIMIT_EXCEEDED` where it used to succeed); the explicit status is kept. Previously the card kept its old board, position and sprint. With a cross-board `column_id`, also setting a `sprint_id` on the destination board now succeeds, and resubmitting the card's old sprint is now refused with `SPRINT_BOARD_MISMATCH` (it used to be accepted and left the card inconsistent). domain: `UpdateCard` refuses to move a card onto another board's column (422 `VALIDATION_FAILED`), which also refuses a batch update that moves one card to another board and back. A card already left inconsistent is repaired by `POST /v1/cards/{id}/move` to its current column.


## [0.10.0] - 2026-09-28 ([#845](https://github.com/kanban-rs/kanban/pull/845))

### Other Changes (2026-09-28)

cli, mcp: fix `board list` / `list_boards` unconditionally fetching archived-board markers before filtering, which made every board listing fail against the HTTP backend (a remote `kanban-server`) even for the default live-only view. Both now reuse the service layer's selector-aware gather, which only fetches archived markers when the selector actually needs them.

tui: adds a `y` keybind in the Diagnostics (F12) popup to copy all log entries to the clipboard, newest first. Log entries can include local file paths and server URLs, so treat a copied log like any other clipboard content before pasting it somewhere public.

cli, mcp: fix unscoped card listing (`card list` without `--board`, e.g. `--sprint`-only queries) unconditionally fetching the workspace-global archived-card marker collection before filtering, breaking every such query against the HTTP backend (a remote `kanban-server`) even for the default live-only view. `list_cards_detailed` now skips that fetch when the selector is live-only, mirroring the board-listing fix.

### KAN-1104 Make Sqlitestore Instance Id Inherent (2026-09-28)

persistence-sqlite: add an inherent `SqliteStore::instance_id` method so callers no longer need `PersistenceStore` in scope to read it, and switch `SqliteBackend`'s own lookup to use it.

### KAN-1108 Delete Sqlitestorefactory Registrations (2026-09-28)

persistence-sqlite: removes the public `SqliteStoreFactory` struct and its
`StoreFactory` impl, since `StoreManager::make_backend` and `detect_backend`
already resolve SQLite locators through the `KanbanBackendRegistry` alone.
service: `StoreManager::detect_backend` now delegates its fallback sniff to
the backend registry instead of a hardcoded `#[cfg(feature = "sqlite")]`
magic-byte check, so it also recognises a not-yet-created `.db` path.
mcp: adds `McpServer::register_backend_only` for registering a backend
factory without a paired `StoreFactory`.

### KAN-1109 Delete Impl Persistencestore Sqlitestore Snapshot Async (2026-09-28)

persistence-sqlite: removes `impl PersistenceStore for SqliteStore` and the
`snapshot_async`/`apply_snapshot_async` whole-store pair, along with the
`list_archived_boards_async`, `list_prefixes_async`, and
`write_prefix_with_conn` helpers that existed only to support them.
`SqliteStore` gains a new inherent `close` method; `SqliteBackend::close`,
the sole production caller, now goes through it directly instead of the
trait. SQLite is now reachable only as a `KanbanBackend`; nothing in the
workspace can ask it for its whole contents as a single storage-format
value. `kanban-persistence` stays a dependency of `kanban-persistence-sqlite`
for `PersistenceMetadata`.

### KAN-1204 Move Json Migration Legs Store (2026-09-28)

service: adds `StoreManager::make_backend_named` for resolving a
`KanbanBackend` by exact name, bypassing header/extension sniffing (a
migration destination never exists yet, so there is nothing to sniff).
`migrate_store`'s JSON-side source and destination now route through
`make_backend`/`make_backend_named` and a typed `Snapshot` via the
`store_adapter` module instead of `PersistenceStore`/`StoreSnapshot`;
FK repair moves with it as `store_adapter::repair_fks`, replacing the
old JSON-level `repair_snapshot_fks`/`fix_card_fks` pair.

### KAN-1359 Move Isolated Model Kanban Domain (2026-09-28)

domain,view,tui: move the `Model` out of `kanban-view` into `kanban-domain` and strip its nine presentation fields into a new `kanban_view::controller::Controller`. The `Model` now holds entities and load state only (eleven fields), so `kanban-service` will be able to name it without depending on the presentation layer. The four `displayed_*` partitions, the `archived_board_at` side map and the four board-sort scalars, together with the nine methods over them, become `Controller` state rebuilt by the new `Controller::sync(&Model)`; `App` holds the two as peers and routes every snapshot load through `App::load_snapshot`. Adds a feature-gated `Model::with_load_states(ModelLoadStates)` test constructor behind `kanban-domain`'s new `test-helpers` feature. This is a `minor` bump rather than `patch` because it is breaking under the pre-1.0 rule in `.changeset/README.md`: the public type `kanban_view::model::Model` and the public module `kanban_view::model` are removed, and nine public methods move from `Model` to a different type in a different crate. Every crate in `crates/` publishes to crates.io, so external callers of `kanban_view::model::Model` break.

### KAN-1362 Tui Navigation Population (2026-09-28)

tui: fetch a board's subtree on activation, on projects-panel navigation, and on every key that reaches the dispatcher, so a lazily-populated Model stops missing tiers for boards the user selects without changing AppMode

### KAN-1365 Tui Card Board Column Refetch (2026-09-28)

tui: refetch only what a card, board or column mutation invalidated instead of reloading the whole model

### KAN-1366 Tui Sprint Dialog Popup Refetch (2026-09-28)

tui: refetch only what a sprint, dialog or popup mutation invalidated instead of reloading the whole model

### KAN-1374 Name Shared Control Surface As (2026-09-28)

domain: adds a `controller` module that names and re-exports the shared control vocabulary (sort enums, filter/query types and functions) used by every application, disambiguated from `kanban_view::Controller`.

### KAN-1407 Relationship Dialogs Must Treat Loaded (2026-09-28)

tui: relationship dialogs (manage parents, manage children, manage children from list) now refuse to open and raise an error banner instead of silently treating an unloaded dependency graph as empty, which previously disabled cycle filtering and turned every checkbox press into an attach. The card detail view's relationship panel now shows a not-loaded/failed marker instead of a misleading "No parents"/"No children" when the graph tier hasn't loaded yet.

### KAN-1415 Reload Model Must Surface Failed Store (2026-09-28)

tui: a failed store read during a model reload now raises the error banner instead of only logging a warning, so a transient read failure cannot leave the user staring at stale data with no visible feedback.

### KAN-1418 Parent Scoped Third Tier Resolved (2026-09-28)

domain: `Collection<T>` in `resolved.rs` gains a third, parent-keyed tier, `by_parent: HashMap<Uuid, LoadState<Vec<T>>>`, alongside the existing `all` and `by_id`. It lets a resolve pass describe the whole child set of one parent (columns of a board, cards of a column, sprints of a board) without loading the entire collection, which is what makes lazy loading actually lazy. `Default` and `is_untouched` account for the new tier and the hand-written `Default` still works for a `T` that is not `Default`. The change is purely additive: nothing fetches into the tier and nothing consumes it yet. It is a `minor` bump because adding a public field to a public struct that is not `#[non_exhaustive]` is both new public API and breaking for any exhaustive struct literal.

### KAN-1419 Scoped Tiers Loadedentities In Fetch (2026-09-28)

domain: `FetchRound` gains three parent-scoped request vectors, `columns_by_board`, `cards_by_column` and `sprints_by_board`, accounted for in `is_empty()` so a scoped-only round is not mistaken for a halt signal. `LoadedState` gains three matching no-default status accessors, `columns_of_board`, `cards_of_column` and `sprints_of_board`, each returning `FetchStatus` and never `Missing`, since the scoped `DataStore` reads that serve them answer an unknown parent with an empty vector rather than an error. A new `LoadedEntities: LoadedState` trait adds the single payload projection `loaded_columns_of_board(&self, board_id: Uuid) -> Option<&[Column]>`, distinguishing a column-less board (`Some(&[])`) from a board whose columns were never read (`None`). `FetchPlan::next_round` now takes `&dyn LoadedEntities` instead of `&dyn LoadedState`. This is a `minor` bump: it adds public fields to a struct that is not `#[non_exhaustive]`, adds trait methods with no default body which breaks every out-of-tree implementor, and changes a public trait method's signature.

### KAN-1420 Resolve Becomes Stateless Free Function (2026-09-28)

service: adds `kanban_service::resolve(plan, loaded, store) -> Resolved`, a new public free function that runs `FetchPlan` rounds against a `DataStore` without owning any state between calls. It reads whole-collection, per-id and the three parent-scoped tiers, deduping within a call and composing the caller's `LoadedEntities` with the in-flight `Resolved` so a scope discovered mid-call resolves in the same call. `resolve` returns `Resolved` directly rather than a `Result`, since backend failures already surface per-entity as `LoadState::Failed`.

### KAN-1421 Model Invalidate Drops Per Id (2026-09-28)

domain,service: `Model` gains `invalidate(Invalidation) -> ModelChanged`, dropping the flat, per-id and parent-scoped tiers named by an `Invalidation`. A card, column or sprint id drops that kind's whole affected parent-scoped tier (`cards_by_column`, `columns_by_board`, `sprints_by_board`) rather than guessing which single scope moved, since `EntityIds` names child ids, not the parent key a scoped tier is keyed on. Where the named id is itself a parent key the drop is exact: a column id drops only its own `cards_by_column` entry, and a board id drops only its own `columns_by_board`/`sprints_by_board` entries. `scoped_card_index` entries are cleared alongside every `cards_by_column` drop. `Invalidation::All` and an empty `EntityIds` both reset the whole `Model`. The snapshot-derived archival markers are left untouched by an ordinary invalidation. `kanban-service` gains a cross-backend contract test proving a card moved between columns reads correctly on in-memory, JSON and SQLite after `invalidate` runs.

### KAN-1424 Mutations Return Invalidation Kanbancontext Resolve (2026-09-28)

service: `KanbanContext::execute`, `execute_with`, `execute_with_extra`, `reload`, `replace_backend` and `migrate_sprint_logs` now return the `Invalidation` they computed instead of discarding it, and every mutating `*_impl` inherent method is now `pub` and returns its value paired with the `Invalidation`. `KanbanContext::resolve` is a new thin wrapper over the standalone `kanban_service::resolve` function, so a caller holding a `KanbanContext` can drive a resolve pass without threading the backend through separately.

### KAN-1425 Fault Injecting (2026-09-28)

service: add `FaultInjectingBackend` under the `test-helpers` feature, a wrapper over any `Arc<dyn KanbanBackend>` that makes named `DataStore` reads fail on demand and records every intercepted read in call order. It lets the cross-backend contract suite prove that a store error resolves to `Failed` rather than `Missing` on JSON and SQLite, not just in-memory, and lets downstream tests assert that a read did not happen at all. Every trait method delegates to the wrapped backend, including the defaulted ones that real backends override, so the wrapper stays transparent.

### KAN-1426 Resolve Invalidate Parity Contract Across (2026-09-28)

domain,service: add a resolve/invalidate parity contract harness that pins `resolve`'s `LoadState` mapping (absent card/column/sprint resolves to `Missing`, a backend read or list error resolves to `Failed`, `Missing` is terminal, `Failed` is retried) across the in-memory, JSON, and SQLite backends, and document the archival semantics of `DataStore::get_card` and `DataStore::list_all_cards` on the trait itself.

### KAN-1427 Tuicontext Forwards Context Sync Path (2026-09-28)

kanban-tui: `TuiContext` gains two thin forwarding methods, `sync` and `sync_invalidated`, delegating to the identically named `KanbanContext` methods. This gives the TUI its only production path to the resolve-and-apply-and-resync seam, mirroring the pass-through pattern already used by `kanban-cli` and `kanban-mcp`. Both methods take `&self` and never touch the save coordinator, since a read must never queue a save.

### KAN-1428 View Scope (2026-09-28)

tui: adds `ViewScope`, kanban-tui's first production `kanban_service::FetchPlan` driver, and `App::view_scope`, which maps the current `AppMode`/`DialogMode`/`SelectionHub` state onto a `FetchRound` covering both the flat tiers the renderer reads and the by-parent tiers the handlers read.

### KAN-1429 Render First Frame Partially Loaded (2026-09-28)

domain, tui: `App::load_initial_state` now runs two scoped `populate` passes over the board list and the auto-selected board's subtree instead of one whole-store `snapshot` read, and `check_ended_sprints` declines on a `NotLoaded` sprint tier instead of scanning it through the collapsing `Model::sprints()` accessor. Startup no longer loads archival markers at all; entering the archived-boards or archived-cards view instead triggers a `reload_model` snapshot on first entry, gated by the new `Model::archived_boards_absorbed` / `Model::archived_card_markers_absorbed` predicates so a later mutation-driven reload is not repeated.

### KAN-1431 Render Notloaded Failed Distinctly Empty (2026-09-28)

tui: distinguish NotLoaded, Failed and Missing panel states from a genuinely empty Loaded collection, so a board or sprint tier that has not been fetched yet no longer renders the same "nothing here" message as one that is truly empty.

### KAN-1432 Panel Titles Never Print Count (2026-09-28)

view,tui: `TasksPanelTitle.count` is now a `PanelCount` (`Known`/`NotLoaded`/
`Failed`) instead of a bare `usize`, so the tasks panel title never prints a
confident `(0)` for a card, column, or sprint tier that has not loaded or has
failed to load. `build_filter_title_parts` resolves active sprint filter
names through the board-scoped sprint tier so an active filter always shows a
label even when that tier is unloaded.

### KAN-1434 Delete Model Columns Model Sprints (2026-09-28)

domain: deletes `Model::columns()` and `Model::sprints()`, the collapsing accessors that silently flattened `NotLoaded`/`Missing`/`Failed` states into an empty slice. Every caller now goes through `columns_state()`/`sprints_state()` (or `.loaded_or_empty()` directly), matching the pattern already established for `boards()`, `all_cards()`, and `graph()`. A source-text guard test pins both accessors' absence. tui: the fallout from the deletion is mechanical, replacing every `X.columns()`/`X.sprints()` call site (all of them in test code) with `X.columns_state().loaded_or_empty()`/`X.sprints_state().loaded_or_empty()`, with no assertion's expected value changed.

### KAN-1435 Re Express Apply Snapshot Prefix Contract (2026-09-28)

service,backend-memory,persistence-sqlite: re-express the prefix contract
suite over `write_full_snapshot` instead of `DataStore::apply_snapshot`.
`test_apply_snapshot_stores_prefix_rows_normalised` and
`test_apply_snapshot_collapses_two_spellings_of_one_namespace` are renamed to
`test_a_whole_store_write_stores_prefix_rows_normalised` and
`test_a_whole_store_write_collapses_two_spellings_of_one_namespace`.
`test_a_referenced_namespace_cannot_be_removed_on_every_backend` is removed
and its guarantee is split into a new per-backend `apply_snapshot` rejection
test in `kanban-backend-memory` and `kanban-persistence-sqlite`, plus two new
cross-backend contract functions pinning `write_full_snapshot`'s merge
semantics: it never removes a namespace and still rejects a card whose
namespace has no backing row.

### KAN-1436 Kanbancontext Transfer State To Per Backend Pair (2026-09-28)

service: add `KanbanContext::transfer_state_to`, copying the whole workspace onto another `DataStore` by composing `read_full_snapshot`/`write_full_snapshot`. Upserts into the target rather than clearing it first, and runs no FK repair.

### KAN-1437 Compose Whole Store Export Atomic (2026-09-28)

service: route the whole-store export branch of `export_board(None)` through `read_full_snapshot` instead of `DataStore::snapshot`, and add a new `KanbanContext::export_all_boards()` that composes an `AllBoardsExport` directly, matching the two-step snapshot-then-convert flow callers previously had to do by hand.

### KAN-1438 Mark Dirty Primitive Backend Can Flushed (2026-09-28)

backend,persistence-json,service: `KanbanBackend` gains a defaulted `mark_dirty()` method, so a backend can be marked dirty and later flushed without routing a fake empty snapshot through `apply_snapshot` just to trip the dirty flag. `JsonDataStore` overrides it to set its real dirty flag; `FaultInjectingBackend` delegates it to the wrapped backend.

### KAN-1439 Seed Empty Storage File Mark Dirty (2026-09-28)

cli: seed a freshly created storage file's dirty flag via the `KanbanBackend::mark_dirty` primitive instead of a `needs_save_worker`-guarded `apply_snapshot(Snapshot::new())` call, so every backend gets the same unconditional write on `kanban init`.

### KAN-1440 Route Board Export Through Kanbancontext (2026-09-28)

tui: adds `TuiContext::export_all_boards`, a pass-through to `KanbanContext::export_all_boards`, and points board export (single-board, export-all, and auto-save) at it instead of building the export from a raw `DataStore::snapshot` call.

### KAN-1441 Seed Adopted Storage File Transfer State To (2026-09-28)

kanban-tui: route the storage-adoption dialog's `adopt_storage_file` through the new `TuiContext::transfer_state_to` instead of a whole-store `snapshot`/`apply_snapshot` round trip, replace the post-seed readability probe with `backend.list_boards()`, and explicitly `mark_dirty()` the seeded backend so the queued flush writes to disk even for an empty workspace.

### KAN-1442 Drop Write Back Hydration Storage (2026-09-28)

tui, persistence: drop the whole-store write-back hydration from storage migration.

`handle_migration_complete` no longer probes the incoming backend by reading a
whole `Snapshot` and writing it back into `App`. The pre-swap readability
check is now a narrow `list_boards()` call, and the sort-field/order sync
that used to ride along in the write-back reads directly from the new
backend via `data_store().get_board(..)` instead. This removes the public
`kanban_tui::state::TuiSnapshot` trait and `crates/kanban-tui/src/state/snapshot.rs`
entirely; its serialization round-trip test moves to `kanban-persistence`,
where the functions it exercises already live.

### KAN-1444 Remove Snapshot Apply Snapshot Datastore Delete (2026-09-28)

domain, backend, backend-http, backend-memory, cli, persistence-json,
persistence-sqlite, service, tui: removes `snapshot`/`apply_snapshot` from
the `DataStore` trait's required surface and deletes the 24 impl pairs
across every backend and test double that satisfied it. Every whole-store
read/write already went through `store_adapter::read_full_snapshot` /
`write_full_snapshot`, which compose per-entity `DataStore` calls instead
of a single whole-store method, so this is a pure trait-surface reduction
with no caller to repair. `kanban_domain::Snapshot`, the type, is
unaffected and stays.

### KAN-1445 Kanbancontext Sync (2026-09-28)

service: `KanbanContext::sync` and `KanbanContext::sync_invalidated` are new inherent methods that run a `FetchPlan` against a `Model` and fold the resolved entities back in, resyncing the caller's `DerivedProjections` with the `ModelChanged` receipt. `sync_invalidated` applies its `Invalidation` before the plan is consulted, so a tier a mutation touched is refetched instead of being left `Loaded` and skipped. Every application now shares one resolve-application step and none of them needs a `&dyn DataStore`.

### KAN-1446 Cli Controller Argv Becomes Commandscope (2026-09-28)

cli: `kanban-cli` becomes a Controller. A new `pub(crate) CommandScope` folds the parsed `Commands` value into a `kanban_service::FetchPlan`, `CliContext` gains a `kanban_domain::Model` plus the stored scope, and `dispatch_subcommand` syncs the Model once before dispatch. The `mutate`/`mutate_unit` seam now applies its returned `Invalidation` into the Model via `KanbanContext::sync_invalidated` instead of discarding it. `KanbanOperations::resolve_board_id` and `GraphOperations::list_children_of`/`list_parents_of` are retargeted to read from the Model's `board_list` and `graph` tiers, behind a shared `pub(crate)` `require_loaded` helper. No public API changes.

### KAN-1449 Relocate Fetch Vocabulary Kanban Domain (2026-09-28)

domain,service: relocate the fetch-planning vocabulary (`FetchPlan`, `FetchRound`, `FetchStatus`, `LoadedState`, `LoadedEntities`, `requestable`) from `kanban-domain` to `kanban-service`. No behavioural change; this is a pure module move. The bump is minor because `kanban-domain` loses seven public items and `kanban-service` gains new public API, and pre-1.0 that qualifies as breaking.

### KAN-1450 Delete Unadopted Entitycache (2026-09-28)

service: remove the unadopted `EntityCache`, deleting the `pub mod cache` module and the `pub use cache::EntityCache` re-export. The module was built with a full test suite but was never wired to anything, and the topology it belonged to was retired when the Model became the single store. Because it removes a public item from a published crate, this is a breaking change for out-of-tree callers and takes a `minor` bump under the pre-1.0 policy, even though nothing in this workspace imported it.

### KAN-1451 Repoint Consumers At Returned Invalidation (2026-09-28)

domain,service,mcp,tui: `Invalidation` is now `#[must_use]`, and `KanbanContext::undo`/`redo` return `KanbanResult<Option<Invalidation>>` instead of `KanbanResult<bool>`, carrying the invalidation the reversed or replayed batch implies rather than discarding it. `KanbanContext::last_invalidation` and its backing field are removed; every caller now reads the value returned from `execute`, `execute_with`, `execute_with_extra`, `undo`, or `redo` directly. `McpContext::undo`/`redo` forward the same `Option<Invalidation>` return type. `TuiContext::undo`/`redo` are unchanged and still return `bool`, since kanban-tui has no consumer for the invalidation yet.

### KAN-1453 Cross Backend Parity Resolve S (2026-09-28)

service: add cross-backend parity contract tests for `resolve`'s scoped tiers (columns-by-board, cards-by-column, sprints-by-board), pinning that every backend agrees on scoped-graph shape, archived-card exclusion, unknown-parent-is-empty, and failed-read-is-Failed-not-empty semantics

### KAN-1455 Unscoped Card Search Must Match (2026-09-28)

domain,service: an unscoped `CardListFilter` search (no `board_id`) now filters cards by their own board instead of silently admitting every card. `filter_and_sort_cards` and `count_filtered_cards` gain a `boards: &[Board]` lookup slice, positioned after `board: Option<&Board>`, that each card's own board is resolved from when the search predicate runs; a card whose board is not present in the slice is excluded rather than admitted. The service tier gathers that boards slice, plus the cross-board sprint set, on the unscoped search path. Because this changes the signature of two public functions re-exported from `kanban-domain`, it takes a `minor` bump under the pre-1.0 policy.

### KAN-1457 Invalidation Plan (2026-09-28)

kanban-service adds `InvalidationPlan`, a `FetchPlan` built from an `Invalidation` plus a pre-invalidation `LoadedState` snapshot. It re-requests exactly the tiers `Model::invalidate` is about to blank, restricted to tiers the model had already read, so a mutation only refetches what was actually visible before it ran.

### KAN-1458 Resync Invalidated (2026-09-28)

kanban-service adds `KanbanContext::resync_invalidated`, a mutate-then-read sibling of `sync_invalidated` that repairs the tiers a `Model` had already read before an `Invalidation` blanks them, then runs the caller's own `FetchPlan`, folding both passes through one `resync` call.

### KAN-1459 Cross Backend Semantic Parity Resolve (2026-09-28)

service: add fifteen cross-backend contract tests under `test_helpers::contract::cache` pinning `resolve`'s semantic parity, not just its `LoadState` mapping, across the in-memory, JSON and SQLite backends. Covers scoped-vs-list read agreement, archival/reversibility identity (including a full `assert_card_eq` round trip through delete/undo and archive/restore), the dependency graph tier (including edges with an archived endpoint), reopen-after-flush freshness, and invalidation scoping. No production code changed.

### KAN-1460 Expose Read Full Snapshot Write Full Snapshot Under Test (2026-09-28)

service: expose `read_full_snapshot` and `write_full_snapshot` as public functions, re-exported from the crate root under the existing `test-helpers` feature, so integration-test crates outside `kanban-service` can seed and read a full workspace snapshot directly.

### KAN-1461 Rewire In Memory Test Callers (2026-09-28)

backend-memory: rewire the 14 test-only callers of `InMemoryStore::snapshot`/`apply_snapshot` onto the already-public inherent methods `snapshot_impl`/`apply_snapshot_impl`, so the tests no longer depend on the `DataStore` trait methods slated for removal.

### KAN-1462 Rewire Backend Snapshot Test Callers (2026-09-28)

kanban-persistence-json, kanban-persistence-sqlite, kanban-persistence: rewire the test call sites off `DataStore::snapshot`/`apply_snapshot` onto their backend-specific replacements (`snapshot_async`/`apply_snapshot_async`, `read_full_snapshot`/`write_full_snapshot`, `snapshot_impl`), and widen `SqliteStore::snapshot_async`/`apply_snapshot_async` from `pub(crate)` to `pub` so a separate crate's tests can call them directly.

### KAN-1463 Rewire Contract Integration Test Callers (2026-09-28)

service: rewire kanban-service's cross-backend contract tests and integration tests off `DataStore::snapshot`/`apply_snapshot` onto `read_full_snapshot`/`write_full_snapshot`, and onto scoped per-collection reads where that is what the test already asserts. Test-only change; `KanbanContext::snapshot`/`apply_snapshot` and the `prefix.rs` contract are untouched.

### KAN-1464 Rewire Last Callers Delete Four (2026-09-28)

cli,tui,service: rewire the last test call sites off `KanbanContext::snapshot`/`apply_snapshot` and `TuiContext::snapshot`/`apply_snapshot` onto `kanban_service::read_full_snapshot`/`write_full_snapshot`, then delete all four whole-store pass-throughs.

### KAN-1465 Model Per Id And Scoped Tiers (2026-09-28)

domain: `Model` gains a per-id tier and a parent-scoped tier for boards, columns, cards and sprints, alongside the flat collections it already held. `apply_resolved` applies all three independently, `load_from_snapshot` clears the new tiers so a whole-store load supersedes every tier, and `mark_failed` marks the flat collection, the per-id entries and the parent scopes without removing any of them. New public accessors expose each tier's `LoadState` so a caller can tell a scope that was never read from one that resolved empty. A `scoped_card_index` maps a card id to the column scope holding it, which keeps the per-id lookup chain from scanning every scope.

### KAN-1466 Model Loaded State (2026-09-28)

service: `Model` now implements `LoadedState` and `LoadedEntities` from `kanban_service::fetch_plan`, so a `resolve` call can read fetch status and loaded columns directly off the domain `Model` instead of only off the `resolve`-internal `Overlay`.

### KAN-1467 Model Changed Receipt (2026-09-28)

kanban-domain, kanban-view, kanban-tui: `Model::apply_resolved`, `Model::mark_failed` and `Model::load_from_snapshot` now return a `#[must_use]` `ModelChanged` receipt instead of `()`. A new one-method `DerivedProjections` trait consumes that receipt, with a `NoProjections` no-op implementor for callers with nothing to derive. `kanban-view`'s inherent `Controller::sync` is replaced by `impl DerivedProjections for Controller`, so forgetting to recompute derived state after a `Model` mutation is now a compile-time lint rather than a doc-comment plea.

### KAN-1469 Live Boards Load State (2026-09-28)

kanban-domain, kanban-tui: replace the collapsing `Model::live_boards()` with `Model::live_boards_state()`, which reports `NotLoaded`/`Failed` instead of flattening every non-loaded state into an empty iterator. Every kanban-tui call site now distinguishes "not loaded yet" from "loaded and genuinely empty".

### KAN-1470 Controller Partition Load State (2026-09-28)

kanban-view, kanban-tui: `Controller::displayed_cards`/`displayed_boards`/`live_cards`/`archived_cards`/`archived_boards_view` now return `LoadState<&[Card]>`/`LoadState<&[Board]>` instead of a bare slice or iterator, and `App::displayed_cards`/`displayed_boards` mirror that as `LoadState<&[Card]>`/`LoadState<Vec<Board>>`. A freshly defaulted or unsynced `Controller` now reports its partitions as `NotLoaded` instead of silently collapsing them to empty. Every `kanban-tui` call site collapses explicitly at the render boundary with `.loaded().copied().unwrap_or(&[])` (or `.loaded().into_iter().flatten()` where an iterator is needed), a temporary marker for KAN-1431 to replace with an explicit not-loaded/failed render. `App::prepare_frame` declines to rebuild the task lists when the card, column, or sprint tier is not `Loaded`, matching the existing columns/sprints decline rule.

### KAN-1473 Graph And Board Spec Mutations Return Invalidation (2026-09-28)

service: `KanbanContext` gains six `pub` inherent graph mutators
(`attach_children_impl`, `detach_children_impl`, `block_impl`, `unblock_impl`,
`relate_impl`, `dissociate_impl`) returning `KanbanResult<Invalidation>`, with
the `GraphOperations` trait impl reduced to thin discards over them.
`create_board_from_spec` now returns `(Board, Invalidation)` and
`create_or_replace_board` now returns `(BoardCreateOutcome, Invalidation)`;
the internal `create_board_from_spec_returning` helper is removed.

### KAN-1474 Cli Mutation Seam (2026-09-28)

cli: introduces `CliContext::mutate`/`mutate_unit`, the sole internal seam through which every mutating handler now consumes the `Invalidation` a mutation returns. No public API changes; all mutation call sites in `handlers/` and `app.rs` route through the new `pub(crate)` seam instead of the `KanbanOperations`/`GraphOperations` trait methods directly.

### KAN-1475 Mcp Mutation Seam (2026-09-28)

mcp: every mutating tool handler now goes through a new `McpContext::mutate` / `mutate_unit` seam that hands the tool the `(value, Invalidation)` pair a service `*_impl` call produces, replacing the `mutating_op!` macro (deleted). `McpContext::create_board_from_spec`, `create_column_from_spec`, `create_card_from_spec`, and `create_sprint_from_spec` are removed; tool handlers now call the equivalent `KanbanContext` method directly through `mutate`.

### KAN-1476 Server Mutation Seam (2026-09-28)

server: route every mutation site through a single `mutate`/`mutate_unit` seam in `state.rs` that owns the `Invalidation` a mutation produces, instead of calling `KanbanOperations` trait methods or raw inherent `*_impl` methods directly from the routes and handlers.

### KAN-1477 Resolver Fetches Archived By Board (2026-09-28)

domain,service: `Resolved` gains a fourth tier, `archived_cards: Collection<ArchivedCard>`, and `FetchRound` gains the two request fields that fill it, `archived_card_list: bool` and `archived_cards_by_board: Vec<Uuid>`. The resolver populates the flat tier from `DataStore::list_archived_cards` and the board-scoped tier from `list_archived_cards_by_board`, mapping a read error to `LoadState::Failed` rather than collapsing it to an empty list. Nothing in `Model`, `LoadedState` or `Overlay` changes, so nobody consumes the new tier yet. It is a `minor` bump because adding public fields to public, non-`#[non_exhaustive]` structs on crates that publish to crates.io is both new public API and breaking for any exhaustive struct literal.

### KAN-1478 Model Archived Card Tier (2026-09-28)

domain,service: `Model` gains a board-scoped archived-card marker tier
(`board_archived_cards_state`, `archived_cards_state`), applied from a
resolve pass's `archived_cards.by_parent`, cleared on `load_from_snapshot`
and marked `Failed` alongside the rest of the card tier by `mark_failed`.
`LoadedState` gains two new required methods, `archived_card_list` and
`archived_cards_of_board`, implemented on `Model` and `Overlay`, letting a
fetch plan see an already-loaded archived scope and stop refetching it on
a later resolve call within the same process.

### KAN-1479 Invalidate Drops Archived Tier (2026-09-28)

domain,service: `Model::invalidate` now drops the board-scoped `archived_cards_by_board` tier alongside the sibling `columns_by_board`/`sprints_by_board`/`cards_by_column` tiers, since a `cards` or `boards` id in `EntityIds` previously left it stale and could serve a just-restored card as still archived until the whole model was reset. `kanban_service::test_helpers::contract::cache` gains a new public `ArchivedByBoardPlan` and two contract functions, registered in `cache_contract_tests!`, that hold the fix and the board-scoping of `list_archived_cards_by_board` to one spec across the in-memory, JSON and SQLite backends. This is `minor`, not `patch`, because it adds new public surface (`ArchivedByBoardPlan`, two `pub async fn` contract functions, two macro arms) on a crate published to crates.io, following the precedent set by KAN-1426.

### KAN-1480 Mcp Tool Scope And Model Resolvers (2026-09-28)

mcp: adds `McpContext::model_for`, `sync_into` and `sync_invalidated`, three new public methods for building and refreshing a call-scoped `Model` over the shared `KanbanContext::sync`/`sync_invalidated` seam. No tool body changes; leaves the seven `mcp_resolve_*` shims and every tool untouched.

### KAN-1481 Mcp Board Tools Read Model (2026-09-28)

mcp: retarget board.rs's four name-resolution call sites (tool_get_board,
tool_update_board, tool_delete_board, tool_archive_board) from the
McpResolve::mcp_resolve_board shim to a call-scoped Model built through a new
ToolScope per request. A failed or unfetched board-list read now surfaces an
error naming "board list" instead of collapsing into a raw backend error.

### KAN-1482 Mcp Card Crud Tools Read Model (2026-09-28)

kanban-mcp: card_crud tools resolve board/column/sprint/card names through the call-scoped Model instead of issuing a whole-collection backend read per call, mirroring the merged board.rs and card_batch.rs shape.

### KAN-1483 Mcp Card Batch Read Model (2026-09-28)

mcp: retarget card_batch.rs's name-resolution call sites (tool_archive_cards,
tool_move_cards, tool_assign_cards_to_sprint, tool_assign_card_to_sprint) from
the McpResolve shim to a call-scoped Model built through ToolScope, and fix
resolve_cards to require the card-list tier lazily so an all-uuid batch no
longer trips an unfetched-tier error. A failed or unfetched column/sprint
collection read now surfaces an error naming "columns of the board" or
"sprints of the board" instead of a raw backend error. Singular card
identifier resolution (tool_unassign_card_from_sprint, and the card lookup
inside tool_assign_card_to_sprint) is left on the indexed
KanbanOperations::resolve_card_id path rather than moved to the Model, since
that path is already an indexed lookup and migrating it would trade an
indexed read for a full collection scan with no correctness gain.
card_relations.rs is unchanged: it has zero McpResolve shim call sites and its
graph reads already surface a failed read as an error.

### KAN-1484 Column Tools Model (2026-09-28)

mcp: column tools resolve board and column names through the call-scoped Model instead of the legacy backend-direct resolvers, matching the pattern already in place for board and card_batch tools. Behavior and JSON output are unchanged; a failed backend read during resolution now names the collection that could not be loaded instead of surfacing the raw backend error text.

### KAN-1485 Mcp Sprint Tools And Shim Removal (2026-09-28)

mcp: retarget every sprint tool and `tool_export_board` off the `McpResolve` shim onto the call-scoped `Model` built via `ToolScope`/`ToolScoped`, delete the now-dead `McpResolve` trait and the unused `ToolScope::renders_board_entity` field, and fix a `ToolScope::next_round` gap where a named global sprint reference never requested the board list needed to resolve it.

### KAN-1486 Tool Scope By Parent Second Round (2026-09-28)

mcp: `ToolScope` gains `resolved_board`, `wants_board_columns`, `wants_board_sprints` and a `for_board` builder so a second sync round can request `columns_by_board`/`sprints_by_board` once a board reference is resolved, fixing `resolve_column_in_board` and `resolve_sprint_in_board` so they actually resolve a name reference. No public API added; `scope` stays `pub(crate)`.

### KAN-1487 Tui App Reads Decline Not Loaded (2026-09-28)

tui: populate_sprint_task_lists, copy_card_output, and get_current_sprint_selection_index now read the columns/sprints tiers through the state-preserving accessors instead of the collapsing `Model::columns()`/`Model::sprints()`, so a `NotLoaded` tier is declined with an error banner (where the call site can signal one) rather than silently treated as empty.

### KAN-1488 Tui Prepare Frame Declines Once (2026-09-28)

tui: `App::prepare_frame` now declines to rebuild the task lists when the columns or sprints tier is not loaded, instead of silently collapsing to an empty collection.

### KAN-1489 Detail View Handlers Decline On Unloaded Tiers (2026-09-28)

tui: board detail, card detail, sprint detail and manage-parents/children handlers now decline with an error banner when the columns or sprints tier they need is not loaded, instead of silently treating an unloaded tier as empty.

### KAN-1490 Card Handler Reads Decline (2026-09-28)

tui: card_handlers.rs no longer collapses a NotLoaded columns or sprints
tier to an empty collection when creating, moving, restoring, or assigning
a card, or when opening the manage-children picker. An unloaded tier now
sets an error banner and leaves the prior state untouched instead of
silently acting as if the board had zero columns or sprints.

### KAN-1491 Tui Column Board Handler Reads Decline (2026-09-28)

tui: the 9 `Model::columns()`/`Model::sprints()` reads in `column_handlers.rs` and `board_handlers.rs` now decline with an error banner on a `NotLoaded` tier instead of silently treating it as empty. `handle_delete_column_key`, `handle_move_column_up`, `handle_move_column_down`, `create_column`, and `delete_column` read the board-scoped columns tier; the internal `board_delete_counts` helper now returns `None` when its columns or sprints tier is unloaded, and its two callers (`handle_delete_board_key`, `handle_delete_archived_board_key`) decline in step.

### KAN-1492 Sprint Popup Handler Reads Decline (2026-09-28)

tui: sprint and sprint-popup handlers (`handle_activate_sprint_key`, `handle_complete_sprint_key`, `handle_carry_over_for_sprint`, `create_sprint`, `handle_assign_card_to_sprint_popup`, `handle_assign_multiple_cards_to_sprint_popup`, `handle_carry_over_sprint_popup`) now read sprints through the state-preserving `Model` accessors instead of the collapsing `Model::sprints()`, so a `NotLoaded` sprint tier surfaces an error banner instead of silently behaving as an empty collection.

### KAN-1493 Dialog Filter Handler Reads Decline (2026-09-28)

tui: dialog and filter handlers now surface an error banner instead of silently treating unloaded sprint data as empty

### KAN-1494 Mcp Card Relations Read Model (2026-09-28)

mcp: retarget the four card_relations tools (set/remove card parent, list card parents/children) at the call-scoped Model instead of the raw KanbanContext. Card identifier resolution now goes through helpers::model_read::resolve_card, and the parent/child edge read goes through Model::graph_state() via require_loaded instead of ctx.list_parents_of/list_children_of. A NotLoaded or Failed card list or dependency graph tier now surfaces as an error naming the collection instead of the tool reporting a false "not found" or silently returning an empty relation list.

### KAN-1495 Board Scoped Tiers (2026-09-28)

domain: `Model::load_from_snapshot` now populates the board-scoped columns
and sprints tiers by grouping the snapshot's flat rows by board id, instead
of leaving them cleared and empty after every load.

### KAN-1496 Archived Boards Fetch Tier (2026-09-28)

domain,service: add an archived-boards fetch tier mirroring the archived-card tier: `FetchRound.archived_board_list`, `Resolved.archived_boards`, a resolve arm over `DataStore::list_archived_boards`, and an `apply_resolved` path that feeds `Model::archived_boards`/`archived_board_ids` on load and records a Failed read without disturbing previously loaded markers. Also applies the flat `resolved.archived_cards.all` tier into the Model, which was previously fetched but silently dropped, and removes the permissive `Ok(Vec::new())` default on `DataStore::list_archived_boards`, making every backend implement it explicitly.

### KAN-1497 Archived Card Markers Over Http (2026-09-28)

api,server,backend-http: add `ArchivedCardResponse` and a
`GET /v1/boards/{board_id}/archived-cards` route, then wire
`HttpBackend::list_archived_cards_by_board` to call it so the remote
backend can serve the board-scoped archived-card tier instead of
returning `Unsupported`.

### KAN-1498 Tui Cards Boards Tier Decline (2026-09-28)

tui: the 19 remaining `loaded_or_empty()` reads on the cards/boards tiers in kanban-tui's handlers and app modules now handle `LoadState` explicitly. Acting handlers decline with a "not loaded yet" banner and leave state unchanged when their cards or boards tier is not loaded; per-frame and read-only search paths skip silently; the shared test fixture that seeds `active_board_id` now panics loudly instead of silently producing `None` if boards were never loaded.

### KAN-1499 Service Creators Return Invalidation (2026-09-28)

service: create_card_from_spec, create_or_replace_card, create_column_from_spec, create_or_replace_column, create_sprint_from_spec and create_or_replace_sprint on `KanbanContext` now return `KanbanResult<(T, Invalidation)>` instead of `KanbanResult<T>`, mirroring the existing create_board_from_spec / create_or_replace_board precedent. Every caller in kanban-mcp, kanban-server and kanban-cli discards the invalidation explicitly for now.

### KAN-1500 Server Session Model (2026-09-28)

server: hold the shared Model beside the context in one Session guard

### KAN-1501 Server Routescope (2026-09-28)

server: add RouteScope FetchPlan and model_read helpers over the shared Model, unconsumed until slices c-g wire the routes

### KAN-1502 Server Boards Graph Model Reads (2026-09-28)

the board and card-graph read routes serve their responses from the shared session Model instead of reading the context directly

### KAN-1503 Server Column Model Reads (2026-09-28)

server: the column read routes (list, get, and the flat get) now read the shared session Model instead of calling the KanbanContext directly, keeping every response byte-identical while populating the Model for later reads in the same request.

### KAN-1504 Server Sprint Model Reads (2026-09-28)

server: sprint read routes now read the shared session Model instead of locking the context directly

### KAN-1505 Server Card Model Reads (2026-09-28)

server: card GET routes read through the session Model via RouteScope

### KAN-1506 Server Mutation Applies Invalidation (2026-09-28)

server: apply the mutation seam's Invalidation to the shared session Model so a mutating request drops exactly the tiers it touched

### KAN-1508 Tui Archived Bodies Fetchable (2026-09-28)

TUI archived card and board bodies are now fetchable without a full-store snapshot, walking the already-fetchable archival marker ids into per-id fetches

### KAN-1509 Populate On Transition (2026-09-28)

tui: fix stale-tier dialogs by populating the ViewScope on every mode and dialog transition

### KAN-1512 Mcp Indexed Card Resolution (2026-09-28)

mcp: resolve single-card identifiers through the indexed lookup instead of the full card list

### KAN-1514 Empty Entities Noop (2026-09-28)

an empty entities invalidation no longer resets the whole model

### KAN-1515 Bound Undo Stack (2026-09-28)

service: the per-session undo stack is now capped at 100 entries, dropping the oldest batch when it overflows. kanban-server holds one process-wide context and never drains the stack, so every HTTP mutation previously retained a command batch plus its captured inverse state for the life of the process. Interactive undo is unaffected: the TUI applies one entry per keypress, so 100 levels is effectively unlimited for a session.

### KAN-1516 Http Archived Missing Board (2026-09-28)

HttpBackend returns an empty list for archived cards of a missing board, matching every local backend

### KAN-1517 Cli Mutation Seam (2026-09-28)

route CLI mutations and the detailed batch invalidations through the shared seam

### KAN-1519 Tui Sprint Tier Mismatch (2026-09-28)

fix the sprint task panel so a filter cursor and rendered list can no longer come from different tiers

### KAN-1520 Tui Graph And Search Collapses (2026-09-28)

fix TUI relationship views to distinguish a cold graph/cards tier from zero parents, children, or search matches

### KAN-1521 Tui Popup Silent Failures (2026-09-28)

fix the assign-to-sprint dialogs no longer close silently on an unloaded card or board, and the active card selection no longer clears on a transient load failure

### KAN-1522 Tui Column And Confirm Reads (2026-09-28)

fix column and delete-count reads that silently ignored a loaded board-scoped tier

### KAN-1523 Mcp Archived Descendant Filter (2026-09-28)

MCP name resolvers ignore archived-board columns, sprints, and cards

### KAN-1524 Mcp Sprint In Board Archived (2026-09-28)

mcp resolves sprint-in-board by name/number when the board is archived

### KAN-1525 Mcp Ambiguity Labels (2026-09-28)

mcp: named column lookups now resolve ambiguity against real board names instead of (unknown)

### KAN-1526 Transfer Transactional (2026-09-28)

service: `KanbanContext::transfer_state_to` now takes the target as `&dyn KanbanBackend` instead of `&dyn DataStore` and runs the whole snapshot write inside `target.with_transaction(..)`, so a mid-write referential-integrity failure rolls the target back to unchanged instead of leaving it half-populated. tui: `TuiContext::transfer_state_to` takes the same new parameter type; its one caller in `App::adopt_storage_file` now passes the backend directly.

### KAN-1527 Write Snapshot Graph Merge (2026-09-28)

transfer_state_to no longer wipes the target's existing dependency graph edges

### KAN-1528 Invalidate Drops Archival Markers (2026-09-28)

invalidate drops the flat archival-marker tiers on the entities path

### KAN-1529 Partition Honest Archival Loadstate (2026-09-28)

controller archived partitions report the join of the collection and marker load states

### KAN-1530 Resync Honours Modelchanged (2026-09-28)

domain,view,tui: `ModelChanged` now carries whether the mutator that minted it actually wrote, exposed as `any()`, and `merge` folds two receipts by disjunction instead of discarding the second one. `apply_resolved` of an untouched `Resolved` and `invalidate` of an empty `EntityIds` report unchanged, while `load_from_snapshot`, `invalidate(Invalidation::All)` and every touched `apply_resolved` still report changed. `Controller::resync` skips rebuilding the archived-at side map and both live/archived partitions when the receipt reports unchanged, so a keystroke that mutates nothing no longer clones every `Card` and `Board` and re-sorts both board partitions. `Model` gains `replace_with`, and `App::reload_model`'s failure-rollback now restores the pre-reload model through that receipt-returning call instead of a direct field assignment paired with a no-op `apply_resolved` used purely to force a rebuild.

### KAN-1533 Tui Delete Highlighted Board Scope (2026-09-28)

tui: scope the delete-board confirmation's transition fetch to the highlighted board rather than the active one, so archiving a board other than the one currently open stops failing with "Board contents are not loaded yet"

### KAN-1535 Server One Backend Kind Decision (2026-09-28)

the file watcher and the per-request Model reset now share one backend-kind decision derived from the registered store manager, so a JSON file at a .db name is watched for external writes instead of silently serving stale data

### KAN-1536 Sse Invalidation Frames (2026-09-28)

api: `ChangeEventFrame` gains an additive `invalidation: Option<InvalidationDto>` field naming a mutation's full blast radius (every board/column/card/sprint id it touched), alongside the existing single `entity_type`/`entity_id`/`kind`. Adds `EntityIdsDto`/`InvalidationDto` as new public exports and `ChangeEventFrame::with_invalidation`.

server: `AppState::broadcast_change` and `AppState::persist_and_broadcast` take a new required `&Invalidation` parameter, the value the mutation's seam returned; `broadcast_unscoped_change` now emits `InvalidationDto::All`. Every write route threads the invalidation from its mutation through to the broadcast, so a subscriber can invalidate exactly what changed instead of falling back to a whole-cache refresh.

### KAN-1542 Session Operations Trait Impl (2026-09-28)

server: Session now implements KanbanOperations and GraphOperations itself, with mutators routed through state::mutate/state::mutate_unit; the server's read helpers take &Session instead of &KanbanContext. No route, request or response changes.

### KAN-1543 Mutation Operations Trait (2026-09-28)

domain: adds a `MutationOperations` trait over the invalidation-carrying mutation surface (the 35 `*_impl` mutators, the eight spec-shaped create/create-or-replace entry points, and `execute`) plus the four `*CreateOutcome` types, moved here from kanban-service.
service: `KanbanContext` implements `MutationOperations` by pure delegation to its existing inherent methods; re-exports the outcome types so no importer changes. No behaviour change and no call site is re-plumbed onto the trait yet.

### KAN-1544 Undo Operations Trait (2026-09-28)

domain: adds an `UndoOperations` trait (`undo`, `redo`, `can_undo`, `can_redo`, no default bodies, object-safe) over the per-session undo/redo capability.
service: `KanbanContext`'s undo/redo/can_undo/can_redo move from an inherent impl onto `impl UndoOperations for KanbanContext`; behaviour is unchanged.
tui: `TuiContext` implements `UndoOperations` directly, now returning the full `Option<Invalidation>` instead of a bool, and still queues a save flush only when something was actually undone or redone.
mcp: `McpContext` implements `UndoOperations` by delegating to the inner context; `tool_undo`/`tool_redo` are unchanged.
cli: `CliContext` implements `UndoOperations` by declining undo and redo with `KanbanError::unsupported`, since the CLI opens a fresh context per invocation.
server: `Session` implements `UndoOperations` by declining undo and redo with `KanbanError::unsupported`, since a session is shared across clients and must not silently inherit the inner context's undo history through `Deref`.

### KAN-1545 Capability Manifest Guards (2026-09-28)

add a capability manifest guard proving every KanbanOperations/GraphOperations/UndoOperations method is wired or explicitly declined in each application

### KAN-1546 Card Archive Restore Routes (2026-09-28)

kanban-server exposes POST /v1/cards/{id}/archive and POST /v1/cards/{id}/restore so HTTP clients can remove a card reversibly instead of only permanently deleting it

### KAN-1547 Board Archive Restore Routes (2026-09-28)

kanban-server exposes POST /v1/boards/{id}/archive, POST /v1/boards/{id}/restore and GET /v1/archived-boards so HTTP clients can remove a board reversibly instead of only permanently deleting it

### KAN-1548 Graph Write Routes (2026-09-28)

dependency-graph write routes (attach/detach children, block/unblock, relate/dissociate) over HTTP, with edge severity/kind now surfaced on the card graph response

### KAN-1549 Sprint Lifecycle Routes (2026-09-28)

kanban-server exposes POST routes to activate, complete, cancel and carry over sprints

### KAN-1550 Batch Op Routes (2026-09-28)

add batch card operation routes for archive, move, assign-sprint and update

### KAN-1551 Card Query Parity (2026-09-28)

server: extend GET /v1/boards/{id}/cards to the full CardListFilter (status, search, sort, hide_assigned, multi-sprint_ids)

### KAN-1552 Import Export Routes (2026-09-28)

server: add board export/import HTTP routes for backup, migration and seeding

### KAN-1553 Backend Agnostic Open Probe (2026-09-28)

kanban_context::open now probes backend liveness instead of the local command log, so opening a context over a remote HttpBackend succeeds instead of failing on batch_count

### KAN-1554 Wire Http Backend Registries (2026-09-28)

register HttpBackendFactory in the CLI, TUI, and MCP backend registries so an http:// or https:// locator opens a remote kanban-server

### KAN-1556 Server Graceful Shutdown (2026-09-28)

kanban-server exits cleanly on SIGTERM and ctrl-c, draining in-flight requests and open SSE streams within a bounded window

### KAN-1557 Server Trace Body Limit Cors Layers (2026-09-28)

kanban-server now logs every request, caps request bodies at 2 MiB, and can serve browser clients from other origins via KANBAN_CORS_ORIGINS

### KAN-1558 Client Identity Core (2026-09-28)

the server stamps mutations and SSE events with the X-Kanban-Client-Id header on board writes and board import

### KAN-1559 Etag If None Match (2026-09-28)

kanban-server single-entity GET routes now send a strong ETag and honour If-None-Match with a bodiless 304 (board, card, column, sprint, and their flat aliases)

### KAN-1560 If Match 412 (2026-09-28)

server,api: add RFC 9110 If-Match optimistic concurrency to the 18 entity PUT/PATCH/DELETE routes (boards, cards, columns, sprints, both board-scoped and flat). A stale (or otherwise non-matching) If-Match on a conditioned write now returns 412 with the new `ErrorCode::PreconditionFailed`, mapped from a new `etag::check_if_match` helper that does RFC 9110 strong comparison with `*` support. The precondition check runs inside the existing per-request write lock, before the mutation, and is skipped entirely when no If-Match header is present. An ETag taken from an entity's GET is accepted by If-Match on that entity's own write routes. CORS under an explicit-origin policy now allows the `If-Match`/`If-None-Match` request headers and exposes `ETag` on responses, so browser clients can participate in the protocol.

### KAN-1561 Server Stateless Requests (2026-09-28)

server: `Session` no longer retains a `kanban_domain::Model` between requests; every read handler builds its own for the duration of its own request. Removes the public `Session::model` field, `AppState::with_reset` and `AppState::reset_model_per_request`. `state::mutate` now returns `KanbanResult<(T, Invalidation)>` and `state::mutate_unit` returns `KanbanResult<Invalidation>`, instead of applying the Invalidation to a retained Model themselves.

### KAN-1562 Mutation Operations Replumb (2026-09-28)

cli: the `mutate`/`mutate_unit` seam closures are now typed against `MutationOperations` instead of `KanbanContext`, so a seam closure can no longer reach a context read or an invalidation-stripping `KanbanOperations` mutator.
mcp: the `mutate`/`mutate_unit` seam closures are now typed against `MutationOperations` instead of `KanbanContext`, same restriction as above.
server: the `mutate`/`mutate_unit` seam closures are now typed against `MutationOperations` instead of `KanbanContext`, same restriction as above; the return shape is unchanged.
tui: `TuiContext` implements `MutationOperations` directly (every method flushes through the existing save-coordinator path) in place of six hand-written inherent forwarders.

Behaviour is unchanged across all four applications.

### KAN-1563 Request Timeout Layer (2026-09-28)

kanban-server now answers 408 Request Timeout for requests that exceed KANBAN_REQUEST_TIMEOUT_SECS (default 30s, 0 to disable); open SSE streams on /v1/events are unaffected.

### KAN-1564 Client Identity Sweep (2026-09-28)

every card, column and sprint write route now honours the client identity header

### KAN-1565 Import Upserts Sprints Before Cards (2026-09-28)

domain: import writes sprints before cards so a sprint-bound card survives import on SQLite

### KAN-1566 Cors Conditional Headers (2026-09-28)

server: the explicit-origin CORS policy's conditional-request headers (if-match, if-none-match, x-kanban-client-id) and its ETag exposure are now pinned by tests, and KANBAN_CORS_ORIGINS documentation lists the headers the policy actually allows and exposes

### KAN-1567 Http Backend Runtime Shutdown Background (2026-09-28)

backend-http: shut the owned runtime down in the background on drop, fixing the exit-101 abort when an http:// locator is dropped from inside an async context

### KAN-1568 Migrate Offers Only Store Capable Backends (2026-09-28)

`kanban migrate` no longer offers `http` as a target backend, since a remote
backend cannot be migrated to. `kanban-backend` adds `KanbanBackendFactory::is_remote`
(defaulted to false) and `KanbanBackendRegistry::local_names`; `kanban-backend-http`
declares itself remote; `kanban-service` adds `StoreManager::local_backend_names`;
`kanban-cli` builds the migrate command's possible values from it, so clap now
rejects `http` as an invalid value instead of failing deep inside the backend.

### KAN-1569 Startup Errors Emit The Cli Response Envelope (2026-09-28)

cli: every failure after argument parsing now writes exactly one CliResponse error envelope to stderr, whether it happened during startup (unreachable remote locator, unsupported future on-disk version, missing data file, unregistered backend) or inside a command handler. Argument-parsing errors keep clap's plain-text output and exit code 2.

### KAN-1570 Ambient Aware Block On (2026-09-28)

backend-http: bridge block_on through block_in_place so reads work when a Tokio runtime already drives the calling thread

### KAN-1571 Remote Writes Divert Arms (2026-09-28)

backend,service: RemoteWrites trait returns the server-derived Invalidation, and the nine v1 mutators divert to it when a backend opts in

### KAN-1572 Mutation Response Invalidation (2026-09-28)

api: adds `MutationResponse<T>` and `DeleteResponse` as new public exports. `MutationResponse<T>` flattens an entity DTO with an `invalidation: InvalidationDto` field, so the body still deserializes as the bare entity while also carrying the mutation's blast radius. `DeleteResponse` carries only `invalidation`, for routes that return no entity body.

server: nine v1 write routes now return the mutation's invalidation: `POST /v1/boards`, `PATCH /v1/boards/{id}`, `POST /v1/boards/{board_id}/columns`, `PATCH /v1/columns/{id}`, `POST /v1/columns/{column_id}/cards`, and `PATCH /v1/cards/{id}` return `MutationResponse<T>`; `DELETE /v1/boards/{id}`, `DELETE /v1/columns/{id}`, and `DELETE /v1/cards/{id}` change from `204 No Content` to `200 OK` with a `DeleteResponse` body. Every other write route (nested board-scoped column/card routes, sprint routes, graph routes) is unchanged.

### KAN-1573 Remote Writes Activation (2026-09-28)

backend-http: implement RemoteWrites over the v1 board/column/card routes and turn remote writes on, so a CLI or MCP session pointed at an http:// locator mutates through kanban-server and receives the server's own invalidation

### KAN-1574 Remote Writes Parity (2026-09-28)

backend-http, server: add write-parity test harness proving remote mutations leave the same on-disk graph as local writes on JSON and SQLite

### KAN-1575 Settings Only Storage Persist (2026-09-28)

board sort now writes only the sort preference to config, never session-injected storage keys

### KAN-1576 Card Lookup Route (2026-09-28)

server: adds GET /v1/cards/lookup, resolving a card identifier (KAN-7 or a bare 7) against the locked Session::find_cards_by_identifier surface. Always answers 200 with an unpaginated JSON array of CardResponse; empty for no match or an unparseable identifier, never 404. backend-http: HttpBackend replaces its list_cards_by_prefix_and_number and list_cards_by_number declines with overrides against the new route, so kanban <url> card get KAN-N and the MCP card-by-identifier tools now work against a remote server.

### KAN-1577 Archived Index Rescope (2026-09-28)

service: `archived_card_index` now takes an optional board scope, so a board-scoped card listing reads only that board's archival markers instead of the workspace-global collection. Board-scoped `card list` now works over a remote (HTTP) locator, which previously failed with `Unsupported: list_archived_cards`. Unscoped listings keep the global read and its decline. Local backends are unchanged: the board-scoped read is the same subset the archival stamping already consulted.

### KAN-1578 Client Id Constant And Patch Conv (2026-09-28)

api, server: the client-id header name now lives in kanban-api (re-exported from kanban-server's old path) and Patch gains the reverse FieldUpdate conversion, so the HTTP client and the server share one constant and one bidirectional patch mapping

### KAN-1579 Mutation Transport And Conversions (2026-09-28)

backend-http: add the json mutation transport and outbound domain-to-request conversions

### KAN-1580 Delete Card Touched Entities (2026-09-28)

domain: DeleteCard::touched_entities now names the card it deletes and the dependency graph instead of returning None. Every card create derives its invalidation from its captured DeleteCard inverse, so creates stop broadening to Invalidation::All and name the created card; the prefix-counter bump they also perform is still declared through execute_with_extra. Card deletes are unaffected on the forward path (their invalidation comes from the ImportEntities inverse) but a redo of a delete is now scoped too.

### KAN-1582 Board Scoped Partitions (2026-09-28)

the TUI's card render path reads board-scoped tiers instead of the flat workspace-wide ones

### KAN-1583 Handler Scoped Reads (2026-09-28)

TUI handler operations read board-scoped tiers instead of the flat card/column/sprint collections

### KAN-1584 Mcp Scope Indexed Resolution (2026-09-28)

MCP/CLI batch card resolution uses the indexed card lookup instead of loading the whole card list, fixing it over a remote backend and unifying archived-board semantics with single-card resolution

### KAN-1585 Viewscope Flat Arm Drop (2026-09-28)

tui: ViewScope stops requesting the flat column/card/sprint tiers; the render path and handlers already read the board-scoped ones. Consequence: CardDetail's parents/children panel no longer resolves a spawns relative on a different board unless its body was already fetched, since nothing populates the flat fallback any more.

### KAN-1586 Retire Flat Fetch Tiers (2026-09-28)

retire the flat column/card/sprint fetch-round tiers, leaving per-parent-scope and per-id fetches as the only expressible reads

### KAN-1587 Sse Remote Freshness (2026-09-28)

TUI sessions on a remote server now stay fresh via SSE, receiving other clients' changes live instead of only on manual refresh

### KAN-1588 Graph Route (2026-09-28)

server adds GET /v1/graph returning the whole workspace dependency graph including archived edges; backend-http fetches it instead of declining, and a 404 from an older server is reported as a loud unsupported error rather than an empty graph

### KAN-1589 Delete Flat Model Collections (2026-09-28)

domain,backend-http: delete the flat column/card/sprint Model collections, leaving scoped and per-id fetches as the only source of truth. User-visible: a CardDetail relation card on another board now has its body fetched (previously it silently vanished from the parents/children panel), and four HttpBackend DataStore methods now decline under their own names instead of a sibling's.

### KAN-1590 Backend Swap Rewires Freshness (2026-09-28)

Switching storage location mid-session, or adopting a new storage file, now re-points live change detection at the new location instead of leaving it on the old one, so a switch to a remote server starts receiving other clients' changes without a restart.

### KAN-1591 Load State Lifecycle Defects (2026-09-28)

fix six LoadState lifecycle defects: relation accessors, archiving animation resolution, save-completion busy-spin guard, archived-body precedence, file watcher restart, and board-detail navigation

### KAN-1592 Ui Honesty Defects (2026-09-28)

fix a stray keystroke leak, a false last-column warning, and a sprint-tier marker that hid load failures

### KAN-1593 Pin Remote Seams (2026-09-28)

Add tests pinning six already-shipped remote path behaviours: SSE CRLF tolerance and multi-data-line joining, graph tier invalidate and refetch over HttpBackend, an MCP graph-backed tool over an http locator, the startup scope's flat-tier avoidance over HttpBackend, and non-None optionals surviving the create wire in write parity. No production behaviour changes.

### KAN-1594 Local Coverage Gaps (2026-09-28)

close eight local test-coverage gaps: rollback tiers, receipt guard, batch ambiguity, cycle-conflicting transfer, archived-board MCP resolution, and discriminating assertion fixes

### KAN-1595 Conditional Requests Docs And Lf (2026-09-28)

server: document the ETag / If-None-Match / If-Match protocol and the real /v1/graph empty body; repo: pin LF line endings; tui: rebuild a tautological relationship-resolution test on an independent expectation

### KAN-1596 Delete Dead Scan And Holes (2026-09-28)

propagate the JSON backend's swallowed load error through flush, delete the dead ended-sprint scan and the write-only SaveCoordinator file watcher, reuse the resolver's board list in MCP sprint carry-over, cap the global sprint and column NotFound enumerations, and narrow Model::set_cards_of_column to crate-private

### KAN-1597 Ended Sprint Count Tasks Panel Title (2026-09-28)

view: adds ended_sprint_count(...) -> PanelCount and a TasksPanelTitle::ended_sprints field, so a title can say how many of a board's sprints ran past their end date without closing out, or say it does not know. build_tasks_panel_title gains a matching parameter. This is a minor bump: it adds a public field to a non-exhaustive-free struct and a parameter to a public fn, breaking every out-of-tree caller.

tui: the main-view tasks panel title now reports the active board's ended sprints, styled with the new theme::ended_marker() that ui/board_detail.rs's " Ended" marker also consumes. PanelConfig carries a ratatui Line instead of a &str so the segment can be styled, and format_tasks_panel_title keeps its String signature as that Line's Display projection.

### KAN-1601 List Archived Boards Over Http (2026-09-28)

backend-http: implement `list_archived_boards` over HTTP. The server already exposed `GET /v1/archived-boards`, but `HttpBackend` declined the read unconditionally; it now pages through that route with the existing `get_json_list` helper and converts each marker with a new `archived_board_from_response`. Unscoped `card list` over HTTP now progresses past the archived-board read instead of failing on it.

### KAN-1602 Whole Store Reads Over Http (2026-09-28)

backend-http,tui: serve every whole-store list read over HTTP by fanning out over the per-board routes that already work. `list_all_cards`, `list_all_columns`, `list_all_sprints` and `list_archived_cards` no longer decline as `Unsupported`, so unscoped listings (`kanban card list` with no `--board`, `tool_list_cards` with no board) work against a remote `kanban-server` for the first time. The fan-out unions live and archived boards, since archiving a board only records a marker and its columns and cards stay in the flat collections; ordering matches the in-memory backend. No server or domain changes. The TUI sprint-log migration now recognises a declined read with `is_unsupported()` instead of matching the operation name as a literal string, so further decline-chain churn cannot resurface the startup error entry.

### KAN-1604 Stamp Archived At (2026-09-28)

server,backend-http: stamp archived_at on the single-card routes and serve get_archived_card over HTTP from them

### KAN-1605 Restore Neighbours (2026-09-28)

Bound RestoreCard's archived-neighbour check to the card's own neighbours instead of scanning every archived card in the store.

### KAN-1606 Column Count Route (2026-09-28)

add a column-scoped card count route and implement it on the HTTP backend

### KAN-1607 Get Column Requires Board (2026-09-28)

mcp: breaking change to the MCP contract. `tool_get_column`, `tool_update_column`, `tool_delete_column`, `tool_reorder_column`, and the board-less column-name arm of `tool_list_cards` now require a `board` when `column` is a name; resolution by column UUID is unaffected. Columns belong to a board and column names are not unique across boards, so a board-less name lookup was ambiguous by construction and failed outright against a remote backend. `resolve_column_global` is removed; every name lookup now routes through the existing board-scoped resolver, which already works remotely.

### KAN-1608 Branch Name Scoped Sprints (2026-09-28)

Resolve branch-name and git-checkout sprints from the card's board instead of the whole sprint store

### KAN-1609 Cli Column Requires Board (2026-09-28)

cli,domain: breaking change to the CLI contract. `kanban column get`, `kanban column update`, `kanban column delete`, `kanban column reorder`, and the board-less column-name arm of `kanban card list` now require a `--board` when the column is given by a name; resolution by column UUID is unaffected. Columns belong to a board and column names are not unique across boards, so a board-less name lookup was ambiguous by construction and failed outright against a remote backend. `KanbanOperations::resolve_column_id_global` is removed; every name lookup now routes through the existing board-scoped `resolve_column_id`, which already works remotely. Removing a public trait's default method is breaking for out-of-tree implementors, hence `minor` under the pre-1.0 rule.

### KAN-1611 Sprint Requires Board (2026-09-28)

cli,mcp,domain: breaking change to the CLI and MCP contracts. `kanban sprint get/update/activate/complete/cancel/delete/carry-over`, `tool_get_sprint`, `tool_update_sprint`, `tool_activate_sprint`, `tool_complete_sprint`, `tool_cancel_sprint`, `tool_delete_sprint`, `tool_carry_over_sprint_cards`, and the board-less sprint arm of `kanban card list` / `tool_list_cards` now require a board when the sprint is given by name or number; resolution by sprint UUID is unaffected. A sprint's name is an index into its board's name pool and sprint numbers can collide across boards, so a board-less lookup was undefined by construction and failed outright against a remote backend (`list_all_sprints` is deliberately declined there). `KanbanOperations::resolve_sprint_id_global`, `resolve_sprint_global`, and `resolve_sprint_global_with_boards` are removed; every name-or-number lookup now routes through the existing board-scoped resolver, which already works remotely for sprint numbers (sprint-name resolution over the HTTP backend remains blocked by a separate, pre-existing gap in `kanban-backend-http`'s response-to-domain conversions, which this card does not touch).

### KAN-1612 Stop Claiming Nothing To Undo After A Write T (2026-09-28)

Undo/redo now decline with an error over the HTTP backend instead of falsely reporting nothing to undo

### KAN-1613 Split Remotewrites Into Per Family Traits And (2026-09-28)

backend,backend-http: split RemoteWrites into per-family traits (RemoteBoardWrites, RemoteCardWrites, RemoteBatchWrites, RemoteSprintWrites, RemoteGraphWrites) as independently optional seams on KanbanBackend. The existing RemoteWrites trait is unchanged and HttpBackend still returns Some only for the board and card families it already covers, so this is a no-behavior-change refactor.

### KAN-1614 Divert Board Archive And Restore To The Serv (2026-09-28)

service,backend-http,server: divert board archive and restore to the remote when a board is backed by a server. `archive_board_impl`/`restore_board_impl` check `remote_board_writes()` before any local read and, when present, call it instead of mutating local state directly. `HttpBackend` implements `RemoteBoardWrites::archive_board`/`restore_board` over `POST /v1/boards/{id}/archive` and `/restore`, and the two server route handlers now return `MutationResponse<BoardResponse>` so the invalidation travels on the wire (additive, since `MutationResponse` flattens `BoardResponse`).

### KAN-1615 Divert Card Archive And Restore To The Server (2026-09-28)

service,backend-http,server: divert card archive and restore to the remote when a card is backed by a server. Card archive/restore now check remote_card_writes() before any local read, and return the server invalidation verbatim over HttpBackend. A backend that carries remote_writes but no card-write support now declines with a per-op message (archive_card/restore_card) instead of the blanket create/update/delete fence text. The archive/restore server routes now wrap their CardResponse in MutationResponse so the invalidation travels over the wire, matching the other card mutation routes. Breaking: RemoteCardWrites gains two required methods, so any external impl RemoteCardWrites for X {} stops compiling.

### KAN-1624 Carry Sprint Name Pool Over Http (2026-09-28)

api,backend-http,cli,mcp,server: carry a board's sprint-name pool (`sprint_names`, `sprint_name_used_count`, `next_sprint_number`) on `BoardResponse`, so a client converting it into a domain `Board` can resolve a sprint's name. Fixes every sprint rendering unnamed over the HTTP backend: a `Sprint` stores its name as an index into the board's pool, and `board_from_response` used to drop the pool while `sprint_from_response` discarded the resolved `name` the server already sends, so `sprint_from_response` now re-derives `Sprint::name_index` from the owning board's pool instead of always leaving it `None`. Sprint numbers are NOT allocated from `next_sprint_number` (allocation reads the `prefixes` row's `sprint_counter`, and every sprint write over HTTP is declined); the field is carried for fidelity only. `BoardResponse` is also the CLI and MCP board projection, so `kanban board get/list/import` and the MCP board tools now emit these three fields; the KAN-769 wire guard is narrowed to match, keeping `card_counter` and `sprint_counters` hidden. The three fields deserialize with `serde(default)` so a newer client degrades to unnamed sprints against an older server rather than failing every board read. Adding fields to the public `BoardResponse` struct breaks external struct-literal construction, hence `minor` under the pre-1.0 rule.

### KAN-1626 Move Adopts Column Status (2026-09-28)

Moving a card to another column now adopts that column's default_status regardless of the card's current status, instead of only when it is Todo. A Blocked card is exempt and keeps its status on moves between non-completion columns.

### KAN-1630 Mcp Honor Kanban File Env (2026-09-28)

mcp: `kanban-mcp` now honors the `KANBAN_FILE` environment variable when no data-file argument is given, matching `kanban-cli` and `kanban-server`. Its startup errors now also name the data file they failed to open. If you already export `KANBAN_FILE` globally and start `kanban-mcp` with no argument, it will switch from the config/`boards.json` fallback to that env var's target.

### KAN-702 Http Locator Routing (2026-09-28)

Route http:// and https:// locators to a new HttpBackendFactory instead of silently misrouting them to the JSON or SQLite backend factories


## [0.9.0] - 2026-08-28 ([#557](https://github.com/kanban-rs/kanban/pull/557))

### Other Changes (2026-08-28)

Completion-column feature completeness across every surface. MCP `tool_create_board` gains `with_default_columns`, seeding the TODO/Doing/Complete template with matching default statuses like the CLI and TUI already do. The TUI create-column dialog can now set a column's `default_status` at creation instead of requiring the separate `s` popup afterwards. The board-settings column list marks the primary completion column (the first status=done column by position, where done cards actually file) distinctly from other done columns. CLI `board create --with-default-columns` now creates the board and its three columns as one atomic command batch, so a mid-seed failure can no longer leave a partial board and undo reverses the whole action in one step. Internally, the status/completion invariant is now encoded once: `CardMoveResult` carries placement only and the service derives the status sync via `target_status_for_column_move`, which drops its unused board parameter.

domain: prefix normalisation now folds ASCII case only, matching the `COLLATE NOCASE` comparison SQLite uses for the `cards.prefix_ref` foreign key. Unicode folding desynced the stored row name from what SQLite could match, so a board with a non-ASCII card prefix (for example `ÖST`) could not store a card at all on the SQLite backend while JSON accepted it. Non-ASCII prefixes now round-trip on every backend, pinned by a new cross-backend contract test.

Fix the release tooling that had been slowly corrupting CHANGELOG.md. `aggregate-changelog` prepended each new release above the entire existing file, including the `# Changelog` title, so the title sank one section per release and had ended up near the bottom after 35 releases. The script now inserts each new version after the title and preamble, demotes any markdown headings inside a changeset body so they cannot collide with the version and entry header levels, and preserves paragraph breaks in multi-paragraph changeset descriptions instead of collapsing them into a single block. CHANGELOG.md itself is repaired in the same change: the title is restored to the top and the stray body-level headings are demoted. No release history was lost.

Fix flaky file watcher test by ignoring events with no content change

persistence-json: keep the pre-migration `.v{N}.backup` after a successful migration instead of deleting it. A migrated file cannot be opened by an older binary, so the backup is the rollback artifact for the whole binary-downgrade window, matching the SQLite backend's existing policy. Delete the backup manually once you are confident you will not downgrade.

api: enable schemars chrono04 feature so JsonSchema derives compile for DateTime fields under --all-features (fixes CI clippy break)

service: name `--column` in the restore hint when the original column is gone. The message pointed at `--column-id`, which `card restore` does not accept.

tui: archiving a project from the Projects panel keeps the highlight at the vacated position again instead of snapping to the first project. The index was pinned against the pre-archive board list, so the next frame's identity-preserving resync moved the selection to the top; the handler now resyncs the list before pinning, matching the restore and permanent-delete handlers.

Group each release's non-card changesets under a single "Other Changes" heading in the changelog instead of emitting one repeated "### Other Changes" header per changeset, and recognize a card ID (e.g. kan-1046) anywhere in a changeset or branch name rather than only at the start. Conventional-commit-style names like `feat/kan-1046-...` now attribute the change to its card instead of filing it under "Other Changes". The repeated headers in CHANGELOG.md are collapsed the same way, and the 0.8.0 section's mis-filed entries (server, backend, and archival work that lost card attribution to the old naming bug) are re-attributed to their real KAN cards.

Fixes the `default_card_prefix` setting having no effect. Card numbers were always allocated from the built-in `task` namespace even when another default was configured, while sprint numbers correctly used the configured `default_sprint_prefix`. Cards already created keep the prefix they were stamped with; new cards in a workspace that sets `default_card_prefix` are now numbered in that namespace.

Sprint and board prefixes now resolve through one shared rule instead of five separate implementations that could disagree, and the card list no longer labels two cards of the same board with different prefixes when neither has been migrated yet. No other user-visible behaviour changes.

Repoint the release pipeline at the kanban-rs org after the repo move: the release workflow's push remote, the tarball SHA URLs for the AUR and Homebrew bumps, the aur-publish repository guard and tarball URL, the AUR PKGBUILD/.SRCINFO source URLs, and the Chocolatey install URL and nuspec project URLs now reference kanban-rs/kanban. The Homebrew tap repo and the winget identifier and fork-user deliberately stay under fulsomenko. The "Sync develop with master" step now fails loudly (exit 1) on a merge conflict instead of warning and exiting 0, so a conflicted develop can no longer pass silently.

Added a `workflow_dispatch` entry point to the release workflow so
`build-windows` and `publish-chocolatey` can be re-run for an
already-published version. Previously they were gated on the changesets
found during the original PR-merge run; once that run consumed and
committed the changesets, no rerun could satisfy the gate again, leaving
no recovery path if either job was skipped by an earlier job's failure
(as happened during the v0.8.0 release, where AUR's own maintenance
outage caused these two jobs to be skipped).

Fixed `build-windows`/`publish-chocolatey` still being skipped on a manual
`workflow_dispatch` recovery run even when their own `if` condition was
true. GitHub Actions auto-skips a job when *any* of its `needs` jobs was
skipped, overriding a custom `if` unless that condition includes
`always()` — `release` is legitimately skipped on `workflow_dispatch`
(it only runs on a merged-PR trigger), which was silently defeating the
recovery path added in the previous changeset.

Completion is now determined solely by `column.default_status == Done`. `Board.completion_column_ids` and its storage (the JSON envelope field and the SQLite `board_completion_columns` table, schema v9) are removed; migrations continue to read the historical shape.

### KAN-1383 Remove Dead Code (2026-08-28)

tui,view,domain,service,persistence: remove twenty dead `pub fn`s and the unused `PersistenceEvent` enum, found by a whole-tree identifier frequency sweep. Includes four domain mutators (`Card::set_points`, `Column::set_wip_limit`, `Column::update_position`, `Sprint::update_name_index`) whose backing fields are public and written directly by every caller instead. No behavior change; the existing test suite is the regression pin.

### KAN-1044 Kanban View Crate (2026-08-28)

view: extract renderer-agnostic `kanban-view` crate from `kanban-tui`'s view-model layer (`Model`, `LayoutStrategy`/`ViewStrategy`, `CardList`/`ListComponent`, filter/search state, selection-dialog and sprint-assign-list logic, scroll-indicator and panel-title formatting), so a future `kanban-web` frontend can reuse it instead of re-deriving it from scratch. `kanban-view`'s dependency set is locked to `kanban-core`/`kanban-domain`/`serde`/`uuid`/`chrono` (no rendering framework), enforced by a manifest-lock test that runs in CI.

### KAN-1046 Configurable Bind Addr (2026-08-28)

server: configurable bind address via --addr flag, KANBAN_ADDR env var, and server_addr config key (default 127.0.0.1:0 preserves existing ephemeral-loopback behavior)

### KAN-1067 (2026-08-28)

persistence-sqlite: `SqliteBackend::with_transaction` now runs a real `BEGIN`/`COMMIT`/`ROLLBACK` database transaction instead of the generic snapshot-and-restore default, so SQLite command execution, undo, and redo no longer pay a full-database read-everything-then-possibly-delete-and-reinsert-everything cost on every failure path. Every `SqliteStore` read and write now resolves its connection through a shared ambient-transaction-aware primitive, so a read inside a batch correctly observes a sibling write from earlier in the same batch before it commits.

### KAN-1070 (2026-08-28)

Route the JSON backend's load and flush paths onto InMemoryStore's inherent snapshot methods instead of the DataStore trait methods, preparing for the trait methods' eventual removal with no further change needed in this crate.

### KAN-1071 (2026-08-28)

JsonDataStore implements with_transaction itself instead of inheriting the generic default, in preparation for that default being removed. Behaviour is unchanged. Adds first-time test coverage for JSON-backend rollback over a full graph including archived boards, archived cards and dependency edges.

### KAN-1086 (2026-08-28)

Add generic Searcher<T>/FieldSearcher<T,F> (kanban-domain) and a search_and_sort composition helper (kanban-view), the foundation for the KAN-1086 list-parity effort. No observable behavior change yet.

### KAN-1089 (2026-08-28)

Board list gains search, ListComponent-backed scroll/selection state (Ctrl+D/Ctrl+U half-page jumps, more-above/below indicators), and real id-keyed multi-select wired into export. Board name search reaches CLI/MCP too via BoardListFilter.search.

### KAN-1093 (2026-08-28)

Column list gains live incremental name search (case-insensitive substring, filters without resorting) and ListComponent-backed scroll/selection state (more-above/below indicators). Manual reorder is deliberately disabled while a column search is active.

### KAN-1105 (2026-08-28)

service: cross-format storage moves now go through a store adapter that reads and writes per entity instead of round-tripping a whole-store snapshot. SQLite-to-SQLite migration previously serialised the entire source database to JSON and parsed it straight back for no reason; it now reads atomically into a single transaction. JSON-to-SQLite writes inside one transaction too, so a failure partway leaves no half-written destination.

### KAN-1106 (2026-08-28)

StoreManager::validate_and_load_store becomes validate_store_readable and probes the backend with a cheap indexed read instead of deserialising the whole store, so validating a storage location no longer pays a full snapshot. The settings migration channel narrows to Result<bool, String> accordingly.

### KAN-1107 (2026-08-28)

kanban init now creates empty storage files through the backend registry instead of the PersistenceStore save path, so a .db locator produces a real SQLite file rather than JSON written to a .db extension.

### KAN-1110 (2026-08-28)

backend: `KanbanBackend::with_transaction` loses its generic default and becomes a required trait method, so every backend answers for its own rollback rather than silently inheriting a whole-store snapshot-and-restore that is cheap in memory and ruinous on disk. SQLite and JSON already had native overrides; in-memory now rolls back through its own single-lock snapshot, and the HTTP backend declines with an unsupported error because the remote server owns the state. A backend that forgets the method is now a compile error.

The closure changes from `&mut dyn FnMut()` to a boxed `FnOnce` (`TransactionFn`), matching the fact that the batch never runs twice. Callers can move owned values into the closure instead of laundering them through an `Option::take()`.

### KAN-1115 Configurable Completion Columns (2026-08-28)

Completion no longer guesses that a board's last column means "done". Previously, marking a card done always moved it to the board's last column, and moving a card into the real Done column could silently reset its status back to todo — on any board whose done column was not physically last, the two rules fought each other forever.

This work first introduced a board-level list of completion columns, but that design was superseded within this same release (see KAN-1163/KAN-1168): v0.9.0 ships completion derived from each column's `default_status` instead. A card marked done files under the board's first status=done column; moving a card into a column applies that column's default status; a board with no status=done column has the coupling off entirely. Configure it per column from any surface — CLI (`column create`/`column update` with `--default-status done`, `--clear-default-status` to remove), HTTP (`default_status` on the column endpoints: `POST /v1/boards/:board_id/columns`, `PATCH /v1/columns/:id`, `PUT /v1/boards/:board_id/columns/:id`), or MCP (`tool_update_column`). There is no `board update --completion-columns` flag in the released binary.

Existing files upgrade automatically with no behaviour change: this release moves the JSON format to V18 and the SQLite schema to version 13, backfilling every board's completion column to what the old last-column rule resolved and deriving `default_status` from it, with a durable backup (`.v{N}.backup`) written beside the file. Boards with duplicate column positions now resolve their backfilled completion column deterministically instead of depending on storage order.

Removed: the old single `completion_column_id` field and the interim `completion_column_ids` list are gone from the HTTP API (requests and responses) and from stored data; their value is carried into the per-column `default_status` by the migration. Files upgraded to the new formats cannot be opened by older versions of the binary; restore the written backup to roll back.

### KAN-1127 (2026-08-28)

persistence-sqlite: gate `SqliteStore::pool()` behind the `test-helpers` feature so raw connection-pool access no longer bypasses the ambient-transaction routing in release builds, and route the `command_log` audit-log functions (`append_command_batch`, `load_all_command_batches`, `truncate_command_log_after`, `shift_command_log`) through the `db_conn` ambient-transaction primitive instead of running raw `.execute`/`.fetch_all` against the pool directly. These functions are scaffolding for KAN-191's command-log persistence and have no callers yet (`SqliteBackend`'s command store still delegates to the in-memory mirror), but they stay in the crate and now honour the same transaction discipline as every other write path.

### KAN-1132 Default Columns Flag (2026-08-28)

board create --with-default-columns

### KAN-1134 Unstable Version (2026-08-28)

-V reports unstable for non-release builds

### KAN-1135 Column Default Status (2026-08-28)

per-column default card status (domain)

### KAN-1136 Json V13 (2026-08-28)

JSON V13 envelope for column default_status

### KAN-1137 Sqlite V7 (2026-08-28)

SQLite schema v7 for column default_status

### KAN-1138 Api Service Default Status (2026-08-28)

column default_status through the API and service layer

### KAN-1139 Cli Mcp Default Status (2026-08-28)

set and clear a column's default_status from the CLI and MCP

### KAN-1140 Tui Default Status (2026-08-28)

view and edit a column's default_status in the TUI

### KAN-1142 Seed Default Status (2026-08-28)

Seed board-creation template columns with their default card status

### KAN-1154 Json V14 (2026-08-28)

JSON V14 derives column default_status from completion_column_ids

### KAN-1157 Sqlite V8 (2026-08-28)

SQLite v8 derives columns.default_status from board_completion_columns

### KAN-1159 Drop Board Dto Field (2026-08-28)

BREAKING: remove completion_column_ids from the REST board DTOs (BoardResponse, UpdateBoardRequest, ReplaceBoardRequest); clients configuring board completion via the wire must migrate to per-column default_status. completion_column_ids never shipped in a released version, so no existing client sent it; a later fix (see the kan-1395 changeset) rejects it explicitly on POST, PATCH, and PUT instead of ignoring it.

### KAN-1163 Repoint Completion V2 (2026-08-28)

Derive completion columns from column default_status in card lifecycle rules

### KAN-1168 Remove Completion Surfaces (2026-08-28)

Remove direct completion-column configuration from the CLI, MCP and TUI

### KAN-1174 Derived Completion (2026-08-28)

Add derived completion-column helpers computed from column default_status

### KAN-1176 Config Writes Default Status (2026-08-28)

Keep column default_status in step with a board's completion-column configuration

### KAN-1219 Load State (2026-08-28)

domain: internal groundwork so a later release can tell "this list has not been loaded yet" apart from "this list is empty", instead of rendering both the same way.

### KAN-1220 Read Op Recorder (2026-08-28)

tui: internal test infrastructure so the suite can assert which entities a screen actually read from storage, not just how many reads happened.

### KAN-1221 Invalidation Vocabulary (2026-08-28)

domain: add `EntityIds`/`Invalidation` and `invalidation_from_inverse` to derive the set of boards/columns/cards/sprints/graph/prefixes a captured inverse command batch touched, plus a pure `Command::touched_entities()` across every command leaf. `KanbanContext::execute_with` computes the derived invalidation on every batch (currently unused, laying groundwork for a future cache-invalidation consumer); no observable behaviour changes.

### KAN-1225 Fetch Plan Contract (2026-08-28)

domain: internal groundwork so a later release can ask storage for exactly the boards, columns, cards, sprints and dependency graph a screen is missing, instead of reloading everything; no behaviour changes yet.

### KAN-1231 Navigation No Reload (2026-08-28)

tui: starting the TUI now reads the workspace once instead of twice, and navigation, scrolling and selection keys are permanently held to zero store reads by a keybinding-level regression guard.

### KAN-1234 Sprint Response Self Resolving (2026-08-28)

api: a sprint's wire response is now built from the sprint plus its already-resolved display name, so reading one sprint no longer structurally requires loading its board; the board lookup moved once into the service layer (`kanban_service::resolve_sprint_name`/`resolve_sprint_names`), and the server, CLI, and MCP sprint-list paths still read the owning board only once.

### KAN-1235 Server Sprint Routes (2026-08-28)

server: sprints are now reachable over HTTP with list, get, create, replace, update and delete routes, both board-nested and via the flat /v1/sprints/{id} alias; listing the sprints of a board that does not exist returns 404 rather than an empty list.

### KAN-1236 Card Response Board Id (2026-08-28)

api: card read responses now carry the owning board's id, so a client reading a card over HTTP no longer needs a second request to find out which board it belongs to.

### KAN-1237 List Cards Dto (2026-08-28)

server: `GET /v1/boards/{board_id}/cards` now returns the same `CardResponse` objects as `GET /v1/boards/{board_id}/cards/{id}` instead of a narrower summary shape. List items now carry `board_id`, `prefix` and `description`, and `priority`/`status` are serialized in snake_case (`"in_progress"`) to match every other card endpoint.

### KAN-1238 List Route Pagination (2026-08-28)

server: the four collection endpoints (GET /v1/boards, /v1/boards/{id}/columns, /v1/boards/{id}/cards and /v1/boards/{id}/sprints) now accept ?page= and ?page_size= and return a { items, total, page, page_size, total_pages } envelope instead of a bare JSON array, so a client can page through a large board and still know how many rows exist; page_size defaults to 50 and is capped at 500, a page or page_size of 0 is a 422, and a page past the end is a 200 with an empty items list rather than an error.

### KAN-1239 Graph Dto Route (2026-08-28)

server: a card's dependency edges are now readable over HTTP at GET /v1/cards/{id}/graph, returning the card's parents, children, blockers, blocked cards and related cards; a request for a card that does not exist returns 404 rather than an empty result.

### KAN-1240 Change Event Entity Identity (2026-08-28)

server: change events streamed from GET /v1/events now identify which entity changed and how, so a client can invalidate just that board, column, card or sprint instead of its whole cache; an event caused by another process writing the file still carries no entity, meaning everything must be refetched.

### KAN-1257 Drop Legacy Counters (2026-08-28)

Card and sprint numbering is now held solely by the shared prefix rows. The per-board counters that preceded them are removed from storage: the SQLite `boards.card_counter` column and `board_sprint_counters` table (schema 12) and the JSON `card_counter` / `sprint_counters` board keys (format V17). Existing files upgrade on open, after the prefix rows are seeded from the old counters, so numbering continues without a gap.

Also fixes a related loss on the `kanban migrate <json> sqlite` path, where a full-snapshot write omitted the prefix rows entirely and left every namespace restarting at 1.

### KAN-1259 Export Prefix Counters (2026-08-28)

Fixes card numbering being lost through `kanban export --board <X>` and `kanban import`. The export carried the board's cards but not the counters that say which numbers are taken, so the next card created after an import re-used a number already on an imported card. Single-board exports now carry the counters for the namespaces they address, and import merges them by taking the higher of the two so a destination that is already further ahead is never rolled backwards. Files exported by earlier versions carry no counters at all; importing one reconstructs them from the highest number on the imported cards. Exporting a workspace to SQLite from Settings now carries the counters too, which it previously dropped.

### KAN-1259 Stamp Imported Card Prefix (2026-08-28)

Imported cards written before the prefix was stored now have it filled in during import, resolved the same way the storage migration resolves it. Such cards previously arrived with no prefix, which left them unreachable by their own identifier and let the restored counter land on a namespace nothing addressed them by. The value written does not depend on the importing workspace's configuration, so a given file imports identically everywhere and matches what opening it directly would produce. One consequence is visible: a workspace that had set `default_card_prefix` saw these prefix-less cards displayed under that configured value in branch names and card detail, and after import they carry the built-in `task` prefix instead, because that is what the file itself implies and what opening it directly has always produced.

### KAN-1267 Unbacked Namespaces (2026-08-28)

domain: internal groundwork for prefix referential integrity - a shared rule for detecting cards whose namespace has no prefix row, and the two errors that will report it. No user-visible behaviour changes yet.

### KAN-1268 Ensure Prefix Rows Exist (2026-08-28)

domain: internal groundwork for prefix referential integrity - a shared check that rejects a write leaving a card naming a namespace with no prefix row, reporting the offending card deterministically. No user-visible behaviour changes yet.

### KAN-1269 Ensure Namespace Unreferenced (2026-08-28)

domain: internal groundwork for prefix referential integrity - a shared rule that refuses to remove a namespace any card still names, matched case-insensitively and reporting how many cards reference it. No user-visible behaviour changes yet; nothing can remove a namespace today.

### KAN-1270 Prefix Rows Append Only (2026-08-28)

domain: state and test that a prefix row is append-only - changing a board's card prefix starts numbering afresh in the new namespace and leaves the old one, and every identifier already minted from it, untouched. No behaviour change; this pins what already happens.

### KAN-1271 Import Writes Rows First (2026-08-28)

domain: importing a board now writes each namespace's prefix row before the cards numbered under it, and refuses the import outright if a card would be written naming a namespace with no row. No change to what an import produces on a healthy workspace.

### KAN-1272 Apply Snapshot Prefix Ordering (2026-08-28)

persistence: replacing a workspace's contents from a snapshot now stores one prefix row per namespace with a normalised name on every backend, so a file that recorded `KAN` and `kan` separately no longer reads back as two namespaces able to hand out the same card number.

### KAN-1273 Sweep Card Writers (2026-08-28)

domain,service: test-only sweep pinning that no card is ever written while the namespace its prefix names has no row (no user-visible change; every production writer already held this invariant)

### KAN-1274 Sqlite Repair Unbacked (2026-08-28)

persistence-sqlite: opening a database now repairs any card whose prefix namespace has no row, so upgrading a workspace where an archived card outlived its column no longer leaves an identifier pointing at a namespace the database does not know about.

### KAN-1275 Empty Prefix Decision (2026-08-28)

persistence-sqlite: opening a database now gives every card that carries no naming prefix the one it is addressed by, so an upgraded workspace no longer holds cards belonging to no namespace.

### KAN-1276 Sqlite V13 Prefix Fk (2026-08-28)

persistence-sqlite: SQLite workspaces now refuse, at the database level, to delete or rename a prefix any card was numbered under, and refuse to store a card naming a prefix that has no row. Databases are upgraded to schema 13 on open, and a `.v12.backup` is kept before the upgrade.

### KAN-1277 Json Write Enforcement (2026-08-28)

persistence-json: a JSON workspace now refuses a change that would create a card whose prefix namespace has no record, and rolls the whole change back, so a JSON store cannot drift into a shape the SQLite backend would reject.

### KAN-1278 Json V18 Repair (2026-08-28)

persistence-json: opening a JSON workspace now repairs any naming prefix whose row is missing or lags the cards using it, so the next card created cannot re-use an identifier a card already holds.

### KAN-1279 Referential Contract Spec (2026-08-28)

persistence-json: reject a snapshot whose cards name a prefix namespace it drops, matching what the SQLite backend already did

### KAN-1280 Cross Backend Repair Equality (2026-08-28)

persistence-json: the prefix rows written when a workspace is upgraded are now stored in name order, so a JSON and a SQLite workspace holding the same content list their naming prefixes identically.

### KAN-1281 Repair Raises Backed Counter (2026-08-28)

persistence-sqlite: opening a database now also raises a naming prefix's counter when a card already carries a higher number, so the next card created in that namespace cannot re-use an identifier a live card already holds.

### KAN-1303 Model Apply Resolved (2026-08-28)

The view-model layer can now apply a per-entity resolve result and mark a failed fetch's scope, so a refresh that only fetched cards no longer discards the loaded boards, columns and sprints, and a backend read failure marks the affected panel instead of leaving it silently stale.

### KAN-1304 Escape Clears Active Search (2026-08-28)

tui: Escape now clears whichever search is active - the projects panel search and the board detail column search, not only the cards search. Committing a search with Enter and then pressing Escape previously left the panel filtered with no way out but reopening the search.

### KAN-1305 Sprint Counter Survives Upgrade (2026-08-28)

persistence-sqlite, persistence-json: upgrading a workspace now carries every sprint-naming namespace's counter forward, not only the one its board currently resolves to. Workspaces that used `sprint create --prefix`, renamed a board's sprint prefix, or configured a default sprint prefix previously lost those counters on upgrade and could re-issue a sprint identifier a live sprint already held; they repair themselves on the next open.

### KAN-1306 Columnless Board Card Column Field (2026-08-28)

tui: The create-card dialog now shows a "Column:" field naming exactly where the new card will land. On a board that already has columns the field is disabled and greyed, filled in from the destination column and cannot be edited. On a board with no columns yet, the field is editable, prefilled with the template column name, and its value (falling back to the template name if left blank) becomes the name of the column the TUI creates alongside the card. That column create now shares the card create's undo transaction, so a single undo removes both, and the invented column carries the template's default status instead of none. The CLI's `kanban card create` still requires `--column` explicitly, since a CLI user can simply chain a second `column create` command.

### KAN-1308 Archived View Drops D (2026-08-28)

tui: Pressing `d` in the archived cards view no longer fires the red archive flash on a card that is already archived. The key is now dropped in that view, matching the footer, which already omitted it; previously the stray archive also pushed an undo entry, so a following `u` would unarchive the card.

### KAN-1309 Archived Projects Border (2026-08-28)

tui: the Projects panel now uses the same yellow border as the archived-tasks list while the archived-projects view is open and that panel is focused, so both archived surfaces signal themselves the same way. An unfocused archived Projects panel stays neutral, matching the archived-tasks panel. The tint is keyed on the stack-aware base mode, so a confirm dialog opened over the archived-projects view keeps the underlay tinted rather than flipping back to the normal border colour.

### KAN-1317 Resolved Collection Tier (2026-08-28)

domain: Resolved gains a uniform Collection<T> tier. boards, columns, cards and sprints each carry both an all: LoadState<Vec<T>> for the whole collection and a by_id: HashMap<Uuid, LoadState<T>> for individual entities, so a resolve pass can now say that a collection loaded and is genuinely empty rather than only that a given entity was not fetched. graph stays a bare LoadState<DependencyGraph> because it is a singleton with no id to key on.

### KAN-1318 Undo Redo Invalidation (2026-08-28)

service: undo and redo now derive and record which entities they invalidated, the same way a forward execution does, so a cache attached to the context cannot serve stale entities after an undo; the value is readable via ctx.last_invalidation() and is None until a batch has committed.

### KAN-1319 (2026-08-28)

`KanbanContext`, `TuiContext` and `App` gain `execute_with_extra`, a variant of `execute_with` that lets the batch builder declare an extra `EntityIds` to union into the invalidation the batch derives. This is used by card creation to declare that it wrote a prefix row, so cache invalidation stays honest for builder writes no command in the batch describes.

### KAN-1320 (2026-08-28)

service: add EntityCache, a per-entity-kind cache that resolves a FetchPlan against a DataStore in a single round and maps each backend read to a Loaded, Missing, or Failed state without letting one failed entity starve the rest of the round. Invalidation understands all six dimensions a command batch can touch (boards, columns, cards, sprints, the dependency graph, and prefixes) and always drops the matching whole-collection view alongside the named ids, so a stale collection can never keep serving a row that was just invalidated by id. This is an internal building block; nothing outside kanban-service is wired to it yet.

### KAN-1321 (2026-08-28)

service: EntityCache::resolve now keeps consulting the fetch plan until it has nothing left to ask for, so a need whose ids only become knowable after an earlier read (the cards named by the dependency graph, the subtree under a highlighted board) is served by a single call instead of silently returning short. The returned result accumulates every round rather than only the last, and the cache narrows each round itself so a plan that keeps naming an entity it already received cannot loop; an id the backend does not have costs exactly one read for the lifetime of the cache. Internal building block, nothing outside kanban-service is wired to it yet.

### KAN-1325 Model Load State Fields (2026-08-28)

view: `Model` now records whether each of its board, column, card, sprint and dependency-graph collections has actually been loaded, instead of representing "never fetched" and "fetched and empty" the same way. New `*_state()` accessors expose that distinction; every existing accessor keeps its exact signature and behaviour, so nothing a user sees changes yet.

### KAN-1326 B8b Boards Graph Migration (2026-08-28)

view: every call site that read a `Model`'s boards, resolved a board by id, or read the dependency graph now goes through the load-state accessors, so "never loaded" is named instead of silently collapsing into "empty". The collapsing `Model::boards`, `Model::board_by_id` and `Model::graph` accessors are removed. Behaviour is unchanged everywhere.

### KAN-1326 Stale Accessor Doc Refs (2026-08-28)

Repoint doc comments left over from PR #650, which renamed `Model::boards()`, `Model::board_by_id()` and `Model::graph()` to `boards_state()`, `board_by_id_state()` and `graph_state()` but left several comments in `kanban-view` and `kanban-tui` still naming the deleted accessors. No executable code changed.

### KAN-1327 B8b Cards Accessor Migration (2026-08-28)

view: every call site that read a `Model`'s cards or resolved a card by id now goes through the load-state accessors, so "never loaded" is named instead of silently collapsing into "empty" or "no such card". The collapsing `Model::all_cards` and `Model::card_by_id` accessors are removed. Behaviour is unchanged everywhere.

### KAN-1329 Http Datastore Core (2026-08-28)

backend-http: read boards, columns, cards and sprints from a remote kanban-server instead of declining every call, and report a transport failure (the server never answered) distinctly from an internal fault or a proven-absent record.

### KAN-1332 Nested Collection 404 (2026-08-28)

BREAKING: `GET /v1/boards/{id}/columns` and `GET /v1/boards/{id}/cards` now return 404 when the board does not exist, instead of an empty page. This matches the sprints route and lets a client tell a deleted board from an empty one.

### KAN-1337 (2026-08-28)

tui: track the sprint whose detail view is open by id instead of by its position in the global sprint list. Sprints are ordered across every board, so a sprint deleted anywhere (another TUI session, the CLI, kanban-mcp) while a detail view was open could shift that position onto a different sprint, and activating or completing "the current sprint" would silently act on the wrong one. The selection now resolves by identity, so a deletion elsewhere either leaves the open sprint untouched or, if it was the one deleted, leaves the selection unresolvable rather than pointing at a neighbour.

### KAN-1375 Dedupe File Metadata (2026-08-28)

persistence: dedupe the FileMetadata conflict-detection type into kanban-persistence, importing it from kanban-persistence-json instead of redefining it. No behavior change.

### KAN-1376 Rename Core Page Viewport (2026-08-28)

core: rename the internal TUI scroll-viewport type from Page/PageInfo to Viewport/ViewportInfo to stop it colliding in name with the REST API's Page pagination envelope.

### KAN-1378 Pre Release Cleanup (2026-08-28)

Pre-release cleanup for v0.9.0.

Fixes a path where a failed snapshot read during a storage-location swap could write an empty snapshot back into the store the user just switched to. Renames `validate_branch_prefix` to `validate_prefix_format`, which is what it actually validates. Collapses the duplicate-id checks in entity import into one helper and adds the column and sprint coverage that was missing. Removes twenty unused public functions and the unused `PersistenceEvent` enum. Points the CLAUDE.md persistence sections at the code that defines the format versions instead of restating them.

### KAN-1379 (2026-08-28)

tui: stop collapsing a failed snapshot read into an empty snapshot when switching storage location. `TuiSnapshot::from_app` now returns `KanbanResult<Self>` instead of falling back to `Snapshot::default()` on error; the one call site (`App::handle_migration_complete`) aborts the swap-sync and surfaces the error to the user instead of writing an empty snapshot back into the destination store on a transient read failure.

### KAN-1389 Animation Error Surfacing (2026-08-28)

Surface an error banner when archiving or deleting cards fails during the completion animation

### KAN-1390 Prefixes Rest Readonly (2026-08-28)

api,server,backend-http: expose prefixes read-only over the REST API (`GET /v1/prefixes` for the list, `GET /v1/prefixes?name=<value>` for a single row), backed by a new `PrefixResponse` DTO with high-water-mark-named fields (`last_card_number`/`last_sprint_number`). `HttpBackend::list_prefixes`/`get_prefix` now call these routes instead of failing with `Unsupported`; `upsert_prefix` stays `Unsupported` since no create/rename/delete route exists. The lookup takes `name` as a query parameter rather than a path segment so a value containing `/`, `#`, `?` or a space round-trips correctly, and so the empty prefix (a valid namespace) stays addressable.

### KAN-1391 In Memory Prefix Backing (2026-08-28)

backend-memory: reject a card whose prefix has no backing `prefixes` row, on both `upsert_card` and `apply_snapshot`, matching the JSON and SQLite backends. Previously `InMemoryStore` accepted such a card on either path, which made the in-memory backend non-substitutable for the durable ones and let a green in-memory test pass despite a state the real backends would reject. The empty prefix stays exempt on all three backends.

Because `JsonDataStore::upsert_card` delegates to the inner `InMemoryStore`, the JSON backend's own behaviour changes too, not just its test double: it now rejects an unbacked prefix on the individual write, the same as SQLite's per-statement foreign key, rather than deferring the check to batch flush. A transaction that writes more than one unbacked card now reports whichever one is written first, which may not be the same offender the old batch-level check would have named. `JsonDataStore::ensure_batch_namespaces_backed` still runs at commit but can no longer find anything to reject, since every card recorded into the batch has already passed the eager check.

### KAN-1392 Whole Graph Migration Coverage (2026-08-28)

persistence-json,persistence-sqlite: whole-graph and cross-backend coverage for the V14-V18 JSON migration chain (schema 9-13 on SQLite). Every prior test in this chain fixtured a bare board plus cards with empty columns/sprints/edges; the new tests seed a non-trivial graph (two columns, one WIP-limited, several cards, a sprint with bound cards, an archived card, and one edge of each of the three kinds) and assert it survives the full chain intact, plus a cross-backend agreement test comparing the JSON and SQLite prefix rows and card-prefix stamps for the same scenario. No migration defects found; the new tests are regression pins.

### KAN-1393 Spawns Is A Dag (2026-08-28)

domain: documentation only. The `spawns` relation is described as a directed acyclic graph rather than a hierarchy, and the doc comments on `SpawnsEdge` and `CardEdgeType::Spawns` now state that a card may have more than one parent. No behaviour changed; the code already supported this and the prose did not say so, which led a reviewer to report the absence of a single-parent check as a defect.

### KAN-1394 Hoist Identifier Projections (2026-08-28)

domain: hoist the per-card column/board/sprint projections and the column-to-board index out of `find_cards_by_identifier`'s filter loop, building them once instead of on every card. No behavior change: match order, plurality, prefix normalization, and the has-board guard are all pinned by the existing and new regression tests.

### KAN-1395 Reject Legacy Completion Column Ids (2026-08-28)

api,server: reject a legacy `completion_column_ids` key on board writes (`POST /v1/boards`, `PATCH /v1/boards/:id`, `PUT /v1/boards/:id`) with a 422 naming `default_status` as the replacement, instead of silently ignoring it. `completion_column_ids` never shipped in a release, so no existing client is affected by this change; it guards against the key some readers of unreleased develop history might plausibly try. Set `default_status` on a column via the column endpoints (`POST /v1/boards/:board_id/columns`, `PATCH /v1/columns/:id`, `PUT /v1/boards/:board_id/columns/:id`) and read it back on `ColumnResponse.default_status`. Also corrects the `CreateBoardRequest` doc comment, which pointed integrators at `update_board`, a request that has no such field and never did.

### KAN-1402 Dependency Graph Filter Merge (2026-08-28)

domain: add `DependencyGraph::filtered_to` and `DependencyGraph::merge_from`, the two whole-graph primitives that scoping an export and merging an import will build on. `filtered_to` keeps only edges whose endpoints are both in a given card set, preserving each edge's live/archived state, kind and metadata (`blocks` severity, `relates` kind). `merge_from` adds another graph's edges without disturbing existing ones, treating an edge already present as a no-op and rejecting a cycle-inducing edge as an error. Purely additive; no existing call site changes.

### KAN-1403 Export Edge Scoping (2026-08-28)

service: single-board export now scopes dependency-graph edges (spawns, blocks, relates) to the exported board's own live and archived cards instead of carrying the whole workspace graph, using the merged `DependencyGraph::filtered_to`. Dropped cross-board edges are logged at `warn` level. Full-workspace export is unaffected.

### KAN-1404 Import Merges Dependency Graph (2026-08-28)

domain: import now merges the imported dependency graph into the destination workspace instead of replacing it, so importing any export no longer deletes every `spawns`/`blocks`/`relates` edge already in the destination. Undo of an import-driven graph merge (via `ImportEntities`'s own `capture_inverse`) removes exactly the edges the merge newly added, leaving the destination's pre-import graph intact.

### KAN-1405 Replay Prefix Row (2026-08-28)

domain: fix `CreateCard` replay leaving its card's prefix row unbacked. The row was previously only created by the service layer's number allocation, which never runs during command-log replay; `CreateCard::execute` now upserts the row itself, raising its counter to the card's frozen number without re-allocating one.

### KAN-1408 Hide Sprint Picker When No Sprints (2026-08-28)

tui: hide the Sprint section in the create-card dialog when the active board has no active or planned sprints, shrinking the dialog to just Title/Column instead of a fixed-height picker with nothing to pick. Focus and Esc-to-close now key off the last VISIBLE field rather than assuming Sprint always closes the dialog, so a board with no such sprints (and, when its column is also fixed, no editable Column either) still cancels correctly; the latter case falls through to the existing title-only popup. The section reappears once sprints load or a re-open finds a different, sprint-bearing board. The picker's own row count is unchanged when the section is shown.

### KAN-1410 Preswap Snapshot Probe (2026-08-28)

tui: probe the post-swap snapshot read before installing the new storage backend. A failed read after a storage-location swap used to leave the app with no save worker and a dead completion receiver, silently breaking persistence until restart.

### KAN-1411 Undo Import Archived Edges (2026-08-28)

core,domain: undoing an import no longer strands an archived dependency edge it added. The inverse-capture the import merge emits (`RemoveSpawns`/`RemoveBlocks`/`RemoveRelates`) now carries the edge's state, so undo removes the edge in whatever state the forward insert left it instead of silently no-opping against a tombstone. `EdgeStore` gains `remove_archived_directed_edge`/`remove_archived_undirected_edge` as archived-only mirrors of the existing active-only removers, which are unchanged.

### KAN-1412 Reject Legacy Completion Column Id (2026-08-28)

api,server: reject a legacy singular `completion_column_id` key on `PATCH /v1/boards/:id` and `PUT /v1/boards/:id` with a 422 naming `default_status` as the replacement, instead of silently dropping it. This is the key every released 0.8.1 client actually sends; the previous guard checked only the plural `completion_column_ids`, which never shipped, so a real legacy client's write was still silently discarded. `POST /v1/boards` keeps ignoring the singular key as it always has (a newly created board has no columns, so nothing could be lost there). Set `default_status` on a column via the column endpoints (`POST /v1/boards/:board_id/columns`, `PATCH /v1/columns/:id`, `PUT /v1/boards/:board_id/columns/:id`) and read it back on `ColumnResponse.default_status`.

### KAN-1233 Card Detail Relation Lookup (2026-08-28)

tui: the card-detail view now resolves the Parents/Children relationship rows by looking each related card up by id instead of cloning the entire workspace card collection on every render.

### KAN-1044 Card List Help Entries (2026-08-28)

view: replace `CardListComponentConfig::help_text()` with `help_entries()`, which returns structured `CardListHelpEntry { action, label }` values instead of a joined vim key-chord string, so a non-terminal frontend can render its own affordances. `kanban-tui` derives its own keyboard-chord hints and joins them back into the same footer text; terminal output is unchanged.

### KAN-1044 Scroll Indicator Structured Data (2026-08-28)

view: `scroll_indicators` now returns structured `ScrollIndicator { count, direction }` instead of pre-formatted terminal strings, so a non-terminal frontend can render its own wording. `kanban-tui` owns the `"  2 Tasks above"` formatting; terminal output is unchanged.

### KAN-1044 Tasks Panel Title Structured (2026-08-28)

view: `panel_titles` now returns a structured `TasksPanelTitle { kind, count, filters }` and bare filter labels instead of a formatted string with the terminal-only `[2]` panel hotkey baked in, so a non-terminal frontend can title its own panels. `kanban-tui` renders them; terminal titles are unchanged.

### KAN-1381 Validate Prefix Format (2026-08-28)

core: rename `validate_branch_prefix` to `validate_prefix_format`. It validates card and sprint prefixes, not git branches; the old name was leftover vocabulary that made the function hard to find and easy to misread. No behavior change.

### KAN-1382 Import Duplicate Id Helper (2026-08-28)

domain: collapse the five duplicate-id validation loops in `ImportEntities::execute` into a single `reject_duplicate_ids` helper. No behavior change: same error type, message and check order for boards, columns, cards, archived cards, sprints and archived boards.

### KAN-1394 Review Nits (2026-08-28)

domain: `find_cards_by_identifier` derives its column-id lookup from the pair projection it already builds, rather than scanning `columns` a second time to build the same data twice. Also corrects a comment that named `resolve_card_prefix` in a path that calls `resolve_card_prefix_by_ids`.


## [0.8.1] - 2026-08-04 ([#540](https://github.com/fulsomenko/kanban/pull/540))

### Other Changes (2026-08-04)

Fix the release tooling that had been slowly corrupting CHANGELOG.md. `aggregate-changelog` prepended each new release above the entire existing file, including the `# Changelog` title, so the title sank one section per release and had ended up near the bottom after 35 releases. The script now inserts each new version after the title and preamble, demotes any markdown headings inside a changeset body so they cannot collide with the version and entry header levels, and preserves paragraph breaks in multi-paragraph changeset descriptions instead of collapsing them into a single block. CHANGELOG.md itself is repaired in the same change: the title is restored to the top and the stray body-level headings are demoted. No release history was lost.

Fix flaky file watcher test by ignoring events with no content change

api: enable schemars chrono04 feature so JsonSchema derives compile for DateTime fields under --all-features (fixes CI clippy break)

Group each release's non-card changesets under a single "Other Changes" heading in the changelog instead of emitting one repeated "### Other Changes" header per changeset, and recognize a card ID (e.g. kan-1046) anywhere in a changeset or branch name rather than only at the start. Conventional-commit-style names like `feat/kan-1046-...` now attribute the change to its card instead of filing it under "Other Changes". The repeated headers in CHANGELOG.md are collapsed the same way, and the 0.8.0 section's mis-filed entries (server, backend, and archival work that lost card attribution to the old naming bug) are re-attributed to their real KAN cards.

Added a `workflow_dispatch` entry point to the release workflow so
`build-windows` and `publish-chocolatey` can be re-run for an
already-published version. Previously they were gated on the changesets
found during the original PR-merge run; once that run consumed and
committed the changesets, no rerun could satisfy the gate again, leaving
no recovery path if either job was skipped by an earlier job's failure
(as happened during the v0.8.0 release, where AUR's own maintenance
outage caused these two jobs to be skipped).

Fixed `build-windows`/`publish-chocolatey` still being skipped on a manual
`workflow_dispatch` recovery run even when their own `if` condition was
true. GitHub Actions auto-skips a job when *any* of its `needs` jobs was
skipped, overriding a custom `if` unless that condition includes
`always()` — `release` is legitimately skipped on `workflow_dispatch`
(it only runs on a merged-PR trigger), which was silently defeating the
recovery path added in the previous changeset.

### KAN-1046 Configurable Bind Addr (2026-08-04)

server: configurable bind address via --addr flag, KANBAN_ADDR env var, and server_addr config key (default 127.0.0.1:0 preserves existing ephemeral-loopback behavior)


## [0.8.0] - 2026-08-02 ([#379](https://github.com/fulsomenko/kanban/pull/379))

### KAN-1023 Extract In Memory Store Into Backend Memory Crate (2026-08-02)

Internal restructuring with no user-visible effect: the in-memory store now lives in its own `kanban-backend-memory` crate instead of inside `kanban-domain`. It becomes an ordinary backend alongside JSON, SQLite, and HTTP, so an application can choose to run with no storage backend, with one, or with a combination, rather than always inheriting an in-memory implementation from the domain layer. `kanban-domain` is now purely entities, commands, and trait definitions. All existing behaviour, on-disk formats, and command-line usage are unchanged.

### KAN-1024 Add Kanban Backend Factory Trait And Registry (2026-08-02)

Internal groundwork with no user-visible effect: backends can now be described by a factory registered against a URI scheme, rather than being named directly by the service layer. Nothing uses the registry yet, so behaviour, storage formats, and commands are unchanged. This is the seam that will later let an application decide for itself which backends exist, including pointing the CLI, TUI, or MCP server at a remote server instead of a local file.

### KAN-1025 Move Json Backend Adapter Out Of Service (2026-08-02)

Internal groundwork with no user-visible effect: the JSON backend adapter now lives in `kanban-persistence-json`, alongside the store it wraps, instead of `kanban-service`. A new `JsonBackendFactory` reports its backend name (`"json"`) and constructs a `JsonDataStore` directly from a locator. `kanban-service` still constructs the JSON backend directly; behaviour, storage formats, and commands are unchanged.

### KAN-1026 Move Sqlite Backend Adapter Out Of Service (2026-08-02)

Internal groundwork with no user-visible effect: the SQLite backend adapter now lives in `kanban-persistence-sqlite`, alongside the store it wraps, instead of `kanban-service`. The `KanbanBackendFactory` trait's `scheme()` method is renamed to `name()` to match the registry's dispatch-by-backend-name semantics. `kanban-service` still constructs the SQLite backend directly; behaviour, storage formats, and commands are unchanged.

### KAN-1029 Local Persistence Capability Accessor (2026-08-02)

Internal groundwork with no user-visible effect: `KanbanBackend::persistence_metadata()` is
replaced by a `local_persistence()` capability accessor returning `Option<&dyn
LocalPersistence>`, mirroring the existing `remote_writes()` pattern. Only the JSON and SQLite
backends implement `LocalPersistence`; the in-memory and HTTP backends simply have no
capability to return, instead of being forced to answer a question they cannot meaningfully
answer. The TUI's F12 diagnostics panel still shows the writer stamp exactly as before;
behaviour, storage formats, and commands are unchanged.
Completes the KAN-1021 epic.

### KAN-1032 Add Locator Dispatch To Backend Registry (2026-08-02)

Internal groundwork with no user-visible effect: `KanbanBackendFactory` gains a `matches_locator` method (default: never matches by content) and `KanbanBackendRegistry` gains `for_locator`, which reads up to the first 32 bytes of a locator and asks each registered factory in registration order whether it should handle it. This mirrors the existing `StoreRegistry::detect_backend` dispatch pattern one layer down. `SqliteBackendFactory` now matches SQLite magic bytes or a `.sqlite`/`.sqlite3`/`.db` extension on a new file; `JsonBackendFactory` is the catch-all. Nothing calls `for_locator` yet, so behaviour, storage formats, and commands are unchanged.

### KAN-1033 Registry Based Backend Dispatch (2026-08-02)

**BREAKING:** `McpServer::register_backend` and `CliApp::register_backend` now take two
arguments, `(Box<dyn StoreFactory>, Box<dyn KanbanBackendFactory>)`, instead of one. A
backend registered through the old single-argument signature could pass `has_backends()`
while still being unreachable from `make_backend`, since only the store-level registry was
populated. The new signature makes that failure mode structurally impossible: registering a
backend now always wires both dispatch paths together. Both types also gain a `backends()`
accessor mirroring the existing `registry()`.
Otherwise this is internal groundwork with no other user-visible effect: `StoreManager`
now dispatches `make_backend` purely through an injected `KanbanBackendRegistry` instead of
consulting `#[cfg(feature = ...)]` blocks internally, and each application (`kanban-cli`,
`kanban-mcp`, `kanban-tui`, `kanban-server`) assembles its own pair of registries rather than
asking `kanban-service` for a pre-populated one. Storage formats, commands, and CLI/MCP/TUI
behavior are unchanged.

### KAN-1034 Drop Json Feature From Kanban Service (2026-08-02)

Removes the `json` feature from `kanban-service`. `sqlite` is now the crate's
only optional persistence feature; `kanban-persistence-json` and
`kanban-backend-memory` moved from optional production dependencies to
unconditional dev-dependencies.
This is internal groundwork with no user-visible behavior change:
`kanban-service`'s production surface no longer depends on the JSON
persistence crate directly. `kanban-cli` and `kanban-mcp` already gate their
own `kanban-persistence-json` dependency independently, so nothing changes
for consumers of those binaries. Storage formats, commands, and CLI/MCP/TUI
behavior are unchanged.
Completes the KAN-1027 split (final child, after KAN-1032 and KAN-1033).

### KAN-675 Add Nixpkgs Stable Badge To Readme And Switch Web Nix Install To Stable (2026-08-02)

kanban is now packaged in nixpkgs 26.05 stable. The README gains a dedicated
"nixpkgs stable" version badge alongside the existing unstable one, so you can
see the latest version available on each channel at a glance. The project
website's install instructions now point at the stable channel, installing with
`nix run nixpkgs#kanban` instead of the unstable flake reference.

### KAN-712 Add Api Module To Kanban Service (2026-08-02)

Internal infrastructure change with no user-visible behaviour difference. Adds the `api` module to kanban-service (`kanban_service::api`) holding the shared HTTP wire types for the upcoming collaborative backend: ApiError (the HTTP error envelope) and ChangeEventFrame (the SSE frame carrying writer identity, correlation ID, and timestamp). These form the contract between the server and all clients. They live as a module in kanban-service rather than a standalone crate so the server and every KanbanBackend transport share one definition without a separate crate boundary.

### KAN-713 Board Column Api Dto Surface (2026-08-02)

Added the v1 HTTP API foundation and the full board/column DTO surface to the kanban-service api module (`kanban_service::api`).
Foundation: a `Patch<T>` wire type implementing JSON Merge Patch (RFC 7386) for PATCH bodies (absent = no change, `null` = clear, value = set), a paginated list envelope (`Page<T>`, `PageParams`), five new machine-readable `ErrorCode` variants (`BATCH_RESOLUTION_FAILED`, `CYCLE_DETECTED`, `SELF_REFERENCE`, `EDGE_NOT_FOUND`, `DUPLICATE_EDGE`) with a `KanbanError → ApiError`/HTTP-status mapping, and wire-enum mirrors (`SortFieldDto`, `SortOrderDto`, `TaskListViewDto`) that serialize as snake_case and decouple the HTTP contract from the domain enums.
Board/column: create (`CreateBoardRequest`/`CreateColumnRequest`), PATCH (`UpdateBoardRequest`/`UpdateColumnRequest`, now merge-patch), PUT full-replace (`ReplaceBoardRequest`/`ReplaceColumnRequest`), read responses (`BoardResponse`/`ColumnResponse`), and `ReorderColumnRequest`. Request types convert to the domain `BoardUpdate`/`ColumnUpdate` via exhaustive `From`/`TryFrom` conversions that exclude server-managed fields and validate at the boundary (e.g. non-negative `wip_limit`/`position`). `BoardResponse` omits internal allocation state (counters and sprint-name pools). These are wire types only; routing and handlers come with the server crate.

### KAN-728 Define Client Id Newtype (2026-08-02)

Added a `ClientId` newtype to `kanban-core`. This is an internal infrastructure type with no user-visible behaviour change. It provides typed identity for connected clients and will be used by the upcoming HTTP collaborative backend to attribute mutations in the audit log and real-time event stream.

### KAN-729 Wrap Commands In Commandbatch With Provenance (2026-08-02)

Internal infrastructure change with no user-visible behaviour difference. Every command batch executed by the tool now carries a correlation ID, a session ID, and app-surface attribution (which app issued it) through the audit log. Client identity is populated when commands are routed through the upcoming HTTP collaborative backend; locally it is left unset. This prepares the persistence layer for multi-client attribution in the command log and real-time event stream.

### KAN-732 Add Health Status And Health Checker (2026-08-02)

Added a `HealthStatus` enum and `HealthChecker` trait to `kanban-core`, and an optional `health_checker()` hook on the `KanbanBackend` trait. This is an internal infrastructure addition with no user-visible behaviour change. It will be used by the upcoming HTTP collaborative backend to power the `GET /health` endpoint, letting the server report whether its underlying storage backend is reachable and healthy.

### KAN-742 Add Kanban Api Server Http Backend Crate Stubs (2026-08-02)

Added three new crate stubs to the workspace -- `kanban-api`, `kanban-server`, and `kanban-http-backend` -- and registered the shared HTTP dependencies (`axum`, `reqwest`, `tower`, `tower-http`, `tokio-tungstenite`, `prometheus`) in the workspace manifest. These are empty scaffolds only; no features are available yet. This prepares the workspace for the HTTP collaborative backend implementation (KAN-684).

### KAN-752 Drop Tokio Tungstenite From Http Backend (2026-08-02)

Dropped the `tokio-tungstenite` dependency from `kanban-http-backend`. The collaborative transport is server-sent events (SSE), not WebSocket, so the dependency was unused.

### KAN-753 Remove The Empty Kanban Http Backend Stub Crate (2026-08-02)

Removed the empty `kanban-http-backend` stub crate (added by KAN-742) from the workspace. Per the sprint-19 decision, the HTTP KanbanBackend implementation will live as a module inside kanban-service (`kanban_service::http_backend`) alongside the JSON and SQLite backends, rather than as a standalone crate, so the placeholder crate is no longer needed. No behaviour change: the crate contained no code.

### KAN-755 Move Aur Packaging Into Packaging Dir (2026-08-02)

Repository housekeeping with no user-visible behaviour change. The AUR package sources (`PKGBUILD`, `.SRCINFO`) moved from the top-level `aur/` directory into `packaging/aur/`, making them a sibling of the existing `packaging/chocolatey/` sources. The release workflows were updated to the new path, and `packaging/` now carries an index README plus a per-package README for the AUR sources.

### KAN-762 Decompose Oversized Modules (2026-08-02)

Internal code-quality refactor with no user-visible behaviour change. Six of the largest modules in the codebase were broken up from single multi-thousand-line files into focused, single-responsibility submodules: the terminal UI application loop, the SQLite storage backend, the MCP server, the service-layer context, the in-memory store, and the card command set. All public interfaces, commands, and runtime behaviour are unchanged; this is purely a maintainability and readability improvement that makes the code easier to navigate and extend. Nothing to do as a user.

### KAN-769 Factory Rerun (2026-08-02)

Introduces a versioned v1 API DTO surface and a unified entity-construction factory across all four core entities (boards, columns, cards, sprints).
New capabilities:
- A versioned wire DTO layer (`kanban_service::api::v1`) with create, update, replace, and response types for every entity, decoupled from the internal domain model. Update requests follow JSON Merge Patch semantics (a field that is absent means no change, null means clear, a value means set); replace requests are true full replacements.
- Client-supplied IDs on create. You may now provide an id when creating an entity (enabling idempotent creation); a collision returns a conflict (ALREADY_EXISTS, HTTP 409 at the wire) instead of silently overwriting existing data.
- Every entity is now built through a single construction path: one funnel for brand-new entities and one for loading existing ones, with identity and timestamps supplied by the caller rather than generated deep inside the domain. Creation is now deterministic.
Behaviour changes to be aware of:
- The CLI `--json` output for entities is now projected through the v1 response types. Wire field names are snake_case and internal bookkeeping fields (per-board counters, sprint name-pool indices) are no longer exposed. Scripts that parse the CLI JSON output should expect the snake_case, counter-free shape.
- The MCP server now exposes the shared v1 create fields rather than its own per-tool create schemas, so the create inputs are identical across the MCP and HTTP surfaces.
- These wire-shape changes ship as a `minor` bump on purpose: pre-1.0, the CLI `--json` output and the MCP request shapes are not yet covered by semantic versioning. Treat them as evolving until the v1 API stabilises.
Reliability and internals:
- Persistence (both the JSON and SQLite backends) now round-trips every entity through a dedicated record type, so a field can no longer be silently dropped when saving or loading. On-disk and database formats are unchanged, so no data migration is required.
- Loading a board or column with a blank name (possible in older data) no longer fails. The blank name is migrated to "Untitled" on load and persisted on the next save; creating a new board or column with a blank name is still rejected.
- A compile-time lock keeps the DTO, persistence, and domain representations in sync: the boundary types are free of defaults and rest-patterns and every conversion is exhaustive, enforced by a CI guard, so adding a field fails the build until every layer handles it.

### KAN-822 Board Delete From The Tui (2026-08-02)

Added the ability to delete a board (project) directly from the TUI. Until now the only way to remove a board was the `kanban board delete` CLI command; there was no keybinding in the interface. Press `d` on the boards panel to delete the selected board, with a confirmation dialog that shows what will be removed (columns, tasks, archived tasks, and sprints) for a non-empty board, or a lighter prompt for an empty one. Deletion reuses the existing undoable cascade, so removing a board and everything in it can be undone with `u`, and the confirmation can be dismissed with `q`, `n`, or `Esc`.

### KAN-828 Shared Archival Abstraction (2026-08-02)

Internal foundation with no user-visible behaviour change. Adds a bounded shared archival abstraction to the domain layer: an `ArchiveMetadata` envelope and a thin `ArchivedEntity` trait (stable id + metadata), implemented first by `ArchivedCard`. Also adds a `KanbanError::unsupported` affordance (a `DomainError::Unsupported` variant) that later slices use as the default body for backend methods not yet implemented, so trait extensions compile cleanly. This is the groundwork the archived-cards retrofit and board archival build on; nothing changes for users yet.

### KAN-829 Archivedcard First Class Board Id (2026-08-02)

Internal domain change with no user-visible behaviour yet. `ArchivedCard` now carries its own `board_id` as a first-class field (D2) so board scoping can become a direct lookup rather than loading every column and post-filtering; the board-scoped query that uses it lands in a later slice. The archive command captures the board from the card's column best-effort, tolerating a dangling column by recording a nil board id rather than failing the archive. The field is additive with `#[serde(default)]`, so existing snapshots still load (nil until the persistence migration backfills a correct board id in a later slice); a nil board id is omitted from archived-card list output rather than surfaced as a zero UUID.

### KAN-830 Board Scoped Archived Card Query (2026-08-02)

Internal domain change with no user-visible behaviour. Adds an additive `DataStore::list_archived_cards_by_board` method (a functional default filtering the archived list by the `board_id` field first-class on `ArchivedCard`, with an in-memory override) that SQL backends will override with a single `WHERE board_id = ?` query once the persistence `board_id` column and its backfill land. Nothing consumes the method yet: the consumer-facing switch (repointing board-scoped archived listing and relaxing the column-delete guard) is deferred to land together with that backfill, so no query changes behaviour until `board_id` is actually populated. Also routes the archived-card map key through `ArchivedEntity::entity_id()` (no behaviour change).

### KAN-831 Json Board Id Backfill (2026-08-02)

Internal persistence change with no user-visible behaviour. The JSON backend
gains a V7->V8 format migration that backfills `board_id` onto historical
`archived_cards` entries that predate the first-class field, reconstructing the
value from each entry's `original_column_id` -> column -> board mapping. An
archived card whose original column no longer resolves keeps a nil board id
(unrecoverable, tolerated under the first-class model rather than failing the
load). The migration also defensively drops any live `cards` entry that shadows
an archived card by id, hardening the "archived cards are a discrete peer
collection" invariant. A `.v7.backup` is written before the destructive step
and removed on success, matching the existing chain policy. The board-scoping
consumer that reads the backfilled field is deferred to a later slice.

### KAN-832 Sqlite Board Id Column (2026-08-02)

Internal persistence change with no user-visible behaviour. The SQLite backend
schema advances 2 -> 3: `archived_cards` gains a first-class `board_id TEXT NOT
NULL` column (indexed via `idx_archived_cards_board_id`) and the 2 -> 3
migration backfills it from each row's `original_column_id` -> `columns.board_id`
mapping, falling back to a nil board id when the original column no longer
resolves (unrecoverable, tolerated rather than failing the open). The migration
runs before the schema is (re)applied, is idempotent on an already-migrated
database, and preserves archived sprint logs. The `cards.column_id -> columns(id)`
foreign key is dropped (the value stays `TEXT NOT NULL` and intact) so an
archived card survives deletion of its original column; live-card cleanup on
column delete is already explicit via the command tier, so the cascade was
redundant. Because dropping that FK also removed the database-level backstop
that rejected an orphaned live card, cross-backend store migration now enforces
live-card column integrity explicitly: an orphaned live card is repaired to the
first available column and, if none exists, the migration fails cleanly instead
of writing an orphan (archived cards remain exempt, keeping their historical
column). `list_archived_cards_by_board` now overrides with a direct `WHERE
board_id = ?` query, and the archived-card exclusion filters switch to `NOT
EXISTS`. The board-scoping consumer that reads the backfilled field is deferred
to a later slice.

### KAN-833 Board Scoped Archived Queries (2026-08-02)

Board-scoped archived-card listing now reads the first-class `board_id` field
instead of inferring the board from each archived card's (possibly stale)
original column, so an archived card whose original column was later deleted
still appears in its board's archived list. `DeleteColumn` no longer blocks on
archived cards: an archived card's `original_column_id` is historical, not a
live foreign key, so a column that holds only archived cards can be deleted. The
board-delete cascade now gathers archived cards by `board_id` and removes both
their records and their dependency-graph edges via a new `DeleteArchivedCards`
cascade command, closing an orphan leak that occurred when a card's original
column had been deleted after archival. Importing a board now backfills
`board_id` on archived cards that predate the first-class field (reconstructing
it from the archived card's original column), so a legacy export's archived
cards remain visible in board-scoped listing and are not leaked on board delete.
The board-delete cascade also no longer short-circuits a board that has sprints
but no columns or archived cards, so deleting such a board removes its sprints
and undo restores them. The now-unused `DeleteArchivedCardsByColumns` cascade
command and the `list_archived_cards_by_columns` store method have been removed.

### KAN-834 Archived Board (2026-08-02)

Internal foundation for board archiving (no user-facing change): boards can now be represented as first-class archived records via the shared archival abstraction (`ArchivedBoard = Archived<Board>`), and snapshots gain a discrete `archived_boards` collection alongside `archived_cards`. Older data without it loads unchanged. Commands, persistence, and UI for board archiving arrive in later slices.

### KAN-835 Board Archive Restore Domain Commands (2026-08-02)

Internal domain layer for board archiving (no user-facing change yet): a board can now be archived and restored as a discrete first-class record. Archiving moves the board head out of the live set into a separate archived collection while its columns, cards, and sprints stay in place; restore moves it back losslessly, and both operations undo symmetrically. The service wiring, persistence, and UI arrive in later slices.

### KAN-836 Board Archive Service Wiring (2026-08-02)

Board archiving is now usable through the service layer (no surface UI yet): a board can be archived, restored, and its archived records listed, all undoable. Permanent deletion works on a board whether it is live or archived, so applications can offer a safe archive-then-delete flow. Undoing a permanent delete restores the board to the state it was deleted from (archived boards come back archived), along with its columns, cards, and sprints.

### KAN-837 Json Archived Boards (2026-08-02)

The JSON file backend now supports archived boards: archiving a board persists it to the on-disk file and it reloads correctly, with the board's columns and cards kept in place. Older JSON files that predate this feature load unchanged. No file-format migration is needed.

### KAN-838 Sqlite Board Archival (2026-08-02)

Board archiving now works on the SQLite backend. Archiving a board persists it as archived, keeps its columns and cards in place, and reloads correctly; restore and permanent-delete (with undo) all behave the same as on the other backends. The database schema version is raised so an older version of the app safely refuses to open a database that uses this feature instead of misreading it; upgrading writes a one-time backup first.

### KAN-842 Hide Archived Board Descendants (2026-08-02)

Archiving a board now hides its columns, cards, and sprints from every live cross-board view (card lists, search, filters, and the TUI displays), instead of leaving them visible as if the board were still active. Restoring the board brings them back. Save/export/import still see the full contents so nothing is lost while a board is archived.

### KAN-843 Archived Card Response Dto (2026-08-02)

The CLI `card list --archived` output and the MCP `list_archived_cards` tool now serialize a stable v1 `ArchivedCardResponse` DTO instead of the internal domain summary. The archived-card JSON now nests the richer card projection (carrying `description` and `card_number`, hiding internal `sprint_logs`) and surfaces the archived card's `board_id` as a first-class field, matching the v1 DTO direction used elsewhere. An exhaustive mapping means a future `ArchivedCard` field must be deliberately represented (or omitted) in the DTO.

### KAN-845 Sqlite Durable Pre Migration Backup (2026-08-02)

The SQLite backend now writes a durable, transactionally-consistent backup
of the database (`<path>.v<from_version>.backup`, via `VACUUM INTO`) before
running an irreversible schema upgrade, so a user can roll back to the
previous binary version and recover their pre-upgrade data. The backup is
written atomically (to a scratch file, then renamed into place) so a crash
or disk-full mid-copy can never leave a truncated file mistaken for a valid
backup, and it is skipped if a backup for that source version already
exists. The naming convention matches the JSON backend's `.v{N}.backup`
scheme, though unlike the JSON backend's per-step backup it is kept
indefinitely rather than removed on success, since it exists to support
rollback across a binary downgrade rather than just crash recovery within
a single migration step.

### KAN-848 Deterministic Entity Ordering (2026-08-02)

Board, column, and card lists now have a deterministic, stable order. Entities that share the same `position` (for example legacy boards that predate the `position` field and default to `0`) previously fell back to hash-map iteration order, so the projects list and other views could reshuffle on every launch. Ordering now breaks ties by creation time and then by id, giving a total order that is stable across runs. A single shared helper owns this ordering policy so every read path stays consistent.

### KAN-849 Set Priority With P From List (2026-08-02)

Pressing `p` in the task list now sets the highlighted card's priority, matching the on-screen hint. The key was previously wired to the wrong action and did nothing, so priority could only be changed from the card editor. The single-card `p` binding mirrors the existing bulk priority flow and is scoped to the cards panel.

### KAN-850 Declutter Footer Panel Hints (2026-08-02)

The footer shortcut bar no longer lists the `panel N` focus bindings, which crowded out more useful hints (worst on the edit-task screen, which defines five of them). Panel numbers still appear as `[1]` and `[2]` in the panel titles, the number keys still switch panels, and the `?` help overlay still lists them, so nothing about panel switching is lost.

### KAN-855 Generic Archival Abstraction (2026-08-02)

Internal refactor (no user-facing change): archival is now a single reusable abstraction. Archived records are modeled generically as an entity plus its shared archive metadata and an entity-specific restore context, so archiving any entity is a matter of implementing one small trait rather than hand-rolling a bespoke type. Archived cards move onto this abstraction; already-saved archived-card data keeps loading unchanged.

### KAN-856 Json V7 Migration Test (2026-08-02)

Internal test coverage (no user-facing change): adds an end-to-end regression test that a legacy JSON file (format V7) migrates forward correctly and coexists with board archiving — archived cards keep their data with the board reference backfilled, the archived-boards collection defaults to empty, and archiving a board works on the migrated file.

### KAN-857 Json V9 Format Bump (2026-08-02)

The JSON save format is now version 9, marking files as archived-board-capable. An older version of the app that predates board archiving will cleanly refuse to open a version-9 file instead of loading it and silently discarding archived boards on its next save. Existing files upgrade automatically on open, writing a one-time backup first.

### KAN-860 Sqlite Snapshot Archived Boards (2026-08-02)

Fixes data loss where exporting or snapshotting a SQLite database silently dropped every archived board. Archived boards are now included in a SQLite snapshot and restored on import, so exporting a SQLite board to JSON (or copying between backends) preserves them.

### KAN-864 Unified Reference Marker Archival (2026-08-02)

Archived cards and boards are now fully functional everywhere. An archived
entity is just its ordinary card or board plus a marker, so you can view,
browse, edit, and restore archived items exactly like live ones. The
live/archived distinction is now a filter at each surface rather than a
separate, limited mode.
- CLI: `card list` and `board list` gain `--archived` (archived only) and
  `--include-archived` (live and archived together), plus `board archive`,
  `board restore`, and `board delete-archived` commands.
- MCP: `list_cards` and `list_boards` take an `archived` filter (`exclude`,
  `only`, `include`), and there are board archive, restore, and delete-archived
  tools. The separate `list_archived_cards` tool has been removed; use
  `list_cards` with `archived: "only"` instead.
- TUI: an archived boards view you can open into and browse like any live board,
  drilling into its columns and cards, with archive, restore, and
  permanent-delete affordances.
Under the hood the archival model was unified onto a single reference marker
(the entity stays live and a marker records that it is archived), which removes
the old separate archived collections and their drift. JSON files upgrade
automatically from format V9 to V10 on first open, lifting embedded archived
entities into references and writing a `.v9.backup` first; SQLite needs no
migration. The change is backward compatible.

### KAN-912 Remove Unneeded License Txt Verification Txt From Chocolatey Package (2026-08-02)

Repository housekeeping with no user-visible behaviour change. The Chocolatey package source (`packaging/chocolatey/tools/`) no longer ships `LICENSE.txt` or `VERIFICATION.txt` — Chocolatey moderation flagged both as unnecessary for a download-only package with no embedded binary payload, since `chocolateyinstall.ps1` already fetches the release ZIP with an inline SHA256 checksum. The release workflow and the packaging README were updated to match.

### KAN-939 Point Chocolatey Projecturl At Kanban Rs (2026-08-02)

Repository housekeeping with no user-visible behaviour change. The Chocolatey package's "Software Site" link on chocolatey.org now points at the project's dedicated website, https://kanban.rs, instead of the GitHub repo. The "Source" link is unaffected and still points at GitHub.

### KAN-946 Board List Sort (2026-08-02)

The board list is now sortable. You can order boards by position, name,
creation time, or archival recency, and persist a default so every surface
respects it.
- CLI: `kanban board list --sort <field> --order <dir>` sorts a single listing
  (`field` is one of `position`, `name`, `created_at`, `archived_at`; `dir` is
  `asc` or `desc`). `kanban board set-sort --sort <field> --order <dir>`
  persists a default in the app config; later `board list` calls without an
  explicit sort/order use it.
- MCP: `list_boards` gains `sort` and `order` parameters, and a new
  `set_board_sort` tool persists the default.
- TUI: the projects panel gets a sort field picker (`o`) and an order toggle
  (`s`) that work for both the live and archived board views, and the choice is
  persisted across sessions.
The archived-boards view defaults to recency (most recently archived first)
rather than position.

### KAN-958 Archived Board Drill In Parity (2026-08-02)

Fixed the TUI archived-board drill-in so it behaves exactly like a live board.
After opening an archived board's card list, `Esc` (or `q`) now backs out to the
archived-boards list instead of leaving you stranded, and card actions such as
archive (`d`), set priority (`p`), open detail, and move now work on an archived
board's cards, matching a live board. Previously the drill-in used a
boards-list-only key dispatch that silently dropped both the back-out and every
card key, even though the help overlay advertised them.

### KAN-961 Edge Revival Partial Restore (2026-08-02)

Fixed a dependency-graph integrity bug: restoring one of two archived cards that
shared a dependency edge (spawns/blocks/relates) revived the edge even though the
other card was still archived, leaving an active dependency pointing at a hidden
card. Restoring a card now only revives edges whose other endpoint is also live,
matching the invariant already enforced when an edge is created.

### KAN-962 Get Stamps Archived At (2026-08-02)

Fixed single-entity reads returning archived entities as if they were live.
`card get` and `board get` (CLI and MCP, by UUID or identifier) now stamp the
archival marker's `archived_at`, so an archived card or board is clearly marked
instead of being indistinguishable from a live one. This matches what
`card list --archived` already did and keeps the get and list views consistent.

### Other Changes (2026-08-02)

Internal maintenance with no user-visible effect: bumps the `rust-overlay` flake input so `nix develop` resolves stable Rust 1.97.1 instead of 1.93.1 (needed by an in-flight branch depending on a crate with a newer MSRV). The newer clippy this pulls in flags a handful of pre-existing patterns (`manual_checked_ops`, `unnecessary_sort_by`, `collapsible_match`) across `kanban-core`, `kanban-domain`, `kanban-backend-memory`, and `kanban-tui`; all are fixed mechanically with no behavior change.

Correct the CLAUDE.md architecture reference: the dependency graph now shows the JSON and SQLite persistence crates depending on kanban-backend and kanban-backend-memory (they currently host their KanbanBackend adapters), both crate descriptions note that adapter placement, and the JSON envelope version is updated from V10 to the current V11.

Add architecture READMEs (root + one per crate) with dependency diagrams reflecting the post-KAN-1027 workspace graph.

`kanban-service`: `import_board_impl` now runs transactionally and appends an
audit-log entry, matching every other mutation's guarantee. Previously a
successful board import left no audit-log record and had no rollback
guarantee on partial failure. Import still clears undo history afterward
(unchanged) — it remains intentionally not undoable via the normal undo stack.

Documentation fix for contributors: `CONTRIBUTING.md` documented a PR title format (`<branch-name>`) that does not match the convention actually used in this repository, and a commit message format missing the crate scope. Both now reflect real practice.

Fixes a `kanban-server` build break introduced by two independently-developed changes landing back to back: the flat-route integration tests (`tests/flat_routes.rs`) still referenced a test helper module that had been relocated in a parallel change, so `kanban-server` failed to compile with the `test-helpers` feature enabled. No functional change — the test file now imports from the correct location.

- docs: correct PR title and commit message formats in CONTRIBUTING

`kanban-server`: fixes a write-path scoping hole across the card, column, and
sprint create-or-replace handlers. Each honours a client-supplied id for
idempotent create, but only the column PUT handler already guarded against
that id belonging to a different parent. A `PUT`/`POST` targeting an id that
already exists under a *different* column/board now returns 404 instead of
silently relocating a card or column, or silently editing a sprint that
belongs to a different board.

### KAN-1000 Fix Server Version And Help Flag Crash (2026-08-02)

`kanban-server -V`/`--version`/`--help` no longer crash. The binary previously had no argument parsing at all, so any flag was ignored and it tried to open its data file before doing anything else — now these flags print immediately and exit without touching any file.

### KAN-1002 Server Reload On External File Change (2026-08-02)

Internal groundwork for the upcoming HTTP API (no user-facing change, `kanban-server` is not yet released for general use). `kanban-server`, when backed by the JSON store, now detects and reloads when the underlying file is changed by another process (the TUI, CLI, or MCP server) — previously it only ever read the file once at startup and could go stale until restarted.
Also fixes two bugs in the shared `FileWatcher` component (also used by the TUI): starting a watch on a locator whose file doesn't exist yet no longer fails, and starting a watch now waits until the OS-level watch is actually armed before returning, closing a race where a write landing immediately after startup could be missed.

### KAN-1004 Persist Board And Column Writes To Disk (2026-08-02)

Internal groundwork for the upcoming HTTP API (no user-facing change, `kanban-server` is not yet released for general use). Fixes a critical data-loss bug: `kanban-server`, when backed by the JSON store, never wrote any board or column changes to disk — every mutation only ever existed in memory and was lost the moment the process exited, restarted, or crashed. Every write route now durably persists the change before reporting success back to the client.

### KAN-1005 Align Server Data File Resolution With Cli And Mcp (2026-08-02)

Internal groundwork for the upcoming HTTP API (no user-facing change, `kanban-server` is not yet released for general use). `kanban-server` now resolves its data file the same way `kanban-cli` and `kanban-mcp` already do: it reads the shared config file (`~/.config/kanban/config.toml`, or `KANBAN_CONFIG` override), falling back to the same default filename (`boards.json`) instead of a `kanban-server`-specific one. `KANBAN_FILE` still overrides everything, same as before.
Also improves the error message when the data file can't be opened or parsed: it now names the exact file path that failed, and shows a clean message instead of a raw internal error representation.

### KAN-1006 Detect Own File Writes By Content (2026-08-02)

Fixed an intermittent test failure and closed a related edge case in how the TUI detects file changes made by other processes. Own writes are now identified by comparing a stamped identifier in the saved file against the running instance, rather than guessing from how many filesystem events arrived in a short window — a guess that could occasionally be wrong under heavy load, causing the app to briefly (and incorrectly) treat its own save as an external change.

### KAN-1010 Remote Writes Capability Hook (2026-08-02)

Internal groundwork for the upcoming HTTP collaborative backend: `kanban-service` gained a `RemoteWrites` capability hook that lets a future backend delegate board/column/card create/update/delete directly to a remote server instead of applying them locally. This release has no user-visible effect — no backend uses the hook yet, and every existing local backend (JSON, SQLite, in-memory) behaves exactly as before.

### KAN-1011 Flat Columns And Cards Routes (2026-08-02)

`kanban-server` now exposes flat, non-board-scoped routes for columns and cards: `GET/PATCH/DELETE /v1/columns/{id}` and `GET/PATCH/DELETE /v1/cards/{id}`. These behave identically to the existing board-scoped routes (`/v1/boards/{board_id}/columns/{id}`, `/v1/boards/{board_id}/cards/{id}`) but don't require the caller to know which board owns the entity up front. The existing board-scoped routes are unchanged and continue to work exactly as before.

### KAN-1018 Positional Data File Argument (2026-08-02)

`kanban-server` now accepts the data file path as a positional argument (`kanban-server <path>`), matching `kanban-cli` and `kanban-mcp`. Previously it only read the `KANBAN_FILE` environment variable, falling back to the config file's `storage_location`. Precedence is unchanged for existing setups: an explicit positional argument now wins over `KANBAN_FILE`, which still wins over the config-file default.

### KAN-1020 Extract Backend And Api Crates (2026-08-02)

Internal restructuring with no user-visible effect: the backend abstraction (`KanbanBackend`, `RemoteWrites`) and the HTTP wire types now live in their own `kanban-backend` and `kanban-api` crates instead of inside `kanban-service`. This lets storage and transport implementations be plugged in independently of the service layer, and is groundwork for connecting the CLI, TUI, and MCP server to a remote `kanban-server`. All existing behaviour, on-disk formats, and APIs are unchanged.

### KAN-1028 Relocate Command Tests To Integration Tests (2026-08-02)

Internal test reorganisation with no user-visible effect: `kanban-domain`'s command tests move from inline unit-test modules into integration tests. A test that needs a concrete storage implementation to run is an integration test, so this puts them where they belong, and it lets the in-memory store be extracted into its own crate later. Behaviour is unchanged. Six tests that exercised private validation helpers directly were removed as duplicates of existing tests covering the same scenarios through the public command API, and two scenarios that were only covered by such a test are now covered through the public API instead.

### KAN-683 Chocolatey Install Instructions (2026-08-02)

`kanban` is now available on Windows via Chocolatey. Install with:
```powershell
choco install kanban
```
This installs both the `kanban` TUI/CLI and the `kanban-mcp` Model Context
Protocol server binary. The package is published to the Chocolatey Community
Repository under the id `kanban`.

### KAN-689 Scaffold Kanban Server With Health Endpoint (2026-08-02)

Internal groundwork for the upcoming HTTP API (no user-facing change). The
`kanban-server` binary now actually starts and serves a `/health` endpoint;
previously it was an empty stub that did nothing. This lays the foundation
that the rest of the HTTP API's routes will attach to in follow-up releases.

### KAN-696 Sse Live Change Stream (2026-08-02)

`kanban-server` now exposes a live change stream: `GET /v1/events` is a
Server-Sent Events (SSE) endpoint that pushes a small notification to every
connected client whenever any client successfully creates, updates, or
deletes something on the server.
This lets multiple clients stay in sync without polling — open the stream
once and receive a notification the moment something changes elsewhere, with
periodic keep-alive pings so the connection survives idle periods and
proxies. This is server-side plumbing for real-time collaboration; client
support for consuming this stream lands in a future release.

### KAN-697 Scaffold Kanban Backend Http Crate (2026-08-02)

Internal groundwork for the upcoming HTTP collaborative backend: a new `kanban-backend-http` crate now exists, scaffolding `HttpBackend` (a `KanbanBackend` implementation that will eventually talk to a remote `kanban-server` over HTTP). This release has no user-visible effect — the crate isn't wired into any consumer yet, and every read/write method is an explicit stub returning "not supported." `kanban-service` itself gained no new dependencies from this work.

### KAN-703 Test Server Library Module (2026-08-02)

Internal test infrastructure change only, no user-visible effect: `kanban-server`'s in-process test harness (`TestServer`, used to spin up a real server over a real socket for integration tests) moved from a test-only file into a `test-helpers`-feature-gated library module, so other crates in the workspace can reuse it in their own tests. Not included in the production `kanban-server` binary.

### KAN-716 Board Read Routes (2026-08-02)

Internal groundwork for the upcoming HTTP API (no user-facing change). Adds
the first two live routes in `kanban-server`: listing boards and fetching a
single board by id. This is the template every other entity's routes will
follow.

### KAN-717 Board Write Routes (2026-08-02)

Internal groundwork for the upcoming HTTP API (no user-facing change).
`kanban-server` can now create, replace, update, and delete boards over HTTP
(`POST`/`PUT`/`PATCH`/`DELETE /v1/boards`), not just read them. This is the
first entity to get a complete CRUD surface, establishing the pattern the
remaining entities (columns, cards, sprints) will follow.

### KAN-718 Column Read Routes (2026-08-02)

Internal groundwork for the upcoming HTTP API (no user-facing change). Adds
`kanban-server` routes for listing a board's columns and fetching one by id.
Second entity to get its read surface, following the same pattern boards
established.

### KAN-719 Column Write Routes And Reorder (2026-08-02)

Internal groundwork for the upcoming HTTP API (no user-facing change, `kanban-server` is not yet released for general use). Adds column write routes to `kanban-server`: `POST`/`PUT`/`PATCH`/`DELETE` and a dedicated reorder endpoint under `/v1/boards/{board_id}/columns`. `PUT` is a true full replace — it can move a column's position, not just rename it. Every write route now verifies the target column actually belongs to the board named in the URL, matching the read routes.

### KAN-720 Card Read Routes (2026-08-02)

`kanban-server` now exposes read routes for cards:
- `GET /v1/boards/{board_id}/cards` — list a board's cards, optionally filtered
  by `column_id`, `sprint_id`, and a new `archived` query parameter
  (`live_only` [default], `archived_only`, or `include`). An unknown
  `board_id` returns an empty array rather than an error, matching the
  existing board/column list endpoints.
- `GET /v1/boards/{board_id}/cards/{id}` — fetch a single card. Returns 404 if
  the card doesn't exist or belongs to a different board than the one in the
  path.
Cards returned with `archived=include` or `archived=archived_only` carry a
stamped `archived_at` timestamp so clients can distinguish archived cards from
live ones without a separate lookup.

### KAN-721 Card Write Routes (2026-08-02)

`kanban-server` now supports creating, replacing, updating, and deleting cards
over HTTP:
- `POST /v1/columns/{column_id}/cards` — create a card in the given column.
- `PUT /v1/columns/{column_id}/cards/{id}` — idempotent create-or-replace for
  a card at a client-supplied id.
- `PATCH /v1/boards/{board_id}/cards/{id}` — partial update (JSON Merge
  Patch). Moving a card to a different column enforces that column's WIP
  limit, returning a 409 if it's full.
- `DELETE /v1/boards/{board_id}/cards/{id}` — delete a card.
Every mutation is durably persisted before the response is returned, and
broadcasts a change event to connected clients. A request for a card that
doesn't exist, or that belongs to a different board than the one in the URL,
returns 404.

### KAN-743 Map Errors To Http Responses (2026-08-02)

Internal groundwork for the upcoming HTTP API (no user-facing change). Errors
raised inside `kanban-server` now consistently convert to the right HTTP
status code and a flat JSON error body, instead of each future route having
to map that itself. This is the last piece the API's routes need before they
can start landing.

### KAN-963 Durable Card Board Id (2026-08-02)

Fixed a data-integrity bug where an archived card could permanently lose its
board association, making it invisible to that board's archived-cards list
and unreachable by the cleanup that runs when a board is deleted. This
happened in an edge case: archiving a card, then deleting its now-empty
column (allowed since archived cards don't block column deletion), then
archiving that same card again (e.g. a retried save or an undo/redo replay) —
the second archive used to silently overwrite the card's board with "unknown"
instead of leaving the already-correct value alone.
Under the hood, every card now carries its own durable reference to its
board, kept up to date whenever a card moves to a different column (including
moving it to a column on a different board, which continues to work exactly
as before). This removes the need to look up a card's board through its
column at archive time, so the board reference can no longer go stale even
if the column is later removed.
Existing boards, cards, and databases are migrated automatically the next
time they're opened — no action needed.

### KAN-964 Deterministic Board And Column Sort Tiebreak (2026-08-02)

Board, column, and card lists in the sortable/filtered views (and the SQLite backend's raw list queries) could still reshuffle nondeterministically when two entities shared the same position, or two cards additionally shared the same creation time — a gap left over from an earlier ordering fix that covered the in-memory store but not these paths. Boards, columns, and cards now break ties by creation time and then by id everywhere position ordering happens, matching the ordering the rest of the app already guarantees, so a duplicated position (for example after archiving a board and creating a new one) no longer produces an unstable order.

### KAN-965 Archived Boards Independent Recency Default (2026-08-02)

The archived-boards view now always defaults to recency order (most recently archived first), independent of whatever sort preference is saved for the live boards list. Previously, changing the live list's default sort (for example to sort by name) also silently changed the archived view's default, since both shared the same saved preference. This is now consistent everywhere: at the service layer (MCP/CLI/API) and in the terminal UI. The archived-boards panel in the TUI is still independently sortable via its own `s`/`o` keys, but that choice is session-only and no longer bleeds into the live view's default or gets persisted.

### KAN-966 Json Migrations Atomic Write (2026-08-02)

The JSON storage backend's V1-to-V2 and V8-to-V9 format migrations now write their results via the same atomic temp-file-and-rename pattern the rest of the migration chain already used. Previously these two steps wrote the migrated file in place, so a crash or power loss during either specific write could leave the board file truncated or corrupted. They now benefit from the same crash-safety guarantee as every other step in the chain.

### KAN-967 Set Board Sort Echoes Resolved Value (2026-08-02)

The `set_board_sort` MCP tool now reports the actual sort field and order it resolved and persisted, instead of echoing back exactly what the caller sent. Previously, omitting either `sort` or `order` (to leave that dimension unchanged) made the response report `null` for the omitted half, even though a concrete value was computed and saved. The response now always reflects the real, effective sort configuration, matching how the CLI's equivalent command already behaved.

### KAN-968 Create Board Rejects Completion Column (2026-08-02)

Creating a new board no longer accepts a completion-column setting, since a
brand-new board never has any columns yet for it to point at — that field
was always silently ineffective there (accepted and stored, but with nothing
to match against) and is now rejected instead. To set which column marks a
card as complete, create the board's columns first, then set it via the
board-update API.
This applies to MCP's board-creation tool and the underlying create API; the
separate "replace an existing board" API is unaffected and can still set the
completion column, since a board being replaced may already have columns.

### KAN-970 Drilled In Archived Board Parity (2026-08-02)

Fixed the TUI so viewing and restoring archived cards works on an archived
board, matching a live board. Previously, once you drilled into an archived
board, pressing `D` to view its archived cards silently did nothing, which
also made restore (`r`) and permanent-delete (`x`) for those cards
unreachable. `e` (edit) was similarly dead in that view despite being
advertised in the footer/help, and now works exactly as it does on a live
board.
`q`/`Q` in that view now correctly back out one level to the archived-boards
list, instead of silently doing nothing. This isn't identical to a live
board, where `q`/`Q` quits the application entirely — the drilled-in archived
view uses `q`/`Q` for back-navigation instead, matching how `Esc` already
behaved there.
Also fixed two related state-leak bugs surfaced while writing this: a stray
key sequence (e.g. `g` awaiting a second `g` for "jump to top") could survive
backing out with `q` and misfire on the next keystroke; and opening search
from the archived-cards view and closing it could strand you in the live
view with a stale reference to the archived board instead of returning you
to the archived-cards view.

### KAN-971 Confirmation Dialog Footer Hints (2026-08-02)

Three confirmation dialogs — sprint-prefix collision, storage conflict resolution, and the external-file-change prompt — now show footer hints that match what the keys actually do. Previously all three borrowed a generic list-picker's hints (`j`/`k`/`Enter`), which did nothing in any of these dialogs, while their real keys went unlisted. This was most serious on the external-change dialog: `k` (keep local changes, discarding the external write) looked like harmless "navigate up" in the footer, so it was easy to press by accident and silently lose someone else's saved changes. The footer now shows the real keys with accurate, specific descriptions, and the in-app help overlay (`?`) invoked from within any of these three dialogs now performs the same action the direct keypress does, instead of a mismatched or no-op one.

### KAN-972 Drop Leaking Keys From Archived Cards View (2026-08-02)

Pressing `V`, `t`, `T`, or `1` while viewing archived tasks no longer leaks
into live state. Previously these keys fell through to the same handlers
used by the live tasks panel: `V` opened the task-list-view picker and
changed the board's display mode, `t` silently toggled the shared active-
sprint filter, `T` opened the filter-options dialog, and `1` jumped focus
out to the projects panel — all while nominally still looking at the
archived list. All four are now no-ops from the archived-cards view, and
are no longer advertised in its footer help.

### KAN-973 Sprint Detail Dead Keys Fix (2026-08-02)

The Sprint Detail screen's footer hints now match what actually happens when you press the keys. Previously `s`, `y`, and `Y` were shown as available (assign to sprint, copy branch name, copy git checkout command) but did nothing when pressed; they now work, reusing the same assign-to-sprint picker and clipboard-copy behavior already available elsewhere in the app. Conversely, `d` (archive the selected task or tasks) was fully functional but never shown in the footer, so it could be pressed by accident with no indication of what it does; it's now advertised alongside the other keys.

### KAN-974 Help Menu No Op Actions (2026-08-02)

Actions invoked through the in-app help overlay (`?`) now actually run instead of silently doing nothing for four of them: copying a card's branch name (`y`) or git checkout command (`Y`) from the card or sprint detail views, carrying over a completed sprint's tasks (`M`), and exporting all boards (`x`). These all already worked as direct keypresses; only reaching them through the help menu was broken.

### KAN-976 Unify Mcp List Tool Pagination (2026-08-02)

**Breaking change for MCP clients**: all six MCP list tools (`list_boards`, `list_columns`, `list_sprints`, `list_card_parents`, `list_card_children`, and the already-paginated `list_cards`) now consistently return the same paginated envelope shape: `{ "items": [...], "total": N, "page": N, "page_size": N, "total_pages": N }`, with `page`/`page_size` request parameters on every one of them (default: page 1, page size 50).
Previously only `list_cards` used this shape. `list_boards` returned a bare array when no page parameters were supplied and the envelope only when they were — the same tool call could return two different shapes depending on input. `list_columns`, `list_sprints`, `list_card_parents`, and `list_card_children` always returned a bare array with no way to paginate at all.
Any client that read these tools' results as a bare JSON array needs to read `.items` instead, and should use `total` to detect when a result has more entries than fit on one page.

### KAN-977 Sqlite Migration Regression Guards (2026-08-02)

Internal test coverage (no user-facing change): adds regression guards for
three SQLite behaviors that were correct but relied on fragile, previously
untested invariants — foreign-key enforcement is properly restored after the
old-format migration step that temporarily disables it, the safety backup
taken before upgrading an older database file is now verified at every
upgrade step (not just the first one), and restoring a saved snapshot is
confirmed to roll back cleanly instead of leaving the database partially
wiped if something goes wrong partway through.

### KAN-978 Canonical Column Ordering Everywhere (2026-08-02)

Hardened the board view's column ordering so it can no longer disagree with
itself in edge cases (two columns ending up sharing the same internal
position value, which can happen after deleting and recreating columns).
Column list rendering, the move-column-up/down commands, the rename/delete
column dialogs, and the board detail view now all resolve column order the
same consistent way instead of each computing it separately.

### KAN-980 Edit Card Via Help Menu Fix (2026-08-02)

Pressing `e` (edit) through the in-app Help overlay now works everywhere it
should. Previously, selecting "Edit card" from the Help menu (or pressing `?`
then jumping straight to `e`) silently did nothing in every context: the card
list, card detail (title, description, or metadata), sprint detail, and the
settings configuration editor. Pressing `e` directly, outside the Help menu,
already worked correctly in all of these places.
The two paths now share one dispatch, so editing a card through the Help
menu opens the same editor as pressing `e` directly, in every mode.

### KAN-981 Exclude Archived Cards From Counts (2026-08-02)

Card counts and lists no longer include archived cards. Sprint Detail's
"Cards Assigned" count, Board Detail's per-sprint and per-column counts,
the Carry-Over Sprint popup's card count (and the check for whether that
popup should open at all), and a completed sprint's Uncompleted task
panel could previously keep including an archived card forever, since
archiving keeps a card's sprint and column assignment intact rather than
clearing it. All of these now reflect only live cards.

### KAN-982 Live Only Children And Parents Candidates (2026-08-02)

Managing a card's children or parents (from either the tasks panel or Card
Detail) now defaults to offering only live cards as candidates. Previously
an archived card could show up in the picker as if it were a normal,
selectable relative, which wasn't particularly useful in the common case.
Managing relationships from an already-archived card (via the archived
tasks view) is unaffected: archived candidates are still fully available
there, matching how every other action on an archived card already works.

### KAN-986 Fix Board Delete Confirmation Double Count (2026-08-02)

The board delete/archive confirmation dialog's task count no longer
double-counts archived cards against the separate archived-task figure.
This was the last of a small cluster of display counts (see the previous
release's card-count fixes) that read from an internal collection without
excluding archived cards.

### KAN-987 Multi Select Column Move Position Fix (2026-08-02)

Fixed a bug where moving multiple selected cards to another column at once
(multi-select `H`/`L`) could silently place a card on top of an existing
card in the destination column instead of appending it after the others.
The moved card kept its old position from the source column rather than
getting a fresh position in the destination, so it would only avoid
colliding by coincidence. Moving several cards into the same column in one
action now gives each of them its own position, in order.

### KAN-989 Column Move Wip And Board Id Enforcement (2026-08-02)

Fixed a bug where moving cards between columns without also changing their
status (for example the bulk multi-select "move left/right" action in the
TUI) could silently exceed a column's WIP limit, and could leave a card
pointing at the wrong board after a cross-board move. Both of these are now
enforced the same way a direct drag-and-drop move already enforces them, so
the two paths behave consistently.

### KAN-993 Package Kanban Server For Nix (2026-08-02)

`kanban-server` is now available as a Nix package (`nix build .#kanban-server`),
alongside the existing `kanban-cli` and `kanban-mcp` packages.

### KAN-994 Board Put Uses Replace Board Request (2026-08-02)

Internal groundwork for the upcoming HTTP API (no user-facing change). Aligns
how the board create/replace logic will handle PUT requests with the wire
convention the API's design already calls for (sprints already follow it;
columns and cards will be brought in line as their own write-route work
lands), ahead of the routes themselves landing.

### KAN-997 Reject Negative Column Position On Update (2026-08-02)

Updating a column (rename, position change, WIP limit) now rejects a negative position, matching the rule already enforced when creating a column. This closes a gap where reordering a column through the MCP server accepted a negative position with no validation at all.

## [0.7.2] - 2026-06-10 ([#331](https://github.com/fulsomenko/kanban/pull/331))

### KAN-674 Fix Powershell Parser Error In Chocolatey Digest Read Step (2026-06-10)

The Chocolatey publish job now succeeds past the asset-readiness poll
step. A latent PowerShell parser bug in the `Read Windows ZIP digest
from GitHub Release` step (introduced by KAN-656) was masking the rest
of the Chocolatey publish path on every release since that change
landed: PowerShell interpreted `$asset:` as a scoped variable
reference (the same syntax as `$env:VAR`), so the step exited with a
parser error before the SHA256 could be written to the step outputs.
The user-facing effect was that Chocolatey was stuck at the last
version published before KAN-656, even though crates.io, AUR,
Homebrew, and GitHub Release shipped each new version normally. The
silent-failure caveat from KAN-649 plus the warning annotation from
KAN-667 made this visible at release time, but no actual fix for the
parser bug had landed until now.
The fix is one character — wrapping `$asset` in braces (`${asset}`) so
PowerShell stops looking for a scope qualifier after the colon.

## [0.7.1] - 2026-06-08 ([#329](https://github.com/fulsomenko/kanban/pull/329))

### KAN-667 Visible Failure Notification For Publish Chocolatey (2026-06-08)

The release workflow's `publish-chocolatey` job now surfaces a visible
warning when it fails, instead of silently going green at the workflow
level.
Background: KAN-649 marked the job `continue-on-error: true` so that a
stuck Chocolatey moderation queue would not turn the entire release
workflow red after crates.io, GitHub Release, AUR, and Homebrew had
already succeeded. The trade-off was that GitHub Actions only sends
notifications on workflow-level failures, so a failed Chocolatey
publish could become a silent miss for weeks.
A new `Surface chocolatey failure` step runs `if: failure()` at the
end of the job and writes a `::warning::` annotation plus a
`$GITHUB_STEP_SUMMARY` markdown block linking to
`packaging/chocolatey/RECOVERY.md`. The annotation is visible at the
top of the workflow run page and on the PR's checks panel without
clicking through. The step is itself `continue-on-error: true` so a
failure to write the annotation does not defeat the purpose of the
parent flag.
No behavioural change for end users installing the package.

## [0.7.0] - 2026-06-07 ([#327](https://github.com/fulsomenko/kanban/pull/327))

### KAN-174 Save Error Banner (2026-06-07)

Save errors are now shown to the user in the TUI instead of being
silently logged. A persistent red banner with a warning icon appears
between the main view and the footer whenever the save worker fails to
flush changes to disk (e.g. disk full, permission denied, conflict
detected). The banner clears automatically once a subsequent save
succeeds.

### KAN-175 Data Integrity Tests (2026-06-07)

Importing a board now validates that every card references a column
that exists in either the imported snapshot or the current store.
Previously a snapshot with dangling column references would import
partially and leave the board in a broken state. The import now returns
a validation error and writes nothing if any card has an invalid
`column_id`.

### KAN-191 Pure Command Replay Undo Redo (2026-06-07)

Undo and redo are now implemented as **inverse-command CRUD operations**
against current state — no more whole-board snapshot clones held in
RAM, no more wipe-and-replay when you press `u`.
**Unlimited undo within a session.** The previous 200-step cap is gone.
Undo can rewind through every change you've made since opening the
file, whether that's 5 edits or 5,000.
**Lower memory and CPU during heavy editing.** Each undo step now costs
the size of the commands that produced it (a few hundred bytes) instead
of a full clone of the entire board state. Sessions no longer
accumulate snapshot copies in RAM. The pre-execute snapshot that used
to run before every command — even for safe operations — is gone too.
Snapshots are only used as a rollback fallback if a batch fails
partway through.
**Failed undos and redos can be retried.** If an undo or redo encounters
an error (e.g. a validation rule fires on an inverse), the operation
rolls back cleanly and the undo stack stays where it was — the next
attempt sees the same entry, instead of skipping over it.
**Sprint history is no longer bloated by undo cycles.** Previously,
undoing a "card assigned to sprint" would push a *new* sprint-log
entry instead of removing the one the forward action added. A user
repeatedly toggling a sprint assignment could grow a card's
`sprint_logs` vec indefinitely. Inverses now restore the card's full
prior state, so sprint history round-trips cleanly.
**Two stories, properly separated.** The previous design conflated two
concerns under a single "command store":
- **UndoStack** lives in memory for the duration of a session and
  drives `u` / `Ctrl+R`. Closing the app discards it.
- **CommandLog** is the audit history of every action — what happened,
  when, by which forward command. Foundation for the upcoming
  audit-log UI (KAN-36). Currently session-scoped on both backends;
  the on-disk SQLite table is in the schema but is wired up in a
  separate follow-up.
**Cross-session undo is deferred.** The previous attempt at making undo
survive `close → reopen` shipped an `apply_snapshot(empty) + replay`
flow that conflicted with treating SQLite as a CRUD store. Cross-
session undo needs a separate design with conflict invalidation — it
will return as its own feature once that design lands.

### KAN-249 Audit Domainerror Helpers (2026-06-07)

Removes six public convenience constructors from
`kanban-domain::DomainError`: `board_not_found`, `card_not_found`,
`column_not_found`, `sprint_not_found`, `archived_card_not_found`,
and `tag_not_found`. End-user behaviour, error messages, error
variants, and matching behaviour (`is_not_found`) are unchanged, but
direct library consumers of the `kanban-domain` crate must switch to
`KanbanError::not_found(entity, id)`, which has been the standard
construction path in the rest of the workspace for some time.
The still-used `DomainError::wip_limit_exceeded` helper is retained.

### KAN-250 Required Str Sqlite Upserts (2026-06-07)

SQLite upserts for boards, columns, cards, sprint logs, and sprint name
lists now reject empty strings for `TEXT NOT NULL` fields instead of
silently writing them. A new `required_str` helper returns an error if
a required field is blank, preventing corrupted rows that would fail to
load on next open.

### KAN-402 Add Package Version Badges To Readme (2026-06-07)

The README now shows live version badges for the AUR, nixpkgs, and Homebrew tap packages alongside the existing crates.io and license badges, plus a CI status badge linking to the GitHub Actions workflow. Each badge tracks its package source directly so the README always reflects what is currently available to install.

### KAN-414 Welcome Bug Fixes In Contributing (2026-06-07)

`CONTRIBUTING.md` now lists bug fixes as an explicit area for contribution. Small targeted fixes, crash and regression fixes, and cross-platform fixes for Windows, macOS, and Linux are called out as especially welcome. The previous list only enumerated feature-shaped work, which implicitly framed bug fixes as out of scope.

### KAN-437 Selector Follows Card On Column Move (2026-06-07)

In the kanban (column) view, pressing `h` or `l` to move a card to an
adjacent column now keeps the card selected after the move. Previously
the selector stayed on whatever card was previously focused in the
target column, silently dropping focus on the moved card.
The same fix applies to the multi-select move path: after moving a
group of cards with `h`/`l`, the selector follows the first moved card
into the target column.

### KAN-451 Add Cli Init Subcommand To Decouple Storage Bootstrapping From Board Create (2026-06-07)

Add `kanban init` command for non-interactive board file initialization. Creates a new board file with an optional first board and exits cleanly without opening the TUI. Decouples storage bootstrapping from board creation, enabling scriptable first-time setup and fixing Homebrew formula tests that were hanging in non-TTY environments.
**Usage:**
```bash
kanban init boards.json --board "My Project"  # create file + first board, exit
kanban init --board "My Project"              # uses KANBAN_FILE or boards.json
kanban init                                   # creates boards.json with "My Board"
```
File path resolution follows the standard chain: positional argument > `KANBAN_FILE` env var > config file `storage_location` > compiled-in default (`boards.json`).

### KAN-457 Mcp Readme Schema Labels And Descriptions (2026-06-07)

The MCP server's README now matches the actual tool schemas. Tool reference tables previously listed `board: UUID`, `column: UUID`, `sprint: UUID`, and a comma-separated `cards: String` for bulk operations, but the implementation has accepted entity names (and sprint numbers, and card identifiers like `KAN-5`) for some time. Param types are now shown as `String` / `Vec<String>`, the three `Get a specific X by ID` rows now read "by UUID or name" or "by UUID, name, or number", and the formerly card-specific "Card Identifiers" section has been generalized to cover boards, columns, sprints, and bulk-cards inputs.

### KAN-465 Publish To Homebrew Via Personal Tap Fulsomenko Homebrew Kanban (2026-06-07)

Release workflow now auto-bumps the Homebrew tap formula on each version bump. The `release.yml` CI job computes the tarball SHA256, clones the `fulsomenko/homebrew-tap` repository, updates the formula's `url` and `sha256` fields, and pushes the changes — no manual intervention required. Updated README and web landing page with Homebrew install instructions.

### KAN-466 Kanban Mcp V Should Include Git Commit Hash (2026-06-07)

`kanban-mcp -V` now includes the git commit hash, matching the output of `kanban -V`:
```
kanban-mcp 0.6.0
commit: 1e2200b91bf854ca7dac456923fb38d903b67d28
```
Previously the commit line was missing because the `kanban-mcp` Nix build did not forward the `gitRev` parameter to the compiler environment. The nixpkgs package was already correct.

### KAN-469 Refactor Web Installation (2026-06-07)

Web landing page installation section refactored to collapse five separate install method blocks into a single unified code block. All methods (Cargo, Homebrew, Nix, AUR, from source) are now presented together with inline comments for clarity. Nix installation simplified from multi-step instructions to a single command: `nix run nixpkgs/nixpkgs-unstable#kanban`.

### KAN-480 Remove Redundant Git Mcp Server (2026-06-07)

Remove the `mcp-server-git` Nix package output and its `.mcp.json` entry. MCP-aware editors already provide git through their built-in shell tool, so the wrapper added no capability and only contributed permission-prompt noise plus a `nix run` startup cost per session. The `fulsomenko/servers` flake input, which existed solely to provide this package, is dropped as well.

### KAN-482 Kanban Init No Implicit My Board (2026-06-07)

`kanban init` (no flag) now creates only the storage file, with no boards, columns, sprints, or cards. The implicit "My Board" board that was previously created is gone.
Use `kanban init --board "<name>"` for the one-shot file + first board. Anyone who scripted the old default behavior can restore it with `kanban init --board "My Board"`.

### KAN-504 Expose Card Parent Child Via Graph Operations (2026-06-07)

Card parent/child relations are now reachable from the CLI and the MCP server, not only the TUI. A new top-level `kanban relation` subcommand exposes `add`, `remove`, `parents`, and `children`; four matching MCP tools (`tool_set_card_parent`, `tool_remove_card_parent`, `tool_list_card_parents`, `tool_list_card_children`) cover the same surface for LLM clients.
```
kanban relation add KAN-5 KAN-7              # KAN-7 is now a subtask of KAN-5
kanban relation add KAN-5 KAN-7 KAN-8 KAN-9  # attach several children in one atomic batch
kanban relation children KAN-5               # list direct children
kanban relation parents KAN-7                # list direct parents
kanban relation remove KAN-5 KAN-7
```
Multi-child invocations are atomic: a mid-list failure (cycle, self-reference, unknown card) rolls the whole batch back so neither the in-memory graph nor the on-disk file ever holds a partial state.
Under the hood this lands a substantial rework of the graph model. The graph machinery in `kanban-core` is generic in shape; the concrete edge kinds live in `kanban-domain` and carry per-kind metadata directly in their types.
- **Generic graph machinery.** `EdgeStore<E>`, `DagGraph<E: Edge>`, `UndirectedGraph<E: Edge>` are parameterised over any type that implements the `Edge` trait (`source`, `target`, `created_at`, `archived_at`, `archive`, `unarchive`, plus the `from_endpoints` constructor for cross-kind synthesis). External crates can instantiate the graph types with their own edge structs without modifying `kanban-core`. A small trait taxonomy keeps each capability orthogonal: `Graph` (minimal direction-agnostic edge contract), `Directed: Graph` (outgoing/incoming), `Undirected: Graph` (neighbors), `Cascadable: Graph` (archive/unarchive/remove node), `EdgeSet: Graph` (read-only edge counts and membership). All five are generic over `Graph::NodeId` — the kanban domain uses `Uuid` today, but the algorithms themselves can serve a heterogeneous-entity graph keyed on any `Copy + Eq + Hash` type without touching `kanban-core`. Direction is encoded by the sub-graph type. `EdgeStore::add_edge` is crate-private; the public entry points (`Graph::add_edge`, `DagGraph::add_edge_with_metadata`, `UndirectedGraph::add_edge_with_metadata`) run the relevant invariants before delegating to the storage push. Cycle / self-reference validation also runs at load time on `Deserialize`, so a corrupted file fails to load rather than silently rehydrating an invariant-violating graph.
- **Per-kind edge structs.** Three concrete types in `kanban_domain::dependencies::edges` each embed an `EdgeBase` (endpoints + timestamps) and add their own metadata:
  - `SpawnsEdge { base }` — parent/child hierarchy. No metadata today.
  - `BlocksEdge { base, severity: Severity }` — blocker→blocked. `Severity` is `Low / Medium / High / Critical` with `Default = Medium`, derived `Ord` so algorithms can rank blockers without translating.
  - `RelatesEdge { base, kind: RelatesKind }` — undirected. `RelatesKind` is `General / Duplicates / MentionedIn` with `Default = General`.
  Adding a new edge kind means adding a new struct that implements `Edge` and a new sub-graph instantiation — no changes to existing types. The on-disk shape per kind is exactly what the kind needs: no `edge_type` / `direction` / `weight` catch-all fields.
- **`DependencyGraph` holds three typed sub-graphs.**
  - `parent_child: DagGraph<SpawnsEdge>` (cycle + self-ref rejected)
  - `blocks: DagGraph<BlocksEdge>` (cycle + self-ref rejected)
  - `relates: UndirectedGraph<RelatesEdge>` (self-ref rejected, cycles permitted)
  Cross-cutting cascades (`archive_node`, `unarchive_node`, `remove_node`) iterate over `[&mut dyn Cascadable; 3]`; cross-cutting reads (`len`, `active_len`, `contains`) iterate over `[&dyn EdgeSet; 3]`. Per-kind convenience methods live on `DependencyGraph`: `set_parent` / `parents` / `children` / `ancestors` / `descendants` (Spawns), `set_block` / `set_block_with_severity` / `unblock` / `blocked` / `blockers` / `can_start` (Blocks), `relate` / `relate_with_kind` / `dissociate` / `related` (Relates). Persistence backends and tests use per-kind accessors (`spawns_edges()` / `blocks_edges()` / `relates_edges()`) and the validating constructor `from_validated_per_kind_edges`. There is no kind-agnostic edge removal; per-kind methods are the only user-facing remove surface so a single-kind handler cannot accidentally sever a multi-kind pair.
- **Per-kind commands.** `DependencyCommand` has variants `AddSpawns` / `AddBlocks(severity)` / `AddRelates(kind)` / `RemoveSpawns` / `RemoveBlocks` / `RemoveRelates` / `CreateSubcard`. Each carries its kind-specific metadata; undo replay sees the same severity / kind the forward saw. The `Remove*` structs carry a `tolerate_missing: bool` flag (default `false` via `#[serde(default)]`): user-initiated removes surface `EdgeNotFound`, while inverse-replay constructions set the flag so undo succeeds against an already-removed edge. Each `Add*::capture_inverse` emits the matching per-kind tolerant `Remove*` so a `[AddSpawns(a,b), AddBlocks(a,b)]` batch's reverse-order undo handles each forward independently, not as a single kind-agnostic wipe. `RemoveBlocks` / `RemoveRelates` capture metadata at inverse-capture time by reading the pre-remove graph, so undoing a remove restores the original severity/kind. The `Add*` structs symmetrically carry an `as_archived: bool` flag with `#[serde(default)]`: user-initiated paths leave it false (edges land active), while cascade-undo (`DeleteCardEdges` / `DeleteCard`) sets it from `!e.is_active()` per incident edge so archived edges restore as archived instead of silently reviving to active. Three new helpers on `DependencyGraph` (`add_archived_spawns` / `add_archived_blocks` / `add_archived_relates`) provide the typed insertion path; `add_edge_with_metadata` already skips duplicate / cycle checks for archived edges, so these helpers route through the existing infrastructure. A small `edges_to_undo_commands` helper centralises the kind→`Add*` mapping used by the two cross-cutting capture-inverse sites (`DeleteCardEdges`, `DeleteCard`).
- **`GraphOperations` consolidated on plural primitives.** One canonical method per per-kind operation, using directed-graph verbs for the parent/child surface: `attach_children` / `attach_child` and `detach_children` / `detach_child` (Spawns), `block(severity)` / `unblock` (Blocks), `relate(kind)` / `dissociate` (Relates), plus `list_children_of` / `list_parents_of` / `list_blocked_by` / `list_blockers_of` / `list_related_to`. The plural is the atomic primitive — singular methods are default-impl forwards that wrap a single id in `vec![]` and call the plural, so every mutation routes through the same `KanbanContext::execute(Vec<Command>)` transactional path (this matches the project precedent set by `archive_card` calling `archive_cards(vec![id])`). The earlier shape exposed four near-duplicate ways to add a parent edge with three different argument orderings; the consolidated trait is one shape per operation. No `kind: CardEdgeType` parameter anywhere — the type system expresses what's being mutated. Existence guards on add/remove and the list paths reject unknown card UUIDs symmetrically before the command reaches the graph.
- **App alignment.** All three apps (TUI / CLI / MCP) route every graph mutation through `GraphOperations` on their respective context wrappers. The TUI's relationship popup now goes through `attach_child` / `detach_child` like the other two apps; the direct `Command::Dependency(...)` construction in `popup_handlers.rs` is gone. No app reaches into `.graph.parent_child` / `.graph.blocks` / `.graph.relates` directly — the service layer is the only mutation gate.
- **SQLite per-kind tables.** The single `card_edges` table is replaced by `spawns_edges` / `blocks_edges` / `relates_edges`. Each table has just the columns its kind needs: `blocks_edges.severity` with `CHECK (severity IN ('Low','Medium','High','Critical'))`, `relates_edges.kind` with `CHECK (kind IN ('General','Duplicates','MentionedIn'))`. No `edge_type` / `direction` / `weight` catch-all columns. `SqliteStore::open` drops the pre-KAN-504 `card_edges` table on first encounter; nothing of this graph work is live yet on `develop` so there is no installed-base of data to preserve.
- **JSON V5→V6 split-graph migration.** Old shape: `graph.cards.edges: [{ edge_type, direction, weight, ... }]`. New shape: `graph.{ parent_child, blocks, relates }.edges: [{ source, target, created_at, archived_at, severity? / kind? }]`. The migration strips `edge_type` / `direction` / `weight` from each migrated edge and populates per-kind defaults (`Medium` severity for migrated Blocks rows, `General` kind for migrated Relates rows). Files at V1..V5 are auto-migrated on load through the appropriate legacy chain followed by the split-graph step; the chain writes `.v{N}.backup` before the split-graph step for V3/V4/V5 starting points so an upgrade can be rolled back. The split-graph transform is idempotent: invoking it on an already-V6 envelope returns immediately without overwriting the sub-graphs. Migration and sync paths use `AtomicWriter::write_atomic_sync` with a unique random temp file. The new post-migration shape matches what a freshly saved file produces byte-for-byte.
- **Typed error boundaries.** `KanbanCliError` (`Domain` / `Resolution` / `Io` / `Serialization`) and `KanbanMcpError` (`Domain` / `Resolution`) wrap `KanbanError` so handlers thread every failure through `?` uniformly. Both surfaces use the same `Resolution { hint }` variant for handler-built enrichment of anonymous domain errors, and both render the hint verbatim with no wrapper prefix — the MCP enrich helpers route exclusively through `Resolution`, so a `messages::parent_cycle(...)` hint produces byte-identical user-facing messages on both surfaces. The wire-level MCP error code stays `INVALID_PARAMS` because the `From<KanbanMcpError> for McpError` conversion maps `Resolution` to it. Identifier-resolution failures flow through `Domain` directly so the structured `DomainError::NotFoundByName` / `Ambiguous` variants stay introspectable. The MCP `locked_read` / `locked_write` helpers are generic over `E: Into<McpError>` so typed closures plug in without per-handler conversion boilerplate.
- **Correctness hardening.** Graph mutations got four review-driven fixes that close real edge cases:
  - **Duplicate-edge rejection.** `GraphError::Duplicate` (mapped to `DependencyError::DuplicateEdge`) is returned when an active edge with the same endpoints already exists. DAG checks the directed orientation; undirected checks either ordering. Archived edges don't count, so re-add after archive still works. Closes a silent bug where `set_parent` twice would put `child` in `parents()` / `children()` twice and bias future cycle decisions via a duplicated adjacency entry.
  - **`EdgeSet::contains` aligned to active-only.** Previously `EdgeSet::contains` reported true for archived edges while `Graph::contains_edge` (similar name) reported only active — silent divergence between two near-identical methods. Both now mean "is this here right now?". The any-state lookup remains available via the new `EdgeSet::contains_archived` / `DependencyGraph::contains_archived` for callers that genuinely need to consult history.
  - **`remove_edge` preserves archived records.** `EdgeStore::remove_directed_edge` / `remove_undirected_edge` used to retain over the full list, sweeping archived edges alongside the active one — so `Graph::remove_edge` and the per-kind `remove_parent` / `unblock` / `dissociate` all silently destroyed history. They now filter on `is_active()`, so archive records survive a remove.
  - **Load errors carry context.** `from_validated_per_kind_edges` wraps each per-kind add error with the kind tag and offending source/target endpoints (e.g. `"load failed on blocks edge <s> -> <t>: cycle detected"`), so a user inspecting a corrupt-file diagnostic can grep the source for the named UUIDs. The bare `DependencyError` variants only said "cycle detected" with no clue which kind or which edge.
  - **`DependencyGraph` sub-graph fields private.** `parent_child` / `blocks` / `relates` were `pub(crate)`; now fully private. No call site reaches in, but the visibility allowed future regression of the validation gate. External access stays via `*_edges()` accessors and `from_validated_per_kind_edges`.
- **Shared parent-relation messages.** `kanban_domain::dependencies::messages` holds the formatters CLI and MCP both consume — cycle / self-reference / edge-not-found messages name both sides of the offending edge using the user's raw identifiers. The two surfaces produce identical wording for the same failure. Both `enrich_*` helpers in CLI/MCP match exhaustively on `DependencyError` so a new variant fails to compile until the maintainer handles it. The CLI batch-mode enrichment widens the wording to name all children in the batch when the variant alone doesn't pinpoint the offender.
- **Service-level card-existence validation.** `KanbanContext`'s per-kind edge methods reject unknown card ids up front via `require_card_exists`, returning `NotFound { entity: "card", id }` before the command reaches the graph. Closes a data-integrity hole: the CLI's identifier resolver parses raw UUIDs but does not look them up, so a stale or fabricated UUID would silently land in the graph as a dangling edge whose endpoints reference no card.
`CardEdgeType` remains as a discriminator for parameterised tests and cross-kind utilities; production code is per-kind throughout. The transitive `LegacyEdge` struct used during the refactor is gone. Cross-board parent/child is permitted, matching the prior TUI behavior. Cross-kind algorithms can take `&impl Edge` or `&dyn Edge` for uniform read access without knowing concrete metadata; per-kind algorithms take `&DagGraph<BlocksEdge>` directly and see severity as a typed field.

### KAN-520 Card Detail Enter On Parent Child Does Not Navigate To That Card Active Card Id Stale (2026-06-07)

Pressing Enter on a card in the Parents or Children box of the card detail view now reloads the detail view against that card, as it always should have. The same fix applies at the other entry points into the detail view (Enter and 'e' on a sprint-detail card row) and to Backspace returning through the navigation history. Previously the detail view appeared to stay on the original card while the parents box silently emptied out.
The underlying drift between the active-card index and the active-card UUID is now prevented at the type level: the two fields have been collapsed into a single struct whose constructor requires both values, so future handlers cannot reintroduce this bug class.

### KAN-522 Refuse On Version Mismatch In Persistence Backends Writer Stamp Metadata Startup Banner (2026-06-07)

Kanban now refuses to silently mishandle data files written by a newer
version of itself, and surfaces enough information for you to diagnose
version mismatches at a glance.
**Refuse-on-future-version.** Opening a JSON file whose `version` is higher
than the binary supports, or a SQLite database whose `schema_version`
exceeds the binary's, now returns a typed error rather than silently
coercing the file to a lower format (which previously dropped fields the
old reader did not understand). The error message tells you the file's
version, the binary's maximum, and asks you to upgrade. Refused files are
left untouched on disk — no schema bump, no column ALTER, nothing rewritten
before the refusal fires.
**MCP error category.** Pointing the `kanban-mcp` server at a future-format
file now surfaces as `INVALID_PARAMS` to the MCP client (was
`INTERNAL_ERROR`). That category change tells the LLM the input is
unusable, not that the server is broken — so the client can suggest
pointing at a different file or upgrading kanban instead of treating it
as a server bug.
**Writer stamp on save.** Every save now records which kanban produced the
file: a semver version string and the build's git commit. Old files that
lack the stamp continue to load cleanly; the new fields show up the first
time the file is rewritten.
**F12 diagnostics popup.** The "Error Log" popup that already lived behind
F12 has been renamed to **Diagnostics** and now shows:
- File path
- Format version (read live from the file, not assumed from the binary)
- Writer (the kanban that last wrote this file)
- Binary (the kanban you're running right now)
- Last saved timestamp
- Log entries in a separate, titled section below
When the file's writer is a newer semver than the running binary, the
Writer line is highlighted in yellow with a `(newer than this binary)`
suffix, so a mismatch is one keystroke away from being diagnosed instead
of buried in tracing output.
**SQLite schema bump.** The SQLite metadata table gains `writer_version`
and `writer_commit` columns and the on-disk `schema_version` is bumped to
2. Existing databases are upgraded transparently on open via the same
idempotent `ALTER TABLE ADD COLUMN` mechanism used for previous SQLite
schema additions — no manual migration required.
**Renamed const.** Internal API: `kanban_core::VERSION` is renamed to
`kanban_core::CLI_VERSION_DISPLAY` to distinguish the multi-line clap
display string from the new raw `KANBAN_VERSION` / `KANBAN_COMMIT`
components used by the writer stamp. This is only relevant to anyone
embedding kanban-core as a library.
Library consumers exhaustively matching on `kanban_domain::KanbanError`
will need to add an arm for the new `UnsupportedFutureVersion` variant.

### KAN-530 Rename Json Parent Child Graph Field To Spawns To Match Domain Naming (2026-06-07)

The JSON storage backend now uses `spawns` as the key for the parent/child
dependency-graph bucket, matching the name used everywhere else in the app
(the `SpawnsEdge` type, the `spawns_edges` SQLite table). Previously the
JSON file alone exposed this bucket as `parent_child`, a leftover from an
older field name.
Existing kanban files written in the older format are upgraded
automatically on the next load. A `.v6.backup` copy of the original file
is written before the upgrade and removed once it completes successfully,
so a failed upgrade leaves a recoverable file in place. No manual action
is needed.
The on-disk envelope version advances from 6 to 7. Older builds of the
app will refuse to open V7 files (the existing future-version guard) to
prevent silently dropping data they don't understand. SQLite storage is
unaffected, since it already used the `spawns_edges` name internally.

### KAN-534 Fix Detail View Card Lookup To Use Id Not Index After External File Reload (2026-06-07)

Actions you take on the currently-open card right after an external write (a CLI update, an MCP tool call, another TUI saving) now operate on the card you are actually viewing, instead of silently operating on whichever card happens to occupy that slot in the freshly reloaded list.
Affected interactions include pressing `e` on the card detail Metadata section, opening the Manage Parents and Manage Children dialogs, the parent and child counts shown in the detail sidebar, the priority popup, the sprint-assign popup, the points dialog, editing the card title or description, copying the branch name or git checkout command, and the current-priority and current-sprint indicators in their respective dialogs. Pressing Backspace to return through the detail-view navigation history also now resolves the previous card by identity rather than by position, so back-navigation lands on the originally visited card even after the cards list has been re-sorted underneath it.
The underlying bug was that the TUI tracked the active card by both its stable UUID and its position in the cards list. After an external write the file watcher reloaded the list sorted by most recently updated, but the stored position pointed at a now-different card. Every action that resolved the active card by position silently operated on the wrong target. All such call sites now resolve the active card through the model's UUID-keyed lookup, the navigation history stores UUIDs instead of positions, and the active-card type no longer carries a position at all, so this class of bug can no longer be reintroduced by future handlers.

### KAN-538 Author Packaging Chocolatey Skeleton Nuspec Install Scripts License Verification (2026-06-07)

Internal: added the Chocolatey package source files under
`packaging/chocolatey/` (nuspec, install/uninstall scripts, LICENSE
placeholder, VERIFICATION). No user-visible change in this release —
the files sit unused until the Chocolatey publish workflow lands in
a follow-up commit, at which point `choco install kanban` becomes
available on Windows.

### KAN-539 Release Yml Build And Upload Windows Release Archive On Tag Push (2026-06-07)

GitHub releases now include a Windows release archive built directly
by CI. Each release page surfaces
`kanban-v$VERSION-x86_64-pc-windows-msvc.zip` containing prebuilt
`kanban.exe` and `kanban-mcp.exe` binaries (alongside `LICENSE.md`
and `README.md`), plus a `SHA256SUMS` file for integrity verification.
Windows users can download and run the binaries directly from the
GitHub release page without compiling from source. The same archive
is the substrate for the upcoming Chocolatey publish workflow.

### KAN-541 Release Yml Add Chocolatey Publish Step (2026-06-07)

`kanban` is now available on Chocolatey. After this release reaches
moderation approval on community.chocolatey.org (typically 1-7 days
for a first version), Windows users can install via:
    choco install kanban
The package installs both `kanban` (TUI/CLI) and `kanban-mcp` (MCP
server) and adds shims for both onto PATH. Release CI handles
packaging and publishing automatically on every release with
changesets; the `CHOCO_API_KEY` repo secret authenticates the push.
A smoke install on the Windows runner gates the push, so a broken
package never reaches the registry.

### KAN-545 Choco Cosmetic Polish Iconurl Verification Wording Readme Clarity (2026-06-07)

The Chocolatey package page now displays a `kanban` brand icon
instead of the generic placeholder. The full bold-icon family
(PNG + SVG, three transparency variants each) is also committed
to `assets/` for use by other registries, docs, and downstream
distributors.
Two small documentation tweaks ship alongside: the
`VERIFICATION.txt` step that points users at the chocolatey.org
package page is reworded to be less circular, and the
`packaging/chocolatey/README.md` developer example now sets `$VERSION`
and `$SHA` as real PowerShell variables so the snippet is
copy-paste-runnable on Windows without ambiguity.

### KAN-550 Add Claude To Gitignore Cli Tool Scratch Per Machine Settings (2026-06-07)

Internal: `.claude/` is now gitignored. Contributors using the
Claude Code CLI will no longer risk accidentally committing
per-machine settings (`.claude/settings.local.json`) or
agent scratch worktrees (`.claude/worktrees/`, which can grow
to tens of MB during parallel agent runs). No user-visible
change.

### KAN-551 Retain Card Selection After Toggle Completion (2026-06-07)

In the kanban (column) view, toggling a card's completion status now keeps the card
selected after the toggle. Previously, the card would be moved to the Done column
by the service layer, but the selection would silently drop on the next render frame
because the view was not refreshed before the selection was updated.
`select_card_by_id` has also been made robust for any view: if the card is not found
in the currently active column list it now searches all column lists, navigates to the
column that holds the card, and selects it there. This prevents silent selection drops
whenever a card moves between columns as a side effect of an operation.

### KAN-556 Add Optional Sprint Assignment To Card Creation (2026-06-07)

Cards can now be assigned to a sprint at creation time, in a single
action, across all three surfaces.
In the TUI, the Create Task dialog gains a sprint picker below the
title input. If the board has exactly one active (non-ended) sprint,
that sprint is pre-selected, so pressing Enter creates the card already
attached to the active sprint. With no active sprint or with multiple,
the picker defaults to "None" and the user can pick deliberately. Tab
toggles focus between the title input and the sprint picker; Down or
Esc on the title focus drops focus into the picker (Esc on the picker
focus closes the dialog); Up/Down or j/k navigate the picker; Enter
confirms from either side. The focused side is signalled with a bright
border on the title input or the picker block.
From the CLI, `kanban card create` accepts a new `--assign` / `-a`
flag. Pass a sprint UUID, name, or number to assign the new card to a
specific sprint, or pass the flag with no value to use the board's
sole active sprint. The flag fails with a clear message when there
are zero or multiple active sprints on the board.
The MCP `create_card` tool gains an optional `sprint_id` parameter
that accepts a UUID, sprint name, or sprint number and resolves it via
the same in-board sprint resolution used by `assign_card_to_sprint`.
The schema description hints to LLM callers that when a board has a
single active sprint, passing its id at create time avoids the extra
assign round-trip.
The on-disk format is unchanged. Existing scripts and integrations
keep working with no migration required; omitting the new flag/field
preserves the previous "create then assign separately" workflow.

### KAN-557 Extract Radiolist Sprintpicker (2026-06-07)

Internal refactor with no user-visible behaviour change. The two sprint-assignment
dialogs (single-card and bulk) and the existing list-component navigation now
share a single set of reusable building blocks, making future selection dialogs
quicker and safer to add.
The sprint-assignment dialogs render the same Active / Planned and Completed /
Ended sections, the same green-bold "(current)" indicator, the same sticky
section header when scrolling past it, and the same colour coding for Completed
(green) versus Ended (red) sprints. Keyboard navigation, dialog framing, and
selection persistence are unchanged.
Under the hood the rendering and navigation pieces are now factored as:
- `RadioList<T>` — a domain-agnostic single-select list with optional sticky
  section-header overlay, used by both sprint-assignment dialogs.
- `SprintPicker` — a thin adapter on top of `RadioList<Option<Uuid>>` that
  knows about sprint sections, the "(current)" suffix, and the pre-selection
  rule for the create-card flow that's coming next.
- `list_nav` — pure selectable-skipping navigation helpers shared by
  `RadioList`, `sprint_assign_list`, and `ListComponent`. The duplicate
  index-step helpers on `Page` in `kanban-core` have been removed.
The refactor unlocks two upcoming changes: sprint selection at card creation
time (KAN-556) reuses `RadioList` + `SprintPicker` directly, and the planned
multi-select picker (KAN-558) will share the same `ListItem<T>` shape and
`list_nav` primitives rather than duplicating them.

### KAN-580 Refactor Domain Apply Nuanced String Str Impl Into String Rule To Domain Params (2026-06-07)

Internal: domain constructors and mutators that always store their string
input now accept `impl Into<String>` instead of `String`. This means
callers can pass `"foo"` or `String::from("foo")` interchangeably without
a trailing `.to_string()`, and ownership decisions stay at the call site
rather than being forced at the domain boundary.
There is no behaviour change for users. Saved files, the CLI surface,
the MCP tool schemas, and the TUI all work exactly as before. The
refactor is API-source-compatible for any external caller already
passing `String` or `Some("...".to_string())`, and only loosens what
those APIs accept. One ergonomic note: parameters that became
`Option<impl Into<String>>` can no longer infer the type of a bare
`None`, so external callers that previously wrote `update_prefix(None)`
must now write `update_prefix(None::<String>)` (or any concrete
`Option::<T>::None`). This only affects the `None` case; `Some("...")`
callers are unchanged.
Call sites across the service, persistence-sqlite, and TUI test suites
were updated to drop the now-redundant `.to_string()` allocations, which
removes a small amount of test setup noise. The contributor guide gains
a short note describing the "unconditional store rule" so future domain
APIs follow the same convention.

### KAN-643 Fix Domain Accept Yyyy Mm Dd In External Editor Due Date Field (2026-06-07)

Editing a card's metadata through the external editor (`e` on the
Metadata section of Card Detail) now accepts plain `YYYY-MM-DD` dates
in addition to full RFC 3339 timestamps. Previously the editor
silently dropped any value that wasn't full RFC 3339, leaving the
field unchanged with no feedback. This matches what the CLI and MCP
already accepted and what the TUI already displays.
A date like `2024-01-15` is stored as midnight UTC on that day. A
full timestamp like `2024-01-15T14:30:00Z` is stored at the exact
instant the user supplied. When you re-open the editor, midnight-UTC
values are written back as `2024-01-15` (so the format you typed is
the format you see), and any non-midnight value is written back as
RFC 3339.
Malformed dates such as `"yesterday"` no longer disappear silently:
the editor now surfaces a clear error banner explaining the supported
formats. ISO 8601 zero-padding is required (`2024-1-5` is rejected
with the same banner), keeping behaviour predictable.
No file-format changes. Existing kanban files load unchanged and
existing RFC 3339 values continue to round-trip exactly as before.

### KAN-644 Add Due Date Sort Field For Cards (2026-06-07)

Cards can now be sorted by their due date in every view across all three
frontends.
**New features:**
- The TUI's "Order Tasks By" popup gains a **Due Date** option alongside
  the existing Points / Priority / Status / etc. Cards without a due date
  sort last in ascending order (matching the existing behaviour for
  cards without points).
- `kanban card list` accepts `--sort` and `--order` flags. When omitted,
  the listing falls back to the board's persisted default sort. The
  flags also apply to `kanban card list --archived`.
- `kanban board update` accepts `--sort-field` and `--sort-order` to set
  the board's default task sort from the CLI. Previously this was only
  reachable through the TUI popup.
- The MCP `update_board` tool exposes `task_sort_field` and
  `task_sort_order` so agents can persist a board's default sort.
- The MCP `list_cards` and `list_archived_cards` tools accept `sort` and
  `order` parameters; when omitted they inherit the board's default.
  `list_archived_cards` also gains a `board` parameter so archives can be
  scoped to one board.
- `kanban relation parents` and `kanban relation children` accept
  `--sort due-date` to order related cards by due date.
**Supporting improvements:**
- Filtering and sorting now share one pure domain helper,
  `filter_and_sort_cards`, generic over `T: Borrow<Card> + Clone` so
  archived cards flow through the same predicate via the existing
  `Borrow<Card> for ArchivedCard` impl. `KanbanContext::list_cards`,
  `KanbanOperations::list_archived_cards_sorted` (default impl),
  `CardQueryBuilder::execute`, and the TUI render path all delegate to
  it. CLI, MCP and the TUI inherit consistent ordering and filtering
  from one source instead of each re-implementing them.
- `CardListFilter` carries the three filters the TUI used to apply
  client-side: any-of sprint membership (`sprint_ids`), `hide_assigned`,
  and full-text `search`. The TUI's `get_sorted_board_cards`,
  `get_board_card_count`, and the layout-strategy `CardQueryBuilder`
  delegate to the domain helper directly on the model snapshot, so the
  render path no longer touches the backend on every redraw.
- A new `count_filtered_cards` shares the same predicate without
  allocating a result vector or sorting; the TUI badge/count path uses
  it. A regression test pins parity between
  `count_filtered_cards(filter)` and `list_cards(filter).len()` across
  every non-trivial filter combination.
- The (override → board default → none) sort-resolution rule and the
  `OrderedSorter` / `get_sorter_for_field` plumbing have been collapsed
  into two pure helpers, `resolve_sort` and `sort_cards_in_place`. The
  duplicated resolution logic in `KanbanContext` and the
  `KanbanOperations` trait default is gone.
- The TUI sort-field popup is now driven by a single
  `SORT_FIELD_POPUP_ORDER` table; adding a future sort field only
  requires editing one slice instead of three separate index matches.
- MCP descriptions for `task_sort_field`, `sort` and the archived-card
  `sort` now explain that `default` orders by card number and that date
  fields and points place None values last in ascending order.
Library consumers exhaustively matching on `kanban_domain::SortField` or
`kanban_domain::SortBy` will need to add an arm for the new `DueDate`
variant.

### KAN-646 Split Operations Into Trait And Filter Sort (2026-06-07)

Internal cleanup with no user-visible change. The filter+sort engine that
backs `kanban card list`, the TUI's board view, and the MCP `list_cards` /
`list_archived_cards` tools moved into its own module
(`kanban_domain::query::filter_sort`), separated from the
`KanbanOperations` service-contract trait it used to share a file with.
Every public name a downstream user might depend on (`CardListFilter`,
`ArchivedCardListFilter`, `filter_and_sort_cards`, `count_filtered_cards`,
`KanbanOperations`) is still importable from the `kanban_domain` crate
root.
**Supporting improvements:**
- The filter+sort engine is now in a single-purpose module instead of
  buried under the trait surface. Future work in this area (e.g. KAN-645
  generalising sort across listable entities) has a smaller, focused
  file to edit.
- The `KanbanOperations` trait file shrinks from 586 to 442 lines,
  bringing it closer to the project's per-file size guideline. The full
  trait split is tracked separately (KAN-645).

### KAN-649 Make Release Yml Idempotent On Partial Failure Re Runs (2026-06-07)

Hardened the release workflow against partial-failure re-runs. The Tag
version step now guards both the local tag and the push so re-running
after a half-completed prior run no longer crashes on tag collision.
The Publish to Chocolatey job is now marked continue-on-error so a
stuck moderation queue or transient API failure surfaces as a warning
rather than turning the entire workflow red after crates.io, GitHub
Release, AUR, and Homebrew have already succeeded.
A new docs/release-recovery.md runbook enumerates the per-step recovery
procedure: which steps are safe to re-run from the GitHub Actions UI,
what state to expect on origin after each failure mode, and the manual
fallback commands for the cases where a re-run is not enough.
No user-visible runtime behaviour changes; this only affects how the
release pipeline recovers when something goes wrong.

### KAN-650 Sync Migration Backups (2026-06-07)

The synchronous JSON migration path used by `kanban` (CLI), the TUI
startup, and `kanban-mcp` now writes a `.v{N}.backup` file before
running the shape-changing V→V7 migration chain, removes it on
success, and preserves it on failure. Previously only the asynchronous
load path produced these rollback artefacts; the sync path would
overwrite files in place with no recourse if a step failed
mid-chain.
End users upgrading a V3/V4/V5/V6 JSON file to V7 via any sync entry
point now see the same backup-and-cleanup behaviour as users who go
through the async path: a successful migration leaves no extra files
on disk, and a failed migration leaves a `.v3.backup` / `.v4.backup`
/ `.v5.backup` / `.v6.backup` alongside the original file with the
path surfaced in the error log.
V1→V2 keeps its existing in-step `.v1.backup`; V2→V3 is shape-stable
and continues to need no backup.
No API or message changes for library consumers. The
source-version-to-backup-path policy is now shared by both
orchestrators in a single `migration::backup::pre_v7_backup_path_for`
helper so future migration additions only need to update one site.

### KAN-655 Card Create Assign Negative Tests (2026-06-07)

The cross-board sprint check on `card create --assign` now returns a
typed `DomainError::SprintBoardMismatch { sprint_id, sprint_board,
card_board }` error variant instead of an untyped `Validation`
message. End-user error text is unchanged across the CLI, MCP, and
TUI (the message format is preserved verbatim by the new variant's
`Display` impl), but library consumers can now match on the variant
structurally and get the three relevant UUIDs without parsing a
string.
A new `KanbanError::is_sprint_board_mismatch()` predicate follows
the same shape as the other `is_*` helpers.
Negative-path test coverage has been added for `card create
--assign` across all three surfaces:
- `kanban-service` integration tests cover the unknown-sprint-UUID
  case (returns `NotFound { entity: "sprint" }`) and the
  cross-board-sprint case (returns the new typed variant).
- `kanban-cli` integration tests invoke the real binary and assert
  that stderr surfaces "Sprint" and the offending name or UUID when
  `--assign` is given an identifier the resolver cannot find.
- `kanban-mcp` integration tests exercise the same negative paths
  through the actual `tool_create_card` handler so the wire-level
  error message is pinned for LLM clients.
No behavioural change for end users; this fills a coverage gap and
strengthens the error contract for library and MCP consumers.
Library consumers exhaustively matching on `kanban_domain::DomainError`
will need to add an arm for `SprintBoardMismatch`.

### KAN-656 Chocolatey Asset Poll Via Gh Api (2026-06-07)

The release workflow's Chocolatey publish job now reads the Windows
ZIP's SHA256 directly from the GitHub Release API's `digest` field
(exposed since June 2025) and uses `state == "uploaded"` as the
asset-readiness signal. Two release.yml steps collapse into one:
the previous `HEAD`-based poll and the separate download-and-hash
step both go away. The `publish-chocolatey` job also gains an
explicit `permissions: contents: read` scope so a future tightening
of org-default token permissions cannot silently break the digest
lookup, and per-iteration `gh release view` stderr is suppressed so
the action log stays clean while the release tag is still being
created upstream.
The `HEAD` poll was latently broken. GitHub release-download URLs
302-redirect to S3-style presigned URLs that are cryptographically
signed for a specific HTTP method; `Invoke-WebRequest -Method Head`
auto-follows the redirect and gets a 403 even when `GET` on the same
URL would succeed. The bug would have surfaced on the first 0.7.x
release attempt that produced Windows artifacts.
No behavioural change for users. The chocolatey nupkg is templated
with the same `$checksum64$` value as before; the change is only in
how the workflow obtains that value.

### KAN-657 Chocolatey Recovery Runbook (2026-06-07)

The release workflow's `publish-chocolatey` job is now safe to
re-run after a transient post-push failure, and surfaces an
actionable error message that points at a recovery runbook on
real failures.
Chocolatey rejects re-pushing the same `id + version`
permanently, which means a workflow re-run after the underlying
push has already succeeded would silently surface a fresh red
"failure" that obscures the previous success. The job now does a
pre-check against
`community.chocolatey.org/api/v2/Packages(Id='kanban',Version=...)`
and exits 0 with an explanatory message when the version is
already published. On a genuine push failure, the job prints a
pointer to `packaging/chocolatey/RECOVERY.md` along with a clear
"do not simply re-run this job" warning.
The new `packaging/chocolatey/RECOVERY.md` runbook documents the
four real failure scenarios (push-succeeded-but-reported-failure,
malformed nupkg, rejected API key, moderation backlog) with
diagnosis steps for each, an anti-patterns section, and a
"reading this in a hurry" table at the bottom.
`packaging/chocolatey/README.md` cross-links to it.
No behavioural change for end users installing the package.

### KAN-659 Capitalize Not Found Entity Tags (2026-06-07)

Error messages for "not found" lookups now use consistent capitalization
across all code paths. Previously the same error category rendered
differently depending on whether the lookup was by UUID
(`"sprint <uuid> not found"`, lowercase) or by name
(`"Sprint 'foo' not found"`, capitalized). Both forms now read with the
sentence-leading capitalized noun.
User-visible impact: error messages for unknown card / column / sprint
/ board UUIDs now start with a capital letter to match the existing
name-lookup messages. No structural change to error types or
diagnostics; only the first letter of the entity name in the rendered
message changes.
Library consumers exhaustively matching on `DomainError::NotFound`
should note that the `entity` field is now always a capitalized noun
(`"Card"`, `"Column"`, `"Sprint"`, `"Board"`) rather than the previous
lowercase form. The `NotFoundByName` variant's casing is unchanged. A
doc comment on both variants now documents the convention so future
not-found additions inherit the same casing.

### KAN-660 V1 V2 Backup Wrap (2026-06-07)

The synchronous and asynchronous JSON migration paths now also write a
`.v{N}.backup` for V1 and V2 source files before running the V→V7
chain, extending the rollback coverage that KAN-650 added for
V3/V4/V5/V6 sources.
Pre-fix, a V1 file going through the V1→V2→V3→V6→V7 chain only had
a transient `.v1.backup` written by the V1→V2 step itself, and that
backup was removed on V1→V2 success — leaving no rollback artifact if
the subsequent destructive steps (split-graph or v6→v7 rename) failed.
V2 files had no backup at all. Both gaps are now closed: the outer
backup is taken before the first per-step migration runs and is removed
only after the full V→V7 chain succeeds.
Users opening a V1 or V2 file with kanban 0.7.x+ via any normal entry
point (CLI command, MCP tool call, TUI startup) will now see a
`.v1.backup` or `.v2.backup` preserved on disk if a mid-chain step
fails, mirroring the V3..V6 behaviour.
One subtle behaviour change for direct library consumers of the
`kanban-persistence-json` crate: invoking `Migrator::migrate(V1, V2,
path)` or the `V1ToV2Migration` strategy wrapper as a standalone
*V1→V2* step (not chained through to V7) no longer writes its own
`.v1.backup`. The per-step backup mechanism was removed in favour of
the outer V→V7 wrap, which doesn't fire for the standalone case.
Library consumers wanting backup protection should use
`Migrator::migrate(V1, V7, path)` instead, which provides the outer
wrap that covers the entire chain. No in-repo callers were affected.

### KAN-668 Fix Validate Release Sh Step 5 Silently Passing When Every Dry Run Fails (2026-06-07)

The release-tooling pre-publish validation now actually catches packaging
defects. Step 5 of `validate-release` previously ran `cargo publish --dry-run`
in offline mode and swallowed the resulting failure, so every release reported
"All crates passed dry-run validation" regardless of manifest state. Step 5
now runs `cargo package --no-verify` and fails the release on any non-zero
exit, so packaging defects (missing required fields, broken readme/license
file references, file-exclusion regressions) are caught before crates.io
publish rather than mid-publish where some sibling crates have already
shipped.
Internal dev-dependencies on sibling workspace crates are now path-only
(no version constraint), per the existing project convention. The previous
version constraints made `cargo package` fail to resolve sibling features
added between releases against the published version. Step 3 of
`validate-release` now enforces this convention so the regression cannot
recur.
No user-visible runtime change; this only affects the release pipeline's
ability to detect manifest defects before publishing.

## [0.6.0] - 2026-05-15 ([#276](https://github.com/fulsomenko/kanban/pull/276))

### CAT-323 Fix Misleading Card Not Found Error When Board File Does Not Exist (2026-05-15)

Running `kanban missing.json card get KAN-1` (or any subcommand) when the
file does not exist now reports `Board file not found: 'missing.json'`
instead of the misleading `Card not found: 'KAN-1'`. The check covers
every path that can supply the file — positional argument, `KANBAN_FILE`
environment variable, and `storage_location` in the config file.
`board create` previously had an implicit dual role: it created the domain
entity AND initialised the storage file when it did not exist yet. That
responsibility has moved to `kanban <file>` with no subcommand. Running
`kanban newboard.json` now creates an empty storage file if one does not
exist and exits cleanly, making it safe to use in scripts and CI without a
live terminal. In a TTY the TUI launches as before.

### Other Changes (2026-05-15)

Refactor editor functionality to handle arbitrary EDITOR strings
- Allow the user-defined EDITOR to fully determine what editor launches and how, while preserving limited fallback behavior to `notepad` and `vi` for Windows and non-Windows respectively
- VS Code is still broken due to issues with `code --wait`, so editors that stay in the terminal are heavily preferred
- Vim-like editors are the most well-tested for this project and expected to work on every OS without issue
- Separate installs are currently recommended for Windows and WSL, as switching between them with the same binary can trigger consistent recompiles
- On Windows, it is strongly recommended to set your `EDITOR` to a program that is in your `PATH`, for example `$env:EDITOR = "vim.exe"` in PowerShell. Path resolution for Windows-like paths in your `EDITOR` will cause issues.

### KAN-328 Sprint Filter Toast (2026-05-15)

Pressing `t` to toggle the active-sprint filter on a board that has no
active sprint now surfaces an error banner reading "No active sprint set
for filtering" instead of failing silently. Previously the keypress
appeared to do nothing while quietly emitting a warning to the trace log,
leaving users confused about why the card list did not change.

### KAN-400 Accept Names Everywhere (2026-05-15)

Every CLI command and MCP tool now accepts a human-readable name (or sprint
number) anywhere it previously required a raw UUID. Plain UUIDs continue to
work, so existing scripts that already use UUIDs still resolve correctly.
You can now write things like:
```
kanban board get Kanban
kanban column list --board Kanban
kanban sprint activate yarara-release
kanban sprint get 15
kanban card create --board Kanban --column TODO --title "Hi"
kanban card move KAN-12 --column Doing
kanban card move-cards --cards KAN-1,KAN-2 --column Doing
kanban card assign-cards-to-sprint --cards KAN-1,KAN-2 --sprint yarara-release
```
The same input flexibility applies to every MCP tool. Board, column, and
sprint fields in tool schemas now read "UUID or name" (or "UUID, name, or
number" for sprints) instead of demanding a UUID. The batch tools
`archive_cards`, `move_cards`, and `assign_cards_to_sprint` take a JSON array
of card UUIDs or identifiers (for example `["KAN-1", "KAN-2"]`) in place of
the old comma-separated string.
**Breaking flag and field renames.** Now that these inputs accept names, the
old `--*-id` flag names and `*_id` schema fields were misleading and have
been replaced with the bare entity name:
CLI flags:
| Old                                  | New                              |
| ------------------------------------ | -------------------------------- |
| `--board-id`                         | `--board`                        |
| `--column-id`                        | `--column`                       |
| `--sprint-id`                        | `--sprint`                       |
| `--ids` (on `card archive-cards`, `card move-cards`, `card assign-cards-to-sprint`) | `--cards` |
Positional arguments now show `<BOARD>` / `<COLUMN>` / `<CARD>` / `<SPRINT>`
in `--help` output instead of the generic `<ID>`.
MCP tool input fields:
| Old                  | New              |
| -------------------- | ---------------- |
| `board_id`           | `board`          |
| `column_id`          | `column`         |
| `sprint_id`          | `sprint`         |
| `card_id`            | `card`           |
| `ids` (batch tools)  | `cards`          |
| `from_sprint_id`     | `from_sprint`    |
| `to_sprint_id`       | `to_sprint`      |
No aliases are kept. Update scripts and MCP clients to the new spellings.
When a name does not match, the error tells you exactly what is available,
for example: `Column 'done' not found. Available: 'TODO', 'Doing', 'Complete'`.
When a name is ambiguous across boards, the error names the boards in
conflict and asks you to disambiguate by UUID or a unique name.
For `card move-cards` and `card assign-cards-to-sprint`, the selection must
now share a single board so the target column or sprint can be resolved
unambiguously within it; mixing cards from different boards produces a clear
"Batch operation requires all cards on the same board" error.
Names are case-insensitive. Sprints accept either a name (matched against
the board's stored sprint names) or a sprint number. Cards accept their
prefix-number identifier (such as `KAN-5`) or a bare card number, in
addition to the full UUID.
The TUI is unchanged in this release, but the same resolver functions are
now available to it for future text-input features (command palette,
jump-to-board, and so on).

### KAN-455 No Scrolling In Board Edit View Sprint And Column Lists (2026-05-15)

The sprint and column lists in the board edit view, and the sprint
section of the card list filter popup, now scroll to keep the selected
item visible. Previously these three lists tracked the j/k cursor but
never scrolled, so items past the visible area of the panel were
unreachable on small terminals or on boards with many sprints or
columns.
Scrolling matches the minimal-scroll behavior of the main card list:
the viewport only shifts when the cursor crosses an edge, so navigating
back and forth inside the visible area no longer reshuffles the list.

## [0.5.1] - 2026-05-14 ([#270](https://github.com/fulsomenko/kanban/pull/270))

### KAN-449 Make Apply Config Edit Test Sandbox Safe (2026-05-14)

Make settings_ui_tests `apply_config_edit` non-default-content test sandbox-safe (KAN-449)
- `test_apply_config_edit_with_non_default_content_writes_config` now pins `configuration_location` to a `tempfile::tempdir()` path before building the DTO. Without this, `AppConfigDto::from_config` resolves `configuration_location` via `effective_configuration_location` → `dirs::config_dir()` → `$HOME/.config/kanban/config.toml`, and `config::save`'s `create_dir_all` fails with `EACCES` in build sandboxes (nixpkgs, etc.) where `$HOME` is non-writable.
- No production code change. Same failure class as the 2026-05-07 nixpkgs-update log that KAN-396 closed for the other `apply_config_edit` tests; this is the one new instance that landed in #267 and slipped past that fix.

## [0.5.0] - 2026-05-14 ([#251](https://github.com/fulsomenko/kanban/pull/251))

### KAN-330 Startup Choose Storage File Dialog (2026-05-14)

Show a "choose storage file" dialog on TUI startup when no file is configured (KAN-330)
- Opening `kanban` with no file argument, no `KANBAN_FILE` env var, and no `storage_location` config now shows a startup dialog explaining both modes instead of silently opening an ephemeral in-memory board
- The dialog has a JSON/SQLite radio (default JSON); pressing `Tab` toggles the selection and swaps the filename's extension to match (`.json` ↔ `.sqlite`)
- The filename input is pre-filled with `boards.json` and shows a "Will be saved at: <abs path>" preview that updates as you type — pressing Enter creates the file at that path
- Pressing Escape dismisses the dialog and continues in memory, with the existing `x` export available to save work to a file at any time
- Choosing a file fully adopts that backend: the in-memory state is transferred to the new on-disk backend, the file is created, undo state is reinitialised, and subsequent changes (creating boards, etc.) are persisted normally
- If the chosen path cannot be opened (e.g. parent directory missing) the dialog stays open with the input preserved and an error banner explains what went wrong, so the user can correct the path and retry
- Layout reads top-to-bottom as description → filename input + path preview → format selector → action keys, with `x`, `Tab`, `Enter`, and `Esc` rendered in bold so the keyboard hints stand out from the surrounding prose

### KAN-332 Require Explicit File Path No Implicit Kanban Json Default (2026-05-14)

Require explicit file path — no implicit kanban.json default (KAN-332)
- Running `kanban <subcommand>` without a file argument, `KANBAN_FILE` env var, or `storage_location` config setting now fails with a clear error that lists all three ways to provide a file, instead of silently falling back to `kanban.json` in the current directory
- `kanban` with no args and no configured file now opens the TUI backed by an in-memory store instead of silently creating `kanban.json` — the TUI is fully usable without a file; data is not persisted until a storage location is configured from within the settings
- `kanban` with `KANBAN_FILE` or a `storage_location` config setting continues to open the TUI with that file as before
- `kanban completions` and `kanban migrate` are not affected — they do not operate on a data file
- README Quick Start updated to remove the implication that `kanban.json` is created automatically on first run

### KAN-394 Mcp Sync Card Status With Completion Column (2026-05-14)

Fix: sync card status ↔ completion column across CLI, MCP, and TUI (KAN-394)
Card status and column position now stay in lockstep with the board's completion column, regardless of which surface initiates the change:
- Marking a card as done via `kanban card update --status done` (CLI), the MCP `update_card` tool, or the TUI's `c` key automatically moves it to the board's resolved completion column and stamps `completed_at`.
- Moving a card *into* the completion column via CLI `kanban card move`, MCP `move_card`, the TUI's `h`/`l` keys, or any of the multi-select batch equivalents now sets `status=done` and stamps `completed_at`. Moving back out clears both.
- Multi-select batch operations (`c`, `h`/`l` on multiple cards, sprint-detail batch toggle) execute as a **single undo unit** — one `undo()` reverses every card and every chained command together — and produce **distinct positions** in the destination column instead of all colliding on the same one.
- Atomic updates that already specify both `column_id` and `status` explicitly are respected as-is; auto-sync only fires when the caller leaves one side unspecified.
Internally, the sync is orchestrated at the service layer (`KanbanContext::update_card`, `move_card`, `update_cards`, `move_cards`) by composing chained commands on top of the existing `execute(Vec<Command>)` atomic-batch infrastructure. Domain commands (`UpdateCard`, `MoveCard`, `MoveCards`) remain pure single-responsibility primitives. A new trait method `KanbanOperations::update_cards(Vec<(Uuid, CardUpdate)>)` provides the batched entry point used by the TUI multi-select handlers.

### KAN-397 Ci Wire Aur Publish Into Release Workflow (2026-05-14)

Wire AUR publish into release workflow
- Move AUR publish steps inline into release.yml so they run automatically on every release
- Remove the dead `release: [published]` trigger from aur-publish.yml (GitHub Actions does not fire it when GITHUB_TOKEN creates the release)
- Keep aur-publish.yml as a workflow_dispatch fallback for manual re-runs

### KAN-403 Regression Card Selector Newly Created Card (2026-05-14)

After creating a new card in the TUI, the selector now jumps to the new card immediately — so the very next action (edit, move, mark complete, open details) lands on the card you just made. Previously, when another card was already selected, the selector stayed on that prior card and the next keystroke acted on it instead.
This restores the demo-recording flow (Beat 2 creates a card, Beat 3 edits it) and matches the pre-regression behaviour.

### KAN-405 Json Backend Should Not Persist Command Log Between Sessions (2026-05-14)

Fix undo crash and strip command log from persistence (KAN-404, KAN-405)
- Undo is now in-session only for all backends — the command log is never written to `kanban.json` or SQLite
- Opening a file with a stale `commands` section no longer causes a crash or corrupts board state when pressing undo
- Existing data files with embedded command logs are cleaned up on the next open — JSON files are rewritten in place and SQLite files have the legacy `command_log`/`undo_state` tables dropped. Both backends announce the cleanup via the application log
- After upgrading, downgrading to a pre-405 build is not supported on SQLite databases — the legacy `command_log` and `undo_state` tables are dropped on first open
- Card sort is now deterministic when multiple cards tie on the primary sort key — tied cards order by ascending `card_number` regardless of how the backend yielded them, so cards no longer visibly jump on every render
- Archiving a card and triggering the resulting column compaction now form a single undo step instead of two, so one undo restores the previous state cleanly
- Archive selection now stays anchored to the focused card's column when archiving across multiple columns, instead of jumping to an unrelated card

### KAN-406 Sprint Assignment Dialog Group Sprints By Status With Completed Sprints In Separate Section (2026-05-14)

Group sprints by status in the sprint assignment dialog (KAN-406)
- Sprint assignment dialog (single-card and multi-card) now splits sprints into two headed sections: `Active / Planned` and `Completed / Ended`.
- Completed sprints render in green, Ended sprints (Active sprints whose `end_date` has passed) in red, so retrospective assignment targets are visually distinct.
- Cards can now be assigned to Completed and Ended sprints — useful for logging work against past sprints in retrospect.
- `j`/`k` navigation skips section headers; the dialog scrolls to keep the selected entry on-screen when the list overflows the viewport.
- When the list is scrolled past a section's header, the relevant header label stays pinned at the top row so the active section is always visible.
- `Cancelled` sprints remain hidden.

### KAN-418 Fix Kanban V Output (2026-05-14)

Fix `kanban -V` / `--version` / `--help` output (KAN-418)
- `kanban -V` and `kanban --version` now write to **stdout** with exit code **0** instead of stderr with exit 1, and no longer carry the spurious `Error:` prefix
- The trailing blank line after the version output is gone — output ends in a single newline
- `kanban --help` is fixed by the same path: stdout, exit 0, no `Error:` prefix
- Real argument errors (e.g. unknown flags) are unaffected — they continue to surface on stderr with a non-zero exit code
- The `commit:` line in `-V` output is still omitted when no commit hash is available at build time (e.g. `cargo install kanban` from crates.io)

### KAN-419 Show Sprint History On Cards With 1 Plus Sprint Assigned (2026-05-14)

Show sprint history on cards with 1+ sprint assigned (KAN-419)
- Sprint history box now appears in the card details view as soon as a card has 1 or more sprints assigned, instead of requiring 2+ sprints
- This makes it easier to see what sprints a card is on without needing to view multiple sprint transitions

### KAN-420 Bump Minimum Rust Version (2026-05-14)

Bump minimum Rust version to 1.74 (KAN-420)
- `CONTRIBUTING.md` prerequisites now correctly state Rust 1.74+ instead of 1.70+
- `rust-version = "1.74"` added to the workspace `Cargo.toml` so `cargo` enforces the minimum at build time
- The actual floor is set by `ratatui 0.29` and `clap 4.5`, both of which declare a 1.74 MSRV

### KAN-421 Add Build Time Debug Info For Target Os And Cfg Flags (2026-05-14)

Add raw key event trace logging to EventHandler (KAN-421)
- Setting `RUST_LOG=trace` logs every raw key event (code, kind, modifiers) before the Windows key filter runs — on Windows this captures both Press and Release events, which is the exact signal needed to diagnose key-doubling issues

### KAN-426 Replace Cfg Gated Keyeventkind Filter (2026-05-14)

Make KeyEventKind::Press filter unconditional across all platforms (KAN-426)
- The Windows-only `#[cfg(target_os = "windows")]` gate on the key event filter is removed — the filter now runs on all platforms
- On Linux/macOS crossterm only emits `Press` events in standard terminal mode, so the filter is a no-op there; behaviour is unchanged on all platforms
- Removes platform-specific code divergence and makes the filter testable on any OS

### KAN-427 Lift Delete Board To Service (2026-05-14)

Lift `DeleteBoard` cascade orchestration from the domain layer to the service layer (KAN-427)
- `BoardCommand::Delete(DeleteBoard)` is now atomic — it only deletes the board record.
- The cascade (dependency-graph edges → active cards → archived cards → columns → sprints → board) is composed in `KanbanContext::delete_board` and executed as a single `execute(...)` batch, which gives one undo unit and snapshot-based rollback on partial failure.
- New `Command::Cascade(CascadeCommand)` variant groups the validation-bypassing cascade primitives: `DeleteCardEdges`, `DeleteCardsByColumns`, `DeleteArchivedCardsByColumns`, `DeleteColumnsByBoard`, `DeleteSprintsByBoard`.
- New `commands::cascade::delete_board(store, id)` is the canonical batch builder.
- New `DataStore::list_cards_by_columns` (SQLite-optimised) eliminates a per-column N+1 read in the cascade.
- User-visible behaviour is unchanged.

### KAN-428 Lift Move Cards To Service (2026-05-14)

Lift MoveCards batch position calculation from domain to service (KAN-428)
- Add pure `kanban_domain::card_lifecycle::compute_move_positions` that returns target positions for a batch move given the current column contents and the moving card IDs.
- Add pure helper `kanban_domain::card_lifecycle::dedup_preserving_order<T: Hash + Eq + Copy>(items: &[T]) -> Vec<T>`, used internally by `compute_move_positions` and by the service-layer move orchestration.
- Remove the `MoveCards` (`CardCommand::MoveMultiple`) domain command — its position-computation orchestration is now performed in the service layer.
- `KanbanContext::move_cards_detailed` and `KanbanContext::move_cards` build a batch of atomic `MoveCard` commands plus the existing chained status updates, executed in a single `execute` call (one undo unit, snapshot rollback on failure).
- `build_move_cards_batch` performs a single batch-level WIP pre-check using the column listing it already fetches for position computation, so a `WipLimitExceeded` error from a batch move is reported once at the batch level instead of per-card. The pre-check compares against the deduplicated mover count, so callers passing duplicates that would fit under the limit are not falsely rejected.
- `InMemoryStore` is now indexed by column: `count_cards_in_column`, `count_cards_in_column_excluding`, and `list_cards_by_column` run in O(column_size) instead of O(total_cards). The index is maintained transactionally across `upsert_card`, `delete_card`, `delete_cards_by_columns`, and `apply_snapshot`. SQLite already does the equivalent indexed lookup via `WHERE column_id = ?`, so behaviour is consistent across backends.
- `KanbanContext::move_cards` and `move_cards_detailed` validate input ids via per-id `backend.get_card(id)` instead of an upfront `list_all_cards()` HashSet — strictly cheaper for typical small batches. Validation is consolidated inside `build_move_cards_batch` so an unknown id surfaces as `not_found` before the WIP pre-check can miscount it. `move_cards_detailed` also dedupes its input upfront so both `succeeded` and `failed` report each id at most once.
- **Behaviour change**: `KanbanContext::move_cards` (and the MCP `move_cards` tool) now error and roll back the entire batch when any input card ID is unknown, instead of silently dropping invalid IDs. Callers that need partial-success semantics should use `move_cards_detailed`, which continues to report per-ID failures without rolling back the rest of the batch.

### KAN-430 Lift Migrate Sprint Logs To Service (2026-05-14)

Lift MigrateSprintLogs from domain to service layer (KAN-430)
- The `CardCommand::MigrateSprintLogs` domain command and its associated struct are removed
- A new `KanbanContext::migrate_sprint_logs()` method takes its place — wraps the pure `card_lifecycle::migrate_sprint_logs()` function with the read → transform → persist-changed loop
- TUI invokes the service method directly via a new `TuiContext::migrate_sprint_logs()` delegation
- Behaviour change: this is now a pure data migration that does not record on the undo stack — sprint-log backfills should not be undoable

### KAN-431 Extract Update Sprint Validators (2026-05-14)

Refactor UpdateSprint to extract validators into pure functions (KAN-431)
- Extract `validate_card_prefix_not_locked`, `validate_card_prefix_unique`, and `allocate_sprint_name` from the inline body of `UpdateSprint::execute`
- Slim `execute` into a thin coordinator that calls the extracted helpers in sequence
- Behavior is unchanged — existing integration tests pass without modification; new focused unit tests added for each extracted function

### KAN-434 Collapse Singular Service Methods (2026-05-14)

Service layer cleanup: singular card mutations now share orchestration with their batch counterparts (KAN-434)
- `update_card` is a one-line shorthand over `update_cards(vec![(id, updates)])`. The status ↔ completion-column auto-sync now fires symmetrically on `update_card` as well — a column-only update into the completion column auto-sets `status=Done`, and a column-only update out of it clears `Done`. Previously only status-driven updates triggered the column move, so column-only callers silently missed the sync. No production caller exercised that path before this release, so existing behaviour is preserved and the gap is closed.
- `assign_card_to_sprint` is a one-line shorthand over `assign_cards_to_sprint(vec![card_id], sprint_id)`. Behaviour is unchanged — both implementations dispatched the same underlying domain command.
- Both singulars retain their original public signature (`KanbanResult<Card>`) and trailing `get_card` for the return value. CLI, MCP, and TUI delegations are untouched.
The design principle: **singular builds on plural, not the other way around.** The atomic-transaction infrastructure (`KanbanContext::execute(Vec<Command>)`) is the fundamental unit at the service layer; the per-card singular is a convenience wrapper for the batch-of-one case. This keeps orchestration in one place — when future tweaks land (e.g. the per-board auto-sync opt-out tracked as KAN-432), they only need to touch the plural.

### KAN-435 Sprint Detail Card Lists (2026-05-14)

The sprint-detail card lists now behave more like the main-board lists:
- **Scrolling works.** Pressing `j` / `k` past the visible viewport in either the Uncompleted or Completed panel scrolls the list to keep the selected card on-screen. Previously the selection moved off-screen and got truncated. Both panels scroll independently of each other.
- **Multi-select works on the Completed panel.** `v` and `V` now toggle multi-selection on completed cards in addition to uncompleted ones. Batch actions you initiate from sprint detail can target either panel.
- **Movement actions are enabled on both panels.** Action configs are aligned — every card action available on the main-board list is also available here.
- **Sort order applies on populate.** Opening a sprint detail with a non-default board sort (e.g. priority, due date) now shows both panels already ordered the way the main board orders. Previously the lists used raw iteration order until you opened the sort dialog manually.
Known gaps remaining (tracked as follow-up cards):
- Search filter (`/` query) does not yet propagate to sprint-detail panels on every frame — only on initial populate.
- Toggling a card from Completed back to Uncompleted in sprint detail still routes to the second-to-last board column (KAN-394 default) rather than the card's pre-completion column. The original-column tracking the user proposed is a separate change.

### KAN-445 Fix Validate Path Windows Unc (2026-05-14)

Fix Windows path handling across `validate_path`, TUI startup, and storage migrations (KAN-445)
- On Windows, launching `kanban` with an existing data file (e.g. `kanban
  kanban.json`) no longer fails with the misleading error `Path traversal
  not allowed: 'kanban.json' resolves outside current directory`
- The path validator now uses `dunce::canonicalize`, which returns the
  ordinary `C:\…` form on Windows instead of the verbatim `\?\C:\…` UNC
  form that `std::fs::canonicalize` emits. The traversal guard's prefix
  comparison against the current working directory now succeeds for paths
  inside the cwd, as intended
- The current working directory is canonicalized through the same path,
  so the comparison is robust even when the cwd itself is in non-canonical
  form (e.g. a UNC-shaped Windows cwd, or a `/var` → `/private/var`
  symlink on macOS)
- The TUI's startup `--file` resolution follows the same canonical form,
  so `app_config.storage_location` no longer leaks `\?\C:\…` paths into
  settings rendering, migration source paths, and other downstream
  consumers
- Absolute paths that point at existing files are likewise returned in
  their plain form, so downstream consumers no longer see surprise UNC
  prefixes leaking out of the service layer
- On Windows, a failed storage migration (`kanban migrate`) now actually
  removes the partially-written destination file instead of leaving an
  orphan that blocks retries. The SQLite store now exposes an async
  `close()` that drains its connection pool before the cleanup `remove_file`
  runs — Windows refuses to delete files with live handles, and the
  previous `drop(store)` was synchronous-only and didn't wait for in-flight
  connections. POSIX behaviour is unchanged
- No change to the path traversal protection — escapes via `..` are
  still rejected

### Other Changes (2026-05-14)

Fix duplicated key presses on Windows
- Filter out non-Press KeyEventKind variants on Windows so each keystroke registers once instead of twice (Press + Release)
- Resolves text input duplicating, backspace deleting two characters at a time, and the help menu not staying open
- Linux behavior unchanged (compile-time cfg gate)

## [0.4.1] - 2026-05-07 ([#242](https://github.com/fulsomenko/kanban/pull/242))

### KAN-396 Fix Tui Make Settings Config Edit Tests Sandbox Safe For Nixpkgs (2026-05-07)

Fix settings_config_edit_tests failing in Nix build sandbox
- 5 tests in kanban-tui called apply_config_edit without a configuration_location
  in the JSON, causing save() to fall back to $HOME/.config/kanban/config.toml
- The Nix sandbox sets $HOME to a non-writable stub, so create_dir_all failed
  with Permission denied
- Fix: each test now creates a TempDir and passes its path as configuration_location
  so save() writes to $TMPDIR (writable in sandbox) instead of $HOME/.config

## [0.4.0] - 2026-05-04 ([#208](https://github.com/fulsomenko/kanban/pull/208))

### CAT-245 Surface Command Errors To User Via Banner In Tui Handlers (2026-05-04)

Adds an in-app error log panel that captures WARN and ERROR tracing events
without corrupting the TUI display.
Previously, `tracing::warn!` and `tracing::error!` calls would write directly
to stderr during raw mode, bleeding into the terminal buffer and garbling the
UI. Log output was also lost once the session ended with no way to review it.
The fix is two-pronged. A custom `InMemoryLogLayer` replaces the stderr
subscriber in TUI mode, intercepting all WARN/ERROR events into a shared
in-memory buffer. The buffer is then surfaced through a dedicated `ErrorLog`
panel that auto-opens whenever a new ERROR is captured, and can be toggled
on demand with F12 and dismissed with Escape. The footer shows a `[!] N errors`
badge while there are unread errors.

### CAT-260 Invert Storage Backend Plugin Architecture (2026-05-04)

- refactor(cli): extract run_with_args from run to enable injection of CLI args in tests
- fix(service): include root cause in export_to_sqlite error when sqlite backend is absent
- feat(cli,mcp): add json/sqlite forwarding features; gate with_defaults on cfg
- fix(cli): early-return Completions before no-backends guard
- refactor(tui): drop direct backend deps, use kanban_service::default_registry()
- refactor(mcp): drop direct backend deps, use kanban_service::default_registry()
- refactor(cli): drop direct backend deps, use kanban_service::default_registry()
- feat(service): add json/sqlite optional features and default_registry()
- fix(mcp): add empty-registry guard, use shared validate_path, remove local fn
- fix(cli): add empty-registry guard, validate file path, align tracing with env-filter
- refactor(service): extract shared validate_path from kanban-mcp
- refactor(service): add StoreManager::has_backends
- refactor(persistence): add StoreRegistry::is_empty
- refactor(cli): restrict internal module visibility to pub(crate)
- fix(service): improve export_to_sqlite error for unregistered sqlite backend
- fix(cli,mcp): use try_init to prevent double-init panic
- docs(service): document export_to_sqlite registry requirement
- fix(mcp): warn on backend auto-correction in McpContext
- refactor(cli,mcp): invert storage backend ownership via builders
- feat(service): introduce StoreManager with injectable StoreRegistry

### CAT-264 Lift Undo Redo Historymanager Into Kanbancontext (2026-05-04)

History-aware execute, StateManager slimming, and TuiContext encapsulation
- Unify `execute()` and `execute_batch()` into a single `execute(Vec<Box<dyn Command>>)` — fixes spurious undo-on-failure bug and provides one uniform API with atomic rollback semantics
- Make `execute()` capture undo history by default — all `KanbanOperations` consumers get undo/redo for free
- Add native batch commands (`ArchiveCards`, `MoveCards`, `AssignCardsToSprint`) with single undo entry
- Extract `clear_history()` from `reload()` — callers decide whether to clear
- Move conflict detection (`has_conflict`/`set_conflict`/`clear_conflict`) from StateManager to KanbanContext
- Slim StateManager to purely a save coordinator (channels + file watcher)
- Add MCP `undo` and `redo` tools
- Encapsulate `TuiContext` by removing `Deref` and making `inner` private
- Remove all `_mut()` accessors from `TuiContext`, routing every mutation through domain commands
- Add `ImportEntities`, `ApplyBoardSettings`, `ApplyCardMetadata`, `CompactColumnPositions`, `MigrateSprintLogs` commands
- Lift sprint counter/name logic into `CreateSprint` command, eliminating caller-side board mutations

### CAT-302 Starting The Tui Doesnt Select A Board (2026-05-04)

- feat(tui): preselect first board and refresh card view on startup
- test(tui): preselect first board and refresh card view on startup

### CAT-312 Adjust Landing Roadmap (2026-05-04)

- fix(web): correct completed elements output

### CAT-341 Redesign Card Identifier Model Drop Stored Prefixes Lock Board Sprint Prefix Simplify Counters (2026-05-04)

- fix(persistence-json): renumber colliding cards instead of aborting V2→V3 migration
- refactor(tui): remove assigned_prefix management from sprint assignment handlers
- test(service,persistence): update contract tests for card_counter
- fix(mcp,cli): remove dead card_prefix/assigned_prefix fields from CardUpdate
- feat(persistence-sqlite): schema v1→v2 migration; card_counter; drop prefix columns
- feat(persistence-json): add V2→V3 migration; strip prefix fields, set card_counter
- refactor(domain): update all Card::new call sites to drop prefix argument
- feat(domain): lock sprint card_prefix after card assigned; enforce prefix uniqueness
- feat(domain): lock board card_prefix after first card is created
- feat(domain): two-level identifier resolution (sprint.card_prefix → board.card_prefix)
- feat(domain): drop assigned_prefix and card_prefix from Card; simplify Card::new
- feat(domain): replace prefix_counters with card_counter on Board
- feat(persistence): add FormatVersion::V3

### KAN-159 Implement Sqlite Storage Backend (2026-05-04)

- docs: add .db extension to SQLite backend documentation
- test(service): add make_store test for .db extension
- fix(service): use store instance_id instead of throwaway UUID in save
- docs(service): document registry registration order rationale
- fix(persistence-json): exclude SQLite extensions from catch-all match
- feat(persistence-sqlite): add .db extension to SqliteStoreFactory
- docs(web): update landing page for SQLite backend support
- docs(service,cli,mcp): update READMEs for pluggable storage
- docs(persistence): add READMEs for JSON and SQLite backends
- docs(persistence): rewrite README as trait abstraction layer
- docs: update workspace structure and diagrams for pluggable persistence
- fix(persistence-sqlite): replace len comparison with is_empty in concurrent test
- test(persistence-json): align roundtrip test with shared snapshot
- refactor(persistence): replace hardcoded make_store with StoreFactory registry
- fix(persistence-sqlite): wrap load in read transaction and batch sync deletes
- docs(persistence-sqlite): document delete-and-reinsert pattern in upserts
- fix(persistence-sqlite): add points range validation
- refactor(persistence-sqlite): replace fragile enum parsing with parse_enum helper
- test(persistence-sqlite): add concurrent access test
- fix(persistence-sqlite): narrow mutex scope in save and add schema migration skeleton
- fix(service): remove dead let _ = ext binding
- fix(persistence-sqlite): require NOT NULL fields in upserts instead of silent defaults
- fix(persistence-sqlite): propagate parse errors for optional UUID and DateTime fields
- fix(persistence-sqlite): narrow sqlx features with default-features = false
- test(service): strengthen make_store no-extension test with save/load roundtrip
- refactor(persistence-sqlite): deduplicate fully_populated_snapshot in roundtrip test
- fix(service): make_store returns Result instead of panicking
- fix(persistence-sqlite): deterministic card order, async mutex, builder API, and pool size
- fix(persistence-sqlite): validate NOT NULL fields and sync edges incrementally
- fix(persistence-sqlite): return errors for unknown enum variants instead of silent fallback
- docs(persistence-sqlite): document missing FK rationale on card_edges table
- test(cli): add sqlite-to-sqlite migration roundtrip test
- test(persistence): add conflict detection contract test for stale metadata
- fix(service): guard .db extension when sqlite-storage feature is disabled
- refactor(persistence-sqlite): move WAL pragma to connection options and document sprint_logs FK
- refactor(persistence-sqlite): split sqlite_store.rs into helpers, builders, and upserts modules
- style: apply cargo fmt across workspace
- refactor(persistence): replace contract test glue with macro
- test(cli): add bidirectional migration tests
- refactor(cli): remove direct persistence crate dependencies
- feat(cli): make migrate command backend-agnostic
- refactor(persistence): remove tests superseded by contract suite
- test(persistence): wire contract tests to JSON and SQLite backends
- feat(service): add test-helpers feature with contract test suite
- test(service): add make_store factory dispatch tests
- refactor(service): extract shared make_store factory from CLI, MCP, and TUI
- feat(persistence): add instance_id() to PersistenceStore trait
- fix(persistence-sqlite): prevent silent data degradation on load
- fix(persistence-sqlite): normalize schema types and add missing constraints
- refactor(persistence): delete dead store/ and migration/ modules
- test(persistence-sqlite): add KanbanContext integration tests for SQLite backend
- test(persistence-sqlite): add dependency graph edges to roundtrip test
- feat(persistence-sqlite): normalize schema — replace JSON columns with relational tables
- fix: update error types and imports after rebase onto develop
- docs(contributing): add 'adding a domain field' checklist for schema enforcement
- test(persistence): add fully-populated roundtrip tests for JSON and SQLite plugins
- feat(domain): add PartialEq to domain types and graph primitives for roundtrip test assertions
- feat(cli/mcp/tui): wire up persistence plugin architecture
- feat(service): decouple KanbanContext from concrete persistence implementations
- feat(persistence-sqlite): add SQLite storage backend with typed struct enforcement in row_to_* functions
- feat(persistence-json): add JSON file store plugin crate
- feat(persistence): refactor trait crate to remove embedded store implementations
- feat(ci): add persistance-* crates to publish script
- fix(tui): remove unused PersistenceStore import missed during rebase
- fix(tui): restore TuiSnapshot export and fix SaveChannel type after rebase conflict
- fix(sqlite): address code review feedback
- refactor(sqlite): use Table enum instead of string literals
- fix(sqlite): use transaction for all save operations
- fix(tui): resolve clippy warnings for type complexity and unused import
- feat(tui,cli): add pluggable storage backend support
- feat(persistence): add JSON to SQLite migration utilities
- feat(persistence): implement SqliteStore with PersistenceStore trait
- feat(persistence): add SQLite schema for kanban data

### KAN-171 Replace Silent Failures With Proper Errors (2026-05-04)

- fix(domain): replace silent failure with NotFound error in CreateSubcardCommand (ef6aa323bdeeca39a07eb6afa273901719158b5f)
- fix(domain): replace silent failures with NotFound errors in sprint commands (6828c75d20bff02169e4f04e41d0b5fdc54de0e4)
- fix(domain): replace silent failure with NotFound error in UpdateColumn (a70a5c449f8236d8cb19e2ee59bec6fd3d9779fd)
- fix(domain): replace silent failures with NotFound errors in card commands (00d17452e29ed77e4de1edcdeaa69b7aec5cd878)
- fix(domain): replace silent failures with NotFound errors in board commands (d3810135a1131be6b0e9ce5acc4643248443433b)
- feat(domain): add CommandContext lookup helpers that return NotFound errors (0e2817bb9573a2e60bb0734f5b5b691ac04b610b)

### KAN-210 Carry Over Cards From Ended Sprint (2026-05-04)

- feat: rebind carry-over from R to M, always moves all uncompleted cards
- test: verify carry_over_sprint_cards skips Done cards
- feat: add R carry-over keybinding to sprint detail help
- feat: add R carry-over and bulk c/d actions in sprint detail view
- feat: add carry-over sprint popup navigation and confirm handler
- feat: trigger carry-over dialog on sprint completion with uncompleted cards
- feat: add CarryOverSprintDialog render component
- feat: add CarryOverSprint dialog mode and state
- feat: add carry_over_sprint_cards MCP tool
- feat: add sprint carry-over CLI subcommand
- feat: implement carry_over_sprint_cards on KanbanContext
- feat: add carry_over_sprint_cards to KanbanOperations trait

### KAN-211 Disambiguate Card Identifier Lookup Across Boards (2026-05-04)

- test: add CLI integration tests for ambiguous identifier resolution
- feat: return all matches from card get for ambiguous identifier
- test: add find_cards_by_identifier integration tests for MCP context
- feat: return ambiguity error when multiple cards match identifier
- refactor: rename find_card_by_identifier to find_cards_by_identifier returning Vec

### KAN-230 Submit Kanban To Aur (2026-05-04)

- ci: add AUR auto-publish workflow on release
- docs: add AUR installation instructions

### KAN-232 Fix C Key Can No Longer Complete Sprint From Sprint Detail View (2026-05-04)

- fix: suppress no planning sprint toast on c key sprint completion
- fix: restore c key sprint completion from sprint detail view

### KAN-233 Sync Web Index Html Roadmap With Readme Md (2026-05-04)

- feat: add roadmap item

### KAN-235 Per Layer Error Types Domainerror Persistenceerror Kanbanerror (2026-05-04)

- refactor(mcp,cli): use kanban_domain error types
- refactor(tui): use kanban_domain error types
- refactor(service): use kanban_domain::KanbanError with typed constructors
- feat(persistence): add PersistenceError/PersistenceResult
- feat(domain): add DomainError, DependencyError, and KanbanError wrapper
- refactor(core): slim to CoreError/CoreResult, remove KanbanError

### KAN-256 Fix Sqlite Db File Loading Read To String On Binary File (2026-05-04)

- fix: load SQLite files via persistence store instead of read_to_string

### KAN-258 Unify Initial File Loading Path Follow Up To Kan 256 (2026-05-04)

- test(tui): update tests to use async load_initial_state()
- fix(tui): unify initial file loading into async load_initial_state()
- feat(persistence-json): implement JSON content detection with BOM support
- feat(persistence-sqlite): implement SQLite content detection via magic bytes
- feat(persistence): add content-based detection to StoreFactory trait

### KAN-259 Make Sqlite A Default Feature In Kanban Cli (2026-05-04)

- feat: make sqlite-storage a default feature and remove redundant sqlite feature flags

### KAN-263 Rework Migrate Cli Backend As Positional Arg Filename As Option (2026-05-04)

- feat(cli): rework migrate command to use positional backend arg
- feat(service): add make_store_for_backend for explicit backend selection
- feat(persistence): add create_by_name and available_backend_names to StoreRegistry

### KAN-274 Settings Page Ui (2026-05-04)

#### Settings page UI (`S`)
Press `S` from the boards view to open a two-column settings screen:
- **Configuration** panel — editing format, card/sprint prefixes, storage backend and location, config format and path. Navigate with `j`/`k` across rows, `h`/`l` or `1`/`2`/`3` to jump between panels.
- **Config File** panel — shows the resolved config path, whether it is loaded, and the serialization format.
- **Storage** panel — shows backend and data-file path; bottom row triggers the export dialog.
Press `e` or `Enter` (on Configuration panel) to open the config in an external editor. The file format respects `editing_format` (json or toml). Changes are validated and applied live; invalid values are rejected with an error banner.
#### Storage backend switching
Changing `storage_location` in the editor triggers an async migration: data is copied to the new file, the store swaps in-place, and the UI reloads. If the destination already exists, data is loaded from it instead of migrated. The source backend is auto-detected from the file extension; mismatches between the configured backend and the actual file are corrected automatically with a warning.
#### Export boards dialog (`x` in Settings)
Opens a board-selection checklist, then an options step to choose JSON or SQLite output and set a filename. JSON export is synchronous; SQLite export is async and reports success or failure via a banner when complete.
#### `kanban migrate` CLI
```
kanban migrate <source> <backend> [--output <path>] [--source-backend <override>]
```
Source backend is auto-detected from the file extension. The output path defaults to the source stem with the target backend's extension.
#### Config persistence (`~/.config/kanban/config.toml`)
Config is written only when at least one value differs from the compiled-in defaults. Default values are stripped before saving so the file stays minimal. Both TOML and JSON serialization formats are supported (`configuration_format`). The `editing_format` field now accepts `"toml"` in addition to `"json"`.
#### Service layer additions
- `kanban_service::config::resolve_storage_location` — resolves relative storage paths to absolute (cwd join extracted from `kanban-core`, which is now a pure data crate).
- `kanban_service::migrate_store` — copies a snapshot between any two stores.
- `kanban_service::validate_and_load_store` — opens an existing store and verifies it is readable.
- `kanban_service::detect_backend` — infers the backend from a locator string.
- `KanbanContext::load_with_defaults` — convenience constructor used throughout tests.

### KAN-278 Hero Demo (2026-05-04)

Create polished hero demo for kanban TUI application
- Add pre-crafted JSON fixture with realistic development board
- Implement single VHS recording script showcasing core workflow
- Add Nix shell environment with vhs and neovim integration
- Create reproducible nvim wrapper for demo editing
- Build record script with automatic fixture reset
- Add comprehensive README documentation
- Replace fragile multi-tape setup with self-contained demo

### KAN-299 Extract Ui Rs Into Reusable Components And View Submodules (2026-05-04)

Splits the monolithic `ui.rs` (2,100 lines) in `kanban-tui` into focused, testable modules.
**New reusable components** (each with integration tests):
- `components/footer.rs` — keybinding footer bar
- `components/help_popup.rs` — help overlay and viewport height calculator
- `components/conflict_popup.rs` — file conflict and external-change dialogs
- `components/relationship_popup.rs` — parent/child card relationship picker
- `components/filter_popup.rs` — sprint/date/tag filter dialog
**View submodules** under `ui/`:
- `ui/mod.rs` — render entry point and dispatcher (~130 lines)
- `ui/main_view.rs` — main kanban board view
- `ui/settings_view.rs` — settings view
- `ui/card_detail.rs` — card detail view
- `ui/board_detail.rs` — board detail view
- `ui/sprint_detail.rs` — sprint detail view
- `ui/dialogs.rs` — thin dialog wrapper functions
No behaviour changes. All existing tests pass.

### KAN-300 Make Version Readout Of Web Landing Dynamic (2026-05-04)

- feat(web): inject version from workspace Cargo.toml at build time
- feat(web): replace hardcoded version with @VERSION@ placeholder

### KAN-305 Fix Config File Corruption And Unnecessary Writes (2026-05-04)

- fix(tui): clear cli_file_provided after migration so storage shows under Storage fields
- fix(tui): use correct selection indices for Active Storage rows in cli-only mode
- feat(tui): use Active Storage labels when storage source is CLI arg, Storage labels when config
- test(tui): add red-green tests for absolute path in Storage Location settings UI
- fix(tui): show resolved absolute path for Storage Location in settings UI
- fix(tui): unload cli_file_override when user explicitly provides storage in editor
- test(tui): add test for cli override unload when storage fields uncommented
- refactor(tui): extract is_storage_line helper; revert annotate editor change
- fix(tui): use annotate_storage_fields in editor when CLI file override is active
- fix(tui): add annotate_storage_fields to show storage as active lines with comment
- fix(tui): don't inject absolute storage path when CLI arg matches config default
- fix(tui): reset config storage to original values when DTO storage is unchanged
- test(tui): add tests for startup-injected absolute storage path not written to config
- fix(tui): strip unchanged storage from DTO to prevent spurious config writes
- test(tui): add test for unchanged storage not written to config
- fix(tui): CLI-supplied storage path is always session-only
- test(service): fix vacuous temp-file leak assertion in config write test
- fix(tui): skip config save when editor exits without changes
- fix(service): atomic write for config file to prevent corruption
- fix(service): promote tempfile to regular dependency

### KAN-326 Hide Grayed Config Storage Rows When Storage Is Not Set In Config (2026-05-04)

Hide grayed config storage rows when storage not set in config
- Only show grayed 'Storage Backend' / 'Storage Location' rows in the Configuration panel when storage is explicitly configured (original_storage_backend or original_storage_location is Some)
- When config defines no storage and a CLI file overrides the default, only Active Storage rows are shown, avoiding the misleading implication that CWD-resolved defaults are configured values

### KAN-339 Address Pr 208 0 4 0 Code Review Feedback (2026-05-04)

- fix(ci): validate release tag and fix sed delimiter in aur-publish
- fix(domain): cap redo stack at MAX_HISTORY_DEPTH
- test(domain): add redo stack bounded test
- fix(domain): validate column exists before restoring card
- test(domain): add restore card column validation test
- feat(domain): enforce WIP limits in CreateCard, MoveCard, MoveCards
- fix(domain): enforce WIP limits in RestoreCard
- test(domain): add failing WIP limit enforcement tests
- test(domain): add WIP limit enforcement test for RestoreCard
- feat(domain): add WipLimitExceeded error variant and predicate
- test(domain): add error.rs predicate and From conversion tests

### KAN-348 Refactor Storage To On Demand Querying Instead Of Full Snapshot In Memory (2026-05-04)

#### Added
- **SQLite storage backend** — use `.sqlite`, `.sqlite3`, or `.db` file extensions to store kanban data in a relational database instead of JSON
- **Command-replay undo/redo** — all mutations are recorded as replayable commands with full history persistence across sessions
- **Indexed snapshots** — undo/redo on SQLite is O(1) via compressed snapshots stored alongside each command, eliminating full replay from baseline
- **Board ordering** — boards now have an explicit `position` field for deterministic sort order
- **Magic bytes detection** — CLI and MCP automatically detect whether a file is SQLite or JSON by reading file headers, with extension-based fallback for new files
#### Changed
- `undo()` and `redo()` now return `KanbanResult<bool>` instead of `bool`, propagating storage errors to callers
- Board import clears command history after completion — imported data is baked into the baseline snapshot and cannot be individually undone
- `MigrateSprintLogs` selectively persists only cards whose sprint logs actually changed, reducing unnecessary writes
#### Fixed
- SQLite databases created before the `card_counter` feature now auto-migrate on open instead of crashing with "no such column: card_counter"
- Input lag when holding navigation keys — buffered key events are now drained before each redraw
- TUI no longer renders at 60fps when idle — redraws are event-driven, reducing CPU usage to near zero when not interacting
- Eliminated O(n²) card cloning in the render loop (was cloning all cards per visible card per frame)
- Eliminated N+1 SQL query pattern when loading sprint logs and board auxiliary data on the SQLite backend
#### Removed
- `SqliteBlobStore` and `SqliteStoreFactory` — replaced by `SqliteStore` (formerly `SqliteDataStore`), wired directly through `StoreManager`
- `InMemoryDataStore` type alias — use `InMemoryStore` directly
- `UndoPointId` and snapshot-based undo-point methods from `DataStore` trait — superseded by command-replay undo
- Command log methods from `PersistenceStore` trait — moved to the dedicated `CommandStore` trait
#### Internal
- `DataStore` trait provides on-demand entity queries (get/list/upsert/delete) replacing full in-memory snapshot
- `CommandStore` trait handles command persistence and indexed snapshot storage
- `KanbanBackend` supertrait combines `DataStore + CommandStore` with manual impls per backend
- Create commands embed deterministic UUIDs for reproducible replay
- TUI render path reads from `ViewState` cache populated by `refresh_view()` — no storage queries during frame rendering

### KAN-364 Fix Tui Card Selection Opens Wrong Details (2026-05-04)

Fixed a bug where opening the card detail view would display the wrong card. The
detail view was resolving the selected card by indexing into
`cards_by_id.values()`, but `HashMap` iteration order is non-deterministic and
does not match the ordered position stored in `active_card_index`. This caused
the wrong card to be shown whenever the HashMap's internal order diverged from
the selection order.
The fix stores the selected card's UUID in `SelectionHub.active_card_id` when
entering the detail view and looks the card up directly by ID via the new
`App::get_card_for_detail_view` method, eliminating the ordering dependency.

### KAN-365 Block Quit During Migration With Double Q Ui (2026-05-04)

Pressing `q` while a storage migration is in progress no longer silently
abandons the migration. The app now shows a warning banner and requires a
second `q` to confirm the abort. If the migration completes before the
second `q` is pressed, the confirmation clears automatically and the next
`q` exits cleanly with no data loss.
This fixes a data loss scenario where triggering a JSON→SQLite migration
via the config editor and immediately pressing `q` would leave the
destination file unwritten.
Also fixes a startup regression where supplying an explicit file argument
(e.g. `kanban myboard.json`) was incorrectly treated as a SQLite file when
the config had `storage_backend = "sqlite"` set, causing a load error.

### KAN-366 Description Doesnt Load In Card Details (2026-05-04)

#### Fixes
- Card descriptions now display correctly when opening card details — previously the description field appeared empty even when content existed
- Editing a card or board field in the detail view now immediately reflects changes without requiring a manual refresh
- Empty card descriptions now show a placeholder prompt instead of a blank field
- Snapshot load errors during rendering are now logged as warnings instead of being silently swallowed
- Stale model reads after `execute_command` eliminated by capturing card/column UUIDs upfront before state mutation
- Archived cards are now indexed in `Model` for O(1) lookup and cached as a flat list to avoid per-frame clones
- Scroll offset is now preserved in `ColumnListsLayout.refresh_lists` after mutations
- Archived cards panel title is now dynamic (shows live card count) instead of hardcoded
- `ArchivedCardsView` is excluded from the global `q` quit intercept — `q` now closes the view instead of quitting the app
#### Refactors
- Replaced the manual `refresh_view()` call pattern with an automatic per-frame render loop (`prepare_frame`), eliminating a class of stale-data bugs where UI state could fall out of sync after mutations
- Introduced a `Model` struct as the single source of truth for all board, column, card, sprint, and dependency graph data rendered each frame
- Removed the intermediate `RenderData`/`ViewState` layer in favour of direct `Model` reads
- Removed granular cache-invalidation methods (`invalidate_boards`, `invalidate_cards`, etc.) — the per-frame full reload makes them unnecessary
- Removed cloning accessors (`boards()`, `sprints()`) from `TuiContext`; callers now read from `Model` or the domain snapshot directly
#### Features
- `SqliteStore` now implements `PersistenceStore` — `path` and `instance_id` fields added; `instance_id` is persisted in the `metadata` table and survives reopens
- `SqliteStoreFactory` added to `kanban-persistence-sqlite`, implementing `StoreFactory` with magic-byte content sniffing (`SQLite format 3\0`)
- `SqliteStoreFactory` registered first in `default_registry()` so SQLite files are detected by content before JSON extension matching
- `is_sqlite` / `open_sqlite` bypass removed from `McpContext` and `CliContext` — all storage backends now routed uniformly through the registry
- `VERSION` constant extracted to a shared module; MCP and CLI now share a single version string source
- MCP server handles `-V` / `--version` flag cleanly — responds with version string and exits without error output

### KAN-371 Kanban Sqlite Add Explicit Wal Checkpoint On App Exit (2026-05-04)

SQLite storage now flushes pending writes to the main database file after
every save. Previously, SQLite's WAL mode accumulated changes in a
`.wal` sidecar file that could grow to several MB between checkpoints,
meaning a backup of just the `.db` file could be missing recent data.
Every write — whether from the TUI, CLI, or MCP server — now triggers a
`PRAGMA wal_checkpoint(TRUNCATE)`, keeping the WAL file at near-zero size
after each operation. Backups of the `.sqlite` file are now always
complete and self-contained.

### KAN-383 Bug X In Archived Cards View Restores Card Instead Of Hard Deleting It Sqlite (2026-05-04)

#### Bug fix: permanently deleting an archived card no longer restores it as active (SQLite)
When using a SQLite-backed board, pressing `x` on a card in the Archived Cards view is supposed to
permanently remove it. Instead, the card reappeared in the normal kanban view as if it had been
restored — as though the action had triggered a restore rather than a deletion.
**The card is now fully removed in both tables** when hard-deleted. It will no longer ghost back
into the active board after pressing `x`.
This fix also closes a broader durability gap: every mutation on the SQLite backend (create, update,
move, archive, undo, redo) now immediately checkpoints the write-ahead log, so the database file on
disk always reflects the latest state. Previously the WAL was only flushed when the app exited
cleanly — meaning a crash or force-quit could silently discard recent changes. That risk is now
eliminated regardless of which interface (TUI, CLI, or MCP) is used.

### KAN-384 Architecture Unified Backends Via True Deferred Reads (2026-05-04)

#### Description
Unified the storage backend architecture so that both JSON and SQLite
backends are opened with zero I/O at construction time. Data is loaded
lazily on the first read, keeping startup fast and making the two
backends interchangeable through a single `open_context()` entry point.
#### New Features
- **`open_context(locator, config)`** — single async function that
  opens any supported backend (JSON or SQLite) by detecting the file
  type automatically from magic bytes or extension, then returns a
  ready-to-use `KanbanContext`. No per-backend wiring required in
  callers.
- **Lazy JSON backend (`JsonDataStore`)** — wraps a JSON persistence
  store with an in-memory cache that is populated only on the first
  read. Subsequent reads are served from the cache; writes set a dirty
  flag and are flushed to disk explicitly via `save()` or by the
  background save worker.
- **`KanbanBackend` lifecycle methods** — `flush()`, `reload()`,
  `needs_flush()`, `needs_save_worker()`, and `on_undo_state_changed()`
  give callers a uniform interface for durability and conflict detection
  across all backend types.
#### Improvements
- `KanbanContext::open` is now the single zero-I/O constructor for all
  backends. The legacy `open_sqlite` / `open_json` constructors are
  retained for backward compatibility but delegate to the new path.
- The TUI flush signal replaces the old snapshot-save channel, removing
  a layer of indirection and aligning JSON saves with the SQLite
  checkpoint model.
- Backend type is auto-detected from file content (magic bytes for
  SQLite, leading `{` / `[` for JSON), so files without a recognised
  extension are handled correctly.
#### Fixes
- `StoreManager::make_backend` now correctly detects SQLite databases
  that have no file extension by reading the SQLite magic-byte header,
  preventing them from being opened as (invalid) JSON stores.
#### Deprecations
None.
#### Testing
Full contract coverage added for the new architecture:
- `KanbanBackend` lifecycle tests for `SqliteStore` (needs_flush, WAL
  checkpoint, reload no-op).
- `JsonDataStore` command-log round-trip (flush → reopen → command
  count matches).
- `StoreManager::make_backend` — JSON path, SQLite path, magic-byte
  detection, and content-sniffing for extension-less files.
- `KanbanContext::open` integration suite — zero-I/O construction,
  lazy load on first read, undo/redo with lazy baseline, save/reload
  delegation, and external-change pickup after `reload()`.
- `open_context()` end-to-end suite — JSON round-trip, SQLite
  round-trip, magic-byte auto-detection, new-file-starts-empty.

### KAN-391 Fix Validate Release Staleness (2026-05-04)

- fix(ci): derive release-script crate list dynamically via cargo metadata
- fix(ci): propagate list-crates failures cleanly to release-script consumers
- fix(ci): broaden crate-list-sync drift regex to catch inline arrays
- test(ci): add crate list sync invariant guard

## [0.3.5] - 2026-03-22 ([#193](https://github.com/fulsomenko/kanban/pull/193))

### KAN-229 Fix Publish Crates Order Add Kanban Service Before Kanban Mcp (2026-03-22)

- fix(ci): add kanban-service to publish script and order mcp as last

## [0.3.4] - 2026-03-22 ([#191](https://github.com/fulsomenko/kanban/pull/191))

### KAN-123 Escape Bind To Clear Search Enter To Apply (2026-03-22)

- fix: remove trailing spaces from active search footer text
- KAN-123: update search mode keybinding descriptions
- KAN-123: show active search filter indicator in footer
- KAN-123: highlight search matches in card titles
- KAN-123: split Enter/Esc in search mode and add n/N navigation

### KAN-221 Help Menu List Doesnt Scroll (2026-03-22)

- fix(help): fixed header/footer layout with ListComponent scroll in render_help_popup
- refactor(help): replace help_selection+help_page with help_list ListComponent
- refactor(generic_list): delegate get_adjusted_viewport_height to Page
- refactor(pagination): add get_adjusted_viewport_height to Page
- refactor: use render_scroll_indicators helper at all scroll indicator sites
- feat: add scroll support to help menu popup (KAN-221)
- refactor: generalize render_scroll_indicators to accept plain args and label

### KAN-222 Fix Post Search Ux Issues Gg Scroll Unicode Panic Footer Hint N N Nav (2026-03-22)

- fix: remove n/N search-navigation shortcuts — n is for new card only
- fix: drop n/N from active-search footer hint — redundant with j/k when results are filtered
- fix: active-search footer shows navigation hint alongside ESC
- refactor: add SearchState::active_query() and collapse repeated search_query expressions
- fix: Unicode panic in build_title_spans — map lowercase byte offsets back to original
- fix: gg jumps to top but doesn't scroll view — call ensure_selected_visible

### KAN-224 Decompose App Rs Into Focused Modules (2026-03-22)

- refactor: decompose app.rs into focused sub-modules
- Split 2060-line `app.rs` into 12 focused sub-modules under `app/`
- Each concern now lives in its own file: `mode`, `focus`, `selection`, `filter`, `multi_select`, `dialog_input`, `sprint_view`, `relationship`, `view`, `animation`, `persistence`, `ui_state`
- Zero behavioral change — all types re-exported from `app/mod.rs`

### KAN-226 Extract Kanban Service Crate From Kanban Cli Handlers (2026-03-22)

- docs: use graph LR for dependency diagram in README to match other docs
- docs: replace repeated workspace graphs in crate READMEs with CONTRIBUTING.md links
- docs: add kanban-service to architecture section with Mermaid diagram
- docs: update CONTRIBUTING.md workspace structure to 7 crates with Mermaid diagram
- docs: update CLAUDE.md workspace structure to 7 crates with Mermaid diagram
- docs: replace StateManager references with KanbanContext in persistence README
- docs: rewrite kanban-mcp README for in-process KanbanContext architecture
- docs: add kanban-service README
- test: verify reload() picks up external changes to the kanban file
- feat: reload from disk before every mutating_op in kanban-mcp
- feat: add reload() to KanbanContext to re-read state from disk
- test: restore McpContext in kanban-mcp integration tests, add persistence coverage
- test: add KanbanContext persistence round-trip tests
- refactor: replace parking_lot::Mutex with tokio::sync::Mutex in kanban-mcp
- refactor: remove instance_id field and save_sync from KanbanContext
- chore: remove kanban binary dep from kanban-mcp Nix build
- test: rewrite kanban-mcp integration tests to use KanbanContext directly
- refactor: migrate McpContext to KanbanContext, delete subprocess executor
- refactor: delegate CliContext to KanbanContext from kanban-service
- feat: add kanban-service crate with KanbanContext over PersistenceStore

## [0.3.3] - 2026-03-18 ([#184](https://github.com/fulsomenko/kanban/pull/184))

### KAN-220 Fix Kanban Binary Discovery In Mcp Integration Tests For Nix Builds (2026-03-18)

- fix: check direct target profiles before triple subdirs in kanban_bin()
- fix: discover kanban binary across target triples and profiles in integration tests

## [0.3.2] - 2026-03-18 ([#182](https://github.com/fulsomenko/kanban/pull/182))

### KAN-217 Mcp List Cards Pagination Returns Max 50 Cards Instead Of All Cards (2026-03-18)

- fix: pass page/page_size through to CLI subprocess in MCP list_cards
- refactor: change list_cards to return Vec<CardSummary> instead of Vec<Card>

### KAN-218 Gate Kanban Tui Behind Default Feature Flag In Kanban Cli (2026-03-18)

- ci: add no-tui build check
- fix: improve no-tui error message to point to --help
- feat: build kanban-mcp with no-tui kanban binary to skip wayland/xcb
- feat: gate kanban-tui behind optional 'tui' default feature

## [0.3.1] - 2026-03-17 ([#179](https://github.com/fulsomenko/kanban/pull/179))

### KAN-216 Changelog Md Grouping By Card (2026-03-17)

- docs: retroactively group CHANGELOG entries by changeset for 0.1.11–0.3.0
- fix: group changelog entries by changeset in aggregate-changelog.sh

## [0.3.0] - 2026-03-17 ([#175](https://github.com/fulsomenko/kanban/pull/175))

### KAN-193 Bring Mcp To Full Feature Parity With Cli Tui Via Kanbanoperations Trait (2026-03-17)

- test: add integration tests for MCP round-trips
- test: add unit tests for MCP helpers and ArgsBuilder
- feat: update MCP server tools for full CLI parity
- feat: bring MCP context to full parity with CLI
- fix: error handling in MCP executor
- feat: add sprint update fields to CLI (name, dates, clear flags)
- feat: add --clear-wip-limit flag to CLI column update
- feat: rewrite MCP server with 37 tools via KanbanOperations trait
- feat: remove McpTools trait, replaced by KanbanOperations from kanban-domain
- feat: add McpContext implementing KanbanOperations trait
- feat: replace async CliExecutor with sync SyncExecutor
- feat: add kanban-domain, kanban-core, uuid, chrono, tempfile deps to kanban-mcp
- fix: remove create_card_full bypass, use trait two-step create+update pattern
- fix: remove update_sprint_full bypass, route through trait's update_sprint
- feat: add name field to SprintUpdate for MCP name passthrough
- fix: remove broken clear_description and clear_points MCP flags
- refactor: remove 4 dead pre-animation functions from TUI card_handlers

### KAN-196 Redesign Release Workflow Defer Version Bump To Master Merge (2026-03-17)

- fix: address PR review findings for release workflow
- fix: quote variable in parameter expansion to satisfy shellcheck SC2295
- chore: wire all scripts into nix dev shell
- fix: use robust frontmatter parsing in changeset-check
- fix: reorder release workflow to validate before push
- refactor: extract changelog aggregation into standalone script
- fix: exclude README.md from changeset detection in bump-version.sh
- fix: defer version bump to master merge

### KAN-197 Add Card Identifier Search Prefix Number (2026-03-17)

- feat: add card identifier search (KAN-197)

### KAN-208 Fix Shift Y Branch Copy Crash On Linux Nixos Wayland (2026-03-17)

- docs: document Linux clipboard manager requirement
- refactor(tui): replace last_error with unified Banner system
- feat(tui): add reusable Banner component
- feat(tui): enable Wayland support with clipboard manager handoff
- chore: add Wayland/X11 clipboard dependencies

### KAN-209 Multi Select Cards (2026-03-17)

- feat(tui): add bulk priority popup rendering
- feat(tui): add selection mode indicator to footer
- feat(tui): handle SetMultipleCardsPriority dialog in event loop
- feat(tui): add keyboard shortcuts for multi-select
- feat(tui): wire keybinding actions in execute_action
- feat(tui): add bulk priority popup handler
- feat(tui): update escape handler for selection mode
- feat(tui): add auto-select on navigation in selection mode
- feat(tui): implement vim-style selection mode toggle
- feat(tui): add bulk move for selected cards
- feat(tui): add card selection handler functions
- feat(tui): add card list keybindings for bulk operations
- feat(tui): register bulk priority dialog provider
- feat(tui): add BulkPriorityDialog component
- feat(tui): add keybinding actions for multi-select operations
- feat(tui): add SetMultipleCardsPriority dialog mode
- feat(tui): add selection_mode_active field to App

### KAN-210 Find Cards By Prefix Increment Identifier E G Kan 5 (2026-03-17)

- feat(mcp): resolve card identifier (e.g. KAN-5) in all card tools
- feat(cli): accept card identifier (e.g. KAN-5) in all card commands
- feat(cli,tui,mcp): implement find_card_by_identifier in all contexts
- feat(domain): add find_card_by_identifier to KanbanOperations trait
- fix(domain): use sprint card_prefix in identifier resolution
- fix(domain): PrefixAndNumber with no resolved prefix returns no match instead of falling back to "task"
- fix(cli): remove redundant find-by-identifier subcommand (card get KAN-5 already works)

### KAN-212 Add Compact Names Only Flag To Card Listing For Token Efficient Search (2026-03-17)

- feat(core): add PaginatedList<T> with paginate() helper and resolve_page_params() utility
- feat(domain): add ArchivedCardSummary with From<&ArchivedCard> impl
- feat(cli): card list defaults to CardSummary (no description); use card get for full details
- feat(cli): add --page, --page-size flags to card, board, column, sprint list
- feat(cli): archived card list returns PaginatedList<ArchivedCardSummary>
- feat(mcp): tool_list_cards and tool_list_archived_cards return PaginatedList<CardSummary>
- test(cli): card list pagination, summary shape, out-of-bounds page

### KAN-215 Version Flag (2026-03-17)

- nix: inject self.rev as GIT_COMMIT_HASH in Nix builds
- fix: suppress commit: line in -V when git hash is unknown
- fmt: wrap long lines

## [0.2.0] - 2026-02-01

### KAN-134 Undo Action (2026-02-01)

- feat(tui): register undo/redo keybindings in CardList provider
- feat(tui): register undo/redo keybindings in BoardDetail provider
- feat(tui): register undo/redo keybindings in CardDetail provider
- feat(tui): register undo/redo keybindings in NormalMode providers
- feat(tui): add Undo and Redo KeybindingAction variants
- feat(tui): add undo() and redo() methods to App
- feat(tui): capture snapshots before command execution for undo history
- feat(tui): integrate HistoryManager into StateManager
- feat(tui): create HistoryManager module for undo/redo support

### KAN-170 Cascade Cleanup Delete Operations (2026-02-01)

- test: add cycle detection tests for dependency graph
- test: add integration tests for cascade cleanup operations
- feat(domain): unassign cards when deleting sprints
- feat(domain): add validation to DeleteColumn command
- feat(domain): implement cascade cleanup in card deletion and archival
- feat(domain): add cascade cleanup methods to DependencyGraph trait

### KAN-177 Parent And Child Relationship Boxes Layout (2026-02-01)

- feat(tui): implement backward wrap-around navigation from title to children
- feat(tui): add scrolling support to parent/child relationship boxes
- feat(tui): Implement interactive navigation for parent/child relationship boxes
- feat(tui): add infrastructure for parent/child relationship navigation
- feat(tui): Display parent/child relationship boxes side-by-side with increased height

### KAN-178 Tui To Domain Refactoring Migration (2026-02-01)

Extract business logic from kanban-tui into kanban-domain and kanban-core, establishing a clean layered architecture.

#### kanban-core
- Add `InputState`, `SelectionState`, and `PageInfo` modules for reusable UI-agnostic state primitives

#### kanban-domain
- Add `sort`, `filter`, `search`, and `query` modules for card filtering/sorting pipeline
- Add `CardQueryBuilder` with fluent API for composing card queries
- Add `card_lifecycle` module for card movement, completion toggling, and archival logic
- Add `HistoryManager` for bounded undo/redo (capped at 100 entries)
- Add `export`/`import` modules with `BoardExporter` and `BoardImporter`
- Add `Snapshot` serialization (`to_json_bytes`/`from_json_bytes`) directly on the domain type
- Add sprint query functions and `CardFilters` struct
- Replace dyn dispatch with enum dispatch in search and sort

#### kanban-tui
- Remove re-export wrappers and thin delegation layers that proxied domain logic
- Replace inline business logic in handlers with `card_lifecycle` calls
- Replace duplicated filter/sort service with `CardQueryBuilder`
- Fix multi-byte UTF-8 cursor handling via core `InputState`

### KAN-6 Card Dependencies (2026-02-01)

- feat(tui): Add TUI for managing parent-child card relationships
- feat(domain): Add commands for parent-child card relationships
- feat(domain): Add ParentOf edge type for hierarchical card grouping
- feat(tui,cli): integrate dependency graph into persistence
- feat(domain): add dependency management commands
- feat(domain): add card dependency graph types
- feat(core): add graph-related error variants
- feat(core): add graph cycle detection algorithms
- feat(core): add generic Graph<E> data structure
- feat(core): add graph module with edge types and GraphNode trait

## [0.1.16] - 2025-12-21

### Other Changes (2025-12-21)

- chore: bump version to 16

### KAN-154 P Dialog Does Not Correctly Set Points (2025-12-21)

- fix: points dialog now correctly updates card from detail view

## [0.1.15] - 2025-12-21

### KAN-129 Include Commit Hash In V (2025-12-21)

- feat(cli): include git commit hash in version output

### KAN-139 If No Sprints Cant Scroll To Column Settings (2025-12-21)

- fix(tui): skip empty sprints section when navigating board details

### KAN-140 Filter Out Completed Sprints From Assign List (2025-12-21)

- fix: filter out completed and cancelled sprints from assign list

### KAN-141 Scrolling Up From Column Options Lands The Cursor On The First Sprint In The List (2025-12-21)

- fix: navigate to last sprint when scrolling up from columns in board settings

### KAN-142 Updating Fields Jumps The User Back To Board 2 (2025-12-21)

- fix: preserve navigation mode during auto-reload from external changes

### KAN-143 Gg G Works Poorly (2025-12-21)

- chore: cargo fmt
- fix(tui): fix gg/G vim navigation in grouped-by-column view
- chore: remove wip file

### KAN-144 Kanban View Switches Column On The Second To Last Item (2025-12-21)

- fix: prevent premature column switching in handle_navigation_down

### KAN-145 We Broke The File Watcher Having A Conflict With One Instance (2025-12-21)

- fix: Centralize file watcher pause/resume in StateManager

### KAN-146 Kanban Mcp (2025-12-21)

- feat: add kanban-mcp server
- feat(mcp): add McpTools trait for compile-time parity with KanbanOperations
- docs(mcp): add subprocess architecture documentation and Nix wrapper
- feat(mcp): add CLI executor for subprocess-based operations
- feat(mcp): enhance card operations and add delete/archive functionality
- feat: add kanban-mcp: Model Context Protocol server implementation

### KAN-147 Multiselecting And Assigning Cards Causes Write Race Condition (2025-12-21)

- fix: batch card creation with optional status update
- fix: batch card movements with conditional status updates
- fix: batch sprint activation and completion with board updates
- fix: batch column position swaps
- fix: batch card unassignment from sprint
- fix: batch card completion toggles
- fix: batch card moves when deleting column
- fix: batch default column creation to prevent conflict dialog on new board
- refactor: use batch command execution in sprint assignment handlers
- feat: add execute_commands_batch for race-free command execution
- fix: enhance AssignCardToSprint to handle sprint log transitions

### KAN-148 Archiving Deleting Cards Is Broken (2025-12-21)

- fix: batch card archive and delete operations in animation completion

### KAN-15 Progressive Saving Detect Changes To Current Json (2025-12-21)

- feat(persistence): create kanban-persistence crate structure
- feat(state): create Command trait and StateManager
- feat(domain): add CreateBoard command
- feat(domain): add active_sprint_id field to BoardUpdate
- feat(state): add debouncing to StateManager::save_if_needed()
- feat(persistence): add automatic V1→V2 migration on load
- feat(core,persistence): add conflict detection for multi-instance saves
- feat(persistence): detect file conflicts before save
- feat(state): propagate conflict errors in StateManager
- feat(tui): Implement conflict resolution dialog and event loop integration
- feat(tui): Integrate FileWatcher with App event loop
- feat(state): Add view refresh tracking to StateManager
- feat(tui): Add ExternalChangeDetected dialog
- feat(tui): add user-visible error display banner
- feat(app): prevent quit with pending saves
- feat(app): add save completion receiver to App struct
- feat(state): add bidirectional save completion channel

### KAN-150 File Path To A Non Existant File Crashes The App (2025-12-21)

- feat: Add migration verification and automatic backup cleanup
- fix: Add instance ID check to file watcher to prevent false positives
- fix: Remove redundant version fields from PersistenceMetadata

### KAN-151 Kanban Cli (2025-12-21)

- fix(tui): restoring restoring cards
- fix(cli): restoring to a non existing column
- docs: add CLI quick start section to root README
- docs: update CLI README with command documentation
- fix: use get_selected_card_in_context for points dialog
- feat: add TuiContext struct with KanbanOperations implementation
- feat: implement KanbanOperations trait for TUI App
- test: update CLI tests for positional ID arguments
- feat: make ID positional argument for single-resource commands
- fix: return descriptive errors for invalid priority and status values
- feat: add API version to CLI output and document never type
- feat: simplify CLI file argument and add shell completions
- fix: CLI context bugs and improve error messages
- fix: Support positional file argument for TUI mode
- test: Add comprehensive integration tests for CLI
- feat: Implement full CLI with subcommand interface
- feat: Add KanbanOperations trait for TUI/CLI feature parity

### KAN-152 Dont Include Description Of Card For Get Cards (2025-12-21)

- feat(mcp): omit description and sprint_logs from card list responses
- feat(cli): include git commit hash in version output (#132)

### KAN-155 Publish New Version (2025-12-21)

- fix: stabilize release pipeline for v0.1.15

### KAN-30 Vim Motions (2025-12-21)

Jumping cards

- fix: jump by actual visible cards count from render_info, not cards_to_show
- feat: add vim jump motions to normal mode keybinding display
- feat: add vim jump motions to card list keybinding display
- feat: wire up vim jump motions to keybinding handlers
- feat: add jump motion handlers
- feat: add jump methods to CardList
- feat: add jump_to_first and jump_to_last methods to SelectionState
- feat: add jump action variants to KeybindingAction enum
- feat: add pending_key field to App struct for multi-key sequences

### KAN-93 Dialogs Always Return To Main When Opened (2025-12-21)

Refactored dialog mode handling to use nested AppMode::Dialog(DialogMode) enum
for type-safe dialog management. Dialogs now correctly display their parent
view in the background instead of hardcoded destinations.

- Added DialogMode enum with all 23 dialog variants
- Simplified is_dialog_mode() to matches!(self.mode, AppMode::Dialog(_))
- Added get_base_mode() to determine parent view from mode_stack
- Two-phase rendering: base view first, then dialog overlay
- Converted all push_mode(AppMode::X) calls to open_dialog(DialogMode::X)

## [0.1.14] - 2025-11-17 ([#patch](https://github.com/fulsomenko/kanban/pull/patch))

### KAN-111 Sprint Binding Help Is Wrong (2025-11-17)

- refactor: integrate card list into keybinding registry
- refactor: unify keybinding management for footer and help popup

### KAN-118 Unfilter Tasks List On Completed Sprint (2025-11-17)

Remove filtering of cards from completed sprints

- fix: remove auto-hiding of completed sprint cards from app methods
- fix: remove auto-hiding of completed sprint cards from view strategies

### KAN-130 Three Card List Components To Become One (2025-11-17)

A refactoring.

- refactor: simplify navigation handlers to work with unified view strategy
- refactor: simplify card handlers to work with unified view strategy
- refactor: update app initialization to use UnifiedViewStrategy
- refactor: simplify render_tasks to use unified view strategy
- refactor: introduce UnifiedViewStrategy to compose layout and render strategies
- refactor: create render strategy abstraction for card list rendering
- refactor: create layout strategy abstraction for card list management
- refactor: extract card filtering and sorting logic into card_filter_service
- KAN-118/unfilter-tasks-list-on-completed-sprint (#93)
- KAN-111/sprint-binding-help-is-wrong (#92)
- KAN-33: Add Help mode with context-aware keybindings (#91)
- ci: automatically sync develop with master after release (#90)

### KAN-132 Urgent Migrations (2025-11-17)

- migration: add reconciliation of branch_prefix and sprint_prefix to migrate old boards
- migration: add serde default to support migration to archived cards board

### KAN-133 Scrolling Doesnt Work In Grouped By Columns List (2025-11-17)

- feat: Synchronize navigation viewport with grouped view column headers
- feat: Implement unified scrolling rendering for grouped view
- feat: Wire up VirtualUnifiedLayout for grouped view mode
- feat: Add VirtualUnifiedLayout for unified card scrolling in grouped view

### KAN-196 Make Help Menu Items Selectable And Activateable (2025-11-17)

- fix: help menu keybinding matching for special keys and /
- fix: implement missing action handlers for help menu
- refactor: couple keybindings with actions
- feat: add visual selection to help popup
- feat: add generic list component

### KAN-20 Remove A Card (2025-11-17)

- chore: simplify archived cards view keybindings
- refactor: rename delete to archive, permanent delete to delete
- refactor: consolidate keybinding providers into CardListProvider
- feat: add animation state infrastructure and types
- feat: add yellow border for deleted cards view visual distinction
- feat: add card deletion from detail view
- fix: card lookup in DeletedCardsView mode
- feat: add deleted cards UI rendering
- feat: add keybindings for card deletion
- feat: implement card deletion with position compacting
- feat: add DeletedCardsView mode to App
- feat: add deleted_cards persistence
- feat: add DeletedCard domain model

### KAN-33 Add Binding (2025-11-17)

Add help dialogue for keybindings.

- feat: implement Help popup rendering with context-aware keybindings
- feat: add global ? key handler for help across all modes
- refactor: make CardFocus and BoardFocus Copy
- feat: add Help app mode with context preservation
- feat: create keybinding registry to route contexts
- feat: implement keybinding providers for all contexts
- feat: create keybindings module with traits and data structures
- refactor: add keybindings module to lib
- ci: automatically sync develop with master after release (#90)

### KAN-55 Scroll In Cards List (2025-11-17)

- fix: ensure forward progress when viewport shrinks during down navigation
- fix: correct viewport height calculation across all renderers
- feat: add viewport calculation infrastructure to CardList
- fix: allow scrolling down to show the final card
- feat: update navigation to account for scroll indicator space
- feat: add scroll indicators showing tasks above and below viewport
- feat: use actual viewport_height instead of hardcoded value
- feat: calculate and update viewport_height during rendering
- feat: add viewport_height tracking to App
- fix: eliminate selector jitter by moving selection with scroll
- refactor: remove preemptive ensure_selected_visible calls
- refactor: update CardListComponent navigate methods for viewport awareness
- refactor: implement scroll-on-boundary logic in navigate methods
- feat: wire up automatic scroll adjustment on navigation
- feat: implement scroll-aware rendering for sprint detail panels
- feat: implement scroll-aware rendering in all card list views
- feat: expose scroll management in CardListComponent
- feat: add scroll offset tracking to CardList

## [0.1.12] - 2025-11-02 ([#patch](https://github.com/fulsomenko/kanban/pull/patch))

### KAN-117 Workflows And Releases (2025-11-02)

Update release flow

- chore: remove unnecessary backup logic from update-changelog script
- chore: update bump-version script to output new version
- ci: enhance release workflow with version bump and changelog
- ci: simplify aggregate-changesets workflow
- fix: prevent stdout pollution of GITHUB_OUTPUT in release workflow

## [0.1.11] - 2025-11-02 ([#patch](https://github.com/fulsomenko/kanban/pull/patch))

### KAN-105 We Probably Should Move Sprint Prefix Into Sprint Level Settings (2025-11-02)

- refactor: fix clippy enum variant naming warnings
- chore: cargo fmt
- refactor: consolidate copy methods with generic implementation
- refactor: create generic prefix dialog handler abstraction
- refactor: remove dead code render_sprint_task_panel
- fix: remove used for filtering output
- fix: scope sprint counter initialization to board context
- feat: show active sprint card prefix override in board details
- feat: add board_context module for board-related queries
- feat: initialize sprint counter when prefix is assigned
- feat: initialize sprint counter when creating new sprints
- feat: add Board::ensure_sprint_counter_initialized method
- fix: separate default prefixes for sprints and cards
- test: fix import test to include new card_prefix field
- test: add integration tests for export/import with prefixes (Phase 4D)
- test: add backward compatibility tests (Phase 4C)
- test: add card prefix hierarchy tests (Phase 4B)
- feat: display separate sprint and card prefix fields in UI
- feat: add UI rendering for SetSprintCardPrefix dialog
- fix: rename branch_prefix to sprint_prefix throughout codebase
- feat: update sprint creation to use per-prefix sprint counters
- feat: add separate sprint_prefix and card_prefix to BoardSettingsDto
- feat: add card_prefix field to Card domain model
- feat: add card_prefix field to Sprint domain model
- feat: add card_prefix field to Board domain model
- chore: cargo fmt
- chore: add changeset
- feat: add help text for sprint prefix collision confirmation
- feat: set assigned_prefix when assigning cards to sprints
- feat: add sprint prefix collision confirmation mode
- test: update Card::new() call sites to use prefix parameter
- fix: resolve borrow checker constraint in create_card handler
- feat: update Card::new() signature to accept and use prefix parameter
- feat: add assigned_prefix field to Card domain model
- feat: add prefix registry system to Board domain model
- feat: Implement sprint prefix editing UI and handlers
- feat: Add sprint prefix settings support to domain and app modes
- refactor: simplify effective_prefix() using or() instead of or_else()
- refactor: remove board.sprint_prefix from TUI layer
- refactor: add Sprint.effective_prefix() and update branch name logic
- refactor: remove sprint_prefix from Board and BoardSettingsDto
- refactor: rename Sprint.prefix_override to Sprint.prefix

### KAN-109 Choose Which Sprint To Filter By (2025-11-02)

Adding a dialogue to chose card filters

- feat: support filtering by multiple sprints simultaneously
- feat: display all active filters in card list header
- chore: cargo fmt
- fix: simplify Space key handler to remove clippy single-match warning
- refactor: merge unassigned sprints into sprints section with graphical separation
- feat: apply filters immediately when toggled in dialog
- feat: implement filter dialog item selection and cursor feedback
- feat: add filter dialog UI rendering
- feat: implement filter dialog handlers
- feat: add filters module with FilterOptions AppMode

### KAN-113 Dont Add To Sprint Log For A Card If The Same Sprint Is Added (2025-11-02)

- fix: prevent duplicate sprint log entries when reassigning to same sprint

### KAN-95 Marketing (2025-11-02)

- add demo

### MVP-108 Keep A Log Of Sprints For A Card (2025-11-02)

Implement log for sprints that a card has seen

- chore: cargo fmt
- feat: integrate sprint logging into card-to-sprint assignment
- feat: add sprint logging to Card domain model
- feat: add SprintLog struct for tracking sprint history
- feat: add logging abstraction to kanban-core

### MVP-110 In Card Metadata Show The Sprint Log For A Card (2025-11-02)

Adding a sprint history view to Card Details

- feat: increase sprint history display to 4 elements
- feat: show sprint history tail with correct absolute indexing
- feat: migrate sprint logs for existing assigned cards
- feat: display sprint history in card detail view

### MVP-40 Make Card Meta Data Editing Like Board Settings Edit (2025-11-02)

Introduce JSON editing for card meta

- refactor: swap keybindings - 'p' for points, 'P' for priority in card detail
- chore: cargo fmt
- refactor: remove unused BoardSettingsDto import from app.rs
- chore: update Cargo.lock
- feat: use generic editor for card metadata and board settings
- feat: add generic edit_entity_json_impl method for JSON-based entity editing
- feat: add BoardSettingsDto and CardMetadataDto with Editable implementations
- feat: add Editable<T> trait for entity subset editing

## [0.1.10] - 2025-11-02

### KAN-105 We Probably Should Move Sprint Prefix Into Sprint Level Settings (2025-11-02 15:57)

- refactor: fix clippy enum variant naming warnings
- chore: cargo fmt
- refactor: consolidate copy methods with generic implementation
- refactor: create generic prefix dialog handler abstraction
- refactor: remove dead code render_sprint_task_panel
- fix: remove used for filtering output
- fix: scope sprint counter initialization to board context
- feat: show active sprint card prefix override in board details
- feat: add board_context module for board-related queries
- feat: initialize sprint counter when prefix is assigned
- feat: initialize sprint counter when creating new sprints
- feat: add Board::ensure_sprint_counter_initialized method
- fix: separate default prefixes for sprints and cards
- test: fix import test to include new card_prefix field
- test: add integration tests for export/import with prefixes (Phase 4D)
- test: add backward compatibility tests (Phase 4C)
- test: add card prefix hierarchy tests (Phase 4B)
- feat: display separate sprint and card prefix fields in UI
- feat: add UI rendering for SetSprintCardPrefix dialog
- fix: rename branch_prefix to sprint_prefix throughout codebase
- feat: update sprint creation to use per-prefix sprint counters
- feat: add separate sprint_prefix and card_prefix to BoardSettingsDto
- feat: add card_prefix field to Card domain model
- feat: add card_prefix field to Sprint domain model
- feat: add card_prefix field to Board domain model
- chore: cargo fmt
- chore: add changeset
- feat: add help text for sprint prefix collision confirmation
- feat: set assigned_prefix when assigning cards to sprints
- feat: add sprint prefix collision confirmation mode
- test: update Card::new() call sites to use prefix parameter
- fix: resolve borrow checker constraint in create_card handler
- feat: update Card::new() signature to accept and use prefix parameter
- feat: add assigned_prefix field to Card domain model
- feat: add prefix registry system to Board domain model
- feat: Implement sprint prefix editing UI and handlers
- feat: Add sprint prefix settings support to domain and app modes
- refactor: simplify effective_prefix() using or() instead of or_else()
- refactor: remove board.sprint_prefix from TUI layer
- refactor: add Sprint.effective_prefix() and update branch name logic
- refactor: remove sprint_prefix from Board and BoardSettingsDto
- refactor: rename Sprint.prefix_override to Sprint.prefix

### KAN-109 Choose Which Sprint To Filter By (2025-11-02 15:57)

Adding a dialogue to chose card filters
- feat: support filtering by multiple sprints simultaneously
- feat: display all active filters in card list header
- chore: cargo fmt
- fix: simplify Space key handler to remove clippy single-match warning
- refactor: merge unassigned sprints into sprints section with graphical separation
- feat: apply filters immediately when toggled in dialog
- feat: implement filter dialog item selection and cursor feedback
- feat: add filter dialog UI rendering
- feat: implement filter dialog handlers
- feat: add filters module with FilterOptions AppMode

### KAN-113 Dont Add To Sprint Log For A Card If The Same Sprint Is Added (2025-11-02 15:57)

- fix: prevent duplicate sprint log entries when reassigning to same sprint

### KAN-95 Marketing (2025-11-02 15:57)

- add demo

### MVP-108 Keep A Log Of Sprints For A Card (2025-11-02 15:57)

Implement log for sprints that a card has seen
- chore: cargo fmt
- feat: integrate sprint logging into card-to-sprint assignment
- feat: add sprint logging to Card domain model
- feat: add SprintLog struct for tracking sprint history
- feat: add logging abstraction to kanban-core

### MVP-110 In Card Metadata Show The Sprint Log For A Card (2025-11-02 15:57)

Adding a sprint history view to Card Details
- feat: increase sprint history display to 4 elements
- feat: show sprint history tail with correct absolute indexing
- feat: migrate sprint logs for existing assigned cards
- feat: display sprint history in card detail view

### MVP-40 Make Card Meta Data Editing Like Board Settings Edit (2025-11-02 15:57)

Introduce JSON editing for card meta
- refactor: swap keybindings - 'p' for points, 'P' for priority in card detail
- chore: cargo fmt
- refactor: remove unused BoardSettingsDto import from app.rs
- chore: update Cargo.lock
- feat: use generic editor for card metadata and board settings
- feat: add generic edit_entity_json_impl method for JSON-based entity editing
- feat: add BoardSettingsDto and CardMetadataDto with Editable implementations
- feat: add Editable<T> trait for entity subset editing

## [0.1.10] - 2025-10-26 ([#75](https://github.com/fulsomenko/kanban/pull/75))

### MVP-77 Changeset Script To Add Timestamp Of Changeset Creation And Card Name (2025-10-26)
- feat: group changelog entries by card with timestamps and branch names

### MVP-101 Add Column Header For Non-Assigned Filter (2025-10-26)
- refactor: extract tasks panel title builder
- refactor: extract filter title suffix helper
- feat: add unassigned cards header to filter view

### MVP-29 Search In Cards List (2025-10-26)
- style: make search query text white for better visibility
- feat: add vim-style search query display in footer
- refactor: consolidate refresh_view and refresh_preview functions
- Add Search mode help text to footer
- Integrate search functionality into App
- Add search query parameter to view strategies
- Add search module to crate exports
- Add search module with trait-based architecture

### MVP-49 Hitting 'Q' In Dialogue Quits The Program (2025-10-26)
- fix: exclude AppModes with text input form the `q` to quit binding

### MVP-86 Missing Sprint Header For Sprint Filter In Kanban View (2025-10-26)
- feat: add sprint filter indicator to kanban view

### MVP-90 Moving Cards From Last Column Doesn't Uncomplete (2025-10-26)
- Update CardListAction::MoveColumn handler to reflect card status changes
- Fix handle_move_card_right to complete cards moved to last column
- Fix handle_move_card_left to uncomplete cards moved from last column

### KAN-81 J K Doesn't Work On Empty Columns (2025-10-26)
- Fix j/k navigation on empty card lists. Pressing j/k on an empty column now correctly navigates to adjacent columns instead of doing nothing.

### MVP-60 Move Card Out Of Completed Column Doesn't Unmark As Complete (2025-10-26)
- fix: moving cards from the last column should uncomplete said card

### KAN-94 When Opening A Dialogue Put Selector On The Currently Selected Item (2025-10-26)
- refactor: delegate dialog rendering to SelectionDialog components
- refactor: use dialog selection state helpers in event handlers
- refactor: export SelectionDialog component from components module
- refactor: create SelectionDialog trait and implementations
- refactor: add dialog selection state helpers to app
- Implement CardListComponent for reusable card list interactions (#65)

### MVP-35 Make J K Work For Changing Panels (2025-10-26)
- Add vim-style j/k navigation for panel changes in detail views
- Enable j/k keys to navigate between panels in CardDetail view (Title, Metadata, Description)
- Enable j/k keys to navigate between panels in BoardDetail view (Name, Description, Settings, Sprints, Columns)
- Wrap navigation at list boundaries: reaching the end of Sprints/Columns lists transitions to next panel
- Both arrow keys and vim-style j/k keys work consistently across all views

### MVP-68 Treesitter For Syntax Highlighting (2025-10-26)
- Add markdown rendering support for task and board descriptions
- Integrate pulldown-cmark for markdown parsing
- Support bold, italic, inline code, and code blocks with proper spacing
- Code blocks render as plain text with top/bottom margins and left indent for readability
- Enhance card detail view with formatted markdown descriptions
- Enhance board detail view with formatted markdown descriptions
- Add comprehensive integration tests for markdown renderer (9 tests)
- Note: Chose markdown-only approach over syntax highlighting to maintain simplicity and performance

### MVP-64 Create Task In The Focused Column (2025-10-26)
- feat: auto-complete cards created in last column when >2 columns exist
- feat: create cards in focused column of grouped and kanban views
- feat: add helper method to get focused column ID from view strategy
- KAN-59/fix card movement and completion display (#61)

### KAN-59 Fix Card Movement And Completion Display (2025-10-26)
- Add view refresh for card movement (H/L keys) in all view modes
- Add view refresh for card completion (c key) in all view modes
- Add smart column navigation: cards move to last column when marked Done, and to second-to-last column when unmarked from Done

## [0.1.8] - 2025-10-21 && [0.1.9] - 2025-10-21 ([#patch](https://github.com/fulsomenko/kanban/pull/patch))

- Fix critical release workflow issues that prevented successful publishing to crates.io:
- Fix Nix script path resolution in publish-crates (validate-release now called directly)
- Use portable sed syntax compatible with both Linux and macOS
- Preserve .changeset/README.md when cleaning up changesets
- Correct changeset description parsing in update-changelog script
- Add runtime dependencies (cargo, git, grep, sed, find) to Nix shell applications
- Add concurrency control to aggregate workflow to prevent race conditions
- Remove error suppression that was hiding failures
- Extract repository URL from git remote instead of hardcoding

## [0.2.1] - 2025-10-20 ([#patch](https://github.com/fulsomenko/kanban/pull/patch))

- Testing the release flow
- Created aggregate-changesets.sh: collects all changesets and determines highest priority bump type
- Created update-changelog.sh: merges changesets into CHANGELOG.md with version header and date
- Modified aggregate-changesets.yml: aggregates all pending changesets into single version bump, updates changelog, cleans up changesets
- Modified release.yml: uses version comparison (Cargo.toml vs git tags) instead of changeset checking - idempotent and race-condition free
- Eliminates race conditions by not pushing back to trigger branch
- Single version bump per release cycle instead of per feature
- Full changelog history preserved in CHANGELOG.md
- Fix CI workflow and publish workflow issues
- Implement monorepo versioning and release validation to prevent cross-crate API mismatches during publishing. Adds validate-release.sh script that runs in CI to catch version skew and dependency resolution issues before they reach crates.io.
- Fix cross-crate dependency version specifications to enable crates.io publishing. All workspace dependencies now include required version specs.

## [0.2.0] - 2025-10-20

---
Testing the release flow
- Created aggregate-changesets.sh: collects all changesets and determines highest priority bump type
- Created update-changelog.sh: merges changesets into CHANGELOG.md with version header and date
- Modified aggregate-changesets.yml: aggregates all pending changesets into single version bump, updates changelog, cleans up changesets
- Modified release.yml: uses version comparison (Cargo.toml vs git tags) instead of changeset checking - idempotent and race-condition free
- Eliminates race conditions by not pushing back to trigger branch
- Single version bump per release cycle instead of per feature
- Full changelog history preserved in CHANGELOG.md
---
Fix CI workflow and publish workflow issues
---
Implement monorepo versioning and release validation to prevent cross-crate API mismatches during publishing. Adds validate-release.sh script that runs in CI to catch version skew and dependency resolution issues before they reach crates.io.
---
Fix cross-crate dependency version specifications to enable crates.io publishing. All workspace dependencies now include required version specs.

## [0.2.0] - 2025-10-19 ([#40](https://github.com/fulsomenko/kanban/pull/40))

- Fix CI workflow and publish workflow issues
- Implement monorepo versioning and release validation to prevent cross-crate API mismatches during publishing. Adds validate-release.sh script that runs in CI to catch version skew and dependency resolution issues before they reach crates.io.

## [0.1.7] - 2025-10-18 ([#32](https://github.com/fulsomenko/kanban/pull/32))

- - update CONTRIBUTING.md with branching and release workflow
- check for changesets onm develop branch
- add create-changeset.sh
- Fix card selection in kanban column view
- Fix card selection in kanban column view
- Fixed bug where card operations (edit, move, toggle completion) were using incorrect card indices
- Card selection index now correctly maps to cards within the focused column in kanban view
- Added get_selected_card_id() helper method to resolve selection properly
- CI/CD improvements and grouped view navigation fixes
- Add comprehensive CI workflow with format, clippy, test, and build checks
- Add sync-develop workflow to prevent branch divergence
- Refactor GroupedViewStrategy to use per-column TaskLists
- Fix navigation and sorting in grouped by column view
- Add seamless column wrapping for grouped and kanban views
- Document required GitHub secrets in CONTRIBUTING.md
- Set cursor to newly created task after creation
- - feat: add kanban column navigation
- feat: implement three task list view modes
- feat: add column and view selection UI state
- feat: add task list view support to Board domain
- feat: add column management handlers
- feat: add TaskListView domain enum

## [0.1.6] - 2025-10-16 ([#25](https://github.com/fulsomenko/kanban/pull/25))

- Enable direct card description editing from task list
- Add 'e' key binding to edit card description when focus is on Cards
- Previously required entering CardDetail mode first (Enter then 'e')

## [0.1.5] - 2025-10-14 ([#24](https://github.com/fulsomenko/kanban/pull/24))

- - only show prefix+number as task label on filtered by sprint task list

## [0.1.4] - 2025-10-14 ([#23](https://github.com/fulsomenko/kanban/pull/23))

- Show branch name in sprint-filtered task list and fix UI issues
- Show branch name instead of redundant sprint name when task list filtered by sprint
- Fix duplicate title rendering in tasks panel (removed redundant title call)
- Change LABEL_TEXT color from Gray to DarkGray for better visual separation

## [0.1.3] - 2025-10-14 ([#22](https://github.com/fulsomenko/kanban/pull/22))

- Extract theme system and reusable UI components
- Add theme module with semantic colors and style functions
- Create composable components (ListItem, Panel, Popup, DetailView, CardListItem, SelectionList)
- Refactor ui.rs using new components (1227→869 lines, 29% reduction)
- Improve code reusability and maintainability through composition
- CardListItem provides reusable task list rendering for board and sprint views

## [0.1.2] - 2025-10-13 ([#20](https://github.com/fulsomenko/kanban/pull/20))

- KAN-45: Automated release workflow with changeset-based versioning
- Add GitHub Actions workflow for automated crates.io publishing
- Implement changeset system for version management
- Add changeset validation check for PRs to master
- Create Nix-based bump-version and publish-crates scripts
- Configure deploy key authentication for protected branch bypass
- Update `CHANGELOG.md` generation with PR links
- Add unified workspace versioning across all crates
- Document changeset workflow in `README.md` and `CONTRIBUTING.md`
- Add semantic commit message guidelines
- Add PR title and description format guidelines
- Cross-reference `CLAUDE.md`, `CONTRIBUTING.md`, and `README.md`

## [0.1.1] - 2025-10-13 ([#19](https://github.com/fulsomenko/kanban/pull/19))

- # Changesets
When creating a PR, add a changeset file to describe your changes.
#### Creating a Changeset
Create a file `.changeset/<descriptive-name>.md`:
```md
Brief description of changes for the changelog
```
#### Bump Types
- `patch` - Bug fixes, small changes (0.1.0 → 0.1.1)
- `minor` - New features, backwards compatible (0.1.0 → 0.2.0)
- `major` - Breaking changes (0.1.0 → 1.0.0)
#### Example
`.changeset/add-vim-keybindings.md`:
```md
Add vim-style keybindings for navigation
```
On merge to master, this will:
1. Update CHANGELOG.md with the description
2. Bump version according to the highest bump type
3. Tag and publish to crates.io
4. Delete processed changesets
- Add automated release workflow with changeset-based version management

## [0.1.0] - 2025-10-10

- Initial release
- Terminal-based kanban board interface
- Nix development environment
