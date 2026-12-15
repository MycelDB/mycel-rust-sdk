use std::collections::HashSet;

use mycel::{
    admin::v1::{
        Analyzer, AnalyzerVersion, ApplySchemaRequest, EmbeddingDefinition,
        EmbeddingDefinitionVersion, InferenceAuthorizationPolicy, InferenceBudgetPolicy,
        InferenceBudgetPolicyVersion, InferenceCapability, InferenceCatalogModel,
        InferenceCatalogVersion, InferenceCredentialGrant, InferenceCredentialMetadata,
        InferenceEndpoint, InferencePriceDefinition, InferenceProfile, InferenceProfileVersion,
        PlanSchemaRequest, SchemaPlan, ValidateSchemaRequest,
    },
    common::v1::{
        DomainRevision as ProtoDomainRevision, EtagPrecondition, GetMyAccessResponse,
        ResourceLifecycle as ProtoResourceLifecycle,
    },
};

use crate::{Error, Result};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResourceLifecycle {
    Active,
    Deprecated,
    Retired,
    Deleted,
}

impl TryFrom<ProtoResourceLifecycle> for ResourceLifecycle {
    type Error = &'static str;

    fn try_from(value: ProtoResourceLifecycle) -> std::result::Result<Self, Self::Error> {
        match value {
            ProtoResourceLifecycle::Active => Ok(Self::Active),
            ProtoResourceLifecycle::Deprecated => Ok(Self::Deprecated),
            ProtoResourceLifecycle::Retired => Ok(Self::Retired),
            ProtoResourceLifecycle::Deleted => Ok(Self::Deleted),
            ProtoResourceLifecycle::Unspecified => Err("resource lifecycle is unspecified"),
        }
    }
}

/// Complete/incomplete capability snapshot for UX gating. Server-side
/// authorization remains authoritative for every operation.
#[derive(Clone, Debug, Default)]
pub struct EffectiveCapabilities {
    values: HashSet<String>,
    complete: bool,
    warnings: Vec<String>,
}

impl EffectiveCapabilities {
    pub fn from_response(response: &GetMyAccessResponse) -> Self {
        Self {
            values: response
                .effective_capabilities
                .iter()
                .map(|value| value.trim().to_ascii_lowercase())
                .filter(|value| !value.is_empty())
                .collect(),
            complete: response.complete,
            warnings: response.warnings.clone(),
        }
    }

    pub fn has(&self, capability: &str) -> bool {
        self.values
            .contains(&capability.trim().to_ascii_lowercase())
    }

    pub fn complete(&self) -> bool {
        self.complete
    }

    pub fn warnings(&self) -> &[String] {
        &self.warnings
    }
}

/// Opaque schema plan evidence required for optimistic ApplySchema.
#[derive(Clone, Debug)]
pub struct SchemaPlanHandle {
    domain_id: String,
    plan_id: String,
    fingerprint: Vec<u8>,
    base_revision: ProtoDomainRevision,
}

impl SchemaPlanHandle {
    pub fn from_plan(plan: &SchemaPlan) -> Result<Self> {
        let base_revision = plan
            .base_revision
            .clone()
            .ok_or_else(|| Error::Message("schema plan requires a base revision".into()))?;
        if plan.domain_id.trim().is_empty()
            || plan.schema_plan_id.trim().is_empty()
            || plan.structural_fingerprint.is_empty()
        {
            return Err(Error::Message(
                "schema plan requires domain, plan id and fingerprint".into(),
            ));
        }
        Ok(Self {
            domain_id: plan.domain_id.clone(),
            plan_id: plan.schema_plan_id.clone(),
            fingerprint: plan.structural_fingerprint.clone(),
            base_revision,
        })
    }

    pub fn apply_request(&self, idempotency_key: impl Into<String>) -> Result<ApplySchemaRequest> {
        let idempotency_key = idempotency_key.into().trim().to_owned();
        if idempotency_key.is_empty() {
            return Err(Error::Message("idempotency key is required".into()));
        }
        Ok(ApplySchemaRequest {
            domain_id: self.domain_id.clone(),
            schema_plan_id: self.plan_id.clone(),
            expected_plan_fingerprint: self.fingerprint.clone(),
            expected_base_revision: Some(self.base_revision.clone()),
            idempotency_key,
        })
    }
}

pub fn validate_schema_request(
    domain_id: impl Into<String>,
    gwl: impl Into<String>,
    base_revision: Option<ProtoDomainRevision>,
) -> Result<ValidateSchemaRequest> {
    let domain_id = domain_id.into().trim().to_owned();
    let gwl = gwl.into();
    if domain_id.is_empty() || gwl.trim().is_empty() {
        return Err(Error::Message(
            "domain id and schema source are required".into(),
        ));
    }
    Ok(ValidateSchemaRequest {
        gwl,
        domain_id,
        base_revision,
    })
}

pub fn plan_schema_request(
    domain_id: impl Into<String>,
    gwl: impl Into<String>,
    base_revision: Option<ProtoDomainRevision>,
) -> Result<PlanSchemaRequest> {
    let domain_id = domain_id.into().trim().to_owned();
    let gwl = gwl.into();
    if domain_id.is_empty() || gwl.trim().is_empty() {
        return Err(Error::Message(
            "domain id and schema source are required".into(),
        ));
    }
    Ok(PlanSchemaRequest {
        domain_id,
        gwl,
        base_revision,
    })
}

macro_rules! etag_from {
    ($($kind:ty),+ $(,)?) => {$ (
        impl From<&$kind> for crate::catalog::OpaqueEtag {
            fn from(value: &$kind) -> Self {
                Self::from_server_bytes(value.etag.clone())
            }
        }
    )+ };
}

etag_from!(
    EmbeddingDefinition,
    EmbeddingDefinitionVersion,
    Analyzer,
    AnalyzerVersion,
    InferenceEndpoint,
    InferenceCatalogModel,
    InferenceCapability,
    InferencePriceDefinition,
    InferenceCatalogVersion,
    InferenceProfile,
    InferenceProfileVersion,
    InferenceCredentialMetadata,
    InferenceCredentialGrant,
    InferenceAuthorizationPolicy,
    InferenceBudgetPolicy,
    InferenceBudgetPolicyVersion,
);

pub fn etag_precondition(etag: &crate::catalog::OpaqueEtag) -> Option<EtagPrecondition> {
    etag.precondition()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_plan_handle_preserves_opaque_evidence() {
        let mut plan = SchemaPlan {
            schema_plan_id: "plan-1".into(),
            domain_id: "domain-1".into(),
            structural_fingerprint: vec![1, 2],
            base_revision: Some(ProtoDomainRevision {
                consistency_domain_id: "domain-1".into(),
                revision: 9,
            }),
            ..Default::default()
        };
        let handle = SchemaPlanHandle::from_plan(&plan).unwrap();
        plan.structural_fingerprint[0] = 9;
        let request = handle.apply_request("apply-1").unwrap();
        assert_eq!(request.expected_plan_fingerprint, vec![1, 2]);
        assert_eq!(request.expected_base_revision.unwrap().revision, 9);
    }

    #[test]
    fn capabilities_are_normalized_and_keep_completeness() {
        let access = GetMyAccessResponse {
            effective_capabilities: vec![" Query.Run ".into(), "schema.apply".into()],
            complete: false,
            warnings: vec!["partial".into()],
            ..Default::default()
        };
        let capabilities = EffectiveCapabilities::from_response(&access);
        assert!(capabilities.has("QUERY.RUN"));
        assert!(!capabilities.complete());
        assert_eq!(capabilities.warnings(), &["partial"]);
    }
}
