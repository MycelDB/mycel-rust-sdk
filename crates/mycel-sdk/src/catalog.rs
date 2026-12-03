use mycel::{admin::v1::EmbeddingType, common::v1::EtagPrecondition};

/// Optimistic-concurrency token whose contents are intentionally opaque.
#[derive(Clone, Debug, Default)]
pub struct OpaqueEtag(Vec<u8>);

impl OpaqueEtag {
    pub(crate) fn from_server_bytes(value: impl Into<Vec<u8>>) -> Self {
        Self(value.into())
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.0
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn precondition(&self) -> Option<EtagPrecondition> {
        (!self.is_empty()).then(|| EtagPrecondition {
            etag: self.0.clone(),
        })
    }
}

impl From<&EmbeddingType> for OpaqueEtag {
    fn from(value: &EmbeddingType) -> Self {
        Self::from_server_bytes(value.etag.clone())
    }
}

pub type EmbeddingTypeLifecycle = crate::phase3::ResourceLifecycle;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opaque_etag_copies_into_precondition() {
        let etag = OpaqueEtag::from(&EmbeddingType {
            etag: vec![1, 2, 3],
            ..Default::default()
        });
        let mut precondition = etag.precondition().expect("precondition");
        precondition.etag[0] = 9;
        assert_eq!(etag.as_bytes(), &[1, 2, 3]);
    }

    #[test]
    fn lifecycle_is_typed() {
        assert_eq!(
            EmbeddingTypeLifecycle::try_from(mycel::common::v1::ResourceLifecycle::Deprecated),
            Ok(EmbeddingTypeLifecycle::Deprecated)
        );
        assert!(EmbeddingTypeLifecycle::try_from(
            mycel::common::v1::ResourceLifecycle::Unspecified
        )
        .is_err());
    }
}
