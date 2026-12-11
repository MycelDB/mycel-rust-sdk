use std::{fmt, str::FromStr};

use mycel::common::v1::{
    read_context, DomainRevision as ProtoDomainRevision, ReadContext, ReadSecurityEvidence,
};

use crate::error::{Error, Result};

/// Opaque/string-safe committed consistency-domain transaction revision.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DomainRevision {
    consistency_domain_id: String,
    value: String,
}

impl DomainRevision {
    pub fn new(
        consistency_domain_id: impl Into<String>,
        revision: impl Into<String>,
    ) -> Result<Self> {
        let consistency_domain_id = consistency_domain_id.into().trim().to_owned();
        let value = revision.into().trim().to_owned();
        let parsed = u64::from_str(&value)
            .map_err(|_| Error::Message("domain revision must be an unsigned decimal".into()))?;
        if consistency_domain_id.is_empty() || parsed == 0 {
            return Err(Error::Message(
                "domain revision requires a domain and nonzero revision".into(),
            ));
        }
        Ok(Self {
            consistency_domain_id,
            value,
        })
    }

    pub fn consistency_domain_id(&self) -> &str {
        &self.consistency_domain_id
    }

    pub fn as_str(&self) -> &str {
        &self.value
    }

    pub fn to_proto(&self) -> Result<ProtoDomainRevision> {
        let revision = self
            .value
            .parse::<u64>()
            .map_err(|_| Error::Message("invalid domain revision".into()))?;
        if self.consistency_domain_id.is_empty() || revision == 0 {
            return Err(Error::Message("invalid domain revision".into()));
        }
        Ok(ProtoDomainRevision {
            consistency_domain_id: self.consistency_domain_id.clone(),
            revision,
        })
    }

    pub fn from_proto(value: ProtoDomainRevision) -> Result<Self> {
        Self::new(value.consistency_domain_id, value.revision.to_string())
    }
}

/// Authenticated authorization evidence is opaque: callers may preserve and
/// retransmit these bytes but cannot construct, parse, or order the value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpaqueAuthorizationRevision(Vec<u8>);

impl OpaqueAuthorizationRevision {
    pub fn from_evidence(evidence: &ReadSecurityEvidence) -> Option<Self> {
        (!evidence.authorization_revision.is_empty())
            .then(|| Self(evidence.authorization_revision.clone()))
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

impl fmt::Display for DomainRevision {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.value)
    }
}

pub fn latest_read_context() -> ReadContext {
    ReadContext {
        selector: Some(read_context::Selector::Latest(())),
    }
}

pub fn exact_read_context(revision: &DomainRevision) -> Result<ReadContext> {
    Ok(ReadContext {
        selector: Some(read_context::Selector::ExactRevision(revision.to_proto()?)),
    })
}

pub fn minimum_read_context(revision: &DomainRevision) -> Result<ReadContext> {
    Ok(ReadContext {
        selector: Some(read_context::Selector::MinimumRevision(
            revision.to_proto()?,
        )),
    })
}

pub fn read_only_transaction_context(transaction_id: impl Into<String>) -> Result<ReadContext> {
    let transaction_id = transaction_id.into().trim().to_owned();
    if transaction_id.is_empty() {
        return Err(Error::Message(
            "read-only transaction id is required".into(),
        ));
    }
    Ok(ReadContext {
        selector: Some(read_context::Selector::ReadOnlyTransactionId(
            transaction_id,
        )),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn domain_revision_round_trips_without_numeric_public_api() {
        let revision = DomainRevision::new("domain-1", "18446744073709551615").unwrap();
        let decoded = DomainRevision::from_proto(revision.to_proto().unwrap()).unwrap();
        assert_eq!(decoded.as_str(), "18446744073709551615");
        assert!(matches!(
            exact_read_context(&decoded).unwrap().selector,
            Some(read_context::Selector::ExactRevision(_))
        ));
        let evidence = ReadSecurityEvidence {
            authorization_revision: vec![1, 2, 3],
            ..Default::default()
        };
        assert_eq!(
            OpaqueAuthorizationRevision::from_evidence(&evidence)
                .unwrap()
                .as_bytes(),
            &[1, 2, 3]
        );
    }
}
