use assert_cmd::{cargo_bin_cmd, Command};
use predicates::prelude::*;
use serde_json::Value;
use std::fs;
use tempfile::tempdir;

fn kanban() -> Command {
    cargo_bin_cmd!("kanban")
}

fn parse_json_output(output: &str) -> Value {
    serde_json::from_str(output).expect("Failed to parse JSON output")
}

fn extract_id(json: &Value) -> String {
    json["data"]["id"].as_str().unwrap().to_string()
}

fn kanban_no_config(dir: &std::path::Path) -> Command {
    let mut cmd = kanban();
    cmd.current_dir(dir)
        .env_remove("KANBAN_FILE")
        .env_remove("XDG_CONFIG_HOME")
        .env("HOME", dir)
        // dirs::config_dir() can't be redirected by env on Windows, so pin the
        // config path explicitly via the KANBAN_CONFIG override for cross-platform
        // isolation (else set-sort leaks to the real user config on Windows CI).
        .env("KANBAN_CONFIG", dir.join("config.toml"));
    cmd
}

mod future_version_tests {
    use super::*;

    /// SQLite parallel of the JSON refusal test below. The data preservation
    /// contract is stronger than byte-equality (SQLite's WAL setup touches
    /// the file header just by opening) — we instead pin that the on-disk
    /// schema_version was NOT normalised down from 99, which would prove the
    /// migrate() bumping ran on a refused file.
    #[test]
    fn test_cli_refuses_to_open_v99_sqlite_file_without_normalising_schema_version() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("future.db");
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .unwrap();
        rt.block_on(kanban_persistence_sqlite::write_test_metadata_with_schema_version(&file, 99))
            .unwrap();

        kanban_no_config(dir.path())
            .args([file.to_str().unwrap(), "board", "list"])
            .assert()
            .failure()
            .stderr(predicate::str::contains("v99"))
            .stderr(predicate::str::contains("upgrade kanban"));

        let post_refusal_version = rt
            .block_on(kanban_persistence_sqlite::read_test_schema_version(&file))
            .unwrap();
        assert_eq!(
            post_refusal_version,
            Some(99),
            "refusal must not bump schema_version — migrate() ran on a refused file"
        );
    }

    /// Pointing the CLI at a JSON file written by a future kanban must fail
    /// loudly: non-zero exit code with the typed UnsupportedFutureVersion
    /// message on stderr. The data on disk must not be touched. Mirrors what
    /// the persistence-layer guards already enforce — this test pins the
    /// end-to-end CLI contract so the typed error doesn't get accidentally
    /// stringified away again at some boundary upstream.
    #[test]
    fn test_cli_refuses_to_open_v99_json_file() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("future.json");
        let v99 = serde_json::json!({
            "version": 99,
            "metadata": {
                "instance_id": "550e8400-e29b-41d4-a716-446655440000",
                "saved_at": "2030-01-01T00:00:00Z"
            },
            "data": {}
        });
        fs::write(&file, v99.to_string()).unwrap();
        let original = fs::read(&file).unwrap();

        kanban_no_config(dir.path())
            .args([file.to_str().unwrap(), "board", "list"])
            .assert()
            .failure()
            .stderr(predicate::str::contains("v99"))
            .stderr(predicate::str::contains("upgrade kanban"));

        // Refusal must not mutate the file on disk.
        let after = fs::read(&file).unwrap();
        assert_eq!(original, after, "refusal must leave the file untouched");
    }
}

mod board_tests {
    use super::*;

    /// KAN-792: the CLI board-create path funnels through the Board factory
    /// (`create_board_from_spec` via the name/card_prefix shim) and the JSON
    /// output edge projects the result via `BoardResponse` — so `card_counter`
    /// and `sprint_counters` (prefix-level counters, not part of `Board`) never
    /// leak onto the wire, while the seeded factory output (server-managed
    /// `position`) is present. `BoardResponse` DOES carry the sprint-naming
    /// allocation state (`next_sprint_number`, `sprint_names`,
    /// `sprint_name_used_count`) by design, so those are asserted present
    /// rather than absent.
    #[test]
    fn test_cli_create_board_routes_through_factory() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");

        kanban().args([file.to_str().unwrap()]).assert().success();
        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "create",
                "--name",
                "Roadmap",
                "--card-prefix",
                "KAN",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        let data = &json["data"];
        assert_eq!(data["name"], "Roadmap");
        assert_eq!(data["card_prefix"], "KAN");
        // Server-managed factory output present (read-only projection):
        assert_eq!(data["position"], 0);
        for leaked in ["card_counter", "sprint_counters"] {
            assert!(
                data.get(leaked).is_none(),
                "JSON output must project via BoardResponse, leaked `{leaked}`: {data}"
            );
        }
        for carried in [
            "next_sprint_number",
            "sprint_names",
            "sprint_name_used_count",
        ] {
            assert!(
                data.get(carried).is_some(),
                "BoardResponse must carry `{carried}`: {data}"
            );
        }
        // Decoupled wire enums serialize snake_case (default view = flat):
        assert_eq!(data["task_list_view"], "flat");
    }

    #[test]
    fn test_board_create() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");

        kanban().args([file.to_str().unwrap()]).assert().success();
        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "create",
                "--name",
                "Test Board",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert_eq!(json["data"]["name"], "Test Board");
    }

    #[test]
    fn test_board_update_with_prefix() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");

        kanban().args([file.to_str().unwrap()]).assert().success();
        let create_output = kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "create",
                "--name",
                "Test Board",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let create_json = parse_json_output(&String::from_utf8_lossy(&create_output));
        let board_id = extract_id(&create_json);

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "update",
                &board_id,
                "--card-prefix",
                "PROJ",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert_eq!(json["data"]["card_prefix"], "PROJ");
    }

    #[test]
    fn test_board_list_empty() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");

        kanban().args([file.to_str().unwrap()]).assert().success();

        let output = kanban()
            .args([file.to_str().unwrap(), "board", "list"])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert_eq!(json["data"]["total"], 0);
    }

    #[test]
    fn test_board_list_with_data() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");

        kanban().args([file.to_str().unwrap()]).assert().success();
        kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "create",
                "--name",
                "Board 1",
            ])
            .assert()
            .success();

        kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "create",
                "--name",
                "Board 2",
            ])
            .assert()
            .success();

        let output = kanban()
            .args([file.to_str().unwrap(), "board", "list"])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert_eq!(json["data"]["total"], 2);
        for item in json["data"]["items"].as_array().unwrap() {
            for leaked in ["card_counter", "sprint_counters"] {
                assert!(
                    item.get(leaked).is_none(),
                    "board list must project via BoardResponse, leaked `{leaked}`: {item}"
                );
            }
            for carried in [
                "next_sprint_number",
                "sprint_names",
                "sprint_name_used_count",
            ] {
                assert!(
                    item.get(carried).is_some(),
                    "BoardResponse must carry `{carried}`: {item}"
                );
            }
        }
    }

    #[test]
    fn test_board_get() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");

        kanban().args([file.to_str().unwrap()]).assert().success();
        let create_output = kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "create",
                "--name",
                "Test Board",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let create_json = parse_json_output(&String::from_utf8_lossy(&create_output));
        let board_id = extract_id(&create_json);

        let output = kanban()
            .args([file.to_str().unwrap(), "board", "get", &board_id])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert_eq!(json["data"]["name"], "Test Board");
    }

    #[test]
    fn test_board_update() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");

        kanban().args([file.to_str().unwrap()]).assert().success();
        let create_output = kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "create",
                "--name",
                "Original",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let create_json = parse_json_output(&String::from_utf8_lossy(&create_output));
        let board_id = extract_id(&create_json);

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "update",
                &board_id,
                "--name",
                "Updated",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert_eq!(json["data"]["name"], "Updated");
    }

    #[test]
    fn test_board_update_sort_field_and_order_persists() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");

        kanban().args([file.to_str().unwrap()]).assert().success();
        let create_output = kanban()
            .args([file.to_str().unwrap(), "board", "create", "--name", "B"])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let board_id = extract_id(&parse_json_output(&String::from_utf8_lossy(&create_output)));

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "update",
                &board_id,
                "--sort-field",
                "due-date",
                "--sort-order",
                "desc",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        // The JSON edge projects via BoardResponse: decoupled wire enums
        // serialize snake_case (KAN-792), not the domain PascalCase.
        assert_eq!(json["data"]["task_sort_field"], "due_date");
        assert_eq!(json["data"]["task_sort_order"], "descending");
    }

    #[test]
    fn test_board_delete() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");

        kanban().args([file.to_str().unwrap()]).assert().success();
        let create_output = kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "create",
                "--name",
                "To Delete",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let create_json = parse_json_output(&String::from_utf8_lossy(&create_output));
        let board_id = extract_id(&create_json);

        kanban()
            .args([file.to_str().unwrap(), "board", "delete", &board_id])
            .assert()
            .success()
            .stdout(predicate::str::contains("\"deleted\""));

        let list_output = kanban()
            .args([file.to_str().unwrap(), "board", "list"])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&list_output));
        assert_eq!(json["data"]["total"], 0);
    }

    // ---- I4 (KAN-886): the CLI board surface — archived selector + subcommands ----

    /// Create a board and return its id.
    fn mk_board(file: &std::path::Path, name: &str) -> String {
        let out = kanban()
            .args([file.to_str().unwrap(), "board", "create", "--name", name])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        extract_id(&parse_json_output(&String::from_utf8_lossy(&out)))
    }

    fn board_list(file: &std::path::Path, extra: &[&str]) -> Value {
        let mut a = vec![file.to_str().unwrap(), "board", "list"];
        a.extend_from_slice(extra);
        let out = kanban()
            .args(a)
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        parse_json_output(&String::from_utf8_lossy(&out))
    }

    #[test]
    fn test_board_list_archived_selector_states() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        kanban().args([file.to_str().unwrap()]).assert().success();

        let _live = mk_board(&file, "Live Board");
        let archived = mk_board(&file, "Archived Board");
        kanban()
            .args([file.to_str().unwrap(), "board", "archive", &archived])
            .assert()
            .success();

        // Default: live only, no archived_at.
        let live = board_list(&file, &[]);
        assert_eq!(live["data"]["total"], 1);
        assert_eq!(live["data"]["items"][0]["name"], "Live Board");
        assert!(live["data"]["items"][0].get("archived_at").is_none());

        // --archived: archived only, stamped with archived_at.
        let arch = board_list(&file, &["--archived"]);
        assert_eq!(arch["data"]["total"], 1);
        assert_eq!(arch["data"]["items"][0]["name"], "Archived Board");
        assert!(arch["data"]["items"][0]["archived_at"].is_string());

        // --include-archived: both, each stamped appropriately.
        let both = board_list(&file, &["--include-archived"]);
        assert_eq!(both["data"]["total"], 2);
        let stamped: Vec<bool> = both["data"]["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| i.get("archived_at").is_some())
            .collect();
        assert!(
            stamped.contains(&true) && stamped.contains(&false),
            "include mixes one stamped (archived) and one unstamped (live)"
        );

        // Mutually exclusive flags are rejected by clap.
        kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "list",
                "--archived",
                "--include-archived",
            ])
            .assert()
            .failure();
    }

    // B4a (KAN-927): `board list` builds a `BoardListFilter` from the flags and
    // routes through `list_boards_filtered`, dropping the hand-rolled builder.
    // These three pin the per-flag contract so the refactor is behavior-safe.

    /// Default (no flag): only live boards, and their payload carries no
    /// `archived_at` key (live wire shape is byte-identical to before).
    #[test]
    fn test_board_list_default_is_live_only() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        kanban().args([file.to_str().unwrap()]).assert().success();

        let _live = mk_board(&file, "Live Board");
        let archived = mk_board(&file, "Archived Board");
        kanban()
            .args([file.to_str().unwrap(), "board", "archive", &archived])
            .assert()
            .success();

        let live = board_list(&file, &[]);
        assert_eq!(live["data"]["total"], 1);
        assert_eq!(live["data"]["items"][0]["name"], "Live Board");
        assert!(
            live["data"]["items"][0].get("archived_at").is_none(),
            "a live board list item must not carry an archived_at key"
        );
    }

    /// `--archived`: only archived boards, each stamped with `archived_at` from
    /// its marker.
    #[test]
    fn test_board_list_archived_flag_only_archived() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        kanban().args([file.to_str().unwrap()]).assert().success();

        let _live = mk_board(&file, "Live Board");
        let archived = mk_board(&file, "Archived Board");
        kanban()
            .args([file.to_str().unwrap(), "board", "archive", &archived])
            .assert()
            .success();

        let arch = board_list(&file, &["--archived"]);
        assert_eq!(arch["data"]["total"], 1);
        assert_eq!(arch["data"]["items"][0]["name"], "Archived Board");
        assert!(
            arch["data"]["items"][0]["archived_at"].is_string(),
            "an archived board list item must carry the marker's archived_at"
        );
    }

    /// `--include-archived`: both live and archived, each stamped appropriately
    /// (live unstamped, archived stamped).
    #[test]
    fn test_board_list_include_both() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        kanban().args([file.to_str().unwrap()]).assert().success();

        let _live = mk_board(&file, "Live Board");
        let archived = mk_board(&file, "Archived Board");
        kanban()
            .args([file.to_str().unwrap(), "board", "archive", &archived])
            .assert()
            .success();

        let both = board_list(&file, &["--include-archived"]);
        assert_eq!(both["data"]["total"], 2);
        let stamped: Vec<bool> = both["data"]["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| i.get("archived_at").is_some())
            .collect();
        assert!(
            stamped.contains(&true) && stamped.contains(&false),
            "include mixes one stamped (archived) and one unstamped (live)"
        );
    }

    // REGR-4 (KAN-894): `-archived` commands must resolve ONLY archived boards,
    // never a same-named live board (delete_board cascades → data loss).
    #[test]
    fn test_delete_archived_with_name_collision_deletes_archived_not_live() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        kanban().args([file.to_str().unwrap()]).assert().success();
        let live = mk_board(&file, "Roadmap");
        let arch = mk_board(&file, "Roadmap");
        kanban()
            .args([file.to_str().unwrap(), "board", "archive", &arch])
            .assert()
            .success();
        kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "delete-archived",
                "Roadmap",
            ])
            .assert()
            .success();
        // The LIVE Roadmap survives; the archived one is gone.
        let live_list = board_list(&file, &[]);
        assert_eq!(live_list["data"]["total"], 1);
        assert_eq!(live_list["data"]["items"][0]["id"].as_str().unwrap(), live);
        assert_eq!(board_list(&file, &["--archived"])["data"]["total"], 0);
    }

    #[test]
    fn test_delete_archived_unknown_name_errors_without_touching_live() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        kanban().args([file.to_str().unwrap()]).assert().success();
        let live = mk_board(&file, "Roadmap");
        // No archived board named "Roadmap" → error, live board untouched.
        kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "delete-archived",
                "Roadmap",
            ])
            .assert()
            .failure();
        let live_list = board_list(&file, &[]);
        assert_eq!(live_list["data"]["total"], 1);
        assert_eq!(live_list["data"]["items"][0]["id"].as_str().unwrap(), live);
    }

    #[test]
    fn test_restore_with_name_collision_restores_archived() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        kanban().args([file.to_str().unwrap()]).assert().success();
        let _live = mk_board(&file, "Roadmap");
        let arch = mk_board(&file, "Roadmap");
        kanban()
            .args([file.to_str().unwrap(), "board", "archive", &arch])
            .assert()
            .success();
        let out = kanban()
            .args([file.to_str().unwrap(), "board", "restore", "Roadmap"])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let restored = parse_json_output(&String::from_utf8_lossy(&out));
        assert_eq!(restored["data"]["id"].as_str().unwrap(), arch);
        assert_eq!(board_list(&file, &["--archived"])["data"]["total"], 0);
        assert_eq!(board_list(&file, &[])["data"]["total"], 2);
    }

    #[test]
    fn test_delete_archived_by_uuid_still_works() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        kanban().args([file.to_str().unwrap()]).assert().success();
        let arch = mk_board(&file, "Solo");
        kanban()
            .args([file.to_str().unwrap(), "board", "archive", &arch])
            .assert()
            .success();
        kanban()
            .args([file.to_str().unwrap(), "board", "delete-archived", &arch])
            .assert()
            .success();
        assert_eq!(
            board_list(&file, &["--include-archived"])["data"]["total"],
            0
        );
    }

    // KAN-928 (B4b): the archived-only resolver is collapsed onto the
    // ArchivedOnly filter path; these pin the KAN-894 invariant across the swap.

    /// KAN-894 data-loss guard: with a live and an archived board of the SAME
    /// name, `delete-archived <name>` must target the ARCHIVED one and leave the
    /// live board untouched. ArchivedOnly guarantees a name never hits a live board.
    #[test]
    fn test_delete_archived_by_name_never_matches_live_board() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        kanban().args([file.to_str().unwrap()]).assert().success();
        let live = mk_board(&file, "Roadmap");
        let arch = mk_board(&file, "Roadmap");
        kanban()
            .args([file.to_str().unwrap(), "board", "archive", &arch])
            .assert()
            .success();
        kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "delete-archived",
                "Roadmap",
            ])
            .assert()
            .success();
        // The live Roadmap survives; the archived one is permanently gone.
        let live_list = board_list(&file, &[]);
        assert_eq!(live_list["data"]["total"], 1);
        assert_eq!(live_list["data"]["items"][0]["id"].as_str().unwrap(), live);
        assert_eq!(board_list(&file, &["--archived"])["data"]["total"], 0);
    }

    /// A name that matches only an archived board resolves via the ArchivedOnly
    /// filter and restores it to the live list.
    #[test]
    fn test_restore_by_name_resolves_archived() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        kanban().args([file.to_str().unwrap()]).assert().success();
        let arch = mk_board(&file, "Roadmap");
        kanban()
            .args([file.to_str().unwrap(), "board", "archive", &arch])
            .assert()
            .success();
        let out = kanban()
            .args([file.to_str().unwrap(), "board", "restore", "Roadmap"])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let restored = parse_json_output(&String::from_utf8_lossy(&out));
        assert_eq!(restored["data"]["id"].as_str().unwrap(), arch);
        assert_eq!(board_list(&file, &["--archived"])["data"]["total"], 0);
        assert_eq!(board_list(&file, &[])["data"]["total"], 1);
    }

    /// A UUID passes straight through the resolver (no name lookup); the op
    /// validates existence. Works for both restore and delete-archived.
    #[test]
    fn test_archived_resolver_uuid_passthrough() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        kanban().args([file.to_str().unwrap()]).assert().success();
        let arch = mk_board(&file, "Solo");
        kanban()
            .args([file.to_str().unwrap(), "board", "archive", &arch])
            .assert()
            .success();
        kanban()
            .args([file.to_str().unwrap(), "board", "delete-archived", &arch])
            .assert()
            .success();
        assert_eq!(
            board_list(&file, &["--include-archived"])["data"]["total"],
            0
        );
    }

    #[test]
    fn test_board_archive_and_restore() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        kanban().args([file.to_str().unwrap()]).assert().success();
        let id = mk_board(&file, "Round Trip");

        // Archive: leaves the live list.
        let out = kanban()
            .args([file.to_str().unwrap(), "board", "archive", &id])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let archived = parse_json_output(&String::from_utf8_lossy(&out));
        assert_eq!(archived["data"]["archived"].as_str().unwrap(), id);
        assert_eq!(board_list(&file, &[])["data"]["total"], 0);
        assert_eq!(board_list(&file, &["--archived"])["data"]["total"], 1);

        // Restore (by UUID): returns to the live list, projected via BoardResponse.
        let out = kanban()
            .args([file.to_str().unwrap(), "board", "restore", &id])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let restored = parse_json_output(&String::from_utf8_lossy(&out));
        assert_eq!(restored["data"]["id"].as_str().unwrap(), id);
        assert!(
            restored["data"].get("archived_at").is_none(),
            "restored board is live: no archived_at"
        );
        assert_eq!(board_list(&file, &[])["data"]["total"], 1);
        assert_eq!(board_list(&file, &["--archived"])["data"]["total"], 0);
    }

    #[test]
    fn test_board_restore_by_archived_name() {
        // An archived board is not in the live list, so name resolution must fall
        // back to the archived view.
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        kanban().args([file.to_str().unwrap()]).assert().success();
        let id = mk_board(&file, "By Name");
        kanban()
            .args([file.to_str().unwrap(), "board", "archive", &id])
            .assert()
            .success();

        kanban()
            .args([file.to_str().unwrap(), "board", "restore", "By Name"])
            .assert()
            .success();
        assert_eq!(board_list(&file, &[])["data"]["total"], 1);
    }

    #[test]
    fn test_board_delete_archived_removes_permanently() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        kanban().args([file.to_str().unwrap()]).assert().success();
        let id = mk_board(&file, "Doomed");
        kanban()
            .args([file.to_str().unwrap(), "board", "archive", &id])
            .assert()
            .success();
        assert_eq!(board_list(&file, &["--archived"])["data"]["total"], 1);

        let out = kanban()
            .args([file.to_str().unwrap(), "board", "delete-archived", &id])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let deleted = parse_json_output(&String::from_utf8_lossy(&out));
        assert_eq!(deleted["data"]["deleted"].as_str().unwrap(), id);

        // Absent from BOTH the live and archived lists afterward.
        assert_eq!(board_list(&file, &[])["data"]["total"], 0);
        assert_eq!(board_list(&file, &["--archived"])["data"]["total"], 0);
        assert_eq!(
            board_list(&file, &["--include-archived"])["data"]["total"],
            0
        );
    }

    // KAN-905: archived-board name resolution uses case-insensitive matching.

    #[test]
    fn test_restore_archived_board_by_case_insensitive_name_resolves() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        kanban().args([file.to_str().unwrap()]).assert().success();
        mk_board(&file, "Roadmap 2026");
        kanban()
            .args([file.to_str().unwrap(), "board", "archive", "Roadmap 2026"])
            .assert()
            .success();
        // Restore by lowercase name — case-insensitive match.
        let out = kanban()
            .args([file.to_str().unwrap(), "board", "restore", "roadmap 2026"])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let restored = parse_json_output(&String::from_utf8_lossy(&out));
        assert_eq!(restored["data"]["name"], "Roadmap 2026");
        assert_eq!(board_list(&file, &[])["data"]["total"], 1);
        assert_eq!(board_list(&file, &["--archived"])["data"]["total"], 0);
    }

    #[test]
    fn test_delete_archived_ambiguous_case_insensitive_name_errors() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        kanban().args([file.to_str().unwrap()]).assert().success();
        // Archive each board by UUID to avoid the live resolver's own case-insensitive
        // ambiguity (both "Shared" and "SHARED" would match "shared" on archive too).
        let id1 = mk_board(&file, "Shared");
        kanban()
            .args([file.to_str().unwrap(), "board", "archive", &id1])
            .assert()
            .success();
        let id2 = mk_board(&file, "SHARED");
        kanban()
            .args([file.to_str().unwrap(), "board", "archive", &id2])
            .assert()
            .success();
        // Both "Shared" and "SHARED" match the lowercase query "shared" — ambiguous.
        kanban()
            .args([file.to_str().unwrap(), "board", "delete-archived", "shared"])
            .assert()
            .failure()
            .stderr(
                predicate::str::contains("Ambiguous").or(predicate::str::contains("ambiguous")),
            );
    }
}

mod column_tests {
    use super::*;

    fn setup_board(file: &std::path::Path) -> String {
        kanban().args([file.to_str().unwrap()]).assert().success();
        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "create",
                "--name",
                "Test Board",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        extract_id(&json)
    }

    #[test]
    fn test_column_create() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "create",
                "--board",
                &board_id,
                "--name",
                "TODO",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert_eq!(json["data"]["name"], "TODO");
        assert_eq!(json["data"]["board_id"], board_id);
    }

    /// KAN-794: the CLI column-create path funnels through the Column factory
    /// (`create_column` shim → `create_column_from_spec` for the append case)
    /// and the JSON output edge projects the result via `ColumnResponse`. Two
    /// successive creates append at positions 0 then 1 (server-assigned), and
    /// the wire body carries exactly the documented `ColumnResponse` fields.
    #[test]
    fn test_cli_column_add_creates_via_factory() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);

        let create = |name: &str| {
            let output = kanban()
                .args([
                    file.to_str().unwrap(),
                    "column",
                    "create",
                    "--board",
                    &board_id,
                    "--name",
                    name,
                ])
                .assert()
                .success()
                .get_output()
                .stdout
                .clone();
            parse_json_output(&String::from_utf8_lossy(&output))
        };

        let first = create("Backlog");
        assert!(first["success"].as_bool().unwrap());
        let first = &first["data"];
        assert_eq!(first["name"], "Backlog");
        assert_eq!(first["board_id"], board_id);
        // Server-assigned append position via the factory.
        assert_eq!(first["position"], 0);
        // ColumnResponse projection: documented wire fields present.
        assert!(first.get("created_at").is_some());
        assert!(first.get("updated_at").is_some());
        assert!(first.get("wip_limit").is_some());

        let second = create("Doing");
        assert_eq!(second["data"]["position"], 1, "second column appends at 1");
    }

    #[test]
    fn test_column_list() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);

        kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "create",
                "--board",
                &board_id,
                "--name",
                "TODO",
            ])
            .assert()
            .success();

        kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "create",
                "--board",
                &board_id,
                "--name",
                "DONE",
            ])
            .assert()
            .success();

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "list",
                "--board",
                &board_id,
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert_eq!(json["data"]["total"], 2);
    }

    #[test]
    fn test_column_reorder() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);

        let col1_output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "create",
                "--board",
                &board_id,
                "--name",
                "First",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let col1_json = parse_json_output(&String::from_utf8_lossy(&col1_output));
        let col1_id = extract_id(&col1_json);

        kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "create",
                "--board",
                &board_id,
                "--name",
                "Second",
            ])
            .assert()
            .success();

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "reorder",
                &col1_id,
                "--position",
                "1",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert_eq!(json["data"]["position"], 1);
    }

    #[test]
    fn test_column_delete() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);

        let create_output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "create",
                "--board",
                &board_id,
                "--name",
                "To Delete",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let create_json = parse_json_output(&String::from_utf8_lossy(&create_output));
        let column_id = extract_id(&create_json);

        kanban()
            .args([file.to_str().unwrap(), "column", "delete", &column_id])
            .assert()
            .success()
            .stdout(predicate::str::contains("\"deleted\""));
    }

    #[test]
    fn test_column_create_with_default_status_sets_it() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "create",
                "--board",
                &board_id,
                "--name",
                "Doing",
                "--default-status",
                "InProgress",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert_eq!(json["data"]["default_status"], "in_progress");
    }

    #[test]
    fn test_column_create_with_position_and_default_status_honours_both() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);

        kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "create",
                "--board",
                &board_id,
                "--name",
                "First",
            ])
            .assert()
            .success();
        kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "create",
                "--board",
                &board_id,
                "--name",
                "Second",
            ])
            .assert()
            .success();

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "create",
                "--board",
                &board_id,
                "--name",
                "Mid",
                "--position",
                "1",
                "--default-status",
                "InProgress",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert_eq!(json["data"]["position"], 1);
        assert_eq!(json["data"]["default_status"], "in_progress");

        let list_output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "list",
                "--board",
                &board_id,
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let list_json = parse_json_output(&String::from_utf8_lossy(&list_output));
        let items = list_json["data"]["items"].as_array().unwrap();
        let names: Vec<(&str, i64)> = items
            .iter()
            .map(|c| (c["name"].as_str().unwrap(), c["position"].as_i64().unwrap()))
            .collect();
        assert_eq!(
            names,
            vec![("First", 0), ("Second", 1), ("Mid", 1)],
            "Mid takes the requested position value (1); whether Second's position shifts, \
             and tie-break ordering among equal positions, is a pre-existing --position quirk \
             (positions are not unique/reflowed today), not something this card changes"
        );
    }

    #[test]
    fn test_column_update_sets_default_status() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);

        let create_output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "create",
                "--board",
                &board_id,
                "--name",
                "Doing",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let column_id = extract_id(&parse_json_output(&String::from_utf8_lossy(&create_output)));

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "update",
                &column_id,
                "--default-status",
                "InProgress",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert_eq!(json["data"]["default_status"], "in_progress");
    }

    #[test]
    fn test_column_update_clear_default_status_removes_it() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);

        let create_output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "create",
                "--board",
                &board_id,
                "--name",
                "Doing",
                "--default-status",
                "InProgress",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let column_id = extract_id(&parse_json_output(&String::from_utf8_lossy(&create_output)));

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "update",
                &column_id,
                "--clear-default-status",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert!(json["data"]["default_status"].is_null());
    }

    /// `wip_limit`/`clear_wip_limit` do not conflict-guard today: passing both
    /// lets `clear_wip_limit` win (checked first in `handle_update`).
    /// `default_status`/`clear_default_status` mirrors that precedence rather
    /// than inventing a new conflict-rejection rule for this one field.
    #[test]
    fn test_column_update_clear_default_status_wins_over_set_when_both_given() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);

        let create_output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "create",
                "--board",
                &board_id,
                "--name",
                "Doing",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let column_id = extract_id(&parse_json_output(&String::from_utf8_lossy(&create_output)));

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "update",
                &column_id,
                "--default-status",
                "InProgress",
                "--clear-default-status",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert!(json["data"]["default_status"].is_null());
    }

    #[test]
    fn test_column_get_by_name_without_a_board_fails_with_a_validation_error() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);
        kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "create",
                "--board",
                &board_id,
                "--name",
                "TODO",
            ])
            .assert()
            .success();

        kanban()
            .args([file.to_str().unwrap(), "column", "get", "TODO"])
            .assert()
            .failure();
    }

    #[test]
    fn test_column_update_by_name_without_a_board_fails_with_a_validation_error() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);
        kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "create",
                "--board",
                &board_id,
                "--name",
                "TODO",
            ])
            .assert()
            .success();

        kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "update",
                "TODO",
                "--name",
                "Doing",
            ])
            .assert()
            .failure();
    }

    #[test]
    fn test_column_delete_by_name_without_a_board_fails_with_a_validation_error() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);
        kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "create",
                "--board",
                &board_id,
                "--name",
                "TODO",
            ])
            .assert()
            .success();

        kanban()
            .args([file.to_str().unwrap(), "column", "delete", "TODO"])
            .assert()
            .failure();
    }

    #[test]
    fn test_column_reorder_by_name_without_a_board_fails_with_a_validation_error() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);
        kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "create",
                "--board",
                &board_id,
                "--name",
                "TODO",
            ])
            .assert()
            .success();

        kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "reorder",
                "TODO",
                "--position",
                "1",
            ])
            .assert()
            .failure();
    }

    #[test]
    fn test_board_less_column_name_error_names_both_remedies() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);
        kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "create",
                "--board",
                &board_id,
                "--name",
                "TODO",
            ])
            .assert()
            .success();

        let assert = kanban()
            .args([file.to_str().unwrap(), "column", "get", "TODO"])
            .assert()
            .failure();
        let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
        assert!(stderr.contains("--board"), "stderr: {stderr}");
        assert!(stderr.contains("UUID"), "stderr: {stderr}");
    }

    #[test]
    fn test_column_get_by_uuid_without_a_board_still_resolves() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);
        let create_output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "create",
                "--board",
                &board_id,
                "--name",
                "TODO",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let column_id = extract_id(&parse_json_output(&String::from_utf8_lossy(&create_output)));

        let output = kanban()
            .args([file.to_str().unwrap(), "column", "get", &column_id])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert_eq!(json["data"]["id"], column_id);
    }

    #[test]
    fn test_column_get_by_name_with_a_board_resolves_within_that_board() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);
        let create_output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "create",
                "--board",
                &board_id,
                "--name",
                "TODO",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let column_id = extract_id(&parse_json_output(&String::from_utf8_lossy(&create_output)));

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "get",
                "TODO",
                "--board",
                &board_id,
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert_eq!(json["data"]["id"], column_id);
    }

    #[test]
    fn test_column_get_by_name_with_a_board_does_not_match_a_same_named_column_on_another_board() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_a_id = setup_board(&file);
        let board_b_output = kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "create",
                "--name",
                "Board B",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let board_b_id = extract_id(&parse_json_output(&String::from_utf8_lossy(
            &board_b_output,
        )));

        kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "create",
                "--board",
                &board_a_id,
                "--name",
                "Ready",
            ])
            .assert()
            .success();
        let col_b_output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "create",
                "--board",
                &board_b_id,
                "--name",
                "Ready",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let col_b_id = extract_id(&parse_json_output(&String::from_utf8_lossy(&col_b_output)));

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "get",
                "Ready",
                "--board",
                "Board B",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert_eq!(json["data"]["id"], col_b_id);
    }
}

mod card_tests {
    use super::*;

    fn setup_board_and_column(file: &std::path::Path) -> (String, String) {
        kanban().args([file.to_str().unwrap()]).assert().success();
        let board_output = kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "create",
                "--name",
                "Test Board",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let board_json = parse_json_output(&String::from_utf8_lossy(&board_output));
        let board_id = extract_id(&board_json);

        let column_output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "create",
                "--board",
                &board_id,
                "--name",
                "TODO",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let column_json = parse_json_output(&String::from_utf8_lossy(&column_output));
        let column_id = extract_id(&column_json);

        (board_id, column_id)
    }

    #[test]
    fn test_card_create() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column(&file);

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "Test Task",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert_eq!(json["data"]["title"], "Test Task");
        assert_eq!(json["data"]["column_id"], column_id);
    }

    #[test]
    fn test_card_create_with_options() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column(&file);

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "Test Task",
                "--description",
                "A test description",
                "--priority",
                "high",
                "--points",
                "5",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert_eq!(json["data"]["description"], "A test description");
        // The JSON edge projects via CardResponse: decoupled wire enums serialize
        // snake_case (KAN-796), not the domain PascalCase.
        assert_eq!(json["data"]["priority"], "high");
        assert_eq!(json["data"]["points"], 5);
    }

    /// KAN-1793: the CLI card-create path threads the repeatable `--labels` flag
    /// into `CreateCardOptions.labels` -> the Card factory -> the persisted store.
    /// The wire projection (CardResponse) intentionally omits labels in this leaf,
    /// so the assertion reads the persisted store and proves the two labels land
    /// on the card in the order given.
    #[test]
    fn test_cli_card_create_with_labels_produces_labels() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column(&file);

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "Tagged Task",
                "--labels",
                "a",
                "--labels",
                "b",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert_eq!(json["data"]["title"], "Tagged Task");

        // CardResponse omits labels in this leaf, so verify on the store row.
        let store: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        let cards = store["data"]["cards"]
            .as_array()
            .expect("store has a cards array");
        let card = cards
            .iter()
            .find(|c| c["title"] == "Tagged Task")
            .expect("the created card is persisted");
        assert_eq!(
            card["labels"],
            serde_json::json!(["a", "b"]),
            "two --labels flags land on the persisted card in order (KAN-1793)"
        );
    }

    /// KAN-L3: the CLI card-update path maps `--labels` (repeatable) and
    /// `--clear-labels` to `FieldUpdate::Set` and `FieldUpdate::Clear` respectively;
    /// neither flag leaves `labels` as `NoChange`. CardResponse omits labels in
    /// this leaf, so the assertion reads the persisted store row.
    #[test]
    fn test_cli_card_update_tags_produces_set_and_clear() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column(&file);

        // Create a card with no labels initially.
        let create_out = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "Update Me",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let card_json = parse_json_output(&String::from_utf8_lossy(&create_out));
        let card_id = extract_id(&card_json);

        // Phase 1: --labels a --labels b → card.labels == ["a","b"]
        kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "update",
                &card_id,
                "--labels",
                "a",
                "--labels",
                "b",
            ])
            .assert()
            .success();

        let store: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        let cards = store["data"]["cards"]
            .as_array()
            .expect("store has a cards array");
        let card = cards
            .iter()
            .find(|c| c["id"] == card_id)
            .expect("card found in store");
        assert_eq!(
            card["labels"],
            serde_json::json!(["a", "b"]),
            "--labels a --labels b sets card.labels to [a,b]"
        );

        // Phase 2: --clear-labels → card.labels == []
        kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "update",
                &card_id,
                "--clear-labels",
            ])
            .assert()
            .success();

        let store: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        let cards = store["data"]["cards"]
            .as_array()
            .expect("store has a cards array");
        let card = cards
            .iter()
            .find(|c| c["id"] == card_id)
            .expect("card found in store");
        assert_eq!(
            card["labels"],
            serde_json::json!([]),
            "--clear-labels empties card.labels"
        );

        // Phase 3: no tag flags → card.labels unchanged (NoChange)
        kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "update",
                &card_id,
                "--title",
                "Renamed",
            ])
            .assert()
            .success();

        let store: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        let cards = store["data"]["cards"]
            .as_array()
            .expect("store has a cards array");
        let card = cards
            .iter()
            .find(|c| c["id"] == card_id)
            .expect("card found in store");
        assert_eq!(
            card["labels"],
            serde_json::json!([]),
            "no --labels flags leaves card.labels unchanged (still [])"
        );
        assert_eq!(card["title"], "Renamed", "title update still works");
    }

    /// KAN-1791: the CLI batch `label assign/remove <name> <cards>...` applies a
    /// label to (and removes it from) cards in one undo step, auto-registering
    /// the label on assign and leaving the registry intact on remove — this
    /// aligns the CLI surface with MCP/HTTP/TUI (which already had both ops).
    #[test]
    fn test_cli_label_assign_remove_batch() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column(&file);

        let create_out = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "Batch Task",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let card_id = extract_id(&parse_json_output(&String::from_utf8_lossy(&create_out)));

        // 'bug' is not in the registry yet.
        kanban()
            .args([file.to_str().unwrap(), "label", "get", "bug"])
            .assert()
            .failure();

        // Assign 'bug' to the card: auto-registers and applies.
        let assign_out = kanban()
            .args([file.to_str().unwrap(), "label", "assign", "bug", &card_id])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let assign_json = parse_json_output(&String::from_utf8_lossy(&assign_out));
        assert!(assign_json["success"].as_bool().unwrap());
        assert_eq!(assign_json["data"]["assigned_count"], 1);

        // Now 'bug' is registered in the global registry ...
        kanban()
            .args([file.to_str().unwrap(), "label", "get", "bug"])
            .assert()
            .success();
        // ... and the card carries it.
        let store: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        let card = store["data"]["cards"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == card_id)
            .unwrap();
        assert!(
            card["labels"]
                .as_array()
                .unwrap()
                .iter()
                .any(|l| l == "bug"),
            "assign must add 'bug' to the card"
        );

        // Remove 'bug' from the card: the card loses it but the registry stays.
        let remove_out = kanban()
            .args([file.to_str().unwrap(), "label", "remove", "bug", &card_id])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let remove_json = parse_json_output(&String::from_utf8_lossy(&remove_out));
        assert!(remove_json["success"].as_bool().unwrap());
        assert_eq!(remove_json["data"]["removed_count"], 1);

        // The card no longer carries 'bug' ...
        let store: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        let card = store["data"]["cards"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == card_id)
            .unwrap();
        assert!(
            !card["labels"]
                .as_array()
                .unwrap()
                .iter()
                .any(|l| l == "bug"),
            "remove must drop 'bug' from the card"
        );
        // ... but 'bug' is still registered.
        kanban()
            .args([file.to_str().unwrap(), "label", "get", "bug"])
            .assert()
            .success();
    }

    /// KAN-796: the CLI card-create path funnels through the Card factory
    /// (`Card::create` via the create command), so a created card carries the
    /// factory-seeded server-managed `card_number`, and the JSON output edge
    /// projects the result via `CardResponse` (wire enums snake_case, internal
    /// `sprint_logs` never on the wire).
    #[test]
    fn test_cli_card_create_produces_card_through_factory() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column(&file);

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "Ship it",
                "--priority",
                "high",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        let data = &json["data"];
        assert_eq!(data["title"], "Ship it");
        assert_eq!(data["column_id"], column_id);
        // Factory-seeded user-facing number (first card on the board).
        assert_eq!(data["card_number"], 1);
        // CardResponse projection: snake_case wire enums, default status.
        assert_eq!(data["priority"], "high");
        assert_eq!(data["status"], "todo");
        // Internal history must not leak onto the wire.
        assert!(
            data.get("sprint_logs").is_none(),
            "JSON output must project via CardResponse, leaked sprint_logs: {data}"
        );
    }

    #[test]
    fn test_card_list() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column(&file);

        kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "Task 1",
            ])
            .assert()
            .success();

        kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "Task 2",
            ])
            .assert()
            .success();

        let output = kanban()
            .args([file.to_str().unwrap(), "card", "list"])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert_eq!(json["data"]["total"], 2);
        assert!(json["data"]["total_pages"].is_number());
    }

    #[test]
    fn test_card_list_summary_omits_description() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column(&file);

        kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "Task With Desc",
                "--description",
                "Hello description",
            ])
            .assert()
            .success();

        let output = kanban()
            .args([file.to_str().unwrap(), "card", "list"])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(!json["data"]["items"][0]
            .as_object()
            .unwrap()
            .contains_key("description"));
    }

    #[test]
    fn test_card_list_sort_due_date_orders_earliest_first() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column(&file);

        // Insert in non-due-date order so the sort proves it ran rather than
        // the storage order coincidentally matching.
        let due_dates = [
            ("Middle", "2026-06-01T00:00:00Z"),
            ("Latest", "2026-12-01T00:00:00Z"),
            ("Earliest", "2026-01-01T00:00:00Z"),
        ];
        for (title, due) in &due_dates {
            kanban()
                .args([
                    file.to_str().unwrap(),
                    "card",
                    "create",
                    "--board",
                    &board_id,
                    "--column",
                    &column_id,
                    "--title",
                    title,
                    "--due-date",
                    due,
                ])
                .assert()
                .success();
        }

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "list",
                "--sort",
                "due-date",
                "--order",
                "asc",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        let titles: Vec<String> = json["data"]["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| i["title"].as_str().unwrap().to_string())
            .collect();
        assert_eq!(titles, vec!["Earliest", "Middle", "Latest"]);
    }

    #[test]
    fn test_card_list_pagination() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column(&file);

        for i in 1..=3 {
            kanban()
                .args([
                    file.to_str().unwrap(),
                    "card",
                    "create",
                    "--board",
                    &board_id,
                    "--column",
                    &column_id,
                    "--title",
                    &format!("Task {i}"),
                ])
                .assert()
                .success();
        }

        let page1_output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "list",
                "--page-size",
                "2",
                "--page",
                "1",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let page1_json = parse_json_output(&String::from_utf8_lossy(&page1_output));
        assert_eq!(page1_json["data"]["total"], 3);
        assert_eq!(page1_json["data"]["total_pages"], 2);
        assert_eq!(page1_json["data"]["items"].as_array().unwrap().len(), 2);

        let page2_output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "list",
                "--page-size",
                "2",
                "--page",
                "2",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let page2_json = parse_json_output(&String::from_utf8_lossy(&page2_output));
        assert_eq!(page2_json["data"]["items"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn test_card_list_out_of_bounds_page() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column(&file);

        kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "Only Card",
            ])
            .assert()
            .success();

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "list",
                "--page-size",
                "5",
                "--page",
                "99",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert_eq!(json["data"]["items"].as_array().unwrap().len(), 0);
        assert_eq!(json["data"]["total"], 1);
    }

    #[test]
    fn test_card_update() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column(&file);

        let create_output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "Original",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let create_json = parse_json_output(&String::from_utf8_lossy(&create_output));
        let card_id = extract_id(&create_json);

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "update",
                &card_id,
                "--title",
                "Updated",
                "--priority",
                "critical",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert_eq!(json["data"]["title"], "Updated");
        // The JSON edge projects via CardResponse: decoupled wire enums serialize
        // snake_case (KAN-796), not the domain PascalCase.
        assert_eq!(json["data"]["priority"], "critical");
    }

    #[test]
    fn test_card_move_into_default_status_column_reports_new_status() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column(&file);

        let doing_output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "create",
                "--board",
                &board_id,
                "--name",
                "Doing",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let doing_id = extract_id(&parse_json_output(&String::from_utf8_lossy(&doing_output)));

        kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "update",
                &doing_id,
                "--default-status",
                "InProgress",
            ])
            .assert()
            .success();

        let create_output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "Task",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let card_id = extract_id(&parse_json_output(&String::from_utf8_lossy(&create_output)));

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "move",
                &card_id,
                "--column",
                "Doing",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert_eq!(json["data"]["column_id"], doing_id);
        assert_eq!(json["data"]["status"], "in_progress");
    }

    #[test]
    fn test_card_move() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column(&file);

        let col2_output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "create",
                "--board",
                &board_id,
                "--name",
                "DONE",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let col2_json = parse_json_output(&String::from_utf8_lossy(&col2_output));
        let col2_id = extract_id(&col2_json);

        let create_output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "Task",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let create_json = parse_json_output(&String::from_utf8_lossy(&create_output));
        let card_id = extract_id(&create_json);

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "move",
                &card_id,
                "--column",
                &col2_id,
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert_eq!(json["data"]["column_id"], col2_id);
    }

    #[test]
    fn test_card_list_archived_selector_states() {
        // I1 (KAN-881): one `card list` path, archival as a three-state filter.
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column(&file);

        let mk = |title: &str| -> String {
            let out = kanban()
                .args([
                    file.to_str().unwrap(),
                    "card",
                    "create",
                    "--board",
                    &board_id,
                    "--column",
                    &column_id,
                    "--title",
                    title,
                ])
                .assert()
                .success()
                .get_output()
                .stdout
                .clone();
            extract_id(&parse_json_output(&String::from_utf8_lossy(&out)))
        };
        let _live = mk("Live");
        let archived = mk("Archived");
        kanban()
            .args([file.to_str().unwrap(), "card", "archive", &archived])
            .assert()
            .success();

        let list = |extra: &[&str]| -> serde_json::Value {
            let mut a = vec![file.to_str().unwrap(), "card", "list"];
            a.extend_from_slice(extra);
            let out = kanban()
                .args(a)
                .assert()
                .success()
                .get_output()
                .stdout
                .clone();
            parse_json_output(&String::from_utf8_lossy(&out))
        };

        // Default: live only, no archived_at.
        let live = list(&[]);
        assert_eq!(live["data"]["total"], 1);
        assert_eq!(live["data"]["items"][0]["title"], "Live");
        assert!(live["data"]["items"][0].get("archived_at").is_none());

        // --archived: archived only, stamped.
        let arch = list(&["--archived"]);
        assert_eq!(arch["data"]["total"], 1);
        assert_eq!(arch["data"]["items"][0]["title"], "Archived");
        assert!(arch["data"]["items"][0]["archived_at"].is_string());

        // --include-archived: both, each stamped appropriately.
        let both = list(&["--include-archived"]);
        assert_eq!(both["data"]["total"], 2);
        let stamped: Vec<bool> = both["data"]["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| i.get("archived_at").is_some())
            .collect();
        assert!(
            stamped.contains(&true) && stamped.contains(&false),
            "include mixes one stamped (archived) and one unstamped (live)"
        );

        // Mutually exclusive flags are rejected by clap.
        kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "list",
                "--archived",
                "--include-archived",
            ])
            .assert()
            .failure();
    }

    #[test]
    fn test_card_archive_and_restore() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column(&file);

        let create_output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "To Archive",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let create_json = parse_json_output(&String::from_utf8_lossy(&create_output));
        let card_id = extract_id(&create_json);

        kanban()
            .args([file.to_str().unwrap(), "card", "archive", &card_id])
            .assert()
            .success()
            .stdout(predicate::str::contains("\"archived\""));

        let archived_output = kanban()
            .args([file.to_str().unwrap(), "card", "list", "--archived"])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let archived_json = parse_json_output(&String::from_utf8_lossy(&archived_output));
        assert_eq!(archived_json["data"]["total"], 1);
        let item = &archived_json["data"]["items"][0];
        // I1 (KAN-881): `card list --archived` now flows through the ONE unified
        // path and emits the same lean `CardSummary` as the live list, plus a
        // top-level `archived_at`. No nested `card`, no restore-context; and
        // (like the live list) no `description` — that lives on `card get`.
        assert!(item["archived_at"].is_string());
        assert!(item.get("title").is_some());
        assert!(item.get("card").is_none(), "no nested card object");
        assert!(
            item.get("original_column_id").is_none(),
            "no original_column_id"
        );
        assert!(item.get("board_id").is_none(), "no first-class board_id");

        let restore_output = kanban()
            .args([file.to_str().unwrap(), "card", "restore", &card_id])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let restore_json = parse_json_output(&String::from_utf8_lossy(&restore_output));
        assert!(restore_json["success"].as_bool().unwrap());
        assert_eq!(restore_json["data"]["title"], "To Archive");
    }

    #[test]
    fn test_card_branch_name() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column(&file);

        let create_output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "My Feature Task",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let create_json = parse_json_output(&String::from_utf8_lossy(&create_output));
        let card_id = extract_id(&create_json);

        let output = kanban()
            .args([file.to_str().unwrap(), "card", "branch-name", &card_id])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert!(json["data"]["branch_name"]
            .as_str()
            .unwrap()
            .contains("my-feature-task"));
    }

    #[test]
    fn test_card_git_checkout() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column(&file);

        let create_output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "My Task",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let create_json = parse_json_output(&String::from_utf8_lossy(&create_output));
        let card_id = extract_id(&create_json);

        let output = kanban()
            .args([file.to_str().unwrap(), "card", "git-checkout", &card_id])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert!(json["data"]["command"]
            .as_str()
            .unwrap()
            .starts_with("git checkout -b"));
    }

    #[test]
    fn test_card_archive_cards() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column(&file);

        let card1_output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "Task 1",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let card1_json = parse_json_output(&String::from_utf8_lossy(&card1_output));
        let card1_id = extract_id(&card1_json);

        let card2_output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "Task 2",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let card2_json = parse_json_output(&String::from_utf8_lossy(&card2_output));
        let card2_id = extract_id(&card2_json);

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "archive-cards",
                "--cards",
                &format!("{},{}", card1_id, card2_id),
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert_eq!(json["data"]["succeeded_count"], 2);
        assert_eq!(json["data"]["failed_count"], 0);
    }

    #[test]
    fn test_card_move_cards() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column(&file);

        let col2_output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "create",
                "--board",
                &board_id,
                "--name",
                "DONE",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let col2_json = parse_json_output(&String::from_utf8_lossy(&col2_output));
        let col2_id = extract_id(&col2_json);

        let card1_output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "Task 1",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let card1_json = parse_json_output(&String::from_utf8_lossy(&card1_output));
        let card1_id = extract_id(&card1_json);

        let card2_output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "Task 2",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let card2_json = parse_json_output(&String::from_utf8_lossy(&card2_output));
        let card2_id = extract_id(&card2_json);

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "move-cards",
                "--cards",
                &format!("{},{}", card1_id, card2_id),
                "--column",
                &col2_id,
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert_eq!(json["data"]["succeeded_count"], 2);
        assert_eq!(json["data"]["failed_count"], 0);
    }

    fn setup_board_and_column_with_prefix(
        file: &std::path::Path,
        prefix: &str,
    ) -> (String, String) {
        kanban().args([file.to_str().unwrap()]).assert().success();
        let board_output = kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "create",
                "--name",
                "Test Board",
                "--card-prefix",
                prefix,
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let board_json = parse_json_output(&String::from_utf8_lossy(&board_output));
        let board_id = extract_id(&board_json);

        let column_output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "create",
                "--board",
                &board_id,
                "--name",
                "TODO",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let column_json = parse_json_output(&String::from_utf8_lossy(&column_output));
        let column_id = extract_id(&column_json);

        (board_id, column_id)
    }

    #[test]
    fn test_card_get_by_prefix_identifier() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column_with_prefix(&file, "KAN");

        let create_output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "Prefix Test Card",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let create_json = parse_json_output(&String::from_utf8_lossy(&create_output));
        let card_uuid = extract_id(&create_json);

        let output = kanban()
            .args([file.to_str().unwrap(), "card", "get", "KAN-1"])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert_eq!(json["data"]["id"], card_uuid);
        assert_eq!(json["data"]["title"], "Prefix Test Card");
    }

    #[test]
    fn test_card_get_by_number_only() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column_with_prefix(&file, "KAN");

        let create_output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "Number Lookup Card",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let create_json = parse_json_output(&String::from_utf8_lossy(&create_output));
        let card_uuid = extract_id(&create_json);

        let output = kanban()
            .args([file.to_str().unwrap(), "card", "get", "1"])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert_eq!(json["data"]["id"], card_uuid);
        assert_eq!(json["data"]["title"], "Number Lookup Card");
    }

    #[test]
    fn test_card_archive_by_identifier() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column_with_prefix(&file, "KAN");

        let create_output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "Archive Me",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let create_json = parse_json_output(&String::from_utf8_lossy(&create_output));
        let card_uuid = extract_id(&create_json);

        let output = kanban()
            .args([file.to_str().unwrap(), "card", "archive", "KAN-1"])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert_eq!(json["data"]["archived"], card_uuid);
    }

    fn setup_two_boards_same_prefix(
        file: &std::path::Path,
    ) -> (String, String, String, String, String, String) {
        let (board_a_id, col_a_id) = setup_board_and_column_with_prefix(file, "KAN");
        let (board_b_id, col_b_id) = {
            let board_output = kanban()
                .args([
                    file.to_str().unwrap(),
                    "board",
                    "create",
                    "--name",
                    "Board B",
                    "--card-prefix",
                    "KAN",
                ])
                .assert()
                .success()
                .get_output()
                .stdout
                .clone();
            let board_json = parse_json_output(&String::from_utf8_lossy(&board_output));
            let board_b_id = extract_id(&board_json);
            let col_output = kanban()
                .args([
                    file.to_str().unwrap(),
                    "column",
                    "create",
                    "--board",
                    &board_b_id,
                    "--name",
                    "TODO",
                ])
                .assert()
                .success()
                .get_output()
                .stdout
                .clone();
            let col_json = parse_json_output(&String::from_utf8_lossy(&col_output));
            (board_b_id, extract_id(&col_json))
        };

        let card_a_output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_a_id,
                "--column",
                &col_a_id,
                "--title",
                "Card on A",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let card_a_id = extract_id(&parse_json_output(&String::from_utf8_lossy(&card_a_output)));

        let card_b_output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_b_id,
                "--column",
                &col_b_id,
                "--title",
                "Card on B",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let card_b_id = extract_id(&parse_json_output(&String::from_utf8_lossy(&card_b_output)));

        (
            board_a_id, col_a_id, board_b_id, col_b_id, card_a_id, card_b_id,
        )
    }

    /// Two boards deliberately given the same prefix now SHARE one namespace
    /// and one counter, so they cannot both hold KAN-1. This is the defect the
    /// prefix row removes: previously each board minted from its own counter
    /// and `KAN-1` named two different cards.
    ///
    /// The ambiguous-resolution path is not dead -- historical duplicates
    /// survive in migrated data, deliberately, because renumbering them would
    /// change identifiers users already reference. It simply can no longer be
    /// reached by creating cards.
    #[test]
    fn test_two_boards_sharing_a_prefix_get_distinct_identifiers() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (_, _, _, _, card_a_id, card_b_id) = setup_two_boards_same_prefix(&file);

        let get = |ident: &str| {
            let out = kanban()
                .args([file.to_str().unwrap(), "card", "get", ident])
                .assert()
                .success()
                .get_output()
                .stdout
                .clone();
            parse_json_output(&String::from_utf8_lossy(&out))
        };

        let first = get("KAN-1");
        assert!(
            first["data"].as_array().is_none(),
            "KAN-1 must resolve to exactly one card, not a set: {}",
            first["data"]
        );
        assert_eq!(first["data"]["id"].as_str().unwrap(), card_a_id);

        let second = get("KAN-2");
        assert_eq!(
            second["data"]["id"].as_str().unwrap(),
            card_b_id,
            "the second board drew the next number from the shared counter"
        );
    }

    /// The ambiguous-identifier error still fires -- for data that already
    /// contains duplicates. Those cannot be produced by creating cards any
    /// more, so the file is seeded directly, which is exactly the shape a
    /// migrated pre-prefix workspace has.
    #[test]
    fn test_card_mutate_ambiguous_identifier_error_lists_candidates() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (_, _, _, _, card_a_id, card_b_id) = setup_two_boards_same_prefix(&file);

        // Force the historical collision the shared counter now prevents.
        let mut env: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
        for card in env["data"]["cards"].as_array_mut().unwrap() {
            card["card_number"] = serde_json::json!(1);
            card["prefix"] = serde_json::json!("kan");
        }
        std::fs::write(&file, serde_json::to_string_pretty(&env).unwrap()).unwrap();

        kanban()
            .args([file.to_str().unwrap(), "card", "archive", "KAN-1"])
            .assert()
            .failure()
            .stderr(predicate::str::contains("ambiguous"))
            .stderr(predicate::str::contains(&card_a_id))
            .stderr(predicate::str::contains(&card_b_id));
    }

    fn create_sprint(file: &std::path::Path, board_id: &str) -> String {
        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "create",
                "--board",
                board_id,
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        extract_id(&parse_json_output(&String::from_utf8_lossy(&output)))
    }

    fn activate_sprint(file: &std::path::Path, sprint_id: &str) {
        kanban()
            .args([file.to_str().unwrap(), "sprint", "activate", sprint_id])
            .assert()
            .success();
    }

    #[test]
    fn test_card_create_with_assign_id_assigns_new_card_to_sprint() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column(&file);
        let sprint_id = create_sprint(&file, &board_id);

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "Sprinted",
                "--assign",
                &sprint_id,
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert_eq!(json["data"]["sprint_id"], sprint_id);
    }

    #[test]
    fn test_card_create_with_assign_short_flag_assigns_to_sprint() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column(&file);
        let sprint_id = create_sprint(&file, &board_id);

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "Sprinted",
                "-a",
                &sprint_id,
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert_eq!(json["data"]["sprint_id"], sprint_id);
    }

    #[test]
    fn test_card_create_with_assign_no_value_uses_sole_active_sprint() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column(&file);
        let sprint_id = create_sprint(&file, &board_id);
        activate_sprint(&file, &sprint_id);

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "AutoSprinted",
                "--assign",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert_eq!(json["data"]["sprint_id"], sprint_id);
    }

    #[test]
    fn test_card_create_with_assign_no_value_errors_when_no_active_sprint() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column(&file);
        let _ = create_sprint(&file, &board_id); // planning only

        kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "NoSprint",
                "--assign",
            ])
            .assert()
            .failure()
            .stderr(predicate::str::contains("found none"));
    }

    #[test]
    fn test_card_create_with_assign_no_value_errors_when_multiple_active_sprints() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column(&file);
        let s1 = create_sprint(&file, &board_id);
        let s2 = create_sprint(&file, &board_id);
        activate_sprint(&file, &s1);
        activate_sprint(&file, &s2);

        kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "Ambig",
                "--assign",
            ])
            .assert()
            .failure()
            .stderr(predicate::str::contains("found 2"));
    }

    #[test]
    fn test_card_create_without_assign_leaves_card_unassigned() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column(&file);
        let _ = create_sprint(&file, &board_id);

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "NoAssign",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["data"]["sprint_id"].is_null());
    }

    /// Negative path: `--assign` with a name that doesn't match any sprint
    /// produces an error mentioning both "sprint" and the offending name,
    /// not a panic or a generic message. Pins the surface contract that
    /// MCP/CLI/TUI agents rely on when learning the schema by trial.
    #[test]
    fn test_card_create_with_assign_unknown_name_fails_with_useful_error() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column(&file);
        // No sprint created on purpose.

        kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "X",
                "--assign",
                "nonexistent",
            ])
            .assert()
            .failure()
            .stderr(predicate::str::contains("Sprint"))
            .stderr(predicate::str::contains("nonexistent"));
    }

    /// Negative path: `--assign <random-uuid>` produces an error mentioning
    /// both "Sprint" and the offending UUID. Same surface contract as the
    /// name case above; the resolver accepts UUIDs first, so this exercises
    /// a different code path inside `resolve_sprint_id`. Post-KAN-659,
    /// both this test and the name-path sibling assert on the same
    /// capitalized "Sprint" tag.
    #[test]
    fn test_card_create_with_assign_unknown_uuid_fails_with_useful_error() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column(&file);

        let bogus = "11111111-2222-3333-4444-555555555555";
        kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "X",
                "--assign",
                bogus,
            ])
            .assert()
            .failure()
            .stderr(predicate::str::contains("Sprint"))
            .stderr(predicate::str::contains(bogus));
    }
}

mod sprint_tests {
    use super::*;

    fn setup_board(file: &std::path::Path) -> String {
        kanban().args([file.to_str().unwrap()]).assert().success();
        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "create",
                "--name",
                "Test Board",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        extract_id(&json)
    }

    fn create_sprint(file: &std::path::Path, board_id: &str) -> String {
        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "create",
                "--board",
                board_id,
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        extract_id(&parse_json_output(&String::from_utf8_lossy(&output)))
    }

    #[test]
    fn test_sprint_create() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "create",
                "--board",
                &board_id,
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert_eq!(json["data"]["board_id"], board_id);
        // The JSON edge projects via SprintResponse: the decoupled wire enum
        // serializes snake_case (KAN-798), not the domain PascalCase.
        assert_eq!(json["data"]["status"], "planning");
    }

    /// KAN-798: the CLI sprint-create path funnels through the Sprint factory
    /// (`Sprint::create` via the create command), so a created sprint carries
    /// the factory-minted server-managed `sprint_number` (1 for the first
    /// sprint), and the JSON output edge projects the result via
    /// `SprintResponse` (wire status snake_case, internal `name_index` never on
    /// the wire, resolved `name` exposed).
    #[test]
    fn test_cli_sprint_create_mints_number_and_outputs_response() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "create",
                "--board",
                &board_id,
                "--name",
                "Alpha",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        let data = &json["data"];
        assert_eq!(data["board_id"], board_id);
        // Factory-minted user-facing number (first sprint on the board).
        assert_eq!(data["sprint_number"], 1);
        // SprintResponse projection: resolved name, snake_case default status.
        assert_eq!(data["name"], "Alpha");
        assert_eq!(data["status"], "planning");
        // Internal allocation state must not leak onto the wire.
        assert!(
            data.get("name_index").is_none(),
            "JSON output must project via SprintResponse, leaked name_index: {data}"
        );
    }

    #[test]
    fn test_sprint_create_with_options() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "create",
                "--board",
                &board_id,
                "--prefix",
                "SPRINT",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert_eq!(json["data"]["prefix"], "SPRINT");
    }

    #[test]
    fn test_sprint_list() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);

        kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "create",
                "--board",
                &board_id,
            ])
            .assert()
            .success();

        kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "create",
                "--board",
                &board_id,
            ])
            .assert()
            .success();

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "list",
                "--board",
                &board_id,
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert_eq!(json["data"]["total"], 2);
        // List output must project each sprint via SprintResponse: the internal
        // name_index must never leak per item.
        for item in json["data"]["items"].as_array().unwrap() {
            assert!(
                item.get("name_index").is_none(),
                "sprint list must project via SprintResponse, leaked name_index: {item}"
            );
        }
    }

    #[test]
    fn test_sprint_activate() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);

        let create_output = kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "create",
                "--board",
                &board_id,
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let create_json = parse_json_output(&String::from_utf8_lossy(&create_output));
        let sprint_id = extract_id(&create_json);

        let output = kanban()
            .args([file.to_str().unwrap(), "sprint", "activate", &sprint_id])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        // Projected via SprintResponse: wire status is snake_case (not the
        // domain PascalCase), and the internal name_index never leaks.
        assert_eq!(json["data"]["status"], "active");
        assert!(json["data"]["start_date"].as_str().is_some());
        assert!(json["data"]["end_date"].as_str().is_some());
        assert!(
            json["data"].get("name_index").is_none(),
            "JSON output must project via SprintResponse, leaked name_index: {}",
            json["data"]
        );
    }

    #[test]
    fn test_sprint_complete() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);

        let create_output = kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "create",
                "--board",
                &board_id,
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let create_json = parse_json_output(&String::from_utf8_lossy(&create_output));
        let sprint_id = extract_id(&create_json);

        kanban()
            .args([file.to_str().unwrap(), "sprint", "activate", &sprint_id])
            .assert()
            .success();

        let output = kanban()
            .args([file.to_str().unwrap(), "sprint", "complete", &sprint_id])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        // Projected via SprintResponse: snake_case wire status.
        assert_eq!(json["data"]["status"], "completed");
        assert!(
            json["data"].get("name_index").is_none(),
            "JSON output must project via SprintResponse, leaked name_index: {}",
            json["data"]
        );
    }

    #[test]
    fn test_sprint_cancel() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);

        let create_output = kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "create",
                "--board",
                &board_id,
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let create_json = parse_json_output(&String::from_utf8_lossy(&create_output));
        let sprint_id = extract_id(&create_json);

        kanban()
            .args([file.to_str().unwrap(), "sprint", "activate", &sprint_id])
            .assert()
            .success();

        let output = kanban()
            .args([file.to_str().unwrap(), "sprint", "cancel", &sprint_id])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        // Projected via SprintResponse: snake_case wire status.
        assert_eq!(json["data"]["status"], "cancelled");
        assert!(
            json["data"].get("name_index").is_none(),
            "JSON output must project via SprintResponse, leaked name_index: {}",
            json["data"]
        );
    }

    #[test]
    fn test_card_assign_sprint() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);

        let column_output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "create",
                "--board",
                &board_id,
                "--name",
                "TODO",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let column_json = parse_json_output(&String::from_utf8_lossy(&column_output));
        let column_id = extract_id(&column_json);

        let card_output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "Task",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let card_json = parse_json_output(&String::from_utf8_lossy(&card_output));
        let card_id = extract_id(&card_json);

        let sprint_output = kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "create",
                "--board",
                &board_id,
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let sprint_json = parse_json_output(&String::from_utf8_lossy(&sprint_output));
        let sprint_id = extract_id(&sprint_json);

        kanban()
            .args([file.to_str().unwrap(), "sprint", "activate", &sprint_id])
            .assert()
            .success();

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "assign-sprint",
                &card_id,
                "--sprint",
                &sprint_id,
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert_eq!(json["data"]["sprint_id"], sprint_id);
    }

    #[test]
    fn test_card_unassign_sprint() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);

        let column_output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "create",
                "--board",
                &board_id,
                "--name",
                "TODO",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let column_json = parse_json_output(&String::from_utf8_lossy(&column_output));
        let column_id = extract_id(&column_json);

        let card_output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "Task",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let card_json = parse_json_output(&String::from_utf8_lossy(&card_output));
        let card_id = extract_id(&card_json);

        let sprint_output = kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "create",
                "--board",
                &board_id,
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let sprint_json = parse_json_output(&String::from_utf8_lossy(&sprint_output));
        let sprint_id = extract_id(&sprint_json);

        kanban()
            .args([file.to_str().unwrap(), "sprint", "activate", &sprint_id])
            .assert()
            .success();

        kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "assign-sprint",
                &card_id,
                "--sprint",
                &sprint_id,
            ])
            .assert()
            .success();

        let output = kanban()
            .args([file.to_str().unwrap(), "card", "unassign-sprint", &card_id])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert!(json["data"]["sprint_id"].is_null());
    }

    #[test]
    fn test_sprint_get_by_name_without_a_board_fails_with_a_validation_error() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);
        kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "create",
                "--board",
                &board_id,
                "--name",
                "alpha",
            ])
            .assert()
            .success();

        kanban()
            .args([file.to_str().unwrap(), "sprint", "get", "alpha"])
            .assert()
            .failure();
    }

    #[test]
    fn test_sprint_update_by_name_without_a_board_fails_with_a_validation_error() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);
        kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "create",
                "--board",
                &board_id,
                "--name",
                "alpha",
            ])
            .assert()
            .success();

        kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "update",
                "alpha",
                "--name",
                "beta",
            ])
            .assert()
            .failure();
    }

    #[test]
    fn test_sprint_activate_by_name_without_a_board_fails_with_a_validation_error() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);
        kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "create",
                "--board",
                &board_id,
                "--name",
                "alpha",
            ])
            .assert()
            .success();

        kanban()
            .args([file.to_str().unwrap(), "sprint", "activate", "alpha"])
            .assert()
            .failure();
    }

    #[test]
    fn test_sprint_complete_by_name_without_a_board_fails_with_a_validation_error() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);
        kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "create",
                "--board",
                &board_id,
                "--name",
                "alpha",
            ])
            .assert()
            .success();

        kanban()
            .args([file.to_str().unwrap(), "sprint", "complete", "alpha"])
            .assert()
            .failure();
    }

    #[test]
    fn test_sprint_cancel_by_name_without_a_board_fails_with_a_validation_error() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);
        kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "create",
                "--board",
                &board_id,
                "--name",
                "alpha",
            ])
            .assert()
            .success();

        kanban()
            .args([file.to_str().unwrap(), "sprint", "cancel", "alpha"])
            .assert()
            .failure();
    }

    #[test]
    fn test_sprint_delete_by_name_without_a_board_fails_with_a_validation_error() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);
        kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "create",
                "--board",
                &board_id,
                "--name",
                "alpha",
            ])
            .assert()
            .success();

        kanban()
            .args([file.to_str().unwrap(), "sprint", "delete", "alpha"])
            .assert()
            .failure();
    }

    #[test]
    fn test_sprint_carry_over_by_name_without_a_board_fails_with_a_validation_error() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);
        kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "create",
                "--board",
                &board_id,
                "--name",
                "alpha",
            ])
            .assert()
            .success();
        kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "create",
                "--board",
                &board_id,
                "--name",
                "beta",
            ])
            .assert()
            .success();

        kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "carry-over",
                "--from",
                "alpha",
                "--to",
                "beta",
            ])
            .assert()
            .failure();
    }

    #[test]
    fn test_sprint_get_by_number_without_a_board_fails_with_a_validation_error() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);
        kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "create",
                "--board",
                &board_id,
                "--name",
                "alpha",
            ])
            .assert()
            .success();

        kanban()
            .args([file.to_str().unwrap(), "sprint", "get", "1"])
            .assert()
            .failure();
    }

    #[test]
    fn test_board_less_sprint_name_error_names_both_remedies() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);
        kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "create",
                "--board",
                &board_id,
                "--name",
                "alpha",
            ])
            .assert()
            .success();

        let assert = kanban()
            .args([file.to_str().unwrap(), "sprint", "get", "alpha"])
            .assert()
            .failure();
        let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
        assert!(stderr.contains("--board"), "stderr: {stderr}");
        assert!(stderr.contains("UUID"), "stderr: {stderr}");
    }

    #[test]
    fn test_sprint_get_by_uuid_without_a_board_still_resolves() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);
        let sprint_id = create_sprint(&file, &board_id);

        let output = kanban()
            .args([file.to_str().unwrap(), "sprint", "get", &sprint_id])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert_eq!(json["data"]["id"], sprint_id);
    }

    #[test]
    fn test_sprint_get_by_name_with_a_board_resolves_within_that_board() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);
        let sprint_output = kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "create",
                "--board",
                &board_id,
                "--name",
                "alpha",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let sprint_id = extract_id(&parse_json_output(&String::from_utf8_lossy(&sprint_output)));

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "get",
                "alpha",
                "--board",
                &board_id,
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert_eq!(json["data"]["id"], sprint_id);
    }

    #[test]
    fn test_sprint_get_by_name_with_a_board_does_not_match_a_same_named_sprint_on_another_board() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_a_id = setup_board(&file);
        let board_b_output = kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "create",
                "--name",
                "Board B",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let board_b_id = extract_id(&parse_json_output(&String::from_utf8_lossy(
            &board_b_output,
        )));

        kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "create",
                "--board",
                &board_a_id,
                "--name",
                "shared",
            ])
            .assert()
            .success();
        let sprint_b_output = kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "create",
                "--board",
                &board_b_id,
                "--name",
                "shared",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let sprint_b_id = extract_id(&parse_json_output(&String::from_utf8_lossy(
            &sprint_b_output,
        )));

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "get",
                "shared",
                "--board",
                "Board B",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert_eq!(json["data"]["id"], sprint_b_id);
    }

    #[test]
    fn test_sprint_get_by_number_with_a_board_does_not_match_a_same_numbered_sprint_on_another_board(
    ) {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_a_id = setup_board(&file);
        let board_b_output = kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "create",
                "--name",
                "Board B",
                "--card-prefix",
                "B",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let board_b_id = extract_id(&parse_json_output(&String::from_utf8_lossy(
            &board_b_output,
        )));

        // Distinct sprint prefixes so both boards allocate from separate
        // namespaces and both reach number 1.
        kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "create",
                "--board",
                &board_a_id,
                "--prefix",
                "ALPHA",
            ])
            .assert()
            .success();
        let sprint_b_output = kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "create",
                "--board",
                &board_b_id,
                "--prefix",
                "BETA",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let sprint_b_id = extract_id(&parse_json_output(&String::from_utf8_lossy(
            &sprint_b_output,
        )));

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "get",
                "1",
                "--board",
                "Board B",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert_eq!(json["data"]["id"], sprint_b_id);
    }

    #[test]
    fn test_card_list_with_a_sprint_name_and_no_board_fails_with_a_validation_error() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);
        kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "create",
                "--board",
                &board_id,
                "--name",
                "alpha",
            ])
            .assert()
            .success();

        let assert = kanban()
            .args([file.to_str().unwrap(), "card", "list", "--sprint", "alpha"])
            .assert()
            .failure();
        let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
        assert!(stderr.contains("--board"), "stderr: {stderr}");
        assert!(stderr.contains("UUID"), "stderr: {stderr}");
    }

    #[test]
    fn test_card_list_with_a_sprint_uuid_and_no_board_still_filters() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let board_id = setup_board(&file);
        let column_output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "create",
                "--board",
                &board_id,
                "--name",
                "TODO",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let column_id = extract_id(&parse_json_output(&String::from_utf8_lossy(&column_output)));
        let sprint_id = create_sprint(&file, &board_id);
        kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "T1",
                "--assign",
                &sprint_id,
            ])
            .assert()
            .success();

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "list",
                "--sprint",
                &sprint_id,
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert_eq!(json["data"]["items"].as_array().unwrap().len(), 1);
    }
}

mod export_import_tests {
    use super::*;

    #[test]
    fn test_export_full() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");

        kanban().args([file.to_str().unwrap()]).assert().success();
        kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "create",
                "--name",
                "Test Board",
            ])
            .assert()
            .success();

        kanban()
            .args([file.to_str().unwrap(), "export"])
            .assert()
            .success()
            .stdout(predicate::str::contains("\"boards\""))
            .stdout(predicate::str::contains("\"columns\""))
            .stdout(predicate::str::contains("Test Board"));
    }

    #[test]
    fn test_export_single_board() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");

        kanban().args([file.to_str().unwrap()]).assert().success();
        let board_output = kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "create",
                "--name",
                "Test Board",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let board_json = parse_json_output(&String::from_utf8_lossy(&board_output));
        let board_id = extract_id(&board_json);

        kanban()
            .args([file.to_str().unwrap(), "export", "--board", &board_id])
            .assert()
            .success()
            .stdout(predicate::str::contains("\"boards\""))
            .stdout(predicate::str::contains("Test Board"));
    }

    #[test]
    fn test_import() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let import_file = dir.path().join("import.json");

        kanban().args([file.to_str().unwrap()]).assert().success();
        kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "create",
                "--name",
                "Original Board",
            ])
            .assert()
            .success();

        let export_output = kanban()
            .args([file.to_str().unwrap(), "export"])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        fs::write(
            &import_file,
            String::from_utf8_lossy(&export_output).as_ref(),
        )
        .unwrap();

        let new_file = dir.path().join("new.json");
        kanban()
            .args([new_file.to_str().unwrap()])
            .assert()
            .success();

        let output = kanban()
            .args([
                new_file.to_str().unwrap(),
                "import",
                "--file",
                import_file.to_str().unwrap(),
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        let data = &json["data"];
        assert_eq!(data["name"], "Original Board");
        for leaked in ["card_counter", "sprint_counters"] {
            assert!(
                data.get(leaked).is_none(),
                "board import must project via BoardResponse, leaked `{leaked}`: {data}"
            );
        }
        for carried in [
            "next_sprint_number",
            "sprint_names",
            "sprint_name_used_count",
        ] {
            assert!(
                data.get(carried).is_some(),
                "BoardResponse must carry `{carried}`: {data}"
            );
        }
    }
}

mod error_tests {
    use super::*;

    #[test]
    fn test_missing_required_args() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");

        kanban()
            .args([file.to_str().unwrap(), "board", "create"])
            .assert()
            .failure()
            .stderr(predicate::str::contains("--name"));
    }

    #[test]
    fn test_invalid_uuid() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");

        kanban()
            .args([file.to_str().unwrap(), "board", "get", "not-a-uuid"])
            .assert()
            .failure();
    }

    #[test]
    fn test_nonexistent_board() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");

        kanban().args([file.to_str().unwrap()]).assert().success();
        kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "get",
                "00000000-0000-0000-0000-000000000000",
            ])
            .assert()
            .failure()
            .stderr(predicate::str::contains("\"success\":false"))
            .stderr(predicate::str::contains("not found"));
    }

    #[test]
    fn test_column_list_requires_board_id() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");

        kanban()
            .args([file.to_str().unwrap(), "column", "list"])
            .assert()
            .failure()
            .stderr(predicate::str::contains("--board"));
    }

    #[test]
    fn test_card_get_nonexistent_numeric_identifier() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        kanban().args([file.to_str().unwrap()]).assert().success();

        kanban()
            .args([file.to_str().unwrap(), "card", "get", "555"])
            .assert()
            .failure()
            .stderr(predicate::str::contains("\"success\":false"))
            .stderr(predicate::str::contains("Card not found"))
            .stderr(predicate::str::contains("555"));
    }

    #[test]
    fn test_card_get_nonexistent_prefix_identifier() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        kanban().args([file.to_str().unwrap()]).assert().success();

        kanban()
            .args([file.to_str().unwrap(), "card", "get", "KAN-5"])
            .assert()
            .failure()
            .stderr(predicate::str::contains("\"success\":false"))
            .stderr(predicate::str::contains("Card not found"))
            .stderr(predicate::str::contains("KAN-5"));
    }

    #[test]
    fn test_card_get_no_backtrace() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");

        kanban()
            .env("RUST_BACKTRACE", "1")
            .args([file.to_str().unwrap(), "card", "get", "555"])
            .assert()
            .failure()
            .stderr(predicate::str::contains("stack backtrace").not());
    }

    fn setup_board_and_column(file: &std::path::Path) -> (String, String) {
        kanban().args([file.to_str().unwrap()]).assert().success();
        let board_output = kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "create",
                "--name",
                "Test Board",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let board_json = parse_json_output(&String::from_utf8_lossy(&board_output));
        let board_id = extract_id(&board_json);

        let column_output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "create",
                "--board",
                &board_id,
                "--name",
                "TODO",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let column_json = parse_json_output(&String::from_utf8_lossy(&column_output));
        let column_id = extract_id(&column_json);

        (board_id, column_id)
    }

    #[test]
    fn test_card_create_invalid_priority() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column(&file);

        kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "Test",
                "--priority",
                "badpriority",
            ])
            .assert()
            .failure()
            .stderr(predicate::str::contains("\"success\":false"))
            .stderr(predicate::str::contains("Invalid priority"))
            .stderr(predicate::str::contains("badpriority"));
    }

    #[test]
    fn test_card_list_invalid_status() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        kanban().args([file.to_str().unwrap()]).assert().success();

        kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "list",
                "--status",
                "notastatus",
            ])
            .assert()
            .failure()
            .stderr(predicate::str::contains("\"success\":false"))
            .stderr(predicate::str::contains("Invalid status"))
            .stderr(predicate::str::contains("notastatus"));
    }

    #[test]
    fn test_cli_card_list_with_tag_flag_filters() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column(&file);
        let f = file.to_str().unwrap();

        // Three cards: two tagged with "bug" (Bug-urgent also carries "urgent"),
        // one untagged.
        kanban()
            .args([
                f,
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "Bug-urgent",
                "--labels",
                "bug",
                "--labels",
                "urgent",
            ])
            .assert()
            .success();
        kanban()
            .args([
                f, "card", "create", "--board", &board_id, "--column", &column_id, "--title",
                "Bug-only", "--labels", "bug",
            ])
            .assert()
            .success();
        kanban()
            .args([
                f, "card", "create", "--board", &board_id, "--column", &column_id, "--title",
                "Untagged",
            ])
            .assert()
            .success();

        fn titles(args: &[&str]) -> Vec<String> {
            let stdout = kanban()
                .args(args)
                .assert()
                .success()
                .get_output()
                .stdout
                .clone();
            let json = parse_json_output(&String::from_utf8_lossy(&stdout));
            json["data"]["items"]
                .as_array()
                .expect("items array")
                .iter()
                .map(|it| it["title"].as_str().expect("title").to_string())
                .collect()
        }

        // --labels bug -> Bug-urgent, Bug-only; Untagged excluded.
        let t = titles(&[f, "card", "list", "--labels", "bug"]);
        assert!(
            t.contains(&"Bug-urgent".to_string()),
            "expected Bug-urgent; got: {t:?}"
        );
        assert!(
            t.contains(&"Bug-only".to_string()),
            "expected Bug-only; got: {t:?}"
        );
        assert!(
            !t.contains(&"Untagged".to_string()),
            "Untagged should be excluded; got: {t:?}"
        );

        // --labels bug --labels urgent -> only Bug-urgent (must carry both).
        let t = titles(&[f, "card", "list", "--labels", "bug", "--labels", "urgent"]);
        assert!(
            t.contains(&"Bug-urgent".to_string()),
            "expected Bug-urgent; got: {t:?}"
        );
        assert!(
            !t.contains(&"Bug-only".to_string()),
            "Bug-only should be excluded; got: {t:?}"
        );

        // --labels nonexistent -> no matching cards.
        let t = titles(&[f, "card", "list", "--labels", "nonexistent"]);
        assert!(
            !t.contains(&"Bug-urgent".to_string()),
            "Bug-urgent should not appear; got: {t:?}"
        );
        assert!(
            !t.contains(&"Bug-only".to_string()),
            "Bug-only should not appear; got: {t:?}"
        );
    }

    #[test]
    fn test_card_update_invalid_priority() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, column_id) = setup_board_and_column(&file);

        let card_output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "Test",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let card_json = parse_json_output(&String::from_utf8_lossy(&card_output));
        let card_id = extract_id(&card_json);

        kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "update",
                &card_id,
                "--priority",
                "badpriority",
            ])
            .assert()
            .failure()
            .stderr(predicate::str::contains("\"success\":false"))
            .stderr(predicate::str::contains("Invalid priority"))
            .stderr(predicate::str::contains("badpriority"));
    }

    fn setup_sprint(file: &std::path::Path) -> String {
        kanban().args([file.to_str().unwrap()]).assert().success();
        let board_output = kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "create",
                "--name",
                "Test Board",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let board_json = parse_json_output(&String::from_utf8_lossy(&board_output));
        let board_id = extract_id(&board_json);

        let sprint_output = kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "create",
                "--board",
                &board_id,
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let sprint_json = parse_json_output(&String::from_utf8_lossy(&sprint_output));
        extract_id(&sprint_json)
    }

    #[test]
    fn test_sprint_update_invalid_start_date() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let sprint_id = setup_sprint(&file);

        kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "update",
                &sprint_id,
                "--start-date",
                "notadate",
            ])
            .assert()
            .failure()
            .stderr(predicate::str::contains("\"success\":false"))
            .stderr(predicate::str::contains("Invalid date"))
            .stderr(predicate::str::contains("notadate"));
    }

    #[test]
    fn test_sprint_update_invalid_end_date() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let sprint_id = setup_sprint(&file);

        kanban()
            .args([
                file.to_str().unwrap(),
                "sprint",
                "update",
                &sprint_id,
                "--end-date",
                "notadate",
            ])
            .assert()
            .failure()
            .stderr(predicate::str::contains("\"success\":false"))
            .stderr(predicate::str::contains("Invalid date"))
            .stderr(predicate::str::contains("notadate"));
    }
}

mod no_file_tests {
    use super::*;

    // Runs `kanban <args>` in a fresh temp dir with no KANBAN_FILE env var and
    // HOME pointing at the same empty dir (so no config file is found).
    fn kanban_no_config(dir: &std::path::Path) -> Command {
        let mut cmd = kanban();
        cmd.current_dir(dir)
            .env_remove("KANBAN_FILE")
            .env_remove("XDG_CONFIG_HOME")
            .env("HOME", dir);
        cmd
    }

    #[test]
    fn test_subcommand_with_no_file_and_no_config_fails_with_actionable_message() {
        let dir = tempdir().unwrap();
        kanban_no_config(dir.path())
            .args(["board", "list"])
            .assert()
            .failure()
            .stderr(predicate::str::contains("No data file specified"))
            .stderr(predicate::str::contains("KANBAN_FILE"));
        assert!(
            !dir.path().join("kanban.json").exists(),
            "must not silently create kanban.json"
        );
    }

    #[test]
    fn test_kanban_file_env_var_accepted_without_positional_arg() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("via-env.json");
        // Seed the file via the positional path so this test verifies env-var
        // resolution rather than implicit JSON auto-create-on-open.
        kanban_no_config(dir.path())
            .args([file.to_str().unwrap()])
            .assert()
            .success();
        kanban_no_config(dir.path())
            .args([
                file.to_str().unwrap(),
                "board",
                "create",
                "--name",
                "SeededViaPositional",
            ])
            .assert()
            .success();
        kanban_no_config(dir.path())
            .env("KANBAN_FILE", file.to_str().unwrap())
            .args(["board", "list"])
            .assert()
            .success()
            .stdout(predicate::str::contains("SeededViaPositional"));
    }

    #[test]
    fn test_completions_subcommand_requires_no_file() {
        let dir = tempdir().unwrap();
        kanban_no_config(dir.path())
            .args(["completions", "bash"])
            .assert()
            .success();
    }
}

mod version_and_help_tests {
    use super::*;

    fn kanban_no_config(dir: &std::path::Path) -> Command {
        let mut cmd = kanban();
        cmd.current_dir(dir)
            .env_remove("KANBAN_FILE")
            .env_remove("XDG_CONFIG_HOME")
            .env("HOME", dir);
        cmd
    }

    // The version output must go to stdout with a clean exit, no
    // "Error:" prefix, and a single trailing newline. Both -V and
    // --version must behave identically.
    #[test]
    fn test_short_version_flag_writes_clean_to_stdout() {
        let dir = tempdir().unwrap();
        let assert = kanban_no_config(dir.path()).args(["-V"]).assert().success();
        let output = assert.get_output();
        assert!(
            output.stderr.is_empty(),
            "stderr must be empty for -V, got: {:?}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            stdout.starts_with("kanban "),
            "stdout must start with \"kanban \", got: {:?}",
            stdout
        );
        assert!(
            !stdout.starts_with("Error:"),
            "stdout must not start with \"Error:\", got: {:?}",
            stdout
        );
        assert!(
            stdout.ends_with('\n') && !stdout.ends_with("\n\n"),
            "stdout must end with exactly one newline, got: {:?}",
            stdout
        );
    }

    #[test]
    fn test_long_version_flag_writes_clean_to_stdout() {
        let dir = tempdir().unwrap();
        let assert = kanban_no_config(dir.path())
            .args(["--version"])
            .assert()
            .success();
        let output = assert.get_output();
        assert!(
            output.stderr.is_empty(),
            "stderr must be empty for --version, got: {:?}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            stdout.starts_with("kanban "),
            "stdout must start with \"kanban \", got: {:?}",
            stdout
        );
        assert!(
            !stdout.starts_with("Error:"),
            "stdout must not start with \"Error:\", got: {:?}",
            stdout
        );
        assert!(
            stdout.ends_with('\n') && !stdout.ends_with("\n\n"),
            "stdout must end with exactly one newline, got: {:?}",
            stdout
        );
    }

    // --help must also reach stdout with exit 0 — same clap pitfall.
    #[test]
    fn test_help_flag_writes_clean_to_stdout() {
        let dir = tempdir().unwrap();
        let assert = kanban_no_config(dir.path())
            .args(["--help"])
            .assert()
            .success();
        let output = assert.get_output();
        assert!(
            output.stderr.is_empty(),
            "stderr must be empty for --help, got: {:?}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            !stdout.starts_with("Error:"),
            "--help stdout must not start with \"Error:\", got: {:?}",
            stdout
        );
        assert!(
            stdout.contains("Usage:"),
            "--help stdout must include a Usage: section, got: {:?}",
            stdout
        );
    }

    // KAN-1798: the labels feature must stay discoverable from the CLI help —
    // the docs gap that let the feature ship undocumented.
    #[test]
    fn test_help_exposes_labels() {
        let dir = tempdir().unwrap();
        for subcommand in [
            vec!["card", "create", "--help"],
            vec!["card", "update", "--help"],
            vec!["card", "list", "--help"],
        ] {
            let output = kanban_no_config(dir.path())
                .args(&subcommand)
                .output()
                .unwrap();
            assert!(output.status.success(), "{subcommand:?} must succeed");
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert!(
                stdout.contains("--labels"),
                "{subcommand:?} help must expose the --labels flag"
            );
        }
    }

    // Real argument errors continue to be treated as errors.
    #[test]
    fn test_unknown_flag_still_errors_to_stderr() {
        let dir = tempdir().unwrap();
        let assert = kanban_no_config(dir.path())
            .args(["--no-such-flag"])
            .assert()
            .failure();
        let output = assert.get_output();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            !stderr.is_empty(),
            "an unknown flag must surface a stderr error message"
        );
    }
}

/// Tests that every entity-id argument across the CLI accepts a human-readable name
/// (board name, column name, sprint name, sprint number) — not just a UUID.
mod name_resolution_tests {
    use super::*;

    /// Initialize a fresh file, create one board and one TODO column on it. Returns
    /// (file path string, board_id, column_id).
    fn setup_named_board(name: &str, prefix: &str) -> (tempfile::TempDir, String, String, String) {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json").to_str().unwrap().to_string();
        kanban().args([&file]).assert().success();
        let bjson = parse_json_output(&String::from_utf8_lossy(
            &kanban()
                .args([
                    &file,
                    "board",
                    "create",
                    "--name",
                    name,
                    "--card-prefix",
                    prefix,
                ])
                .assert()
                .success()
                .get_output()
                .stdout,
        ));
        let board_id = extract_id(&bjson);
        let cjson = parse_json_output(&String::from_utf8_lossy(
            &kanban()
                .args([
                    &file, "column", "create", "--board", &board_id, "--name", "TODO",
                ])
                .assert()
                .success()
                .get_output()
                .stdout,
        ));
        let column_id = extract_id(&cjson);
        (dir, file, board_id, column_id)
    }

    // ---------- Board ----------

    #[test]
    fn test_board_get_by_name() {
        let (_dir, file, board_id, _col) = setup_named_board("My Board", "MB");
        let json = parse_json_output(&String::from_utf8_lossy(
            &kanban()
                .args([&file, "board", "get", "My Board"])
                .assert()
                .success()
                .get_output()
                .stdout,
        ));
        assert_eq!(json["data"]["id"], board_id);
    }

    #[test]
    fn test_board_get_by_name_case_insensitive() {
        let (_dir, file, board_id, _col) = setup_named_board("MyBoard", "MB");
        let json = parse_json_output(&String::from_utf8_lossy(
            &kanban()
                .args([&file, "board", "get", "myboard"])
                .assert()
                .success()
                .get_output()
                .stdout,
        ));
        assert_eq!(json["data"]["id"], board_id);
    }

    #[test]
    fn test_board_get_unknown_lists_available() {
        let (_dir, file, _b, _c) = setup_named_board("Kanban", "KAN");
        let assert = kanban()
            .args([&file, "board", "get", "Personal"])
            .assert()
            .failure();
        let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
        assert!(stderr.contains("not found"), "stderr: {stderr}");
        assert!(stderr.contains("Kanban"), "stderr: {stderr}");
    }

    #[test]
    fn test_board_update_by_name() {
        let (_dir, file, board_id, _col) = setup_named_board("Original", "ORG");
        let json = parse_json_output(&String::from_utf8_lossy(
            &kanban()
                .args([&file, "board", "update", "Original", "--card-prefix", "NEW"])
                .assert()
                .success()
                .get_output()
                .stdout,
        ));
        assert_eq!(json["data"]["id"], board_id);
        assert_eq!(json["data"]["card_prefix"], "NEW");
    }

    #[test]
    fn test_board_delete_by_name() {
        let (_dir, file, _board, _col) = setup_named_board("DeleteMe", "DEL");
        kanban()
            .args([&file, "board", "delete", "DeleteMe"])
            .assert()
            .success();
        let assert = kanban()
            .args([&file, "board", "get", "DeleteMe"])
            .assert()
            .failure();
        let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
        assert!(stderr.contains("not found"), "stderr: {stderr}");
    }

    // ---------- Column ----------

    #[test]
    fn test_column_create_with_board_name() {
        let (_dir, file, _board, _col) = setup_named_board("B", "B");
        let json = parse_json_output(&String::from_utf8_lossy(
            &kanban()
                .args([&file, "column", "create", "--board", "B", "--name", "Doing"])
                .assert()
                .success()
                .get_output()
                .stdout,
        ));
        assert_eq!(json["data"]["name"], "Doing");
    }

    #[test]
    fn test_column_list_with_board_name() {
        let (_dir, file, _board, _col) = setup_named_board("MyB", "MB");
        kanban()
            .args([
                &file, "column", "create", "--board", "MyB", "--name", "Doing",
            ])
            .assert()
            .success();
        let json = parse_json_output(&String::from_utf8_lossy(
            &kanban()
                .args([&file, "column", "list", "--board", "MyB"])
                .assert()
                .success()
                .get_output()
                .stdout,
        ));
        assert_eq!(json["data"]["items"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn test_column_get_by_name() {
        let (_dir, file, _board, column_id) = setup_named_board("B", "B");
        let json = parse_json_output(&String::from_utf8_lossy(
            &kanban()
                .args([&file, "column", "get", "TODO", "--board", "B"])
                .assert()
                .success()
                .get_output()
                .stdout,
        ));
        assert_eq!(json["data"]["id"], column_id);
    }

    #[test]
    fn test_column_get_without_board_fails_validation_even_when_name_ambiguous_across_boards() {
        let (_dir, file, _b, _c) = setup_named_board("Alpha", "A");
        kanban()
            .args([
                &file,
                "board",
                "create",
                "--name",
                "Beta",
                "--card-prefix",
                "B",
            ])
            .assert()
            .success();
        kanban()
            .args([
                &file, "column", "create", "--board", "Beta", "--name", "TODO",
            ])
            .assert()
            .success();
        let assert = kanban()
            .args([&file, "column", "get", "TODO"])
            .assert()
            .failure();
        let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
        assert!(stderr.contains("--board"), "stderr: {stderr}");
        assert!(stderr.contains("UUID"), "stderr: {stderr}");
    }

    #[test]
    fn test_column_get_unknown_lists_available() {
        let (_dir, file, _b, _c) = setup_named_board("B", "B");
        let assert = kanban()
            .args([&file, "column", "get", "Nope", "--board", "B"])
            .assert()
            .failure();
        let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
        assert!(stderr.contains("not found"), "stderr: {stderr}");
        assert!(stderr.contains("TODO"), "stderr: {stderr}");
    }

    // ---------- Card ----------

    #[test]
    fn test_card_create_with_board_and_column_names() {
        let (_dir, file, _b, _c) = setup_named_board("B", "B");
        let json = parse_json_output(&String::from_utf8_lossy(
            &kanban()
                .args([
                    &file, "card", "create", "--board", "B", "--column", "TODO", "--title", "Hello",
                ])
                .assert()
                .success()
                .get_output()
                .stdout,
        ));
        assert_eq!(json["data"]["title"], "Hello");
    }

    #[test]
    fn test_card_list_filters_by_names() {
        let (_dir, file, _b, _c) = setup_named_board("B", "B");
        kanban()
            .args([
                &file, "card", "create", "--board", "B", "--column", "TODO", "--title", "T1",
            ])
            .assert()
            .success();
        let json = parse_json_output(&String::from_utf8_lossy(
            &kanban()
                .args([&file, "card", "list", "--board", "B", "--column", "TODO"])
                .assert()
                .success()
                .get_output()
                .stdout,
        ));
        assert_eq!(json["data"]["items"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn test_card_list_with_a_column_name_and_no_board_fails_with_a_validation_error() {
        let (_dir, file, _b, _c) = setup_named_board("B", "B");
        let assert = kanban()
            .args([&file, "card", "list", "--column", "TODO"])
            .assert()
            .failure();
        let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
        assert!(stderr.contains("--board"), "stderr: {stderr}");
        assert!(stderr.contains("UUID"), "stderr: {stderr}");
    }

    #[test]
    fn test_card_list_with_a_column_uuid_and_no_board_still_filters() {
        let (_dir, file, _b, column_id) = setup_named_board("B", "B");
        kanban()
            .args([
                &file, "card", "create", "--board", "B", "--column", "TODO", "--title", "T1",
            ])
            .assert()
            .success();
        let json = parse_json_output(&String::from_utf8_lossy(
            &kanban()
                .args([&file, "card", "list", "--column", &column_id])
                .assert()
                .success()
                .get_output()
                .stdout,
        ));
        assert_eq!(json["data"]["items"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn test_card_move_with_column_name() {
        let (_dir, file, _b, _c) = setup_named_board("B", "KAN");
        kanban()
            .args([&file, "column", "create", "--board", "B", "--name", "Doing"])
            .assert()
            .success();
        let cjson = parse_json_output(&String::from_utf8_lossy(
            &kanban()
                .args([
                    &file, "card", "create", "--board", "B", "--column", "TODO", "--title", "T",
                ])
                .assert()
                .success()
                .get_output()
                .stdout,
        ));
        let card_id = extract_id(&cjson);
        let mjson = parse_json_output(&String::from_utf8_lossy(
            &kanban()
                .args([&file, "card", "move", &card_id, "--column", "Doing"])
                .assert()
                .success()
                .get_output()
                .stdout,
        ));
        assert_eq!(mjson["data"]["id"], card_id);
    }

    #[test]
    fn test_sprint_get_without_board_fails_validation_even_when_name_ambiguous_across_boards() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json").to_str().unwrap().to_string();
        kanban().args([&file]).assert().success();
        kanban()
            .args([
                &file,
                "board",
                "create",
                "--name",
                "Alpha",
                "--card-prefix",
                "A",
            ])
            .assert()
            .success();
        kanban()
            .args([
                &file,
                "board",
                "create",
                "--name",
                "Beta",
                "--card-prefix",
                "B",
            ])
            .assert()
            .success();
        kanban()
            .args([
                &file,
                "sprint",
                "create",
                "--board",
                "Alpha",
                "--name",
                "shared-name",
            ])
            .assert()
            .success();
        kanban()
            .args([
                &file,
                "sprint",
                "create",
                "--board",
                "Beta",
                "--name",
                "shared-name",
            ])
            .assert()
            .success();
        let assert = kanban()
            .args([&file, "sprint", "get", "shared-name"])
            .assert()
            .failure();
        let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
        assert!(stderr.contains("--board"), "stderr: {stderr}");
        assert!(stderr.contains("UUID"), "stderr: {stderr}");
    }

    /// Regression: `card restore <archived_uuid> --column <name>` must work.
    /// The board-derivation helper used to chain via active cards only, which
    /// failed for archived cards. It now derives the board from the archived
    /// marker's first-class `context.board_id` (the referenced card stays live).
    #[test]
    fn test_card_restore_archived_with_column_name() {
        let (_dir, file, _b, _c) = setup_named_board("B", "KAN");
        kanban()
            .args([&file, "column", "create", "--board", "B", "--name", "Doing"])
            .assert()
            .success();
        let cjson = parse_json_output(&String::from_utf8_lossy(
            &kanban()
                .args([
                    &file, "card", "create", "--board", "B", "--column", "TODO", "--title", "X",
                ])
                .assert()
                .success()
                .get_output()
                .stdout,
        ));
        let card_uuid = extract_id(&cjson);
        kanban()
            .args([&file, "card", "archive", "KAN-1"])
            .assert()
            .success();
        // Archived cards aren't reachable via KAN-N identifier, so use UUID.
        // The --column name resolution must still succeed by deriving the board
        // from the archived marker's first-class board_id.
        let rjson = parse_json_output(&String::from_utf8_lossy(
            &kanban()
                .args([&file, "card", "restore", &card_uuid, "--column", "Doing"])
                .assert()
                .success()
                .get_output()
                .stdout,
        ));
        assert_eq!(rjson["data"]["id"], card_uuid);
    }

    #[test]
    fn test_card_assign_sprint_by_name() {
        let (_dir, file, _b, _c) = setup_named_board("B", "KAN");
        kanban()
            .args([&file, "sprint", "create", "--board", "B", "--name", "alpha"])
            .assert()
            .success();
        let cjson = parse_json_output(&String::from_utf8_lossy(
            &kanban()
                .args([
                    &file, "card", "create", "--board", "B", "--column", "TODO", "--title", "T",
                ])
                .assert()
                .success()
                .get_output()
                .stdout,
        ));
        let card_id = extract_id(&cjson);
        let ajson = parse_json_output(&String::from_utf8_lossy(
            &kanban()
                .args([
                    &file,
                    "card",
                    "assign-sprint",
                    &card_id,
                    "--sprint",
                    "alpha",
                ])
                .assert()
                .success()
                .get_output()
                .stdout,
        ));
        assert!(ajson["data"]["sprint_id"].is_string());
    }

    #[test]
    fn test_card_assign_sprint_by_number() {
        let (_dir, file, _b, _c) = setup_named_board("B", "KAN");
        kanban()
            .args([&file, "sprint", "create", "--board", "B", "--name", "alpha"])
            .assert()
            .success();
        let cjson = parse_json_output(&String::from_utf8_lossy(
            &kanban()
                .args([
                    &file, "card", "create", "--board", "B", "--column", "TODO", "--title", "T",
                ])
                .assert()
                .success()
                .get_output()
                .stdout,
        ));
        let card_id = extract_id(&cjson);
        let ajson = parse_json_output(&String::from_utf8_lossy(
            &kanban()
                .args([&file, "card", "assign-sprint", &card_id, "--sprint", "1"])
                .assert()
                .success()
                .get_output()
                .stdout,
        ));
        assert!(ajson["data"]["sprint_id"].is_string());
    }

    #[test]
    fn test_card_assign_sprint_with_a_sprint_uuid_from_another_board_fails() {
        let (_dir, file, _b, _c) = setup_named_board("A", "AAA");
        kanban()
            .args([
                &file,
                "board",
                "create",
                "--name",
                "B",
                "--card-prefix",
                "BBB",
            ])
            .assert()
            .success();
        let sjson = parse_json_output(&String::from_utf8_lossy(
            &kanban()
                .args([&file, "sprint", "create", "--board", "B", "--name", "beta"])
                .assert()
                .success()
                .get_output()
                .stdout,
        ));
        let sprint_id = extract_id(&sjson);
        let cjson = parse_json_output(&String::from_utf8_lossy(
            &kanban()
                .args([
                    &file, "card", "create", "--board", "A", "--column", "TODO", "--title", "T",
                ])
                .assert()
                .success()
                .get_output()
                .stdout,
        ));
        let card_id = extract_id(&cjson);
        kanban()
            .args([
                &file,
                "card",
                "assign-sprint",
                &card_id,
                "--sprint",
                &sprint_id,
            ])
            .assert()
            .failure()
            .stderr(predicate::str::contains("belongs to board"));
    }

    #[test]
    fn test_card_move_cards_with_card_identifiers_and_column_name() {
        let (_dir, file, _b, _c) = setup_named_board("B", "KAN");
        kanban()
            .args([&file, "column", "create", "--board", "B", "--name", "Doing"])
            .assert()
            .success();
        for title in ["T1", "T2"] {
            kanban()
                .args([
                    &file, "card", "create", "--board", "B", "--column", "TODO", "--title", title,
                ])
                .assert()
                .success();
        }
        let json = parse_json_output(&String::from_utf8_lossy(
            &kanban()
                .args([
                    &file,
                    "card",
                    "move-cards",
                    "--cards",
                    "KAN-1,KAN-2",
                    "--column",
                    "Doing",
                ])
                .assert()
                .success()
                .get_output()
                .stdout,
        ));
        assert_eq!(json["data"]["succeeded_count"], 2);
    }

    #[test]
    fn test_card_move_cards_spanning_boards_errors_clearly() {
        let (_dir, file, _b, _c) = setup_named_board("Alpha", "A");
        kanban()
            .args([
                &file,
                "board",
                "create",
                "--name",
                "Beta",
                "--card-prefix",
                "B",
            ])
            .assert()
            .success();
        kanban()
            .args([
                &file, "column", "create", "--board", "Beta", "--name", "TODO",
            ])
            .assert()
            .success();
        kanban()
            .args([
                &file, "card", "create", "--board", "Alpha", "--column", "TODO", "--title", "A1",
            ])
            .assert()
            .success();
        kanban()
            .args([
                &file, "card", "create", "--board", "Beta", "--column", "TODO", "--title", "B1",
            ])
            .assert()
            .success();
        let assert = kanban()
            .args([
                &file,
                "card",
                "move-cards",
                "--cards",
                "A-1,B-1",
                "--column",
                "TODO",
            ])
            .assert()
            .failure();
        let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
        assert!(stderr.contains("same board"), "stderr: {stderr}");
        assert!(stderr.contains("'Alpha'"), "stderr: {stderr}");
        assert!(stderr.contains("'Beta'"), "stderr: {stderr}");
    }

    // ---------- Sprint ----------

    #[test]
    fn test_sprint_create_with_board_name() {
        let (_dir, file, _b, _c) = setup_named_board("B", "B");
        let json = parse_json_output(&String::from_utf8_lossy(
            &kanban()
                .args([&file, "sprint", "create", "--board", "B", "--name", "alpha"])
                .assert()
                .success()
                .get_output()
                .stdout,
        ));
        assert_eq!(json["data"]["sprint_number"], 1);
    }

    #[test]
    fn test_sprint_get_by_name() {
        let (_dir, file, _b, _c) = setup_named_board("B", "B");
        let sjson = parse_json_output(&String::from_utf8_lossy(
            &kanban()
                .args([
                    &file, "sprint", "create", "--board", "B", "--name", "yarara",
                ])
                .assert()
                .success()
                .get_output()
                .stdout,
        ));
        let sprint_id = extract_id(&sjson);
        let g = parse_json_output(&String::from_utf8_lossy(
            &kanban()
                .args([&file, "sprint", "get", "yarara", "--board", "B"])
                .assert()
                .success()
                .get_output()
                .stdout,
        ));
        assert_eq!(g["data"]["id"], sprint_id);
        // `sprint get` projects via SprintResponse: the resolved `name` is
        // exposed, the internal `name_index` never leaks, and the wire status
        // is snake_case (not domain PascalCase).
        assert_eq!(g["data"]["name"], "yarara");
        assert_eq!(g["data"]["status"], "planning");
        assert!(
            g["data"].get("name_index").is_none(),
            "`sprint get` must project via SprintResponse, leaked name_index: {}",
            g["data"]
        );
    }

    #[test]
    fn test_sprint_get_by_number() {
        let (_dir, file, _b, _c) = setup_named_board("B", "B");
        let sjson = parse_json_output(&String::from_utf8_lossy(
            &kanban()
                .args([&file, "sprint", "create", "--board", "B", "--name", "alpha"])
                .assert()
                .success()
                .get_output()
                .stdout,
        ));
        let sprint_id = extract_id(&sjson);
        let g = parse_json_output(&String::from_utf8_lossy(
            &kanban()
                .args([&file, "sprint", "get", "1", "--board", "B"])
                .assert()
                .success()
                .get_output()
                .stdout,
        ));
        assert_eq!(g["data"]["id"], sprint_id);
    }

    #[test]
    fn test_sprint_activate_by_name() {
        let (_dir, file, _b, _c) = setup_named_board("B", "B");
        kanban()
            .args([&file, "sprint", "create", "--board", "B", "--name", "alpha"])
            .assert()
            .success();
        let json = parse_json_output(&String::from_utf8_lossy(
            &kanban()
                .args([&file, "sprint", "activate", "alpha", "--board", "B"])
                .assert()
                .success()
                .get_output()
                .stdout,
        ));
        // Projected via SprintResponse: snake_case wire status.
        assert_eq!(json["data"]["status"], "active");
        assert!(
            json["data"].get("name_index").is_none(),
            "`sprint activate` must project via SprintResponse, leaked name_index: {}",
            json["data"]
        );
    }

    #[test]
    fn test_sprint_carry_over_by_names() {
        let (_dir, file, _b, _c) = setup_named_board("B", "KAN");
        // sprint #1
        kanban()
            .args([&file, "sprint", "create", "--board", "B", "--name", "alpha"])
            .assert()
            .success();
        // sprint #2
        kanban()
            .args([&file, "sprint", "create", "--board", "B", "--name", "beta"])
            .assert()
            .success();
        // activate sprint #1, then complete it
        kanban()
            .args([&file, "sprint", "activate", "alpha", "--board", "B"])
            .assert()
            .success();
        kanban()
            .args([&file, "sprint", "complete", "alpha", "--board", "B"])
            .assert()
            .success();
        // carry over by names
        let json = parse_json_output(&String::from_utf8_lossy(
            &kanban()
                .args([
                    &file,
                    "sprint",
                    "carry-over",
                    "--from",
                    "alpha",
                    "--to",
                    "beta",
                    "--board",
                    "B",
                ])
                .assert()
                .success()
                .get_output()
                .stdout,
        ));
        assert!(json["data"]["carried_over"].is_number());
    }

    // ---------- Export ----------

    #[test]
    fn test_export_with_board_name() {
        let (_dir, file, _b, _c) = setup_named_board("ExpBoard", "E");
        // export prints raw JSON (not the CliResponse envelope)
        let out = kanban()
            .args([&file, "export", "--board", "ExpBoard"])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let parsed: Value = serde_json::from_slice(&out).expect("export output should be JSON");
        // Either {"boards": [...]} or a single board shape — just confirm parseable + non-empty.
        assert!(parsed.is_object() || parsed.is_array());
    }
}

mod missing_file_tests {
    use super::*;

    #[test]
    fn test_missing_file_gives_clear_error() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("doesntexist.json");
        kanban()
            .args([file.to_str().unwrap(), "card", "get", "KAN-1"])
            .assert()
            .failure()
            .stderr(predicate::str::contains("\"success\":false"))
            .stderr(predicate::str::contains("Board file not found"));
    }

    #[test]
    fn test_board_create_requires_existing_file() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("doesntexist.json");
        kanban()
            .args([file.to_str().unwrap(), "board", "create", "--name", "Test"])
            .assert()
            .failure()
            .stderr(predicate::str::contains("Board file not found"));
    }

    #[test]
    fn test_no_subcommand_creates_file_when_missing() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("new.json");
        assert!(!file.exists());
        kanban().args([file.to_str().unwrap()]).assert().success();
        assert!(
            file.exists(),
            "kanban <file> must create the file when missing"
        );
    }
}

mod init_tests {
    use super::*;

    #[test]
    fn test_init_creates_empty_file_when_no_board_flag() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("boards.json");

        let output = kanban()
            .args([file.to_str().unwrap(), "init"])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        assert!(file.exists());
        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        assert_eq!(
            json["data"]["file"].as_str().unwrap(),
            file.to_str().unwrap()
        );

        let list = kanban()
            .args([file.to_str().unwrap(), "board", "list"])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let listed = parse_json_output(&String::from_utf8_lossy(&list));
        assert_eq!(listed["data"]["total"].as_u64().unwrap(), 0);
    }

    #[test]
    fn test_init_is_idempotent_against_existing_file() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("boards.json");

        kanban()
            .args([file.to_str().unwrap(), "init"])
            .assert()
            .success();
        let first = std::fs::read(&file).expect("file should exist after first init");

        let output = kanban()
            .args([file.to_str().unwrap(), "init"])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let second = std::fs::read(&file).expect("file should still exist after second init");
        assert_eq!(
            first, second,
            "second `kanban init` must not rewrite an existing file"
        );

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        let returned = json["data"]["file"]
            .as_str()
            .expect("data.file should be a string");
        assert!(
            std::path::Path::new(returned).exists(),
            "data.file should reference an existing file, got {returned}"
        );
    }

    #[test]
    fn test_init_creates_file_with_named_board() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("boards.json");

        let output = kanban()
            .args([file.to_str().unwrap(), "init", "--board", "Sprint 1"])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        assert!(file.exists());
        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert_eq!(json["data"]["name"], "Sprint 1");
    }

    #[test]
    fn test_init_via_kanban_file_env() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("env-board.json");

        kanban_no_config(dir.path())
            .env("KANBAN_FILE", file.to_str().unwrap())
            .args(["init", "--board", "Env Board"])
            .assert()
            .success();

        assert!(file.exists());
    }

    #[test]
    fn test_init_fails_cleanly_on_bad_path() {
        let dir = tempdir().unwrap();
        let bad = dir
            .path()
            .join("no")
            .join("such")
            .join("dir")
            .join("x.json");

        kanban()
            .args([bad.to_str().unwrap(), "init"])
            .assert()
            .failure();
    }

    #[test]
    fn test_init_creates_loadable_json_file() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("boards.json");

        kanban()
            .args([file.to_str().unwrap(), "init"])
            .assert()
            .success();

        assert!(file.exists());

        // Pin the file TYPE, not just readability. Going through the CLI would
        // content-sniff and happily accept a SQLite file at a .json path, so
        // open the JSON backend directly the way the sqlite test does.
        let head = std::fs::read(&file).unwrap();
        assert_eq!(
            head.iter().find(|b| !b.is_ascii_whitespace()),
            Some(&b'{'),
            "init must write a JSON envelope, not another format, to a .json locator"
        );

        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .unwrap();
        let boards = rt.block_on(async {
            let store = std::sync::Arc::new(kanban_persistence_json::JsonFileStore::new(&file));
            let backend = kanban_persistence_json::JsonDataStore::new(store);
            kanban_domain::DataStore::list_boards(&backend)
                .expect("list_boards should succeed on an initialised JSON envelope")
        });
        assert_eq!(boards.len(), 0);
    }

    #[test]
    fn test_init_creates_loadable_sqlite_file() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("boards.db");

        kanban()
            .args([file.to_str().unwrap(), "init"])
            .assert()
            .success();

        assert!(file.exists());

        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .unwrap();
        let boards = rt.block_on(async {
            let backend = kanban_persistence_sqlite::SqliteBackend::open(file.to_str().unwrap())
                .await
                .expect("SqliteBackend::open should succeed on an initialised file");
            kanban_domain::DataStore::list_boards(&backend)
                .expect("list_boards should succeed on an initialised schema")
        });
        assert_eq!(boards.len(), 0);
    }

    #[test]
    fn test_init_on_an_existing_populated_file_is_a_successful_no_op() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("boards.json");
        let file_str = file.to_str().unwrap().to_string();

        kanban().args([&file_str, "init"]).assert().success();

        let bjson = parse_json_output(&String::from_utf8_lossy(
            &kanban()
                .args([
                    &file_str,
                    "board",
                    "create",
                    "--name",
                    "B",
                    "--card-prefix",
                    "B",
                ])
                .assert()
                .success()
                .get_output()
                .stdout,
        ));
        let board_id = extract_id(&bjson);
        let cjson = parse_json_output(&String::from_utf8_lossy(
            &kanban()
                .args([
                    &file_str, "column", "create", "--board", &board_id, "--name", "TODO",
                ])
                .assert()
                .success()
                .get_output()
                .stdout,
        ));
        let column_id = extract_id(&cjson);
        kanban()
            .args([
                &file_str,
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &column_id,
                "--title",
                "Populated",
            ])
            .assert()
            .success();

        let before = std::fs::read(&file).expect("file should exist after seeding");

        let output = kanban()
            .args([&file_str, "init"])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();

        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        let reported = std::fs::canonicalize(json["data"]["file"].as_str().unwrap())
            .expect("reported path should exist");
        assert_eq!(
            reported,
            std::fs::canonicalize(&file).expect("seeded path should exist"),
            "second init on a populated file should still report the same file path"
        );

        let after = std::fs::read(&file).expect("file should still exist after second init");
        assert_eq!(
            before, after,
            "init on an existing populated file must not rewrite it"
        );

        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .unwrap();
        let boards = rt.block_on(async {
            let store = std::sync::Arc::new(kanban_persistence_json::JsonFileStore::new(&file));
            let backend = kanban_persistence_json::JsonDataStore::new(store);
            kanban_domain::DataStore::list_boards(&backend)
                .expect("list_boards should succeed after the no-op init")
        });
        assert_eq!(boards.len(), 1);
        assert_eq!(boards[0].name, "B");

        let columns = rt.block_on(async {
            let store = std::sync::Arc::new(kanban_persistence_json::JsonFileStore::new(&file));
            let backend = kanban_persistence_json::JsonDataStore::new(store);
            kanban_domain::DataStore::list_columns_by_board(&backend, boards[0].id)
                .expect("list_columns_by_board should succeed after the no-op init")
        });
        assert_eq!(columns.len(), 1);
        assert_eq!(columns[0].name, "TODO");

        let cards = rt.block_on(async {
            let store = std::sync::Arc::new(kanban_persistence_json::JsonFileStore::new(&file));
            let backend = kanban_persistence_json::JsonDataStore::new(store);
            kanban_domain::DataStore::list_cards_by_column(&backend, columns[0].id)
                .expect("list_cards_by_column should succeed after the no-op init")
        });
        assert_eq!(cards.len(), 1);
        assert_eq!(cards[0].title, "Populated");
    }
}

mod relation_tests {
    use super::*;

    fn setup_two_cards(file: &std::path::Path) -> (String, String) {
        kanban().args([file.to_str().unwrap()]).assert().success();

        let board_output = kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "create",
                "--name",
                "Test Board",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let board_id = extract_id(&parse_json_output(&String::from_utf8_lossy(&board_output)));

        let column_output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "create",
                "--board",
                &board_id,
                "--name",
                "TODO",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let column_id = extract_id(&parse_json_output(&String::from_utf8_lossy(&column_output)));

        let make_card = |title: &str| -> String {
            let out = kanban()
                .args([
                    file.to_str().unwrap(),
                    "card",
                    "create",
                    "--board",
                    &board_id,
                    "--column",
                    &column_id,
                    "--title",
                    title,
                ])
                .assert()
                .success()
                .get_output()
                .stdout
                .clone();
            extract_id(&parse_json_output(&String::from_utf8_lossy(&out)))
        };
        let parent_id = make_card("Parent");
        let child_id = make_card("Child");
        (parent_id, child_id)
    }

    fn setup_three_cards(file: &std::path::Path) -> (String, String, String) {
        kanban().args([file.to_str().unwrap()]).assert().success();

        let board_output = kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "create",
                "--name",
                "Test Board",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let board_id = extract_id(&parse_json_output(&String::from_utf8_lossy(&board_output)));

        let column_output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "create",
                "--board",
                &board_id,
                "--name",
                "TODO",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let column_id = extract_id(&parse_json_output(&String::from_utf8_lossy(&column_output)));

        let make_card = |title: &str| -> String {
            let out = kanban()
                .args([
                    file.to_str().unwrap(),
                    "card",
                    "create",
                    "--board",
                    &board_id,
                    "--column",
                    &column_id,
                    "--title",
                    title,
                ])
                .assert()
                .success()
                .get_output()
                .stdout
                .clone();
            extract_id(&parse_json_output(&String::from_utf8_lossy(&out)))
        };
        (
            make_card("Parent"),
            make_card("Child1"),
            make_card("Child2"),
        )
    }

    #[test]
    fn test_relation_add_creates_edge_visible_via_parents() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (parent_id, child_id) = setup_two_cards(&file);

        kanban()
            .args([
                file.to_str().unwrap(),
                "relation",
                "add",
                &parent_id,
                &child_id,
            ])
            .assert()
            .success();

        let output = kanban()
            .args([file.to_str().unwrap(), "relation", "parents", &child_id])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert!(json["success"].as_bool().unwrap());
        let data = json["data"].as_array().unwrap();
        assert_eq!(data.len(), 1);
        assert_eq!(data[0]["id"], parent_id);
    }

    #[test]
    fn test_relation_add_cycle_returns_error_exit_code() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (a, b) = setup_two_cards(&file);

        kanban()
            .args([file.to_str().unwrap(), "relation", "add", &a, &b])
            .assert()
            .success();

        // Closing the cycle b -> a should fail. The error must name
        // both card identifiers so the user can identify which
        // command produced the failure without re-reading their
        // scrollback.
        kanban()
            .args([file.to_str().unwrap(), "relation", "add", &b, &a])
            .assert()
            .failure()
            .stderr(predicate::str::contains(&b))
            .stderr(predicate::str::contains(&a))
            .stderr(predicate::str::contains("cycle"))
            // Must not leak the underlying domain wrapper's prefix —
            // other CLI commands report errors without 'validation
            // error:' on the front.
            .stderr(predicate::str::contains("validation error").not());
    }

    #[test]
    fn test_relation_add_self_reference_error_includes_card_identifier() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (a, _) = setup_two_cards(&file);

        kanban()
            .args([file.to_str().unwrap(), "relation", "add", &a, &a])
            .assert()
            .failure()
            .stderr(predicate::str::contains(&a))
            .stderr(predicate::str::contains("self-reference"))
            .stderr(predicate::str::contains("validation error").not());
    }

    #[test]
    fn test_relation_remove_nonexistent_error_includes_both_card_identifiers() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (a, b) = setup_two_cards(&file);

        // No edge has been added between a and b.
        kanban()
            .args([file.to_str().unwrap(), "relation", "remove", &a, &b])
            .assert()
            .failure()
            .stderr(predicate::str::contains(&a))
            .stderr(predicate::str::contains(&b))
            .stderr(predicate::str::contains("not found"))
            .stderr(predicate::str::contains("validation error").not());
    }

    #[test]
    fn test_relation_remove_removes_edge() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (parent_id, child_id) = setup_two_cards(&file);

        kanban()
            .args([
                file.to_str().unwrap(),
                "relation",
                "add",
                &parent_id,
                &child_id,
            ])
            .assert()
            .success();

        kanban()
            .args([
                file.to_str().unwrap(),
                "relation",
                "remove",
                &parent_id,
                &child_id,
            ])
            .assert()
            .success();

        let output = kanban()
            .args([file.to_str().unwrap(), "relation", "parents", &child_id])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert_eq!(json["data"].as_array().unwrap().len(), 0);
    }

    #[test]
    fn test_relation_children_returns_summaries() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (parent_id, child_id) = setup_two_cards(&file);

        kanban()
            .args([
                file.to_str().unwrap(),
                "relation",
                "add",
                &parent_id,
                &child_id,
            ])
            .assert()
            .success();

        let output = kanban()
            .args([file.to_str().unwrap(), "relation", "children", &parent_id])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let json = parse_json_output(&String::from_utf8_lossy(&output));
        let data = json["data"].as_array().unwrap();
        assert_eq!(data.len(), 1);
        assert_eq!(data[0]["id"], child_id);
        assert_eq!(data[0]["title"], "Child");
    }

    #[test]
    fn test_relation_add_requires_at_least_one_child() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (parent_id, _) = setup_two_cards(&file);

        // Parent only; no child argument supplied.
        kanban()
            .args([file.to_str().unwrap(), "relation", "add", &parent_id])
            .assert()
            .failure();
    }

    /// Multi-child support: a single `relation add P C1 C2 C3` invocation
    /// must create every parent->child edge. Without this the user has
    /// to script a per-child loop themselves.
    #[test]
    fn test_relation_add_with_multiple_children_creates_all_edges() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (parent_id, c1, c2) = setup_three_cards(&file);

        kanban()
            .args([
                file.to_str().unwrap(),
                "relation",
                "add",
                &parent_id,
                &c1,
                &c2,
            ])
            .assert()
            .success();

        let output = kanban()
            .args([file.to_str().unwrap(), "relation", "children", &parent_id])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let json = parse_json_output(&String::from_utf8_lossy(&output));
        let data = json["data"].as_array().unwrap();
        assert_eq!(data.len(), 2, "both children should be attached");
    }

    /// Mid-list failure in a multi-child add is atomic: the entire
    /// batch is rolled back, and an inspection of the persisted graph
    /// shows none of the would-be children attached. This pins the
    /// service-level transactional contract at the CLI boundary so a
    /// future change that breaks atomicity (e.g. reverts to a loop of
    /// singles) is caught here.
    #[test]
    fn test_relation_add_with_cycle_mid_list_aborts_atomically_and_names_offending_child() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (parent_id, c1, c2) = setup_three_cards(&file);

        // Set up a chain so closing it causes a cycle:
        //   parent -> c1 -> c2
        // Then attempt `relation add c2 c1 parent`. The first child
        // (c1) becomes a child of c2 cleanly. The second child
        // (parent) would close the cycle parent -> c1 -> c2 -> parent
        // and must fail with the parent identifier in the message.
        kanban()
            .args([file.to_str().unwrap(), "relation", "add", &parent_id, &c1])
            .assert()
            .success();
        kanban()
            .args([file.to_str().unwrap(), "relation", "add", &c1, &c2])
            .assert()
            .success();

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "relation",
                "add",
                &c2,
                &c1,        // would succeed in isolation (c1 already child of c2 after add)
                &parent_id, // would close the cycle parent -> c1 -> c2 -> parent
            ])
            .assert()
            .failure()
            .get_output()
            .stderr
            .clone();
        let stderr = String::from_utf8_lossy(&output);
        assert!(
            stderr.to_lowercase().contains("cycle"),
            "expected cycle error, got: {stderr}"
        );
        assert!(
            stderr.contains(&c1) || stderr.contains(&c2) || stderr.contains(&parent_id),
            "expected one of the listed children or their parent to appear in the message; got: {stderr}"
        );

        // Atomicity check: c2 must have ZERO children on disk after
        // the failed batch. If atomicity is ever broken, c1 would be
        // visible here.
        let children_output = kanban()
            .args([file.to_str().unwrap(), "relation", "children", &c2])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let children_json = parse_json_output(&String::from_utf8_lossy(&children_output));
        assert_eq!(
            children_json["data"].as_array().unwrap().len(),
            0,
            "batch must have rolled back; c2 should have no children, got: {}",
            children_json["data"]
        );
    }

    /// Duplicate-child rejection: an existing parent->child edge
    /// cannot be re-added. The error message must name both sides
    /// so the user can see which entry collided.
    #[test]
    fn test_relation_add_duplicate_child_returns_error_naming_both_sides() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (parent_id, child_id) = setup_two_cards(&file);

        kanban()
            .args([
                file.to_str().unwrap(),
                "relation",
                "add",
                &parent_id,
                &child_id,
            ])
            .assert()
            .success();

        kanban()
            .args([
                file.to_str().unwrap(),
                "relation",
                "add",
                &parent_id,
                &child_id,
            ])
            .assert()
            .failure()
            .stderr(predicate::str::contains(&parent_id))
            .stderr(predicate::str::contains(&child_id))
            .stderr(predicate::str::contains("already"));

        // Atomicity: still exactly one edge on disk after the
        // rejected duplicate.
        let out = kanban()
            .args([file.to_str().unwrap(), "relation", "children", &parent_id])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let json = parse_json_output(&String::from_utf8_lossy(&out));
        assert_eq!(json["data"].as_array().unwrap().len(), 1);
    }

    /// Atomicity check for `relation remove`: a partial-remove must
    /// roll back, leaving the originally-attached children attached.
    #[test]
    fn test_relation_remove_mid_list_failure_rolls_back_atomically() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (parent_id, c1, c2) = setup_three_cards(&file);

        // Attach only c1; c2 is never made a child of parent.
        kanban()
            .args([file.to_str().unwrap(), "relation", "add", &parent_id, &c1])
            .assert()
            .success();

        // Attempting to remove both c1 and c2 must fail (c2 was never
        // attached) and must NOT detach c1.
        kanban()
            .args([
                file.to_str().unwrap(),
                "relation",
                "remove",
                &parent_id,
                &c1,
                &c2,
            ])
            .assert()
            .failure()
            .stderr(predicate::str::contains("not found"));

        // c1 must still be a child of parent on disk.
        let children_output = kanban()
            .args([file.to_str().unwrap(), "relation", "children", &parent_id])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let children_json = parse_json_output(&String::from_utf8_lossy(&children_output));
        let data = children_json["data"].as_array().unwrap();
        assert_eq!(
            data.len(),
            1,
            "rollback must keep c1 attached; got: {}",
            children_json["data"]
        );
        assert_eq!(data[0]["id"], c1);
    }

    /// Multi-child remove mirrors the add path.
    #[test]
    fn test_relation_remove_with_multiple_children_clears_all_edges() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (parent_id, c1, c2) = setup_three_cards(&file);

        kanban()
            .args([
                file.to_str().unwrap(),
                "relation",
                "add",
                &parent_id,
                &c1,
                &c2,
            ])
            .assert()
            .success();
        kanban()
            .args([
                file.to_str().unwrap(),
                "relation",
                "remove",
                &parent_id,
                &c1,
                &c2,
            ])
            .assert()
            .success();

        let output = kanban()
            .args([file.to_str().unwrap(), "relation", "children", &parent_id])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert_eq!(json["data"].as_array().unwrap().len(), 0);
    }
}

mod board_sort_tests {
    use super::*;

    /// Names in the order they appear in the paginated `board list` output.
    fn board_names(json: &Value) -> Vec<String> {
        json["data"]["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|b| b["name"].as_str().unwrap().to_string())
            .collect()
    }

    #[test]
    fn test_board_list_sort_by_name_orders_alphabetically() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        // Isolate config: `--sort name` omits `--order`, so it inherits the
        // persisted default order; a leaked config would flip it (seen on Windows).
        kanban_no_config(dir.path())
            .args([file.to_str().unwrap()])
            .assert()
            .success();

        // Create out of alphabetical order so the default (position) order
        // differs from the name order.
        for name in ["Charlie", "Alpha", "Bravo"] {
            kanban_no_config(dir.path())
                .args([file.to_str().unwrap(), "board", "create", "--name", name])
                .assert()
                .success();
        }

        let out = kanban_no_config(dir.path())
            .args([file.to_str().unwrap(), "board", "list", "--sort", "name"])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let json = parse_json_output(&String::from_utf8_lossy(&out));
        assert_eq!(board_names(&json), vec!["Alpha", "Bravo", "Charlie"]);
    }

    #[test]
    fn test_board_list_order_desc_reverses() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        kanban().args([file.to_str().unwrap()]).assert().success();

        for name in ["Charlie", "Alpha", "Bravo"] {
            kanban()
                .args([file.to_str().unwrap(), "board", "create", "--name", name])
                .assert()
                .success();
        }

        let out = kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "list",
                "--sort",
                "name",
                "--order",
                "desc",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let json = parse_json_output(&String::from_utf8_lossy(&out));
        assert_eq!(board_names(&json), vec!["Charlie", "Bravo", "Alpha"]);
    }

    #[test]
    fn test_board_set_sort_persists_to_config() {
        // Isolate the config to a tempdir HOME so `set-sort` writes and a later
        // `board list` reads back the persisted default (server-side sort).
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        kanban_no_config(dir.path())
            .args([file.to_str().unwrap()])
            .assert()
            .success();

        for name in ["Charlie", "Alpha", "Bravo"] {
            kanban_no_config(dir.path())
                .args([file.to_str().unwrap(), "board", "create", "--name", name])
                .assert()
                .success();
        }

        // Persist the board sort default = name.
        kanban_no_config(dir.path())
            .args([
                file.to_str().unwrap(),
                "board",
                "set-sort",
                "--sort",
                "name",
            ])
            .assert()
            .success();

        // A plain `board list` (no --sort) must now honor the persisted default.
        let out = kanban_no_config(dir.path())
            .args([file.to_str().unwrap(), "board", "list"])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let json = parse_json_output(&String::from_utf8_lossy(&out));
        assert_eq!(board_names(&json), vec!["Alpha", "Bravo", "Charlie"]);
    }

    #[test]
    fn test_board_set_sort_writes_canonical_config_string() {
        // The on-disk config strings must match the domain canonical `Display`
        // (R1) so CLI/service/MCP/TUI all persist the same tokens:
        // field=`created_at`, order=`descending` (NOT `desc`).
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        kanban_no_config(dir.path())
            .args([file.to_str().unwrap()])
            .assert()
            .success();

        kanban_no_config(dir.path())
            .args([
                file.to_str().unwrap(),
                "board",
                "set-sort",
                "--sort",
                "created_at",
                "--order",
                "desc",
            ])
            .assert()
            .success();

        // KANBAN_CONFIG (set by kanban_no_config) pins the config file here.
        let config_toml = fs::read_to_string(dir.path().join("config.toml"))
            .expect("config.toml should exist after set-sort");
        let parsed: toml::Value = toml::from_str(&config_toml).expect("config.toml parses");
        assert_eq!(
            parsed.get("board_sort_field").and_then(|v| v.as_str()),
            Some("created_at"),
            "field must persist canonical Display string, got: {config_toml:?}"
        );
        assert_eq!(
            parsed.get("board_sort_order").and_then(|v| v.as_str()),
            Some("descending"),
            "order must persist canonical Display string, got: {config_toml:?}"
        );
    }

    #[test]
    fn test_board_set_sort_no_args_errors() {
        // `board set-sort` with neither --sort nor --order must be a clear
        // error, not a silent success that writes nothing.
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        kanban_no_config(dir.path())
            .args([file.to_str().unwrap()])
            .assert()
            .success();

        kanban_no_config(dir.path())
            .args([file.to_str().unwrap(), "board", "set-sort"])
            .assert()
            .failure()
            .stderr(predicate::str::contains("--sort"))
            .stderr(predicate::str::contains("--order"));
    }
}

mod completion_columns_tests {
    use super::*;

    /// Board "TODO, Doing, Done, Decision" — the root reproduction shape, where
    /// the completion column (Done) is deliberately NOT the last column.
    /// Returns (board_id, [column_ids in creation order]).
    fn setup_board_with_columns(file: &std::path::Path) -> (String, Vec<String>) {
        kanban().args([file.to_str().unwrap()]).assert().success();
        let output = kanban()
            .args([file.to_str().unwrap(), "board", "create", "--name", "Board"])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let board_id = extract_id(&parse_json_output(&String::from_utf8_lossy(&output)));

        let mut column_ids = Vec::new();
        for name in ["TODO", "Doing", "Done", "Decision"] {
            let output = kanban()
                .args([
                    file.to_str().unwrap(),
                    "column",
                    "create",
                    "--board",
                    &board_id,
                    "--name",
                    name,
                ])
                .assert()
                .success()
                .get_output()
                .stdout
                .clone();
            column_ids.push(extract_id(&parse_json_output(&String::from_utf8_lossy(
                &output,
            ))));
        }
        (board_id, column_ids)
    }

    /// The replacement for the removed `--completion-columns` flag: give a
    /// column a `default_status` of `done` directly.
    fn set_column_done(file: &std::path::Path, column: &str) -> assert_cmd::assert::Assert {
        kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "update",
                column,
                "--default-status",
                "done",
            ])
            .assert()
    }

    #[test]
    fn test_card_update_status_done_lands_in_configured_column() {
        // The root reproduction: board TODO, Doing, Done, Decision, with Done
        // given default_status = done. status=done must land in Done (not the
        // last column, Decision), and a subsequent move into Done must keep
        // status=done.
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, cols) = setup_board_with_columns(&file);

        set_column_done(&file, &cols[2]).success();

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &cols[0],
                "--title",
                "Card",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let card_id = extract_id(&parse_json_output(&String::from_utf8_lossy(&output)));

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "update",
                &card_id,
                "--status",
                "done",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert_eq!(json["data"]["status"], "done");
        assert_eq!(
            json["data"]["column_id"],
            serde_json::json!(cols[2]),
            "status=done must land in the configured Done column, not the last column"
        );

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "move",
                &card_id,
                "--column",
                "Done",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert_eq!(
            json["data"]["status"], "done",
            "moving into the configured completion column must not reset the status"
        );
    }

    #[test]
    fn test_cli_no_longer_accepts_completion_columns_flag() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, _cols) = setup_board_with_columns(&file);

        kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "update",
                &board_id,
                "--completion-columns",
                "Done",
            ])
            .assert()
            .failure()
            .stderr(predicate::str::contains("--completion-columns"));
    }

    #[test]
    fn test_cli_column_update_default_status_done_makes_it_a_completion_column() {
        // The replacement path, end to end: `column update --default-status
        // done` (not `--completion-columns`) must produce the same completion
        // behavior — moving a card into that column marks it done.
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        let (board_id, cols) = setup_board_with_columns(&file);

        set_column_done(&file, &cols[2]).success();

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "create",
                "--board",
                &board_id,
                "--column",
                &cols[0],
                "--title",
                "Card",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let card_id = extract_id(&parse_json_output(&String::from_utf8_lossy(&output)));

        let output = kanban()
            .args([
                file.to_str().unwrap(),
                "card",
                "move",
                &card_id,
                "--column",
                "Done",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let json = parse_json_output(&String::from_utf8_lossy(&output));
        assert_eq!(
            json["data"]["status"], "done",
            "moving a card into a column with default_status=done must set status=done"
        );
        assert!(
            json["data"]["completed_at"].is_string(),
            "the completion timestamp must be stamped"
        );
    }
}

mod default_columns_tests {
    use super::*;

    #[test]
    fn test_board_create_with_default_columns_creates_three_columns_in_order() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        kanban().args([file.to_str().unwrap()]).assert().success();

        let create_output = kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "create",
                "--name",
                "Board",
                "--with-default-columns",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let board_id = extract_id(&parse_json_output(&String::from_utf8_lossy(&create_output)));

        let list_output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "list",
                "--board",
                &board_id,
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let json = parse_json_output(&String::from_utf8_lossy(&list_output));
        let items = json["data"]["items"].as_array().unwrap();
        let columns: Vec<(String, i64, String)> = items
            .iter()
            .map(|c| {
                (
                    c["name"].as_str().unwrap().to_string(),
                    c["position"].as_i64().unwrap(),
                    c["default_status"].as_str().unwrap().to_string(),
                )
            })
            .collect();
        assert_eq!(
            columns,
            vec![
                ("TODO".to_string(), 0, "todo".to_string()),
                ("Doing".to_string(), 1, "in_progress".to_string()),
                ("Complete".to_string(), 2, "done".to_string()),
            ]
        );
    }

    #[test]
    fn test_board_create_with_default_columns_sets_complete_default_status_done() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        kanban().args([file.to_str().unwrap()]).assert().success();

        let create_output = kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "create",
                "--name",
                "Board",
                "--with-default-columns",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let board_id = extract_id(&parse_json_output(&String::from_utf8_lossy(&create_output)));

        let list_output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "list",
                "--board",
                &board_id,
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let json = parse_json_output(&String::from_utf8_lossy(&list_output));
        let items = json["data"]["items"].as_array().unwrap();
        let complete = items.iter().find(|c| c["name"] == "Complete").unwrap();
        assert_eq!(complete["default_status"], serde_json::json!("done"));
    }

    #[test]
    fn test_cli_board_init_seeds_default_statuses_on_template_columns() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        kanban().args([file.to_str().unwrap()]).assert().success();

        let create_output = kanban()
            .args([
                file.to_str().unwrap(),
                "board",
                "create",
                "--name",
                "Board",
                "--with-default-columns",
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let board_id = extract_id(&parse_json_output(&String::from_utf8_lossy(&create_output)));

        let list_output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "list",
                "--board",
                &board_id,
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let json = parse_json_output(&String::from_utf8_lossy(&list_output));
        let items = json["data"]["items"].as_array().unwrap();
        let names_and_statuses: Vec<(String, Option<String>)> = items
            .iter()
            .map(|c| {
                (
                    c["name"].as_str().unwrap().to_string(),
                    c["default_status"].as_str().map(str::to_string),
                )
            })
            .collect();
        assert_eq!(
            names_and_statuses,
            vec![
                ("TODO".to_string(), Some("todo".to_string())),
                ("Doing".to_string(), Some("in_progress".to_string())),
                ("Complete".to_string(), Some("done".to_string())),
            ]
        );
    }

    #[test]
    fn test_board_create_without_flag_leaves_board_with_no_columns() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("test.json");
        kanban().args([file.to_str().unwrap()]).assert().success();

        let create_output = kanban()
            .args([file.to_str().unwrap(), "board", "create", "--name", "Board"])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let board_id = extract_id(&parse_json_output(&String::from_utf8_lossy(&create_output)));

        let list_output = kanban()
            .args([
                file.to_str().unwrap(),
                "column",
                "list",
                "--board",
                &board_id,
            ])
            .assert()
            .success()
            .get_output()
            .stdout
            .clone();
        let json = parse_json_output(&String::from_utf8_lossy(&list_output));
        assert_eq!(json["data"]["total"], 0);
    }
}
