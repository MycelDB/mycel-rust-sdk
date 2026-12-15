use std::collections::HashMap;
use std::error::Error as StdError;
use std::io;

use prost::Message;
use prost_types::Any;

use mycel::common::v1::{
    AccuracyPolicy, IndexCoveragePolicy, MycelErrorDetail, RetrievalFallback, RetryDisposition,
    StorageCompatibilityClassification,
};

#[derive(Clone, PartialEq, Message)]
struct RpcStatus {
    #[prost(int32, tag = "1")]
    code: i32,
    #[prost(string, tag = "2")]
    message: String,
    #[prost(message, repeated, tag = "3")]
    details: Vec<Any>,
}

#[derive(Clone, PartialEq, Message)]
struct ErrorInfo {
    #[prost(string, tag = "1")]
    reason: String,
    #[prost(string, tag = "2")]
    domain: String,
    #[prost(map = "string, string", tag = "3")]
    metadata: HashMap<String, String>,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid endpoint {0:?}")]
    InvalidEndpoint(String),

    #[error("TLS insecure skip verify is not supported by the Rust SDK yet")]
    InsecureSkipVerifyUnsupported,

    #[error("TLS client cert and key must be set together")]
    PartialClientCertificate,

    #[error("read {path}: {source}")]
    ReadFile {
        path: String,
        #[source]
        source: std::io::Error,
    },

    #[error("transport error: {0}")]
    Transport(#[from] tonic::transport::Error),

    #[error("gRPC status: {0}")]
    Status(Box<tonic::Status>),

    #[error("{0}")]
    Message(String),
}

impl From<tonic::Status> for Error {
    fn from(status: tonic::Status) -> Self {
        Self::Status(Box::new(status))
    }
}

/// `google.rpc.ErrorInfo` domain used by Mycel daemon authentication and
/// durable auth-session errors.
pub const AUTH_ERROR_INFO_DOMAIN: &str = "mycel.auth";

/// The access token refers to no usable durable auth session.
pub const AUTH_REASON_AUTH_SESSION_INVALID: &str = "auth_session_invalid";
/// The durable auth session or refresh-token family was revoked.
pub const AUTH_REASON_AUTH_SESSION_REVOKED: &str = "auth_session_revoked";
/// The durable auth session exceeded idle or absolute expiry.
pub const AUTH_REASON_AUTH_SESSION_EXPIRED: &str = "auth_session_expired";
/// The presented refresh token/session is malformed, unknown, consumed, or otherwise unusable.
pub const AUTH_REASON_REFRESH_SESSION_INVALID: &str = "refresh_session_invalid";

/// `google.rpc.ErrorInfo` domain used by Mycel daemon backup, restore, and quiesce errors.
pub const BACKUP_ERROR_INFO_DOMAIN: &str = "mycel.backup";

/// The daemon is intentionally rejecting work while backup quiescence is active.
pub const BACKUP_REASON_CLUSTER_QUIESCED: &str = "cluster_quiesced";
/// A transaction finalization was aborted because backup quiescence closed admission first.
pub const BACKUP_REASON_TRANSACTION_ABORTED_BY_QUIESCE: &str = "transaction_aborted_by_quiesce";

/// `google.rpc.ErrorInfo` domain used by Mycel usage hard-limit admission errors.
pub const USAGE_ERROR_INFO_DOMAIN: &str = "mycel.usage";

/// A write would exceed a configured hard usage limit.
pub const USAGE_REASON_LIMIT_EXCEEDED: &str = "usage_limit_exceeded";
/// A configured usage write gate is fail-closed because quota-safe accounting is not ready.
pub const USAGE_REASON_WRITE_GATE_BLOCKED: &str = "usage_write_gate_blocked";

/// Stable error category for SDK and downstream application errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    Validation,
    Connectivity,
    Authentication,
    Authorization,
    NotFound,
    Conflict,
    RateLimited,
    Unavailable,
    Timeout,
    Internal,
    Unknown,
}

impl ErrorKind {
    /// Returns the stable snake_case representation for this error kind.
    pub fn as_str(self) -> &'static str {
        match self {
            ErrorKind::Validation => "validation",
            ErrorKind::Connectivity => "connectivity",
            ErrorKind::Authentication => "authentication",
            ErrorKind::Authorization => "authorization",
            ErrorKind::NotFound => "not_found",
            ErrorKind::Conflict => "conflict",
            ErrorKind::RateLimited => "rate_limited",
            ErrorKind::Unavailable => "unavailable",
            ErrorKind::Timeout => "timeout",
            ErrorKind::Internal => "internal",
            ErrorKind::Unknown => "unknown",
        }
    }

    /// Returns the default presentation severity for this error kind.
    pub fn default_severity(self) -> ErrorSeverity {
        match self {
            ErrorKind::Validation
            | ErrorKind::Authentication
            | ErrorKind::Authorization
            | ErrorKind::NotFound
            | ErrorKind::Conflict
            | ErrorKind::RateLimited => ErrorSeverity::Warning,
            ErrorKind::Connectivity
            | ErrorKind::Unavailable
            | ErrorKind::Timeout
            | ErrorKind::Internal
            | ErrorKind::Unknown => ErrorSeverity::Error,
        }
    }
}

impl std::fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Presentation severity hint for a classified SDK error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorSeverity {
    Info,
    Warning,
    Error,
}

impl ErrorSeverity {
    /// Returns the stable snake_case representation for this severity.
    pub fn as_str(self) -> &'static str {
        match self {
            ErrorSeverity::Info => "info",
            ErrorSeverity::Warning => "warning",
            ErrorSeverity::Error => "error",
        }
    }
}

impl std::fmt::Display for ErrorSeverity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructuredDomainRevision {
    pub consistency_domain_id: String,
    pub revision: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructuredRetrievalErrorDetail {
    pub requested_coverage: IndexCoveragePolicy,
    pub requested_accuracy: AccuracyPolicy,
    pub index_id: String,
    pub index_version_id: String,
    pub requested_revision: Option<StructuredDomainRevision>,
    pub searchable_revision: Option<StructuredDomainRevision>,
    pub durable_revision: Option<StructuredDomainRevision>,
    pub attempted_fallback: RetrievalFallback,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructuredLimitErrorDetail {
    pub limit_name: String,
    pub requested: String,
    pub effective_limit: String,
    pub unit: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructuredInferenceErrorDetail {
    pub inference_profile_version_id: String,
    pub inference_attempt_id: String,
    pub endpoint_version_id: String,
    pub model_version_id: String,
    pub provider_effect_may_have_started: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructuredStorageCompatibilityErrorDetail {
    pub classification: StorageCompatibilityClassification,
    pub plan_id: String,
    pub expected_inventory_digest: Vec<u8>,
    pub observed_inventory_digest: Vec<u8>,
    pub expected_plan_digest: Vec<u8>,
    pub action: String,
    pub requires_domain_quiescence: bool,
    pub requires_verified_backup: bool,
    pub requires_external_data_acknowledgement: bool,
}

/// SDK expected-error shape preserving stable unknown reasons and bounded typed
/// details without parsing human-readable messages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructuredError {
    pub code: tonic::Code,
    pub reason: String,
    pub domain: String,
    pub retry_disposition: RetryDisposition,
    pub metadata: HashMap<String, String>,
    pub revision: Option<StructuredDomainRevision>,
    pub resource_type: String,
    pub resource_id: String,
    pub retrieval: Option<StructuredRetrievalErrorDetail>,
    pub limit: Option<StructuredLimitErrorDetail>,
    pub inference: Option<StructuredInferenceErrorDetail>,
    pub storage_compatibility: Option<StructuredStorageCompatibilityErrorDetail>,
}

/// Decodes Mycel's stable expected-error details without relying on message text.
pub fn structured_error(err: &Error) -> Option<StructuredError> {
    let Error::Status(status) = err else {
        return None;
    };
    let rpc_status = RpcStatus::decode(status.details()).ok()?;
    let mut out = StructuredError {
        code: status.code(),
        reason: String::new(),
        domain: String::new(),
        retry_disposition: RetryDisposition::Unspecified,
        metadata: HashMap::new(),
        revision: None,
        resource_type: String::new(),
        resource_id: String::new(),
        retrieval: None,
        limit: None,
        inference: None,
        storage_compatibility: None,
    };
    for detail in rpc_status.details {
        match detail.type_url.as_str() {
            "type.googleapis.com/google.rpc.ErrorInfo" => {
                if let Ok(info) = ErrorInfo::decode(detail.value.as_slice()) {
                    out.reason = info.reason;
                    out.domain = info.domain;
                    out.metadata = info.metadata;
                }
            }
            "type.googleapis.com/mycel.common.v1.MycelErrorDetail" => {
                if let Ok(value) = MycelErrorDetail::decode(detail.value.as_slice()) {
                    if out.reason.is_empty() {
                        out.reason = value.reason;
                    }
                    out.retry_disposition = RetryDisposition::try_from(value.retry_disposition)
                        .unwrap_or(RetryDisposition::Unspecified);
                    if out.metadata.is_empty() {
                        out.metadata = value.metadata;
                    }
                    out.revision = value.revision.map(structured_revision);
                    out.resource_type = value.resource_type;
                    out.resource_id = value.resource_id;
                    out.retrieval = value
                        .retrieval
                        .map(|detail| StructuredRetrievalErrorDetail {
                            requested_coverage: IndexCoveragePolicy::try_from(
                                detail.requested_coverage,
                            )
                            .unwrap_or(IndexCoveragePolicy::Unspecified),
                            requested_accuracy: AccuracyPolicy::try_from(detail.requested_accuracy)
                                .unwrap_or(AccuracyPolicy::Unspecified),
                            index_id: detail.index_id,
                            index_version_id: detail.index_version_id,
                            requested_revision: detail.requested_revision.map(structured_revision),
                            searchable_revision: detail
                                .searchable_revision
                                .map(structured_revision),
                            durable_revision: detail.durable_revision.map(structured_revision),
                            attempted_fallback: RetrievalFallback::try_from(
                                detail.attempted_fallback,
                            )
                            .unwrap_or(RetrievalFallback::Unspecified),
                        });
                    out.limit = value.limit.map(|detail| StructuredLimitErrorDetail {
                        limit_name: detail.limit_name,
                        requested: detail.requested.to_string(),
                        effective_limit: detail.effective_limit.to_string(),
                        unit: detail.unit,
                    });
                    out.inference = value
                        .inference
                        .map(|detail| StructuredInferenceErrorDetail {
                            inference_profile_version_id: detail.inference_profile_version_id,
                            inference_attempt_id: detail.inference_attempt_id,
                            endpoint_version_id: detail.endpoint_version_id,
                            model_version_id: detail.model_version_id,
                            provider_effect_may_have_started: detail
                                .provider_effect_may_have_started,
                        });
                    out.storage_compatibility = value.storage_compatibility.map(|detail| {
                        StructuredStorageCompatibilityErrorDetail {
                            classification: StorageCompatibilityClassification::try_from(
                                detail.classification,
                            )
                            .unwrap_or(StorageCompatibilityClassification::Unspecified),
                            plan_id: detail.plan_id,
                            expected_inventory_digest: detail.expected_inventory_digest,
                            observed_inventory_digest: detail.observed_inventory_digest,
                            expected_plan_digest: detail.expected_plan_digest,
                            action: detail.action,
                            requires_domain_quiescence: detail.requires_domain_quiescence,
                            requires_verified_backup: detail.requires_verified_backup,
                            requires_external_data_acknowledgement: detail
                                .requires_external_data_acknowledgement,
                        }
                    });
                }
            }
            _ => {}
        }
    }
    (!out.reason.is_empty()).then_some(out)
}

fn structured_revision(value: mycel::common::v1::DomainRevision) -> StructuredDomainRevision {
    StructuredDomainRevision {
        consistency_domain_id: value.consistency_domain_id,
        revision: value.revision.to_string(),
    }
}

/// SDK error classification with stable kind, severity, and preserved detail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassifiedError {
    pub kind: ErrorKind,
    pub severity: ErrorSeverity,
    pub message: String,
    pub detail: Option<String>,
}

impl ClassifiedError {
    fn new(kind: ErrorKind, message: impl Into<String>, detail: Option<String>) -> Self {
        let message = message.into();
        Self {
            kind,
            severity: kind.default_severity(),
            message,
            detail,
        }
    }
}

/// Classifies a gRPC status into a stable SDK error category.
pub fn classify_status(status: &tonic::Status) -> ClassifiedError {
    let kind = match status.code() {
        tonic::Code::InvalidArgument => ErrorKind::Validation,
        tonic::Code::Unauthenticated => ErrorKind::Authentication,
        tonic::Code::PermissionDenied => ErrorKind::Authorization,
        tonic::Code::NotFound => ErrorKind::NotFound,
        tonic::Code::AlreadyExists | tonic::Code::Aborted => ErrorKind::Conflict,
        tonic::Code::ResourceExhausted => ErrorKind::RateLimited,
        tonic::Code::Unavailable => ErrorKind::Unavailable,
        tonic::Code::DeadlineExceeded => ErrorKind::Timeout,
        tonic::Code::Internal | tonic::Code::DataLoss => ErrorKind::Internal,
        _ => ErrorKind::Unknown,
    };
    let message = if status.message().trim().is_empty() {
        status.code().to_string()
    } else {
        status.message().to_string()
    };
    let detail = status.to_string();
    ClassifiedError::new(kind, message.clone(), (detail != message).then_some(detail))
}

/// Classifies an SDK or lower-level error into a stable category.
pub fn classify_error(err: &(dyn StdError + 'static)) -> ClassifiedError {
    if let Some(classified) = classify_direct_error(err) {
        return classified;
    }
    let mut source = err.source();
    while let Some(current) = source {
        if let Some(classified) = classify_direct_error(current) {
            return classified;
        }
        source = current.source();
    }
    ClassifiedError::new(
        ErrorKind::Unknown,
        non_empty_message(err.to_string(), "unknown error"),
        None,
    )
}

/// Returns true when `err` is an `Unauthenticated` Mycel auth-session error
/// that means a cached auth/delegated session should be discarded.
///
/// This intentionally does not classify authorization failures, missing graph
/// resources, or ordinary access-token expiry unless the daemon reports one of
/// the durable auth-session reasons recognized by [`auth_session_invalid_reason`].
pub fn is_auth_session_invalid(err: &(dyn StdError + 'static)) -> bool {
    auth_session_invalid_reason(err).is_some()
}

/// Returns the stable Mycel auth-session reason when `err` means a cached
/// auth/delegated session should be discarded.
///
/// Recognized reasons are [`AUTH_REASON_AUTH_SESSION_INVALID`],
/// [`AUTH_REASON_AUTH_SESSION_REVOKED`], [`AUTH_REASON_AUTH_SESSION_EXPIRED`],
/// and [`AUTH_REASON_REFRESH_SESSION_INVALID`].
pub fn auth_session_invalid_reason(err: &(dyn StdError + 'static)) -> Option<&'static str> {
    if let Some(reason) = auth_session_invalid_reason_direct(err) {
        return Some(reason);
    }
    let mut source = err.source();
    while let Some(current) = source {
        if let Some(reason) = auth_session_invalid_reason_direct(current) {
            return Some(reason);
        }
        source = current.source();
    }
    None
}

fn classify_direct_error(err: &(dyn StdError + 'static)) -> Option<ClassifiedError> {
    if let Some(sdk) = err.downcast_ref::<Error>() {
        return Some(classify_sdk_error(sdk));
    }
    if let Some(status) = err.downcast_ref::<tonic::Status>() {
        return Some(classify_status(status));
    }
    if err.downcast_ref::<tonic::transport::Error>().is_some() {
        return Some(ClassifiedError::new(
            ErrorKind::Connectivity,
            "transport error",
            Some(err.to_string()),
        ));
    }
    if let Some(io) = err.downcast_ref::<io::Error>() {
        return Some(classify_io_error(io));
    }
    if err.downcast_ref::<tokio::time::error::Elapsed>().is_some() {
        return Some(ClassifiedError::new(
            ErrorKind::Timeout,
            "operation timed out",
            Some(err.to_string()),
        ));
    }
    None
}

fn classify_sdk_error(err: &Error) -> ClassifiedError {
    match err {
        Error::InvalidEndpoint(_)
        | Error::InsecureSkipVerifyUnsupported
        | Error::PartialClientCertificate
        | Error::ReadFile { .. } => {
            ClassifiedError::new(ErrorKind::Validation, err.to_string(), None)
        }
        Error::Transport(_) => ClassifiedError::new(
            ErrorKind::Connectivity,
            "transport error",
            Some(err.to_string()),
        ),
        Error::Status(status) => classify_status(status),
        Error::Message(message) => ClassifiedError::new(
            ErrorKind::Unknown,
            non_empty_message(message, "unknown error"),
            None,
        ),
    }
}

/// Returns true when `err` is an `Unavailable` Mycel backup/quiesce error with
/// reason `cluster_quiesced`. This intentionally does not classify
/// `PermissionDenied`, `NotFound`, or generic `Unavailable` statuses.
pub fn is_cluster_quiesced(err: &(dyn StdError + 'static)) -> bool {
    backup_quiesce_reason(err) == Some(BACKUP_REASON_CLUSTER_QUIESCED)
}

/// Returns true when `err` indicates a transaction finalization was aborted by
/// backup quiescence.
pub fn is_transaction_aborted_by_quiesce(err: &(dyn StdError + 'static)) -> bool {
    backup_quiesce_reason(err) == Some(BACKUP_REASON_TRANSACTION_ABORTED_BY_QUIESCE)
}

/// Returns the stable Mycel backup/quiesce ErrorInfo reason from an
/// `Unavailable` gRPC status when present.
pub fn backup_quiesce_reason(err: &(dyn StdError + 'static)) -> Option<&'static str> {
    if let Some(reason) = backup_quiesce_reason_direct(err) {
        return Some(reason);
    }
    let mut source = err.source();
    while let Some(current) = source {
        if let Some(reason) = backup_quiesce_reason_direct(current) {
            return Some(reason);
        }
        source = current.source();
    }
    None
}

/// Returns true when `err` is a `ResourceExhausted` Mycel usage admission error
/// with reason `usage_limit_exceeded`.
pub fn is_usage_limit_exceeded(err: &(dyn StdError + 'static)) -> bool {
    usage_admission_reason(err) == Some(USAGE_REASON_LIMIT_EXCEEDED)
}

/// Returns true when `err` is a `ResourceExhausted` Mycel usage admission error
/// with reason `usage_write_gate_blocked`.
pub fn is_usage_write_gate_blocked(err: &(dyn StdError + 'static)) -> bool {
    usage_admission_reason(err) == Some(USAGE_REASON_WRITE_GATE_BLOCKED)
}

/// Returns the stable Mycel usage admission ErrorInfo reason from a
/// `ResourceExhausted` gRPC status when present.
pub fn usage_admission_reason(err: &(dyn StdError + 'static)) -> Option<&'static str> {
    if let Some(reason) = usage_admission_reason_direct(err) {
        return Some(reason);
    }
    let mut source = err.source();
    while let Some(current) = source {
        if let Some(reason) = usage_admission_reason_direct(current) {
            return Some(reason);
        }
        source = current.source();
    }
    None
}

fn auth_session_invalid_reason_direct(err: &(dyn StdError + 'static)) -> Option<&'static str> {
    if let Some(sdk) = err.downcast_ref::<Error>() {
        if let Error::Status(status) = sdk {
            return auth_session_invalid_reason_for_status(status);
        }
    }
    err.downcast_ref::<tonic::Status>()
        .and_then(auth_session_invalid_reason_for_status)
}

fn auth_session_invalid_reason_for_status(status: &tonic::Status) -> Option<&'static str> {
    if status.code() != tonic::Code::Unauthenticated {
        return None;
    }
    for info in status_error_infos(status) {
        if info.domain != AUTH_ERROR_INFO_DOMAIN {
            continue;
        }
        if let Some(reason) = canonical_auth_session_invalid_reason(&info.reason) {
            return Some(reason);
        }
    }
    None
}

fn backup_quiesce_reason_direct(err: &(dyn StdError + 'static)) -> Option<&'static str> {
    if let Some(sdk) = err.downcast_ref::<Error>() {
        if let Error::Status(status) = sdk {
            return backup_quiesce_reason_for_status(status);
        }
    }
    err.downcast_ref::<tonic::Status>()
        .and_then(backup_quiesce_reason_for_status)
}

fn backup_quiesce_reason_for_status(status: &tonic::Status) -> Option<&'static str> {
    if status.code() != tonic::Code::Unavailable {
        return None;
    }
    for info in status_error_infos(status) {
        if info.domain != BACKUP_ERROR_INFO_DOMAIN {
            continue;
        }
        let reason = info.reason.trim();
        if reason.eq_ignore_ascii_case(BACKUP_REASON_CLUSTER_QUIESCED) {
            return Some(BACKUP_REASON_CLUSTER_QUIESCED);
        }
        if reason.eq_ignore_ascii_case(BACKUP_REASON_TRANSACTION_ABORTED_BY_QUIESCE) {
            return Some(BACKUP_REASON_TRANSACTION_ABORTED_BY_QUIESCE);
        }
    }
    None
}

fn usage_admission_reason_direct(err: &(dyn StdError + 'static)) -> Option<&'static str> {
    if let Some(sdk) = err.downcast_ref::<Error>() {
        if let Error::Status(status) = sdk {
            return usage_admission_reason_for_status(status);
        }
    }
    err.downcast_ref::<tonic::Status>()
        .and_then(usage_admission_reason_for_status)
}

fn usage_admission_reason_for_status(status: &tonic::Status) -> Option<&'static str> {
    if status.code() != tonic::Code::ResourceExhausted {
        return None;
    }
    for info in status_error_infos(status) {
        if info.domain != USAGE_ERROR_INFO_DOMAIN {
            continue;
        }
        let reason = info.reason.trim();
        if reason.eq_ignore_ascii_case(USAGE_REASON_LIMIT_EXCEEDED) {
            return Some(USAGE_REASON_LIMIT_EXCEEDED);
        }
        if reason.eq_ignore_ascii_case(USAGE_REASON_WRITE_GATE_BLOCKED) {
            return Some(USAGE_REASON_WRITE_GATE_BLOCKED);
        }
    }
    None
}

fn canonical_auth_session_invalid_reason(reason: &str) -> Option<&'static str> {
    match reason.trim() {
        AUTH_REASON_AUTH_SESSION_INVALID => Some(AUTH_REASON_AUTH_SESSION_INVALID),
        AUTH_REASON_AUTH_SESSION_REVOKED => Some(AUTH_REASON_AUTH_SESSION_REVOKED),
        AUTH_REASON_AUTH_SESSION_EXPIRED => Some(AUTH_REASON_AUTH_SESSION_EXPIRED),
        AUTH_REASON_REFRESH_SESSION_INVALID => Some(AUTH_REASON_REFRESH_SESSION_INVALID),
        _ => None,
    }
}

fn status_error_infos(status: &tonic::Status) -> Vec<ErrorInfo> {
    let Ok(rpc_status) = RpcStatus::decode(status.details()) else {
        return Vec::new();
    };
    rpc_status
        .details
        .into_iter()
        .filter_map(|detail| {
            (detail.type_url == "type.googleapis.com/google.rpc.ErrorInfo")
                .then(|| ErrorInfo::decode(detail.value.as_slice()).ok())
                .flatten()
        })
        .collect()
}

fn status_error_info_metadata(
    status: &tonic::Status,
    reason: &str,
) -> Option<HashMap<String, String>> {
    status_error_infos(status)
        .into_iter()
        .find(|info| info.reason == reason)
        .map(|info| info.metadata)
}

fn classify_io_error(err: &io::Error) -> ClassifiedError {
    let kind = match err.kind() {
        io::ErrorKind::TimedOut => ErrorKind::Timeout,
        io::ErrorKind::ConnectionRefused
        | io::ErrorKind::ConnectionReset
        | io::ErrorKind::ConnectionAborted
        | io::ErrorKind::NotConnected
        | io::ErrorKind::AddrInUse
        | io::ErrorKind::AddrNotAvailable
        | io::ErrorKind::BrokenPipe
        | io::ErrorKind::UnexpectedEof => ErrorKind::Connectivity,
        _ => ErrorKind::Unknown,
    };
    ClassifiedError::new(kind, err.to_string(), None)
}

fn non_empty_message(message: impl AsRef<str>, fallback: &str) -> String {
    let message = message.as_ref().trim();
    if message.is_empty() {
        fallback.to_string()
    } else {
        message.to_string()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SnapshotRequiredInfo {
    pub requested_after_lsn: Option<String>,
    pub next_requested_lsn: Option<String>,
    pub first_retained_lsn: Option<String>,
    pub last_committed_lsn: Option<String>,
    pub checkpoint_lsn: Option<String>,
    pub primary_node_id: Option<String>,
    pub authority_epoch: Option<String>,
}

impl Error {
    pub fn is_snapshot_required(&self) -> bool {
        match self {
            Error::Status(status) => {
                status.code() == tonic::Code::FailedPrecondition
                    && status.message() == "follower requires snapshot catch-up"
            }
            _ => false,
        }
    }

    pub fn snapshot_required_info(&self) -> Option<SnapshotRequiredInfo> {
        let status = match self {
            Error::Status(status) => status,
            _ => return None,
        };
        self.error_info_metadata("MYCEL_WAL_SNAPSHOT_REQUIRED")
            .map(|metadata| SnapshotRequiredInfo {
                requested_after_lsn: metadata.get("requested_after_lsn").cloned(),
                next_requested_lsn: metadata.get("next_requested_lsn").cloned(),
                first_retained_lsn: metadata.get("first_retained_lsn").cloned(),
                last_committed_lsn: metadata.get("last_committed_lsn").cloned(),
                checkpoint_lsn: metadata.get("checkpoint_lsn").cloned(),
                primary_node_id: metadata.get("primary_node_id").cloned(),
                authority_epoch: metadata.get("authority_epoch").cloned(),
            })
            .or_else(|| {
                let _ = status;
                None
            })
    }

    fn error_info_metadata(&self, reason: &str) -> Option<HashMap<String, String>> {
        let status = match self {
            Error::Status(status) => status,
            _ => return None,
        };
        status_error_info_metadata(status, reason)
    }
}

pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    #[derive(Debug, thiserror::Error)]
    #[error("outer: {source}")]
    struct WrappedSdkError {
        #[source]
        source: Error,
    }

    #[test]
    fn classify_status_maps_grpc_codes() {
        let cases = [
            (
                tonic::Code::InvalidArgument,
                ErrorKind::Validation,
                ErrorSeverity::Warning,
            ),
            (
                tonic::Code::Unauthenticated,
                ErrorKind::Authentication,
                ErrorSeverity::Warning,
            ),
            (
                tonic::Code::PermissionDenied,
                ErrorKind::Authorization,
                ErrorSeverity::Warning,
            ),
            (
                tonic::Code::NotFound,
                ErrorKind::NotFound,
                ErrorSeverity::Warning,
            ),
            (
                tonic::Code::AlreadyExists,
                ErrorKind::Conflict,
                ErrorSeverity::Warning,
            ),
            (
                tonic::Code::Aborted,
                ErrorKind::Conflict,
                ErrorSeverity::Warning,
            ),
            (
                tonic::Code::ResourceExhausted,
                ErrorKind::RateLimited,
                ErrorSeverity::Warning,
            ),
            (
                tonic::Code::Unavailable,
                ErrorKind::Unavailable,
                ErrorSeverity::Error,
            ),
            (
                tonic::Code::DeadlineExceeded,
                ErrorKind::Timeout,
                ErrorSeverity::Error,
            ),
            (
                tonic::Code::Internal,
                ErrorKind::Internal,
                ErrorSeverity::Error,
            ),
            (
                tonic::Code::DataLoss,
                ErrorKind::Internal,
                ErrorSeverity::Error,
            ),
            (
                tonic::Code::Cancelled,
                ErrorKind::Unknown,
                ErrorSeverity::Error,
            ),
        ];
        for (code, want_kind, want_severity) in cases {
            let classified = classify_status(&tonic::Status::new(code, "classified message"));
            assert_eq!(classified.kind, want_kind, "{code:?}");
            assert_eq!(classified.severity, want_severity, "{code:?}");
            assert_eq!(classified.message, "classified message");
        }
    }

    #[test]
    fn kind_and_severity_have_stable_strings() {
        assert_eq!(ErrorKind::Connectivity.as_str(), "connectivity");
        assert_eq!(ErrorKind::Authentication.to_string(), "authentication");
        assert_eq!(ErrorSeverity::Warning.as_str(), "warning");
        assert_eq!(ErrorSeverity::Error.to_string(), "error");
    }

    #[test]
    fn classify_sdk_status_error() {
        let err = Error::from(tonic::Status::unauthenticated("invalid credentials"));
        let classified = classify_error(&err);
        assert_eq!(classified.kind, ErrorKind::Authentication);
        assert_eq!(classified.severity, ErrorSeverity::Warning);
        assert_eq!(classified.message, "invalid credentials");
    }

    #[test]
    fn classify_wrapped_sdk_error() {
        let err = WrappedSdkError {
            source: Error::from(tonic::Status::permission_denied("denied")),
        };
        let classified = classify_error(&err);
        assert_eq!(classified.kind, ErrorKind::Authorization);
        assert_eq!(classified.severity, ErrorSeverity::Warning);
    }

    #[test]
    fn auth_session_invalid_reason_matches_stale_session_details() {
        for reason in [
            AUTH_REASON_AUTH_SESSION_INVALID,
            AUTH_REASON_AUTH_SESSION_REVOKED,
            AUTH_REASON_AUTH_SESSION_EXPIRED,
            AUTH_REASON_REFRESH_SESSION_INVALID,
        ] {
            let status = status_with_error_info(
                tonic::Code::Unauthenticated,
                AUTH_ERROR_INFO_DOMAIN,
                reason,
            );
            assert!(is_auth_session_invalid(&status), "{reason}");
            assert_eq!(auth_session_invalid_reason(&status), Some(reason));

            let err = Error::from(status);
            assert!(
                is_auth_session_invalid(&err),
                "wrapped SDK error for {reason}"
            );
            assert_eq!(auth_session_invalid_reason(&err), Some(reason));
        }
    }

    #[test]
    fn auth_session_invalid_reason_ignores_non_matching_errors() {
        let wrong_domain = status_with_error_info(
            tonic::Code::Unauthenticated,
            "other.domain",
            AUTH_REASON_AUTH_SESSION_REVOKED,
        );
        assert!(!is_auth_session_invalid(&wrong_domain));
        assert_eq!(auth_session_invalid_reason(&wrong_domain), None);

        let access_expired = status_with_error_info(
            tonic::Code::Unauthenticated,
            AUTH_ERROR_INFO_DOMAIN,
            "authorization_token_expired",
        );
        assert!(!is_auth_session_invalid(&access_expired));

        let permission_denied = status_with_error_info(
            tonic::Code::PermissionDenied,
            AUTH_ERROR_INFO_DOMAIN,
            AUTH_REASON_AUTH_SESSION_REVOKED,
        );
        assert!(!is_auth_session_invalid(&permission_denied));

        let not_found = tonic::Status::not_found("workspace unavailable");
        assert!(!is_auth_session_invalid(&not_found));
    }

    #[test]
    fn backup_quiesce_reason_matches_stable_details() {
        let cluster = status_with_error_info(
            tonic::Code::Unavailable,
            BACKUP_ERROR_INFO_DOMAIN,
            BACKUP_REASON_CLUSTER_QUIESCED,
        );
        assert!(is_cluster_quiesced(&cluster));
        assert_eq!(
            backup_quiesce_reason(&cluster),
            Some(BACKUP_REASON_CLUSTER_QUIESCED)
        );
        assert!(!is_transaction_aborted_by_quiesce(&cluster));

        let aborted = status_with_error_info(
            tonic::Code::Unavailable,
            BACKUP_ERROR_INFO_DOMAIN,
            BACKUP_REASON_TRANSACTION_ABORTED_BY_QUIESCE,
        );
        assert!(is_transaction_aborted_by_quiesce(&aborted));
        let wrapped = Error::from(aborted);
        assert_eq!(
            backup_quiesce_reason(&wrapped),
            Some(BACKUP_REASON_TRANSACTION_ABORTED_BY_QUIESCE)
        );
    }

    #[test]
    fn backup_quiesce_reason_ignores_non_matching_errors() {
        let generic = tonic::Status::unavailable("temporarily unavailable");
        assert!(!is_cluster_quiesced(&generic));
        assert_eq!(backup_quiesce_reason(&generic), None);

        let denied = status_with_error_info(
            tonic::Code::PermissionDenied,
            BACKUP_ERROR_INFO_DOMAIN,
            BACKUP_REASON_CLUSTER_QUIESCED,
        );
        assert!(!is_cluster_quiesced(&denied));

        let not_found = tonic::Status::not_found("backup set missing");
        assert!(!is_cluster_quiesced(&not_found));
    }

    #[test]
    fn usage_admission_reason_matches_stable_details() {
        let exceeded = status_with_error_info(
            tonic::Code::ResourceExhausted,
            USAGE_ERROR_INFO_DOMAIN,
            USAGE_REASON_LIMIT_EXCEEDED,
        );
        assert!(is_usage_limit_exceeded(&exceeded));
        assert_eq!(
            usage_admission_reason(&exceeded),
            Some(USAGE_REASON_LIMIT_EXCEEDED)
        );
        assert!(!is_usage_write_gate_blocked(&exceeded));

        let blocked = status_with_error_info(
            tonic::Code::ResourceExhausted,
            USAGE_ERROR_INFO_DOMAIN,
            USAGE_REASON_WRITE_GATE_BLOCKED,
        );
        assert!(is_usage_write_gate_blocked(&blocked));
        let wrapped = Error::from(blocked);
        assert_eq!(
            usage_admission_reason(&wrapped),
            Some(USAGE_REASON_WRITE_GATE_BLOCKED)
        );

        let generic = tonic::Status::resource_exhausted("capacity exhausted");
        assert!(!is_usage_limit_exceeded(&generic));
        assert_eq!(usage_admission_reason(&generic), None);
    }

    #[test]
    fn phase13_interoperability_fixture_preserves_structured_error_wire_shape() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../tests/testdata/phase13_sdk_interoperability_v1.json"
        ))
        .unwrap();
        assert_eq!(
            fixture["contract"].as_str(),
            Some("semantic-refactoring-phase13-sdk-interoperability-v1")
        );
        let wire = &fixture["structuredError"];
        assert_eq!(
            wire["grpcCode"].as_i64(),
            Some(tonic::Code::ResourceExhausted as i64)
        );
        let status = tonic::Status::with_details(
            tonic::Code::ResourceExhausted,
            wire["message"].as_str().unwrap(),
            phase13_fixture_bytes(&wire["statusDetailsBytes"]).into(),
        );
        let parsed = structured_error(&Error::from(status)).unwrap();
        let expected = &wire["expected"];
        assert_eq!(parsed.code, tonic::Code::ResourceExhausted);
        assert_eq!(parsed.reason, expected["reason"].as_str().unwrap());
        assert_eq!(parsed.domain, expected["domain"].as_str().unwrap());
        assert_eq!(
            parsed.retry_disposition as i32,
            expected["retryDisposition"].as_i64().unwrap() as i32
        );
        assert_eq!(
            parsed.resource_type,
            expected["resourceType"].as_str().unwrap()
        );
        assert_eq!(parsed.resource_id, expected["resourceId"].as_str().unwrap());
        assert_eq!(
            parsed.revision.as_ref().unwrap().revision,
            expected["revision"].as_str().unwrap()
        );
        let retrieval = parsed.retrieval.as_ref().unwrap();
        assert_eq!(
            retrieval.requested_coverage as i32,
            expected["requestedCoverage"].as_i64().unwrap() as i32
        );
        assert_eq!(
            retrieval.searchable_revision.as_ref().unwrap().revision,
            expected["searchableRevision"].as_str().unwrap()
        );
        let limit = parsed.limit.as_ref().unwrap();
        assert_eq!(limit.limit_name, expected["limitName"].as_str().unwrap());
        assert_eq!(limit.requested, expected["requested"].as_str().unwrap());
        assert_eq!(
            limit.effective_limit,
            expected["effectiveLimit"].as_str().unwrap()
        );
        assert_eq!(limit.unit, expected["unit"].as_str().unwrap());
    }

    fn phase13_fixture_bytes(value: &serde_json::Value) -> Vec<u8> {
        value
            .as_array()
            .unwrap()
            .iter()
            .map(|value| u8::try_from(value.as_u64().unwrap()).unwrap())
            .collect()
    }

    #[test]
    fn structured_error_preserves_phase5_typed_details() {
        let info = ErrorInfo {
            reason: "COVERAGE_MEMORY_LIMIT_EXCEEDED".into(),
            domain: "myceldb.io".into(),
            metadata: HashMap::new(),
        };
        let mycel_detail = MycelErrorDetail {
            reason: info.reason.clone(),
            retry_disposition: RetryDisposition::OperatorAction as i32,
            resource_type: "index".into(),
            resource_id: "index-1".into(),
            retrieval: Some(mycel::common::v1::RetrievalErrorDetail {
                requested_coverage: IndexCoveragePolicy::SnapshotComplete as i32,
                index_id: "index-1".into(),
                ..Default::default()
            }),
            limit: Some(mycel::common::v1::LimitErrorDetail {
                limit_name: "maximum_working_memory_bytes".into(),
                effective_limit: 1024,
                unit: "bytes".into(),
                ..Default::default()
            }),
            storage_compatibility: Some(mycel::common::v1::StorageCompatibilityErrorDetail {
                classification: StorageCompatibilityClassification::AmbiguousLegacy as i32,
                plan_id: "plan-1".into(),
                expected_inventory_digest: vec![1; 32],
                action: "ARCHIVE_AMBIGUOUS_LEGACY".into(),
                requires_domain_quiescence: true,
                ..Default::default()
            }),
            ..Default::default()
        };
        let rpc_status = RpcStatus {
            code: tonic::Code::ResourceExhausted as i32,
            message: "bounded failure".into(),
            details: vec![
                Any {
                    type_url: "type.googleapis.com/google.rpc.ErrorInfo".into(),
                    value: info.encode_to_vec(),
                },
                Any {
                    type_url: "type.googleapis.com/mycel.common.v1.MycelErrorDetail".into(),
                    value: mycel_detail.encode_to_vec(),
                },
            ],
        };
        let status = tonic::Status::with_details(
            tonic::Code::ResourceExhausted,
            "bounded failure",
            rpc_status.encode_to_vec().into(),
        );
        let parsed = structured_error(&Error::from(status)).unwrap();
        assert_eq!(parsed.reason, "COVERAGE_MEMORY_LIMIT_EXCEEDED");
        assert_eq!(parsed.resource_id, "index-1");
        assert_eq!(
            parsed.retrieval.unwrap().requested_coverage,
            IndexCoveragePolicy::SnapshotComplete
        );
        assert_eq!(parsed.limit.unwrap().effective_limit, "1024");
        let storage = parsed.storage_compatibility.unwrap();
        assert_eq!(storage.plan_id, "plan-1");
        assert_eq!(
            storage.classification,
            StorageCompatibilityClassification::AmbiguousLegacy
        );
        assert!(storage.requires_domain_quiescence);
    }

    fn status_with_error_info(code: tonic::Code, domain: &str, reason: &str) -> tonic::Status {
        let info = ErrorInfo {
            reason: reason.to_string(),
            domain: domain.to_string(),
            metadata: HashMap::new(),
        };
        let detail = Any {
            type_url: "type.googleapis.com/google.rpc.ErrorInfo".to_string(),
            value: info.encode_to_vec(),
        };
        let rpc_status = RpcStatus {
            code: code as i32,
            message: "test status".to_string(),
            details: vec![detail],
        };
        tonic::Status::with_details(code, "test status", rpc_status.encode_to_vec().into())
    }

    #[test]
    fn classify_io_connectivity_and_timeout() {
        let refused = io::Error::new(io::ErrorKind::ConnectionRefused, "connection refused");
        let classified = classify_error(&refused);
        assert_eq!(classified.kind, ErrorKind::Connectivity);
        assert_eq!(classified.severity, ErrorSeverity::Error);

        let timed_out = io::Error::new(io::ErrorKind::TimedOut, "timed out");
        let classified = classify_error(&timed_out);
        assert_eq!(classified.kind, ErrorKind::Timeout);
        assert_eq!(classified.severity, ErrorSeverity::Error);
    }

    #[test]
    fn classify_local_sdk_validation_and_unknown_message() {
        let invalid_endpoint = Error::InvalidEndpoint("%%%".to_string());
        let classified = classify_error(&invalid_endpoint);
        assert_eq!(classified.kind, ErrorKind::Validation);
        assert_eq!(classified.severity, ErrorSeverity::Warning);

        let message = Error::Message("opaque".to_string());
        let classified = classify_error(&message);
        assert_eq!(classified.kind, ErrorKind::Unknown);
        assert_eq!(classified.severity, ErrorSeverity::Error);
    }
}
