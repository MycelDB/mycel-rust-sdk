use std::collections::{HashMap, HashSet};

use mycel::admin::v1::{
    Analyzer, AnalyzerVersion, ApplySchemaResponse, CreateEmbeddingTypeRequest,
    CreateEmbeddingTypeResponse, CreateInferenceCredentialRequest,
    CreateInferenceCredentialResponse, DeleteEmbeddingTypeRequest, DeleteEmbeddingTypeResponse,
    DeprecateEmbeddingTypeRequest, DeprecateEmbeddingTypeResponse, EmbeddingDefinition,
    EmbeddingDefinitionVersion, EmbeddingType, EmbeddingTypeUsageClaim, GetEmbeddingTypeRequest,
    InferenceAttempt, InferenceAuthorizationPolicy, InferenceBudgetPolicy,
    InferenceBudgetPolicyVersion, InferenceCapability, InferenceCatalogModel,
    InferenceCatalogVersion, InferenceCredentialGrant, InferenceCredentialMetadata,
    InferenceEndpoint, InferencePriceDefinition, InferenceProfile, InferenceProfileVersion,
    ListAnalyzerVersionsRequest, ListAnalyzersRequest, ListEmbeddingDefinitionVersionsRequest,
    ListEmbeddingDefinitionsRequest, ListEmbeddingTypeUsageClaimsRequest,
    ListEmbeddingTypesRequest, ListInferenceAttemptsRequest,
    ListInferenceAuthorizationPoliciesRequest, ListInferenceBudgetPoliciesRequest,
    ListInferenceBudgetPolicyVersionsRequest, ListInferenceCapabilitiesRequest,
    ListInferenceCatalogVersionsRequest, ListInferenceCredentialGrantsRequest,
    ListInferenceCredentialsRequest, ListInferenceEndpointsRequest, ListInferenceModelsRequest,
    ListInferencePriceDefinitionsRequest, ListInferenceProfileVersionsRequest,
    ListInferenceProfilesRequest, PlanSchemaRequest, PlanSchemaResponse,
    ReactivateEmbeddingTypeRequest, ReactivateEmbeddingTypeResponse,
    ReconcileEmbeddingTypeUsageClaimsRequest, ReconcileEmbeddingTypeUsageClaimsResponse,
    RetireEmbeddingTypeRequest, RetireEmbeddingTypeResponse, RotateInferenceCredentialRequest,
    RotateInferenceCredentialResponse, UpdateEmbeddingTypeMetadataRequest,
    UpdateEmbeddingTypeMetadataResponse, ValidateSchemaRequest, ValidateSchemaResponse,
};

use crate::{
    admin::AdminClient, catalog::OpaqueEtag, error::Result, phase3::SchemaPlanHandle, Error,
};

macro_rules! authenticated_unary {
    ($client_self:ident, $request:expr, $service:ident, $rpc:ident) => {{
        let request = $request;
        $client_self
            .authenticated_call(|client| {
                let request = request.clone();
                Box::pin(async move {
                    let authenticated = client.auth_request(request);
                    client
                        .$service
                        .$rpc(authenticated)
                        .await
                        .map(|response| response.into_inner())
                })
            })
            .await
    }};
}

macro_rules! list_all {
    ($name:ident, $request:ty, $item:ty, $client:ident, $rpc:ident, $items:ident) => {
        pub async fn $name(&mut self, request: Option<$request>) -> Result<Vec<$item>> {
            let mut request = request.unwrap_or_default();
            let mut items = Vec::new();
            let mut seen_page_tokens = HashSet::new();
            loop {
                let response = self
                    .authenticated_call(|client| {
                        let request = request.clone();
                        Box::pin(async move {
                            let authenticated = client.auth_request(request);
                            client
                                .$client
                                .$rpc(authenticated)
                                .await
                                .map(|response| response.into_inner())
                        })
                    })
                    .await?;
                items.extend(response.$items);
                if response.next_page_token.is_empty() {
                    return Ok(items);
                }
                if !seen_page_tokens.insert(response.next_page_token.clone()) {
                    return Err(crate::Error::Message(
                        "pagination returned a repeated page token".into(),
                    ));
                }
                request.page_token = response.next_page_token;
            }
        }
    };
}

impl AdminClient {
    pub async fn validate_domain_schema(
        &mut self,
        request: ValidateSchemaRequest,
    ) -> Result<ValidateSchemaResponse> {
        self.authenticated_call(|client| {
            let request = request.clone();
            Box::pin(async move {
                let authenticated = client.auth_request(request);
                client
                    .schema
                    .validate_schema(authenticated)
                    .await
                    .map(|response| response.into_inner())
            })
        })
        .await
    }

    pub async fn plan_domain_schema(
        &mut self,
        request: PlanSchemaRequest,
    ) -> Result<(PlanSchemaResponse, SchemaPlanHandle)> {
        let response = self
            .authenticated_call(|client| {
                let request = request.clone();
                Box::pin(async move {
                    let authenticated = client.auth_request(request);
                    client
                        .schema
                        .plan_schema(authenticated)
                        .await
                        .map(|response| response.into_inner())
                })
            })
            .await?;
        let plan = response
            .plan
            .as_ref()
            .ok_or_else(|| Error::Message("schema plan response did not include a plan".into()))?;
        let handle = SchemaPlanHandle::from_plan(plan)?;
        Ok((response, handle))
    }

    pub async fn apply_domain_schema_plan(
        &mut self,
        handle: &SchemaPlanHandle,
        idempotency_key: impl Into<String>,
    ) -> Result<ApplySchemaResponse> {
        let request = handle.apply_request(idempotency_key)?;
        self.authenticated_call(|client| {
            let request = request.clone();
            Box::pin(async move {
                let authenticated = client.auth_request(request);
                client
                    .schema
                    .apply_schema(authenticated)
                    .await
                    .map(|response| response.into_inner())
            })
        })
        .await
    }

    pub async fn create_managed_embedding_type(
        &mut self,
        request: CreateEmbeddingTypeRequest,
    ) -> Result<CreateEmbeddingTypeResponse> {
        authenticated_unary!(self, request, embedding_types, create_embedding_type)
    }

    pub async fn get_managed_embedding_type(
        &mut self,
        embedding_type_id: impl Into<String>,
    ) -> Result<EmbeddingType> {
        let response = authenticated_unary!(
            self,
            GetEmbeddingTypeRequest {
                embedding_type_id: embedding_type_id.into(),
            },
            embedding_types,
            get_embedding_type
        )?;
        response.embedding_type.ok_or_else(|| {
            Error::Message("embedding type response did not include a resource".into())
        })
    }

    pub async fn update_managed_embedding_type_metadata(
        &mut self,
        current: &EmbeddingType,
        display_name: impl Into<String>,
        description: impl Into<String>,
        labels: HashMap<String, String>,
        idempotency_key: impl Into<String>,
    ) -> Result<UpdateEmbeddingTypeMetadataResponse> {
        authenticated_unary!(
            self,
            UpdateEmbeddingTypeMetadataRequest {
                embedding_type_id: current.embedding_type_id.clone(),
                display_name: display_name.into(),
                description: description.into(),
                labels,
                precondition: embedding_type_precondition(current)?,
                idempotency_key: idempotency_key.into(),
            },
            embedding_types,
            update_embedding_type_metadata
        )
    }

    pub async fn deprecate_managed_embedding_type(
        &mut self,
        current: &EmbeddingType,
        reason: impl Into<String>,
        idempotency_key: impl Into<String>,
    ) -> Result<DeprecateEmbeddingTypeResponse> {
        authenticated_unary!(
            self,
            DeprecateEmbeddingTypeRequest {
                embedding_type_id: current.embedding_type_id.clone(),
                reason: reason.into(),
                precondition: embedding_type_precondition(current)?,
                idempotency_key: idempotency_key.into(),
            },
            embedding_types,
            deprecate_embedding_type
        )
    }

    pub async fn reactivate_managed_embedding_type(
        &mut self,
        current: &EmbeddingType,
        idempotency_key: impl Into<String>,
    ) -> Result<ReactivateEmbeddingTypeResponse> {
        authenticated_unary!(
            self,
            ReactivateEmbeddingTypeRequest {
                embedding_type_id: current.embedding_type_id.clone(),
                precondition: embedding_type_precondition(current)?,
                idempotency_key: idempotency_key.into(),
            },
            embedding_types,
            reactivate_embedding_type
        )
    }

    pub async fn retire_managed_embedding_type(
        &mut self,
        current: &EmbeddingType,
        idempotency_key: impl Into<String>,
    ) -> Result<RetireEmbeddingTypeResponse> {
        authenticated_unary!(
            self,
            RetireEmbeddingTypeRequest {
                embedding_type_id: current.embedding_type_id.clone(),
                precondition: embedding_type_precondition(current)?,
                idempotency_key: idempotency_key.into(),
            },
            embedding_types,
            retire_embedding_type
        )
    }

    pub async fn delete_managed_embedding_type(
        &mut self,
        current: &EmbeddingType,
        idempotency_key: impl Into<String>,
    ) -> Result<DeleteEmbeddingTypeResponse> {
        authenticated_unary!(
            self,
            DeleteEmbeddingTypeRequest {
                embedding_type_id: current.embedding_type_id.clone(),
                precondition: embedding_type_precondition(current)?,
                idempotency_key: idempotency_key.into(),
            },
            embedding_types,
            delete_embedding_type
        )
    }

    pub async fn reconcile_managed_embedding_type_usage_claims(
        &mut self,
        embedding_type_id: impl Into<String>,
        owner_partition_ids: Vec<String>,
        idempotency_key: impl Into<String>,
    ) -> Result<ReconcileEmbeddingTypeUsageClaimsResponse> {
        authenticated_unary!(
            self,
            ReconcileEmbeddingTypeUsageClaimsRequest {
                embedding_type_id: embedding_type_id.into(),
                owner_partition_ids,
                idempotency_key: idempotency_key.into(),
            },
            embedding_types,
            reconcile_embedding_type_usage_claims
        )
    }

    list_all!(
        list_all_embedding_types,
        ListEmbeddingTypesRequest,
        EmbeddingType,
        embedding_types,
        list_embedding_types,
        embedding_types
    );
    list_all!(
        list_all_embedding_type_usage_claims,
        ListEmbeddingTypeUsageClaimsRequest,
        EmbeddingTypeUsageClaim,
        embedding_types,
        list_embedding_type_usage_claims,
        usage_claims
    );
    list_all!(
        list_all_embedding_definitions,
        ListEmbeddingDefinitionsRequest,
        EmbeddingDefinition,
        embedding_definitions,
        list_embedding_definitions,
        embedding_definitions
    );
    list_all!(
        list_all_embedding_definition_versions,
        ListEmbeddingDefinitionVersionsRequest,
        EmbeddingDefinitionVersion,
        embedding_definitions,
        list_embedding_definition_versions,
        embedding_definition_versions
    );
    list_all!(
        list_all_analyzers,
        ListAnalyzersRequest,
        Analyzer,
        analyzers,
        list_analyzers,
        analyzers
    );
    list_all!(
        list_all_analyzer_versions,
        ListAnalyzerVersionsRequest,
        AnalyzerVersion,
        analyzers,
        list_analyzer_versions,
        analyzer_versions
    );
    list_all!(
        list_all_inference_endpoints,
        ListInferenceEndpointsRequest,
        InferenceEndpoint,
        inference_catalog,
        list_inference_endpoints,
        inference_endpoints
    );
    list_all!(
        list_all_inference_models,
        ListInferenceModelsRequest,
        InferenceCatalogModel,
        inference_catalog,
        list_inference_models,
        inference_models
    );
    list_all!(
        list_all_inference_capabilities,
        ListInferenceCapabilitiesRequest,
        InferenceCapability,
        inference_catalog,
        list_inference_capabilities,
        inference_capabilities
    );
    list_all!(
        list_all_inference_price_definitions,
        ListInferencePriceDefinitionsRequest,
        InferencePriceDefinition,
        inference_catalog,
        list_inference_price_definitions,
        inference_price_definitions
    );
    list_all!(
        list_all_inference_catalog_versions,
        ListInferenceCatalogVersionsRequest,
        InferenceCatalogVersion,
        inference_catalog,
        list_inference_catalog_versions,
        inference_catalog_versions
    );
    list_all!(
        list_all_managed_inference_profiles,
        ListInferenceProfilesRequest,
        InferenceProfile,
        managed_inference_profiles,
        list_inference_profiles,
        inference_profiles
    );
    list_all!(
        list_all_managed_inference_profile_versions,
        ListInferenceProfileVersionsRequest,
        InferenceProfileVersion,
        managed_inference_profiles,
        list_inference_profile_versions,
        inference_profile_versions
    );
    list_all!(
        list_all_managed_inference_credentials,
        ListInferenceCredentialsRequest,
        InferenceCredentialMetadata,
        managed_inference_credentials,
        list_inference_credentials,
        credentials
    );
    list_all!(
        list_all_inference_credential_grants,
        ListInferenceCredentialGrantsRequest,
        InferenceCredentialGrant,
        inference_authorization,
        list_inference_credential_grants,
        grants
    );
    list_all!(
        list_all_inference_authorization_policies,
        ListInferenceAuthorizationPoliciesRequest,
        InferenceAuthorizationPolicy,
        inference_authorization,
        list_inference_authorization_policies,
        policies
    );
    list_all!(
        list_all_inference_budget_policies,
        ListInferenceBudgetPoliciesRequest,
        InferenceBudgetPolicy,
        inference_budgets,
        list_inference_budget_policies,
        inference_budget_policies
    );
    list_all!(
        list_all_inference_budget_policy_versions,
        ListInferenceBudgetPolicyVersionsRequest,
        InferenceBudgetPolicyVersion,
        inference_budgets,
        list_inference_budget_policy_versions,
        inference_budget_policy_versions
    );
    list_all!(
        list_all_inference_attempts,
        ListInferenceAttemptsRequest,
        InferenceAttempt,
        inference_attempts,
        list_inference_attempts,
        attempts
    );

    /// Sends secret material only in the create request and empties the
    /// caller-owned buffer before awaiting the RPC.
    pub async fn create_managed_inference_credential(
        &mut self,
        mut request: CreateInferenceCredentialRequest,
        secret: &mut Vec<u8>,
    ) -> Result<CreateInferenceCredentialResponse> {
        install_write_only_secret(&mut request.secret_value, secret);
        self.authenticated_call(|client| {
            let request = request.clone();
            Box::pin(async move {
                let authenticated = client.auth_request(request);
                client
                    .managed_inference_credentials
                    .create_inference_credential(authenticated)
                    .await
                    .map(|response| response.into_inner())
            })
        })
        .await
    }

    /// Sends secret material only in the rotate request and empties the
    /// caller-owned buffer before awaiting the RPC.
    pub async fn rotate_managed_inference_credential(
        &mut self,
        mut request: RotateInferenceCredentialRequest,
        secret: &mut Vec<u8>,
    ) -> Result<RotateInferenceCredentialResponse> {
        install_write_only_secret(&mut request.secret_value, secret);
        self.authenticated_call(|client| {
            let request = request.clone();
            Box::pin(async move {
                let authenticated = client.auth_request(request);
                client
                    .managed_inference_credentials
                    .rotate_inference_credential(authenticated)
                    .await
                    .map(|response| response.into_inner())
            })
        })
        .await
    }
}

fn embedding_type_precondition(
    current: &EmbeddingType,
) -> Result<Option<mycel::common::v1::EtagPrecondition>> {
    let etag = OpaqueEtag::from(current);
    etag.precondition()
        .map(Some)
        .ok_or_else(|| Error::Message("embedding type did not include an etag".into()))
}

fn install_write_only_secret(target: &mut Vec<u8>, secret: &mut Vec<u8>) {
    target.fill(0);
    *target = std::mem::take(secret);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedding_type_mutations_require_server_etags() {
        assert!(embedding_type_precondition(&EmbeddingType::default()).is_err());
        let precondition = embedding_type_precondition(&EmbeddingType {
            etag: vec![4, 2],
            ..Default::default()
        })
        .unwrap()
        .unwrap();
        assert_eq!(precondition.etag, vec![4, 2]);
    }

    #[test]
    fn write_only_secret_empties_the_caller_buffer() {
        let mut target = b"embedded".to_vec();
        let mut secret = b"replacement".to_vec();
        install_write_only_secret(&mut target, &mut secret);
        assert_eq!(target, b"replacement");
        assert!(secret.is_empty());
    }
}
