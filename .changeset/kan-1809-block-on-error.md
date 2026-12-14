---
bump: patch
---

`HttpBackend::block_on` returns a `KanbanError` instead of panicking when called under a `current_thread` ambient runtime

- The runtime-flavor guard now returns `KanbanError::Internal` naming the required "multi-threaded Tokio runtime" instead of panicking, so binaries built with `#[tokio::main(flavor = "current_thread")]` get a recoverable error on every sync DataStore call (KAN-1809)
- `block_on`'s signature is now `KanbanResult<F::Output>`; all call sites thread the new error with `?` — never `unwrap`
- The `should_panic` flavor test is replaced by `test_block_on_inside_current_thread_runtime_returns_an_error_naming_the_flavor`, which passes in dev and release