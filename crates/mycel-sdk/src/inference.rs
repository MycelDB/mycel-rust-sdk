use mycel::{
    admin::v1::{InferenceAttempt, InferenceAttemptWatchCursor},
    common::v1::InferenceAttemptState,
};

/// Authenticated inference authorization evidence whose contents are opaque.
/// Callers may preserve the bytes, but must not parse, construct, compare, or order them.
#[derive(Clone, Debug)]
pub struct OpaqueInferenceAuthorizationRevision(Vec<u8>);

impl OpaqueInferenceAuthorizationRevision {
    pub fn from_attempt(attempt: &InferenceAttempt) -> Option<Self> {
        (!attempt.authorization_revision.is_empty())
            .then(|| Self(attempt.authorization_revision.clone()))
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.0
    }
}

/// Opaque token used to resume an inference-attempt watch.
#[derive(Clone, Debug)]
pub struct OpaqueInferenceAttemptCursorToken(Vec<u8>);

impl OpaqueInferenceAttemptCursorToken {
    pub fn from_cursor(cursor: &InferenceAttemptWatchCursor) -> Option<Self> {
        (!cursor.token.is_empty()).then(|| Self(cursor.token.clone()))
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.0
    }
}

pub fn inference_attempt_is_terminal(attempt: &InferenceAttempt) -> bool {
    matches!(
        InferenceAttemptState::try_from(attempt.state),
        Ok(InferenceAttemptState::Succeeded)
            | Ok(InferenceAttemptState::Failed)
            | Ok(InferenceAttemptState::Cancelled)
            | Ok(InferenceAttemptState::Ambiguous)
            | Ok(InferenceAttemptState::Denied)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attempt_evidence_is_copied_and_terminal_state_is_typed() {
        let mut attempt = InferenceAttempt {
            authorization_revision: vec![1, 2, 3],
            state: InferenceAttemptState::Ambiguous.into(),
            ..Default::default()
        };
        let revision = OpaqueInferenceAuthorizationRevision::from_attempt(&attempt).unwrap();
        attempt.authorization_revision[0] = 9;
        assert_eq!(revision.as_bytes(), &[1, 2, 3]);
        assert!(inference_attempt_is_terminal(&attempt));

        let mut cursor = InferenceAttemptWatchCursor {
            token: vec![4, 5, 6],
            ..Default::default()
        };
        let token = OpaqueInferenceAttemptCursorToken::from_cursor(&cursor).unwrap();
        cursor.token[0] = 0;
        assert_eq!(token.as_bytes(), &[4, 5, 6]);
    }
}
