# Mycel Rust SDK

[![CI](https://github.com/MycelDB/mycel-rust-sdk/actions/workflows/ci.yml/badge.svg?branch=develop)](https://github.com/MycelDB/mycel-rust-sdk/actions/workflows/ci.yml)
[![License](https://img.shields.io/github/license/MycelDB/mycel-rust-sdk)](LICENSE)

Rust connector for MycelDB daemon APIs.

This SDK mirrors the Go SDK shape:

- daemon dial helpers
- plaintext/TLS/mTLS transport config
- user login, refresh, and logout helpers
- operator/admin login, refresh, and logout helpers
- automatic access-token refresh for SDK convenience methods, with one retry on expired-token `Unauthenticated`
- bearer-token metadata injection
- generated Admin and Client service clients from the language-independent `mycel-api` protobuf contracts, including lexical Search and admin lexical maintenance clients
- call timeout helpers
- session/transaction helpers
- thin graph/query convenience methods
- structured query builders and explain helpers for common indexed/text/semantic/path/aggregate shapes
- graph-change watch helpers
- authoritative embedding-set and derived-data helpers with exact Float32 bytes, replay-safe bounded uploads, validated export streams, opaque publication/source evidence, and repeated-token/cursor rejection
- exact vector retrieval helpers with independent policies and caller-lowered budgets, managed natural-language query embeddings, opaque request-preserving pagination, typed structured failures, and index/retrieval-maintenance operation helpers
- Admin repository-backed deployment backup helpers for repository catalog, backup operations, backup-set validation/deletion, retention, observability, and restore planning/operations
- Admin usage-accounting helpers for read-only space/domain usage snapshots, accounting health, hard usage limit CRUD, and stable usage-admission error reasons

## Compatibility

Use a daemon line listed as supported for the SDK version below. A successful gRPC connection or health check does not prove that an RPC's protobuf wire contract is compatible.

| Rust SDK line | Generated API line | Supported daemon line | Notes |
| --- | --- | --- | --- |
| `v0.20.x` | `v0.20` | `v0.20.x` | Do not use for Mycel v0.21 semantic Admin RPCs. Its string-valued semantic trigger field is wire-incompatible with the v0.21 enum field. |
| `v0.21.x` | `v0.21` | `v0.21.x` | Required for channel-owned Search queries and enum-only semantic trigger events. Older daemon lines are not certified. |
| `v0.22.x` | `v0.22` | `v0.22.x` | Required for graph automation reconciliation and revision-fenced graph-write bindings. |
| `v0.23.x` | `v0.23` | `v0.23.x` | Required for semantic projection consistency policies and per-channel freshness diagnostics. |
| `v0.24.x` | `v0.24` | `v0.24.x` | Required for production backup/restore operations, backup observability, restored-derived readiness, usage accounting, and usage admission helpers. |
| `v0.25.x` | `v0.25` | `v0.25.x` | Repository-backed backup sets are the only public backup model; local backup helpers and cluster-specific backup helper names were removed. |
| `v0.26.x` | `v0.26` | `v0.25.x`, `v0.26.x` | The wire contract is unchanged. The existing usage helpers can read `graph.logical_bytes` from a daemon that supports the metric. |

Machine-readable compatibility metadata is published at [`.release/mycel-compatibility.json`](.release/mycel-compatibility.json). Deployment tooling must fail closed for missing or unknown metadata/schema versions, unknown daemon lines, or contradictory compatibility declarations.

### Migrating semantic trigger events to v0.21

Mycel API v0.21 replaced free-form trigger strings with `SemanticTriggerEventType`. Prost stores repeated enum fields as `Vec<i32>`, so callers must cast generated enum variants rather than placing strings into field 1:

```rust
use mycel_sdk::proto::admin::v1::{
    SemanticTriggerEventType,
    SemanticTriggerPolicy,
};

let trigger = SemanticTriggerPolicy {
    events: vec![
        SemanticTriggerEventType::NodeCreated as i32,
        SemanticTriggerEventType::NodeUpdated as i32,
        SemanticTriggerEventType::EdgeCreated as i32,
        SemanticTriggerEventType::EdgeDeleted as i32,
    ],
    labels: vec!["Note".to_string()],
    debounce: "30s".to_string(),
};
```

Supported explicit variants are:

- `SemanticTriggerEventType::Changed`
- `SemanticTriggerEventType::NodeCreated`
- `SemanticTriggerEventType::NodeUpdated`
- `SemanticTriggerEventType::NodeDeleted`
- `SemanticTriggerEventType::EdgeChanged`
- `SemanticTriggerEventType::EdgeCreated`
- `SemanticTriggerEventType::EdgeUpdated`
- `SemanticTriggerEventType::EdgeDeleted`

`SemanticTriggerEventType::Unspecified` and unknown numeric values are invalid. An empty event vector asks the daemon to apply its documented `Changed` default.

### Read-only daemon compatibility check

The focused daemon test validates an in-memory typed v0.21 rule against an existing authorized space/domain and verifies that the wire-equivalent legacy value `110` is rejected. It performs no semantic-rule mutation:

```sh
MYCEL_V021_COMPAT_SPACE_ID=<space-uuid> \
MYCEL_V021_COMPAT_DOMAIN_ID=<domain-uuid> \
MYCELD_GRPC_ADDR=127.0.0.1:9091 \
MYCEL_ACCESS_TOKEN=<operator-token> \
cargo test -p mycel-sdk v021_semantic_trigger_compatibility_against_daemon -- --nocapture
```

The space/domain must already exist in a disposable or approved test environment, and the supplied operator must have semantic-management authority for that scope. Do not run this check against shared staging unless separately approved.

## Distribution

Releases are distributed as Git tags and GitHub source archives. Neither
`mycel-sdk` nor `myceldb-proto` is published to crates.io. Both package
manifests set `publish = false`; any future registry distribution requires an
explicit policy and release change. Consumers should pin the Git tag or use a
checked-out path dependency; Mycel Console uses the latter. For example:

```toml
mycel-sdk = { git = "https://github.com/MycelDB/mycel-rust-sdk.git", tag = "v0.26.0" }
```

## Crates

- `myceldb-proto`: committed `prost`/`tonic` protobuf and gRPC clients generated from the language-independent `mycel-api` protobuf contracts. Its library/import name remains `mycel`.
- `mycel-sdk`: ergonomic client wrapper around the generated clients.

## Protobuf generation

Generated Rust protobuf/gRPC bindings are committed under `crates/mycel/gen/rust/` so tagged crate releases are self-contained. Normal `cargo build` and `cargo test` use the committed generated files and do not require a `mycel-api` checkout.

The current development line is aligned with `mycel-api` `v0.26.0`.

To regenerate bindings, use a matching `mycel-api` checkout and run:

```sh
MYCEL_API_ROOT=/path/to/mycel-api make generate
```

If `MYCEL_API_ROOT` is not set, generation reads the first available API checkout in this order:

1. `third_party/mycel-api` submodule, pinned to the matching `mycel-api` release or branch
2. sibling `../mycel-api` checkout for local workspace development

Generated files in `crates/mycel/gen/rust/` should be committed when API contracts change.

## Vector retrieval and index maintenance

Retrieval builders validate little-endian Float32 vectors, support `EXACT`,
`APPROXIMATE`, and `AUTO` accuracy, preserve requested versus achieved accuracy
evidence and independent freshness/coverage/partial-result choices, reject
budgets above the accepted hard ceilings, and expose no client fingerprint
channel. `RetrievalPager` sends query text or
typed-vector bytes only on the first request and uses the opaque continuation
for later pages:

```rust
let request = mycel_sdk::natural_language_request(
    mycel_sdk::VectorRetrievalOptions {
        scope: mycel_sdk::proto::common::v1::ResourceScope {
            space_id: space_id.clone(),
            domain_id: domain_id.clone(),
        },
        population: mycel_sdk::VectorPopulationOptions {
            embedding_definition_version_ids: vec![definition_version_id.clone()],
            ..Default::default()
        },
        limit: 100,
        page_size: 25,
        retrieval_request_id: request_id,
        read_context: None,
        minimum_score: None,
        policy: Default::default(),
    },
    query_text,
    definition_version_id,
    profile_version_id,
)?;
let mut pager = mycel_sdk::RetrievalPager::new(request)?;
while !pager.done() {
    let page = pager.next(&mut client).await?;
    let _ = page.results;
}
```

Phase 10 adds immutable Search Profile lifecycle, execution, explanation,
composed retrieval, and GQL-clause helpers. Runtime parameter values remain
execution-only and are removed before profile continuation calls:

```rust
let mut parameters = std::collections::HashMap::new();
parameters.insert("query".into(), mycel_sdk::search_profile_text_parameter(query_text));
let limits = mycel_sdk::RetrievalExecutionLimitOptions {
    maximum_candidates_examined: Some(10_000),
    ..Default::default()
}.to_proto()?;
let request = mycel_sdk::search_profile_request(mycel_sdk::SearchProfileExecutionOptions {
    scope: mycel_sdk::proto::common::v1::ResourceScope {
        space_id: space_id.clone(), domain_id: domain_id.clone(),
    },
    search_profile_id: profile_id,
    search_profile_version_id: profile_version_id, // empty pins active
    parameters,
    retrieval_request_id: request_id,
    page_size: 25,
    execution_limits: Some(limits),
    ..Default::default()
})?;
let mut pager = mycel_sdk::SearchProfilePager::new(request)?;
while !pager.done() {
    let page = pager.next(&mut client).await?;
    let _ = page.results;
}
```

`composed_retrieval_request` validates exact/AUTO production policy, bounded
paths and limits, finite positive fusion weights, and defaults weighted RRF to
`k=60`. `search_profile_gql_clause` separates structural identities from typed
runtime parameters. `AdminClient.search_profiles`, list-all helpers, and
`validate_and_activate_search_profile_version` preserve ETag and validation-plan
evidence across immutable lifecycle operations.

Phase 11 adds `AdminClient` helpers for read-only retrieval-storage inspection,
digest-bound planning, explicit confirmation-gated apply, list/get/watch/cancel,
and typed storage-compatibility error evidence. `RetrievalStorageApplyOptions`
requires idempotency and any backup or non-regenerable-data acknowledgement
specified by the daemon plan; the SDK never constructs plan digests or
confirmation tokens.

Phase 7 added lexical configuration builders. They validate stable
projection/field identities, analyzer-version bindings, BM25/BM25F settings,
and structured TERM/AND/OR/NOT/PHRASE/FIELD/KEYWORD expressions. Phase 8
generated bindings now include the typed lexical retrieval branch and lexical
coverage-budget fields; high-level lexical execute helpers remain intentionally
deferred until the daemon serving path is qualified:

```rust
let membership = mycel_sdk::lexical_index_membership(vec![
    mycel_sdk::LexicalDocumentProjectionOptions {
        projection_id,
        entity_kind: mycel_sdk::proto::common::v1::EntityKind::Node,
        fields: vec![mycel_sdk::LexicalFieldConfigurationOptions {
            lexical_field_id: field_id,
            source_field_id,
            index_analyzer_version_id: analyzer_version_id.clone(),
            search_analyzer_version_id: analyzer_version_id,
            emit_positions: true,
            emit_offsets: false,
        }],
    },
])?;
let configuration = mycel_sdk::LexicalIndexConfigurationOptions {
    default_ranking: mycel_sdk::LexicalRankingOptions {
        algorithm: mycel_sdk::LexicalRankingKind::Bm25,
        ..Default::default()
    },
}.to_proto()?;
let term = mycel_sdk::lexical_term("graph memory")?;
let _ = (membership, configuration, term);
```

`AdminClient` includes generated index and retrieval-maintenance clients,
list-all pagination, server-etag lifecycle helpers, inspect/validate/rebuild/
compaction/managed-generation/backfill/reconciliation helpers, retry/get,
reconnectable maintenance watching, and cancellation. `structured_error` preserves unknown reasons,
retry disposition, and typed retrieval, limit and inference details without
parsing human-readable messages. Revision and limit evidence remains
string-safe for JSON and JavaScript consumers.

## Validate

```sh
make ci
```

This runs `cargo fmt --check`, `cargo test`, and `cargo build`.

## Usage

```rust
use mycel_sdk::{dial, Config};

#[tokio::main]
async fn main() -> mycel_sdk::Result<()> {
    let mut client = dial(Config {
        addr: "127.0.0.1:9091".into(),
        username: "alice".into(),
        password: "secret".into(),
        ..Default::default()
    }).await?;

    let me = client.who_am_i().await?;
    println!("{}", me.username);

    Ok(())
}
```

Admin APIs use `dial_admin`:

```rust
let mut admin = mycel_sdk::dial_admin(mycel_sdk::Config {
    addr: "127.0.0.1:9091".into(),
    username: "operator".into(),
    password: "secret".into(),
    ..Default::default()
}).await?;
```

`dial` and `dial_admin` store access-token expiry and refresh tokens returned by login. SDK convenience methods refresh near-expiry tokens automatically. If a protected convenience call fails with `Unauthenticated` because the access token is expired, the SDK refreshes once and retries once. You can also call `refresh`, `logout`, or `get_my_access` directly on client or admin SDK handles. Raw generated service clients exposed on `client.*` and `admin.*` still receive bearer-token metadata, but callers using them directly should call refresh helpers themselves.

Long-running services that cache delegated user clients should evict and re-mint the cached client when `mycel_sdk::is_auth_session_invalid(&err)` returns true. The predicate recognizes Mycel auth-session `ErrorInfo` reasons such as `auth_session_revoked`, `auth_session_expired`, `auth_session_invalid`, and `refresh_session_invalid`; it does not classify true authorization failures (`PermissionDenied`) or missing graph resources.

Transaction operation IDs can be generated client-side and passed when beginning a transaction. They are correlation metadata only, not idempotency keys:

```rust
let operation_id = mycel_sdk::new_operation_id();
let tx = client
    .begin_read_write_transaction_with_operation_id(session_id, operation_id.clone())
    .await?;
// Perform graph writes against tx.transaction_id.
let commit = client.commit_transaction_result(tx.transaction_id).await?;
let _ = commit.operation_id; // matches operation_id
```

For an ambiguous read-write commit outcome, persist a durable idempotency key
before the first attempt and keep the exact key, space, domain, and canonical
mutation for every retry:

```rust
let tx = client
    .begin_idempotent_read_write_transaction(
        session_id,
        space_id,
        domain_id,
        "import-batch-2026-10-19-0001",
    )
    .await?;
// Stage graph writes against tx.transaction.transaction_id.
let result = client
    .commit_idempotent_transaction_with_retry(
        &tx,
        mycel_sdk::IdempotentCommitRetryPolicy {
            max_attempts: 3,
            ..Default::default()
        },
    )
    .await?;
if result.idempotent_replay {
    // result.commit is the original durable commit, not a new commit.
}
```

The retry helper is opt-in and bounded. By default it retries only ambiguous
transport, `Unavailable`, `DeadlineExceeded`, `Unknown`, or `Internal` errors;
key conflicts, capacity failures, and validation errors return immediately.
Keys are scoped to the authenticated principal, space, and domain and limited
to 128 UTF-8 bytes. Persist and honor the returned
`TransactionCommit.idempotency_expire_time`, which is the authoritative
retention boundary; retrying after that time may create a new commit. Stable
caller-assigned node or edge IDs are usually enough for retrying one idempotent
upsert; use transaction-level idempotency for grouped writes or non-upsert
mutations. `operation_id` remains correlation metadata and is not an
idempotency key.

Common structured query shapes can be built without hand-assembling every protobuf field:

```rust
let query = mycel_sdk::query::indexed_node_lookup_query(
    "n",
    "Note",
    "title",
    mycel_sdk::query::string_value("Roadmap"),
    "note",
);
let diagnostics = client.explain_query(tx_id.clone(), query.clone()).await?;
let result = client.execute_query(tx_id, query, 50).await?;
let _ = (diagnostics.plan, result.result);
```

Other builders include `ordered_node_query`, `text_predicate_query`, `path_query`, `aggregate_count_query`, `aggregate_property_query`, and `Client::explain_gql`.

Ranked lexical and exact-vector retrieval use typed GQL parameters. Query text and `TOP` are values, while index and optional immutable version IDs remain structural:

```rust
use mycel_sdk::{
    client::ExecuteGqlOptions,
    query::{number_value, query_parameter, query_text_parameter, QueryResourceLimitOptions},
};

let limits = QueryResourceLimitOptions {
    maximum_candidates_examined: Some(1_000),
    ..Default::default()
}.into_proto()?;
let response = client.execute_gql_with_options(
    tx_id,
    "MATCH (n:Article) SEARCH n USING LEXICAL INDEX 'articles' QUERY TEXT $query TOP $top AS hit RETURN n, SCORE(hit), RANK(hit), EVIDENCE(hit)",
    ExecuteGqlOptions {
        params: [
            ("query".into(), query_text_parameter("raft recovery")),
            ("top".into(), query_parameter(number_value(25.0))),
        ].into(),
        page_size: 25,
        resource_limits: Some(limits),
        ..Default::default()
    },
).await?;
let _ = response.diagnostics.and_then(|diagnostics| diagnostics.plan_cache_statistics);
```

Use `query_vector_parameter` or `query_vector_bytes_parameter` for canonical typed vectors. `structured_error` exposes stable resource-exhaustion reasons and limit evidence.

Direct semantic search supports typed hard-eligibility filters and opaque continuation tokens from Mycel API/daemon v0.21.0 or later:

```rust
use mycel_sdk::{
    proto::client::v1::SemanticSearchRequest,
    semantic::{string_value, SemanticEligibilityFilterBuilder},
};

let filter = SemanticEligibilityFilterBuilder::new()
    .require_label("Article")
    .equal("status", string_value("published"))
    .missing("deleted_at")
    .build();
let mut request = SemanticSearchRequest {
    space_id,
    domain_id,
    query: "raft recovery".into(),
    limit: 25,
    filter: Some(filter),
    ..Default::default()
};
let page = client.semantic_search(request.clone()).await?;
if !page.next_page_token.is_empty() {
    request.page_token = Some(page.next_page_token);
    let next_page = client.semantic_search(request).await?;
    let _ = next_page;
}
```

Continuation tokens are request- and visibility-bound. Keep them opaque, preserve every result-affecting request field, and surface stale or mismatched-token errors instead of silently restarting pagination. `semantic::null_value()` represents explicit protobuf null; use the `missing` predicate for an absent key.

Graph changes can be watched with `GraphChangeService.WatchGraphChanges` through the SDK helper. Persist the last processed `event.revision` and use it as `after_revision` when reconnecting:

```rust
let mut last_revision: i64 = load_checkpoint();
let mut stream = client
    .watch_graph_changes(mycel::client::v1::WatchGraphChangesRequest {
        space_id,
        domain_id,
        after_revision: Some(last_revision),
        include_current: true,
        ..Default::default()
    })
    .await?;
while let Some(msg) = stream.message().await? {
    match msg.message {
        Some(mycel::client::v1::watch_graph_changes_response::Message::Event(event)) => {
            if event.origin.as_ref().map(|origin| origin.operation_id.as_str())
                == Some(operation_id.as_str())
            {
                continue; // optional: ignore a write issued by this workflow
            }
            // Apply event to local cache or derived state.
            last_revision = event.revision;
            save_checkpoint(last_revision);
        }
        Some(mycel::client::v1::watch_graph_changes_response::Message::Gap(_gap)) => {
            // Requested history is unavailable. Rebuild/resync local state,
            // persist a fresh checkpoint, and open a new stream.
            break;
        }
        _ => {}
    }
}
```

Watch helpers refresh/retry only while opening the stream. They do not automatically reconnect or resume if a long-lived stream ends later. Track the last received `event.revision`, reconnect with `after_revision`, and handle `gap` by invalidating or rebuilding local derived state. Dropping the returned stream stops reading; cancel/drop the parent task when stopping early. Global `call_timeout` / `MYCEL_CALL_TIMEOUT` applies to watch streams, so long-lived watchers should usually avoid a short global call timeout.

### Managed catalog and inference helpers

Phase 3 helpers preserve opaque etags, authorization revisions, and reconnectable
attempt-watch cursors. `SchemaPlanHandle::from_plan` builds fenced apply requests,
`EffectiveCapabilities` provides typed UX gating, and `AdminClient::list_all_*`
methods consume replacement catalog/inference pagination without mutating the
original request. Embedding-type lifecycle helpers create, fetch, update,
deprecate, reactivate, retire, delete, and reconcile usage claims through the
SDK authentication-refresh boundary; mutations require an etag derived from the
current server resource. Analyzer helpers cover parent creation, immutable
pipeline versions, activation, deprecation/reactivation, retirement, deletion,
usage pagination, and server-derived etag fencing through the same refresh
boundary. Embedding-definition helpers provide the equivalent parent/version,
activation, deprecation/reactivation, retirement, deletion, and usage lifecycle
while retaining exact type-claim and profile dependency identities. Managed
inference-profile helpers provide parent/version creation, exact server model
contracts, route/privacy/budget dependencies, activation, lifecycle operations,
deletion, and usage pagination. Profile and version mutations derive opaque etag
preconditions only from server resources. Managed budget helpers provide
parent/version creation, activation, exact limit and price-version contracts,
and scoped authoritative usage reads with server-derived etag fencing. Managed
credential-grant and authorization-policy helpers cover create/get/list plus
revocation or expiration, deriving mandatory optimistic preconditions only from
fresh server resources. Managed credential helpers cover metadata reads,
create/rotate, active/disabled/revoked status transitions, and deletion. Rotate,
status, and delete operations derive mandatory optimistic preconditions from the
current server metadata. Create/rotate take a mutable secret buffer and empty the
caller-owned buffer before awaiting the RPC. Replacement inference catalog
helpers cover endpoint, model, capability, and price-definition roots plus
immutable version creation, activation, and retirement. Version mutations
re-read current scoped resources before deriving mandatory etag preconditions.
Model preprocessing,
output, embedding-type evidence, and fingerprints are installed from an exact
server model version rather than accepted from UI clients.

### Authoritative embedding sets

`Client::embedding` and `Client::derived_data` expose the generated Phase 4 services. Prefer `encode_float32_le` (or the explicitly checked `encode_float64_le` convenience), `prepare_upload_batches`, `Client::upload_embedding_batches`, `finalize_embedding_set_request`, and the opaque `EmbeddingSetHandle` / `DerivedSourceSnapshotHandle` request builders. Prepared uploads retain stable batch IDs, SHA-256 content digests, and idempotency keys across retries. `Client::list_all_embedding_sets` and `Client::list_all_derived_data_work` preserve caller requests and reject repeated page tokens; `Client::open_embedding_set_export` validates stream order and canonical chunk digests. Opaque revision, publication, source-snapshot, page, and cursor evidence is retained for retransmission but has no SDK construction or parsing API.

Admin backup helpers wrap the repository-backed `mycel.admin.v1.AdminBackupService`:

```rust
let policy = admin.get_backup_policy().await?;
let backup = admin.start_backup(mycel::admin::v1::StartBackupRequest {
    repository_id: "repo-prod".into(),
    reason: "before upgrade".into(),
    archive_format: mycel::admin::v1::BackupArchiveFormat::TarZst as i32,
    capture_provider: mycel::admin::v1::BackupCaptureProvider::FilesystemImmutableCopy as i32,
    quiesce_read_profile: mycel::admin::v1::BackupQuiesceReadProfile::ControlOnly as i32,
    ..Default::default()
}).await?;
let operation = admin.get_backup_operation(backup.operation.unwrap().backup_set_id).await?;
let sets = admin.list_backup_sets("repo-prod", 100, "").await?;
let validation = admin.validate_backup_set("repo-prod", "backup-set-...",).await?;
let observability = admin.get_backup_observability(
    mycel::admin::v1::GetBackupObservabilityRequest {
        repository_id: "repo-prod".into(),
        include_retention_probe: true,
        ..Default::default()
    },
).await?;
let _ = (policy, operation, sets, validation, observability);
```

### Migrating backup helpers to v0.25

`v0.25` removes daemon-local backup helpers and cluster-specific backup helper names. Replace `trigger_backup`, `get_backup_status`, `list_backups`, and `delete_backup` with repository-backed `start_backup`, `get_backup_operation`, `list_backup_sets`, `validate_backup_set`, and `delete_backup_set`. Replace `start_cluster_backup`, `get_cluster_backup_status`, `list_cluster_backup_operations`, `list_cluster_backup_sets`, `validate_cluster_backup_set`, `plan_cluster_restore`, and related restore helpers with their deployment-wide `start_backup`, `get_backup_operation`, `list_backup_operations`, `list_backup_sets`, `validate_backup_set`, `plan_restore`, and restore-operation equivalents.

## Environment config

`Config::from_env()` reads:

| Variable | Default | Description |
| --- | --- | --- |
| `MYCELD_GRPC_ADDR` | `127.0.0.1:9091` | MycelDB daemon gRPC address to dial. |
| `MYCEL_USERNAME` | Empty | Username used for SDK login. |
| `MYCEL_PASSWORD` | Empty | Password used for SDK login. |
| `MYCEL_ACCESS_TOKEN` | Empty | Existing bearer access token to use instead of starting unauthenticated. |
| `MYCEL_ACCESS_TOKEN_EXPIRE_TIME` | `None` | RFC3339 access-token expiry timestamp used to decide when refresh is needed. |
| `MYCEL_REFRESH_TOKEN` | Empty | Refresh token used to renew access tokens. |
| `MYCEL_REFRESH_BEFORE` | `30s` effective default | Duration before access-token expiry when the SDK should proactively refresh; accepts `ms`, `s`, `m`, and `h` suffixes. |
| `MYCEL_CALL_TIMEOUT` | No timeout | Per-RPC timeout when set; accepts `ms`, `s`, `m`, and `h` suffixes. |
| `MYCELD_TLS` | `false` | Enables TLS transport when set to a truthy value. |
| `MYCELD_TLS_CA_FILE` | Empty | Path to a PEM CA bundle used to verify the daemon TLS certificate. |
| `MYCELD_TLS_SERVER_NAME` | Empty | TLS server name override for certificate verification. |
| `MYCELD_TLS_INSECURE_SKIP_VERIFY` | `false` | Parsed from the environment, but currently rejected by Rust SDK transport for safety. |
| `MYCELD_TLS_CLIENT_CERT_FILE` | Empty | Path to the client certificate PEM file for mTLS. |
| `MYCELD_TLS_CLIENT_KEY_FILE` | Empty | Path to the client private key PEM file for mTLS. |
| `MYCEL_CLIENT_NAME` | `mycel-rust-sdk` | Client application name sent in login metadata. |
| `MYCEL_CLIENT_VERSION` | Empty | Client application version sent in login metadata. |
| `MYCEL_CLIENT_PLATFORM` | `rust` | Client platform identifier sent in login metadata. |
| `MYCEL_CLIENT_DEVICE_LABEL` | Empty | Optional device label sent in login metadata. |

## Contributing

See [`CONTRIBUTING.md`](CONTRIBUTING.md) for SDK contribution guidelines, generated binding policy, Rust validation checks, and compatibility expectations. See [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md) for community standards and [`CHANGELOG.md`](CHANGELOG.md) for release notes.

## Security

Please report suspected vulnerabilities privately through GitHub Security Advisories / private vulnerability reporting. See [`SECURITY.md`](SECURITY.md).

## License

Licensed under the Apache License, Version 2.0. See [`LICENSE`](LICENSE).
