# Changelog

All notable changes to the Mycel Rust SDK should be documented in this file.

This project follows the spirit of [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and Cargo semantic versioning. Before `1.0.0`, exported helper APIs may still evolve, but source-incompatible changes should be called out clearly.

## [Unreleased]

## [v0.27.0] - 2026-12-15

### Added

- Added generated clients and typed helpers for revision-aware schemas and reads, embedding types and definitions, embedding sets, indexes, inference catalogs, profiles, credentials, authorizations, budgets, attempts, Search Profiles, and derived-data operations.
- Added exact lexical, vector, composed, and Search Profile `RetrievalService` builders with typed policies, explain evidence, graph expansion, and opaque continuation handling.
- Added typed QueryService retrieval clauses, query parameter values, bounded predicate negation, and revision evidence helpers.
- Added retrieval maintenance and retrieval-storage clients for status, operations, classified inventory, digest-bound plans, daemon confirmation evidence, apply, cancel, and watch flows.
- Added stable structured-error, revision, operation, catalog, retrieval, and managed-inference helpers plus the frozen Phase 13 SDK interoperability fixture.

### Changed

- Regenerated committed Rust `prost`/`tonic` bindings and pinned `third_party/mycel-api` to exact v0.27.0 API release source `d11381b2524e63979a0dacb6bce637327b55d2d9`.
- Bumped `mycel-sdk` and `myceldb-proto` package versions to `0.27.0`.
- SDK helpers preserve daemon-provided opaque cursors, digests, confirmation tokens, revisions, and preconditions without synthesizing authority evidence.

### Fixed

- Updated generated-file filtering in the protobuf build helper to pass current workspace Clippy validation without changing generated output.

### Removed

- Removed direct semantic and legacy search generated clients, wrappers, tests, and semantic-trigger compatibility fixtures.
- Removed semantic, lexical-maintenance, semantic-maintenance/migration, and intelligence-access Admin clients.

### Compatibility

- This is a coordinated pre-v1 breaking line. Use it with the v0.27 API and daemon and migrate removed Search/Semantic surfaces to `RetrievalService`, Search Profiles, and the replacement managed admin services.
- v0.25 and v0.26 daemon API lines are incompatible with the v0.27 SDK contract.
- Distribution remains Git tag/GitHub source release only; neither package is published to crates.io.

## [v0.26.0] - 2026-11-26

### Changed

- Regenerated bindings and pinned the API submodule to `mycel-api v0.26.0`, including documentation for the `graph.logical_bytes` usage metric. Existing usage helpers handle it as a string metric name; no new SDK method is required.
- Bumped the `mycel-sdk` and `myceldb-proto` Cargo package versions to `0.26.0`.

### Compatibility

- Protobuf and helper APIs are unchanged from v0.25.0. The SDK retains v0.25 daemon compatibility and targets the v0.26 daemon line. `graph.logical_bytes` is only available from a daemon that supports it and is not hard-limit eligible.
- Distribution remains Git tag/GitHub source release only; neither package is published to crates.io.

## [v0.25.0] - 2026-11-24

### Added

- Regenerated Rust protobuf/gRPC bindings from `mycel-api v0.25.0`, including the repository-only deployment backup contract.
- Added deployment-wide backup helper methods (`start_backup`, `get_backup_operation`, `list_backup_operations`, `list_backup_sets`, `get_backup_set`, `validate_backup_set`, `delete_backup_set`, `plan_restore`, `start_restore`, `get_restore_operation`, `list_restore_operations`, and `cancel_restore_operation`).

### Removed

- Removed daemon-local backup helpers (`trigger_backup`, `get_backup_status`, `list_backups`, and `delete_backup`). Repository-backed backup sets are now the only public durable backup model.
- Removed cluster-specific backup/restore helper names (`start_cluster_backup`, `get_cluster_backup_status`, `list_cluster_backup_operations`, `list_cluster_backup_sets`, `validate_cluster_backup_set`, `plan_cluster_restore`, and related restore helpers) in favor of deployment-wide v0.25 names.

### Compatibility

- Requires the coordinated Mycel API and daemon v0.25.0 backup contract. v0.25 clients and daemons should be updated together; v0.24 local backup helpers and cluster-specific helper names are source-incompatible with this line.

## [v0.24.0] - 2026-11-23

### Added

- Added AdminClient usage-accounting helper methods and regenerated Rust admin usage bindings for read-only space/domain usage snapshots, batch/list responses, accounting health, and hard usage limit CRUD through `AdminUsageAdmissionService`.
- Added stable usage-admission error helpers for `mycel.usage` `google.rpc.ErrorInfo` reasons (`usage_limit_exceeded`, `usage_write_gate_blocked`).
- Regenerated Rust common access bindings for usage-accounting capability enum values.
- Added an AdminClient helper and regenerated Rust admin backup bindings for backup/restore observability snapshots, metric rows, and alert conditions.
- Regenerated Rust admin cluster protobuf/gRPC bindings for restored-cluster derived subsystem readiness fields.
- Added AdminClient helper methods and regenerated Rust protobuf/gRPC bindings for repository retention planning/apply RPCs and plan/action evidence messages.
- Regenerated Rust protobuf/gRPC bindings for per-node restore progress evidence used by Kubernetes restore controller/helper status.
- Regenerated Rust protobuf/gRPC bindings for the Phase 7 restore execution contract additions, including target node mappings, staging location, clean-target/source-fencing preconditions, and restore progress messages.
- Regenerated Rust protobuf/gRPC bindings for the repository-backed backup/restore contract foundation, including backup repository CRUD/validation, backup-set catalog, and restore planning/operation messages.
- Regenerated backup-set validation, compatibility, capacity, and manifest summary fields for daemon Phase 4 restore-readiness validators.
- Added AdminClient helper methods and compile coverage for the new backup repository, backup-set catalog, and restore operation contract types.
- Added `is_cluster_quiesced`, `is_transaction_aborted_by_quiesce`, and `backup_quiesce_reason` helpers for stable `mycel.backup` quiesce ErrorInfo handling.

### Changed

- Bumped both Cargo package versions to `0.24.0` and pinned the API submodule to `mycel-api v0.24.0` for the source release tag.

### Compatibility

- Requires the coordinated Mycel API and daemon v0.24.0 contract for production backup/restore, backup observability, restored-derived readiness, usage accounting, and hard usage admission helpers. v0.24 clients and daemons should be updated together.
- Distribution remains Git tag/GitHub source release only; neither package is published to crates.io.

### Validation

- `cargo fmt --check`, `cargo test -p mycel-sdk`, `git diff --check`, and pull-request CI passed for the merged v0.24 SDK contract.

## [v0.23.1] - 2026-11-18

### Added

- Added `is_auth_session_invalid` and `auth_session_invalid_reason` helpers for long-running services to identify stale delegated/auth sessions and evict cached clients.

### Changed

- Bumped both Cargo package versions to `0.23.1` for the source release tag.

### Compatibility

- SDK patch release. The public protobuf/API contract and generated v0.23 bindings are unchanged from `v0.23.0`.
- The new helpers recognize stable `mycel.auth` `google.rpc.ErrorInfo` reasons emitted by `mycel v0.23.1` and later for stale delegated/auth sessions.
- Distribution remains Git tag/GitHub source release only; neither package is published to crates.io.

## [v0.23.0] - 2026-11-17

### Added

- Regenerated Rust protobuf/gRPC bindings from `mycel-api v0.23.0`, including semantic projection consistency policies and per-channel search freshness diagnostics.

### Changed

- Aligned both Cargo package versions and the pinned API submodule with the coordinated MycelDB v0.23.0 release train.

### Compatibility

- Requires the coordinated Mycel API and daemon v0.23.0 contract for semantic consistency behavior. v0.23 clients and daemons must be updated together; no legacy semantic-search compatibility bridge is provided.
- Distribution remains Git tag/GitHub source release only; neither package is published to crates.io.

## [v0.22.0] - 2026-11-09

### Added

- Regenerated Rust protobuf/gRPC bindings from `mycel-api v0.22.0`, including graph automation reconciliation and revision-fence contracts.
- Added the shared SDK/API/daemon compatibility matrix and semantic-trigger enum migration guidance.
- Added versioned machine-readable compatibility metadata for deployment gates and Console certification.
- Added typed and legacy semantic-trigger wire fixtures plus an opt-in, read-only daemon compatibility test.

### Compatibility

- `mycel-rust-sdk v0.22.0` is the approved immutable v0.22 Rust/Console target. SDK v0.21.x remains available for the v0.21 API/daemon line.

## [v0.21.1] - 2026-10-30

### Added

- Added typed direct-semantic search and hard-eligibility filter helpers over the existing v0.21 contract, preserving opaque continuation tokens, coordinated authentication refresh, and daemon-owned diagnostics.

### Changed

- Aligned both Rust package versions with the v0.21.1 source release. The pinned v0.21.0 API contract is unchanged.

### Compatibility

- Requires Mycel API/daemon v0.21.0 or later for direct-semantic pagination and filter support. This additive SDK release introduces no protobuf, wire, or API-submodule change.
- Distribution remains Git tag/GitHub source release only; neither package is published to crates.io.

## [v0.21.0] - 2026-10-27

### Added

- Added shared Admin/data authentication composition and a guarded authenticated-call boundary that coordinates proactive refresh and one exact expired-token retry across rotating refresh-token generations.
- Regenerated Rust bindings for channel-owned Search queries; deprecated top-level `SearchRequest::query` is removed and callers must populate `lexical.query` and/or `semantic.query`.
- Regenerated Rust bindings for the enum-only `SemanticTriggerPolicy.events` contract; the legacy string representation and transitional `event_types` field are removed. This is intentionally source- and wire-incompatible with earlier unreleased bindings.
- Regenerated Rust bindings for direct semantic pagination, hard-eligibility filters, safe result provenance, and Admin semantic reliability/rebuild diagnostics.
- Regenerated the intervening merged search contract with channel-specific lexical and semantic query overrides.
- Regenerated procedure-inference attempt polling, typed automation-run, procedure control-barrier, and procedure/binding Intelligence Access bindings from the matching pinned API submodule.
- Regenerated daemon-owned semantic provider-budget policy, capability, status, retained-scope, immutable attempt-event, usage, denial, and pagination bindings from `mycel-api` merge commit `e4027b26bcabc546170563434357da63867ad80f`.
- Regenerated vector-store UUID identity, normalized key/display-name uniqueness documentation, and structured catalog-conflict bindings.

### Changed

- Aligned both Rust package versions and the API submodule with the coordinated MycelDB v0.21.0 release train.

### Compatibility

- Best used with Mycel daemon/API v0.21.0.
- Generated additions require a daemon advertising the corresponding semantic reliability capability when applications depend on the new RPCs.
- Additive protobuf fields, including procedure-inference, control, and semantic provider-budget fields, add members to generated Rust structs. Exhaustive struct literals must initialize the new members or use `..Default::default()`; protobuf wire compatibility is preserved.
- The new semantic provider-budget maintenance RPCs are additive generated client methods. Applications may configure and inspect budgets, but scope creation and provider-attempt reservation remain daemon-owned.
- Removing generated `SearchRequest::query` is intentionally source-incompatible. Search callers must migrate to `LexicalSearchOptions::query` and/or `SemanticSearchOptions::query`.
- `LexicalSearchOptions` no longer implements `Copy` because its channel-specific query is an `Option<String>`; callers must borrow or clone it where they previously relied on implicit copying.

## [v0.20.1] - 2026-10-20

### Fixed

- Regenerated committed Rust protobuf/gRPC bindings from `mycel-api v0.20.1` so session, structured-query, and domain-export comments describe read-only operations as repeatable reads pinned to `base_revision`.

### Changed

- Aligned both Cargo package versions and the API submodule with the immutable `mycel-api v0.20.1` correction.
- Removed crates.io/docs.rs badges, marked both Cargo packages `publish = false`, and clarified Git tag/GitHub source-only distribution.

### Compatibility

- Documentation-only generated-binding correction. Rust APIs and protobuf wire behavior are unchanged from v0.20.0; use with Mycel daemon/API v0.20.1 or later in the v0.20 line for the corrected public contract documentation.
- Distribution remains Git tag/GitHub source release only; neither package is published to crates.io.

## [v0.20.0] - 2026-10-19

### Added

- Regenerated Rust bindings from `mycel-api v0.20.0` for durable graph transaction commit idempotency and graph idempotency diagnostics.
- Added explicit idempotent transaction helpers and an opt-in bounded retry policy for ambiguous commit outcomes.

### Changed

- Aligned both Rust package versions and the API submodule with the coordinated MycelDB v0.20.0 release train.
- Renamed the low-level Cargo package to `myceldb-proto` because the `mycel` crates.io name belongs to an unrelated project; its Rust library/import name remains `mycel` for source compatibility.

### Compatibility

- Best used with Mycel daemon/API v0.20.0. Existing non-idempotent transaction methods remain supported, and retries remain opt-in.

## [v0.19.0] - 2026-10-09

### Added

- Regenerated Rust `prost`/`tonic` bindings for `mycel-api` v0.19.0 after the legacy admin space grant RPC was removed.

### Changed

- Aligned Cargo package versions with the coordinated MycelDB v0.19.0 release train.

### Compatibility

- Best used with Mycel daemon/API v0.19.0 for matching identity scoped space access semantics.

## [v0.18.0] - 2026-10-07

### Added

- Regenerated Rust `prost`/`tonic` bindings for `mycel-api` v0.18.0, including asynchronous cluster backup operation contracts, lifecycle states, cancellation flow, retry hints, and readiness blockers.
- Added `AdminClient` helper methods for async cluster backup start, status, cancellation, listing, and backup-set validation.

### Changed

- Aligned Cargo package versions with the coordinated MycelDB v0.18.0 release train.
- Updated backup helper documentation to steer cluster backup callers toward the asynchronous operation API.

### Compatibility

- Best used with Mycel daemon/API v0.18.0 for matching async cluster backup operation semantics.

## [v0.17.0] - 2026-09-30

### Added

- Regenerated Rust `prost`/`tonic` bindings for `mycel-api` v0.17.0, including client space export job APIs, admin Raft snapshot APIs, and graph checkpoint/index status fields.

### Changed

- Aligned Cargo package versions with the coordinated MycelDB v0.17.0 release train.

## [v0.16.0] - 2026-09-24

### Added

- Regenerated Rust `prost`/`tonic` bindings for `mycel-api` v0.16.0, including graph reference replacement messages and results.

### Changed

- Aligned Cargo package versions with the coordinated MycelDB v0.16.0 release train.

## [v0.15.0] - 2026-09-18

### Added

- Regenerated Rust `prost`/`tonic` bindings for `mycel-api` v0.15.0, including dimensioned cluster readiness fields.

### Changed

- Aligned Cargo package versions with the coordinated MycelDB v0.15.0 release train.

## [v0.12.0] - 2026-09-09

### Added

- Regenerated Rust `prost`/`tonic` bindings for hybrid search API additions, including weighted fusion options, metadata filters, and source diagnostics.

## [v0.11.0] - 2026-09-07

### Added

- Regenerated Rust `prost`/`tonic` bindings for the lexical search APIs and exposed thin `Client.search` and `AdminClient.lexical_maintenance` service clients.

## [v0.9.0] - 2026-08-31

### Added

- First public-release baseline for the MycelDB Rust SDK.
- Open-source project documentation: contributing guide, security policy, code of conduct, changelog, pull request template, issue templates, and README badges.
- README environment configuration table with variable defaults and descriptions.
- Committed Rust `prost`/`tonic` generated bindings under `crates/mycel/gen/rust/` so normal Cargo builds do not require an external `mycel-api` checkout.

### Changed

- Renamed the low-level generated bindings crate from `mycel-proto` to `mycel`.
- Documented generated-binding policy, SDK compatibility expectations, and Rust validation checks.

## Release notes policy

For each release, add a dated section such as:

```md
## [v0.9.0] - YYYY-MM-DD

### Added
### Changed
### Deprecated
### Removed
### Fixed
### Security
```

Include compatibility notes for exported Rust SDK helpers, authentication behavior, timeout/retry behavior, TLS behavior, generated API bindings, and any required matching `mycel-api` tag or commit.
