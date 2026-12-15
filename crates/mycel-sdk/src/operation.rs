use mycel::common::v1::{
    LongRunningOperation, OperationState, OperationWatchCursor as ProtoOperationWatchCursor,
};

use crate::{error::Result, revision::DomainRevision};

/// Returns a new UUID v4 string suitable for
/// `mycel.client.v1.BeginTransactionRequest.operation_id`.
///
/// Operation IDs are client-side correlation metadata only. They are not
/// idempotency keys, authorization credentials, replay protection, or commit
/// ordering guarantees.
pub fn new_operation_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

#[derive(Debug, Clone, PartialEq)]
pub struct OperationWatchCursor {
    operation_id: String,
    event_sequence: String,
    token: Vec<u8>,
    expire_time: Option<prost_types::Timestamp>,
}

impl OperationWatchCursor {
    pub fn from_proto(cursor: ProtoOperationWatchCursor) -> Result<Self> {
        if cursor.operation_id.trim().is_empty() || cursor.token.is_empty() {
            return Err(crate::Error::Message(
                "operation watch cursor requires an operation id and opaque token".into(),
            ));
        }
        Ok(Self {
            operation_id: cursor.operation_id,
            event_sequence: cursor.event_sequence.to_string(),
            token: cursor.token,
            expire_time: cursor.expire_time,
        })
    }

    pub fn operation_id(&self) -> &str {
        &self.operation_id
    }

    pub fn event_sequence(&self) -> &str {
        &self.event_sequence
    }

    pub fn to_proto(&self) -> Result<ProtoOperationWatchCursor> {
        let event_sequence = self
            .event_sequence
            .parse::<u64>()
            .map_err(|_| crate::Error::Message("invalid operation watch cursor".into()))?;
        if self.operation_id.trim().is_empty() || self.token.is_empty() {
            return Err(crate::Error::Message(
                "invalid operation watch cursor".into(),
            ));
        }
        Ok(ProtoOperationWatchCursor {
            operation_id: self.operation_id.clone(),
            event_sequence,
            token: self.token.clone(),
            expire_time: self.expire_time,
        })
    }
}

pub fn operation_is_terminal(operation: &LongRunningOperation) -> bool {
    matches!(
        OperationState::try_from(operation.state).unwrap_or(OperationState::Unspecified),
        OperationState::Succeeded | OperationState::Failed | OperationState::Cancelled
    )
}

pub fn operation_intent_revision(
    operation: &LongRunningOperation,
) -> Result<Option<DomainRevision>> {
    operation
        .logical_intent_revision
        .clone()
        .map(DomainRevision::from_proto)
        .transpose()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_operation_id_returns_uuid_v4() {
        let operation_id = new_operation_id();
        let parsed = uuid::Uuid::parse_str(&operation_id).expect("operation ID should parse");
        assert_eq!(parsed.get_version_num(), 4);
        assert_eq!(operation_id.len(), 36);
    }

    #[test]
    fn operation_watch_cursor_round_trips_opaque_token() {
        let cursor = OperationWatchCursor::from_proto(ProtoOperationWatchCursor {
            operation_id: "op-1".into(),
            event_sequence: u64::MAX,
            token: vec![1, 2, 3],
            expire_time: None,
        })
        .unwrap();
        assert_eq!(cursor.event_sequence(), "18446744073709551615");
        assert_eq!(cursor.to_proto().unwrap().token, vec![1, 2, 3]);
    }

    #[test]
    fn operation_helpers_preserve_string_safe_revision() {
        let operation = LongRunningOperation {
            state: OperationState::Succeeded as i32,
            logical_intent_revision: Some(mycel::common::v1::DomainRevision {
                consistency_domain_id: "domain-1".into(),
                revision: u64::MAX,
            }),
            ..Default::default()
        };
        assert!(operation_is_terminal(&operation));
        assert_eq!(
            operation_intent_revision(&operation)
                .unwrap()
                .unwrap()
                .as_str(),
            "18446744073709551615"
        );
    }
}
