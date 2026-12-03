use std::collections::HashSet;

use mycel::admin::v1::{
    Analyzer, AnalyzerVersion, ApplySchemaResponse, CreateInferenceCredentialRequest,
    CreateInferenceCredentialResponse, EmbeddingDefinition, EmbeddingDefinitionVersion,
    EmbeddingTypeUsageClaim, InferenceAttempt, InferenceAuthorizationPolicy, InferenceBudgetPolicy,
    InferenceBudgetPolicyVersion, InferenceCapability, InferenceCatalogModel,
    InferenceCatalogVersion, InferenceCredentialGrant, InferenceCredentialMetadata,
    InferenceEndpoint, InferencePriceDefinition, InferenceProfile, InferenceProfileVersion,
    ListAnalyzerVersionsRequest, ListAnalyzersRequest, ListEmbeddingDefinitionVersionsRequest,
    ListEmbeddingDefinitionsRequest, ListEmbeddingTypeUsageClaimsRequest,
    ListInferenceAttemptsRequest, ListInferenceAuthorizationPoliciesRequest,
    ListInferenceBudgetPoliciesRequest, ListInferenceBudgetPolicyVersionsRequest,
    ListInferenceCapabilitiesRequest, ListInferenceCatalogVersionsRequest,
    ListInferenceCredentialGrantsRequest, ListInferenceCredentialsRequest,
    ListInferenceEndpointsRequest, ListInferenceModelsRequest,
    ListInferencePriceDefinitionsRequest, ListInferenceProfileVersionsRequest,
    ListInferenceProfilesRequest, PlanSchemaRequest, PlanSchemaResponse,
    RotateInferenceCredentialRequest, RotateInferenceCredentialResponse, ValidateSchemaRequest,
    ValidateSchemaResponse,
};

use crate::{admin::AdminClient, error::Result, phase3::SchemaPlanHandle, Error};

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

fn install_write_only_secret(target: &mut Vec<u8>, secret: &mut Vec<u8>) {
    target.fill(0);
    *target = std::mem::take(secret);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_only_secret_empties_the_caller_buffer() {
        let mut target = b"embedded".to_vec();
        let mut secret = b"replacement".to_vec();
        install_write_only_secret(&mut target, &mut secret);
        assert_eq!(target, b"replacement");
        assert!(secret.is_empty());
    }
}
