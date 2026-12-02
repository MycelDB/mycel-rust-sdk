use mycel::{
    admin::v1::EmbeddingType,
    common::v1::{EtagPrecondition, ResourceLifecycle},
};

/// Optimistic-concurrency token whose contents are intentionally opaque.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct OpaqueEtag(Vec<u8>);

impl OpaqueEtag {
    pub fn new(value: impl Into<Vec<u8>>) -> Self {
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
        Self::new(value.etag.clone())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EmbeddingTypeLifecycle {
    Active,
    Deprecated,
    Retired,
    Deleted,
}

impl TryFrom<ResourceLifecycle> for EmbeddingTypeLifecycle {
    type Error = &'static str;

    fn try_from(value: ResourceLifecycle) -> Result<Self, Self::Error> {
        match value {
            ResourceLifecycle::Active => Ok(Self::Active),
            ResourceLifecycle::Deprecated => Ok(Self::Deprecated),
            ResourceLifecycle::Retired => Ok(Self::Retired),
            ResourceLifecycle::Deleted => Ok(Self::Deleted),
            ResourceLifecycle::Unspecified => Err("resource lifecycle is unspecified"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opaque_etag_copies_into_precondition() {
        let etag = OpaqueEtag::new(vec![1, 2, 3]);
        let mut precondition = etag.precondition().expect("precondition");
        precondition.etag[0] = 9;
        assert_eq!(etag.as_bytes(), &[1, 2, 3]);
    }

    #[test]
    fn lifecycle_is_typed() {
        assert_eq!(
            EmbeddingTypeLifecycle::try_from(ResourceLifecycle::Deprecated),
            Ok(EmbeddingTypeLifecycle::Deprecated)
        );
        assert!(EmbeddingTypeLifecycle::try_from(ResourceLifecycle::Unspecified).is_err());
    }
}
