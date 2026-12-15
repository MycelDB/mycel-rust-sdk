pub mod admin;
pub mod auth;
pub mod catalog;
pub mod client;
pub mod config;
pub mod embedding;
pub mod error;
pub mod index;
pub mod inference;
pub mod operation;
pub mod phase3;
mod phase3_admin;
pub mod query;
pub mod retrieval;
pub mod retrieval_maintenance;
pub mod retrieval_storage;
pub mod revision;
pub mod search_profile;
pub mod semantic;
mod transport;

pub use auth::TokenSource;
pub use config::{Config, DEFAULT_ADDR};
pub use error::{
    auth_session_invalid_reason, backup_quiesce_reason, classify_error, classify_status,
    is_auth_session_invalid, is_cluster_quiesced, is_transaction_aborted_by_quiesce,
    is_usage_limit_exceeded, is_usage_write_gate_blocked, structured_error, usage_admission_reason,
    ClassifiedError, Error, ErrorKind, ErrorSeverity, Result, StructuredDomainRevision,
    StructuredError, StructuredInferenceErrorDetail, StructuredLimitErrorDetail,
    StructuredRetrievalErrorDetail, StructuredStorageCompatibilityErrorDetail,
    AUTH_ERROR_INFO_DOMAIN, AUTH_REASON_AUTH_SESSION_EXPIRED, AUTH_REASON_AUTH_SESSION_INVALID,
    AUTH_REASON_AUTH_SESSION_REVOKED, AUTH_REASON_REFRESH_SESSION_INVALID,
    BACKUP_ERROR_INFO_DOMAIN, BACKUP_REASON_CLUSTER_QUIESCED,
    BACKUP_REASON_TRANSACTION_ABORTED_BY_QUIESCE, USAGE_ERROR_INFO_DOMAIN,
    USAGE_REASON_LIMIT_EXCEEDED, USAGE_REASON_WRITE_GATE_BLOCKED,
};
pub use mycel as proto;

pub use admin::AdminClient;
pub use catalog::{EmbeddingTypeLifecycle, OpaqueEtag};
pub use client::session::{
    is_ambiguous_commit_error, CommitTransactionOptions, IdempotentCommitBackoff,
    IdempotentCommitRetryPolicy, IdempotentCommitRetryPredicate, IdempotentTransaction,
};
pub use client::Client;
pub use embedding::{
    abort_request as abort_embedding_set_request, canonical_batch_digest, canonical_set_digest,
    decode_float32_le, delete_request as delete_embedding_set_request, encode_float32_le,
    encode_float64_le, finalize_request as finalize_embedding_set_request, is_obsolete_publication,
    is_source_precondition_failed, prepare_upload_batches, publish_derived_request,
    publish_request as publish_embedding_set_request, DerivedInvalidationStream,
    DerivedSourceSnapshotHandle, EmbeddingExportStream, EmbeddingSetHandle, EmbeddingUploadBatch,
    MAXIMUM_EMBEDDING_DIMENSIONS,
};
pub use index::{
    lexical_and, lexical_field, lexical_index_membership, lexical_keyword, lexical_not, lexical_or,
    lexical_phrase, lexical_term, validate_lexical_expression, HnswConstructionOptions,
    LexicalDocumentProjectionOptions, LexicalFieldConfigurationOptions, LexicalFieldRankingOptions,
    LexicalIndexConfigurationOptions, LexicalRankingKind, LexicalRankingOptions,
};
pub use inference::{
    inference_attempt_is_terminal, InferenceAttemptWatchCursor, OpaqueInferenceAttemptCursorToken,
    OpaqueInferenceAuthorizationRevision,
};
pub use operation::{
    new_operation_id, operation_intent_revision, operation_is_terminal, OperationWatchCursor,
};
pub use phase3::{
    plan_schema_request, validate_schema_request, EffectiveCapabilities, ResourceLifecycle,
    SchemaPlanHandle,
};
pub use retrieval::{
    lexical_access_paths, lexical_evidence, lexical_explain_request, lexical_request,
    lexical_retrieval_reason, natural_language_request, typed_vector_request,
    CoverageBudgetOptions, LexicalPopulationOptions, LexicalRetrievalOptions, RetrievalPager,
    RetrievalPolicyOptions, VectorPopulationOptions, VectorRetrievalOptions,
    LEXICAL_REASON_AUTHORIZATION_CHANGED, LEXICAL_REASON_CATCHUP_BYTE_LIMIT_EXCEEDED,
    LEXICAL_REASON_CATCHUP_DOCUMENT_LIMIT_EXCEEDED, LEXICAL_REASON_COVERAGE_MEMORY_LIMIT_EXCEEDED,
    LEXICAL_REASON_CURSOR_EXPIRED, LEXICAL_REASON_FALLBACK_DOCUMENT_LIMIT_EXCEEDED,
    LEXICAL_REASON_FALLBACK_POPULATION_LIMIT_EXCEEDED, LEXICAL_REASON_INDEX_COVERAGE_UNAVAILABLE,
    LEXICAL_REASON_INDEX_NOT_READY, LEXICAL_REASON_INDEX_VERSION_INCOMPATIBLE,
    LEXICAL_REASON_INDEX_WAIT_TIMEOUT, LEXICAL_REASON_MISSING_DERIVED_DATA,
    LEXICAL_REASON_PENDING_REVISION_SPAN_LIMIT_EXCEEDED,
    LEXICAL_REASON_QUERY_RESOURCE_LIMIT_EXCEEDED, LEXICAL_REASON_SECURITY_POPULATION_UNSUPPORTED,
    LEXICAL_REASON_SNAPSHOT_EXPIRED, MAXIMUM_RETRIEVAL_PAGE_SIZE,
};
pub use retrieval_maintenance::RetrievalMaintenanceWatchOptions;
pub use retrieval_storage::{RetrievalStorageApplyOptions, RetrievalStorageWatchOptions};
pub use revision::{
    exact_read_context, latest_read_context, minimum_read_context, read_only_transaction_context,
    DomainRevision, OpaqueAuthorizationRevision,
};
pub use search_profile::{
    composed_retrieval_request, explain_search_profile_request, search_profile_gql_clause,
    search_profile_parameter, search_profile_request, search_profile_text_parameter,
    search_profile_vector_bytes_parameter, search_profile_vector_parameter,
    ComposedRetrievalOptions, RetrievalExecutionLimitOptions, SearchProfileExecutionOptions,
    SearchProfilePager, MAXIMUM_PROFILE_EXECUTION_TIME, MAXIMUM_PROFILE_OUTPUT_ROWS,
    MAXIMUM_PROFILE_RETRIEVAL_PATHS, MAXIMUM_PROFILE_TRAVERSAL_DEPTH,
};

pub async fn dial(cfg: Config) -> Result<Client> {
    Client::dial(cfg).await
}

pub async fn dial_admin(cfg: Config) -> Result<AdminClient> {
    AdminClient::dial(cfg).await
}
