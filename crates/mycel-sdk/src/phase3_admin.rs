use std::collections::{HashMap, HashSet};

use mycel::admin::v1::{
    ActivateAnalyzerVersionRequest, ActivateAnalyzerVersionResponse,
    ActivateEmbeddingDefinitionVersionRequest, ActivateEmbeddingDefinitionVersionResponse,
    Analyzer, AnalyzerVersion, ApplySchemaResponse, CreateAnalyzerRequest, CreateAnalyzerResponse,
    CreateAnalyzerVersionRequest, CreateAnalyzerVersionResponse, CreateEmbeddingDefinitionRequest,
    CreateEmbeddingDefinitionResponse, CreateEmbeddingDefinitionVersionRequest,
    CreateEmbeddingDefinitionVersionResponse, CreateEmbeddingTypeRequest,
    CreateEmbeddingTypeResponse, CreateInferenceCredentialRequest,
    CreateInferenceCredentialResponse, DeleteAnalyzerRequest, DeleteAnalyzerResponse,
    DeleteEmbeddingDefinitionRequest, DeleteEmbeddingDefinitionResponse,
    DeleteEmbeddingTypeRequest, DeleteEmbeddingTypeResponse, DeprecateAnalyzerVersionRequest,
    DeprecateAnalyzerVersionResponse, DeprecateEmbeddingDefinitionVersionRequest,
    DeprecateEmbeddingDefinitionVersionResponse, DeprecateEmbeddingTypeRequest,
    DeprecateEmbeddingTypeResponse, EmbeddingDefinition, EmbeddingDefinitionVersion, EmbeddingType,
    EmbeddingTypeUsageClaim, GetAnalyzerRequest, GetAnalyzerVersionRequest,
    GetEmbeddingDefinitionRequest, GetEmbeddingDefinitionVersionRequest, GetEmbeddingTypeRequest,
    InferenceAttempt, InferenceAuthorizationPolicy, InferenceBudgetPolicy,
    InferenceBudgetPolicyVersion, InferenceCapability, InferenceCatalogModel,
    InferenceCatalogVersion, InferenceCredentialGrant, InferenceCredentialMetadata,
    InferenceEndpoint, InferencePriceDefinition, InferenceProfile, InferenceProfileVersion,
    ListAnalyzerUsageRequest, ListAnalyzerVersionsRequest, ListAnalyzersRequest,
    ListEmbeddingDefinitionUsageRequest, ListEmbeddingDefinitionVersionsRequest,
    ListEmbeddingDefinitionsRequest, ListEmbeddingTypeUsageClaimsRequest,
    ListEmbeddingTypesRequest, ListInferenceAttemptsRequest,
    ListInferenceAuthorizationPoliciesRequest, ListInferenceBudgetPoliciesRequest,
    ListInferenceBudgetPolicyVersionsRequest, ListInferenceCapabilitiesRequest,
    ListInferenceCatalogVersionsRequest, ListInferenceCredentialGrantsRequest,
    ListInferenceCredentialsRequest, ListInferenceEndpointsRequest, ListInferenceModelsRequest,
    ListInferencePriceDefinitionsRequest, ListInferenceProfileVersionsRequest,
    ListInferenceProfilesRequest, PlanSchemaRequest, PlanSchemaResponse,
    ReactivateAnalyzerVersionRequest, ReactivateAnalyzerVersionResponse,
    ReactivateEmbeddingDefinitionVersionRequest, ReactivateEmbeddingDefinitionVersionResponse,
    ReactivateEmbeddingTypeRequest, ReactivateEmbeddingTypeResponse,
    ReconcileEmbeddingTypeUsageClaimsRequest, ReconcileEmbeddingTypeUsageClaimsResponse,
    RetireAnalyzerVersionRequest, RetireAnalyzerVersionResponse,
    RetireEmbeddingDefinitionVersionRequest, RetireEmbeddingDefinitionVersionResponse,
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

    pub async fn create_managed_analyzer(
        &mut self,
        request: CreateAnalyzerRequest,
    ) -> Result<CreateAnalyzerResponse> {
        authenticated_unary!(self, request, analyzers, create_analyzer)
    }

    pub async fn get_managed_analyzer(
        &mut self,
        scope: mycel::common::v1::ResourceScope,
        analyzer_id: impl Into<String>,
    ) -> Result<Analyzer> {
        let response = authenticated_unary!(
            self,
            GetAnalyzerRequest {
                scope: Some(scope),
                analyzer_id: analyzer_id.into(),
            },
            analyzers,
            get_analyzer
        )?;
        response
            .analyzer
            .ok_or_else(|| Error::Message("analyzer response did not include a resource".into()))
    }

    pub async fn create_managed_analyzer_version(
        &mut self,
        current: &Analyzer,
        mut request: CreateAnalyzerVersionRequest,
    ) -> Result<CreateAnalyzerVersionResponse> {
        request.scope = current.scope.clone();
        request.analyzer_id = current.analyzer_id.clone();
        request.analyzer_precondition = analyzer_precondition(current)?;
        authenticated_unary!(self, request, analyzers, create_analyzer_version)
    }

    pub async fn get_managed_analyzer_version(
        &mut self,
        scope: mycel::common::v1::ResourceScope,
        analyzer_version_id: impl Into<String>,
    ) -> Result<AnalyzerVersion> {
        let response = authenticated_unary!(
            self,
            GetAnalyzerVersionRequest {
                scope: Some(scope),
                analyzer_version_id: analyzer_version_id.into(),
            },
            analyzers,
            get_analyzer_version
        )?;
        response.analyzer_version.ok_or_else(|| {
            Error::Message("analyzer version response did not include a resource".into())
        })
    }

    pub async fn activate_managed_analyzer_version(
        &mut self,
        current: &AnalyzerVersion,
        idempotency_key: impl Into<String>,
    ) -> Result<ActivateAnalyzerVersionResponse> {
        authenticated_unary!(
            self,
            ActivateAnalyzerVersionRequest {
                scope: current.scope.clone(),
                analyzer_version_id: current.analyzer_version_id.clone(),
                precondition: analyzer_version_precondition(current)?,
                idempotency_key: idempotency_key.into(),
            },
            analyzers,
            activate_analyzer_version
        )
    }

    pub async fn deprecate_managed_analyzer_version(
        &mut self,
        current: &AnalyzerVersion,
        reason: impl Into<String>,
        idempotency_key: impl Into<String>,
    ) -> Result<DeprecateAnalyzerVersionResponse> {
        authenticated_unary!(
            self,
            DeprecateAnalyzerVersionRequest {
                scope: current.scope.clone(),
                analyzer_version_id: current.analyzer_version_id.clone(),
                reason: reason.into(),
                precondition: analyzer_version_precondition(current)?,
                idempotency_key: idempotency_key.into(),
            },
            analyzers,
            deprecate_analyzer_version
        )
    }

    pub async fn reactivate_managed_analyzer_version(
        &mut self,
        current: &AnalyzerVersion,
        idempotency_key: impl Into<String>,
    ) -> Result<ReactivateAnalyzerVersionResponse> {
        authenticated_unary!(
            self,
            ReactivateAnalyzerVersionRequest {
                scope: current.scope.clone(),
                analyzer_version_id: current.analyzer_version_id.clone(),
                precondition: analyzer_version_precondition(current)?,
                idempotency_key: idempotency_key.into(),
            },
            analyzers,
            reactivate_analyzer_version
        )
    }

    pub async fn retire_managed_analyzer_version(
        &mut self,
        current: &AnalyzerVersion,
        idempotency_key: impl Into<String>,
    ) -> Result<RetireAnalyzerVersionResponse> {
        authenticated_unary!(
            self,
            RetireAnalyzerVersionRequest {
                scope: current.scope.clone(),
                analyzer_version_id: current.analyzer_version_id.clone(),
                precondition: analyzer_version_precondition(current)?,
                idempotency_key: idempotency_key.into(),
            },
            analyzers,
            retire_analyzer_version
        )
    }

    pub async fn delete_managed_analyzer(
        &mut self,
        current: &Analyzer,
        idempotency_key: impl Into<String>,
    ) -> Result<DeleteAnalyzerResponse> {
        authenticated_unary!(
            self,
            DeleteAnalyzerRequest {
                scope: current.scope.clone(),
                analyzer_id: current.analyzer_id.clone(),
                precondition: analyzer_precondition(current)?,
                idempotency_key: idempotency_key.into(),
            },
            analyzers,
            delete_analyzer
        )
    }

    pub async fn create_managed_embedding_definition(
        &mut self,
        request: CreateEmbeddingDefinitionRequest,
    ) -> Result<CreateEmbeddingDefinitionResponse> {
        authenticated_unary!(
            self,
            request,
            embedding_definitions,
            create_embedding_definition
        )
    }

    pub async fn get_managed_embedding_definition(
        &mut self,
        scope: mycel::common::v1::ResourceScope,
        embedding_definition_id: impl Into<String>,
    ) -> Result<EmbeddingDefinition> {
        let response = authenticated_unary!(
            self,
            GetEmbeddingDefinitionRequest {
                scope: Some(scope),
                embedding_definition_id: embedding_definition_id.into(),
            },
            embedding_definitions,
            get_embedding_definition
        )?;
        response.embedding_definition.ok_or_else(|| {
            Error::Message("embedding definition response did not include a resource".into())
        })
    }

    pub async fn create_managed_embedding_definition_version(
        &mut self,
        current: &EmbeddingDefinition,
        mut request: CreateEmbeddingDefinitionVersionRequest,
    ) -> Result<CreateEmbeddingDefinitionVersionResponse> {
        request.scope = current.scope.clone();
        request.embedding_definition_id = current.embedding_definition_id.clone();
        request.definition_precondition = embedding_definition_precondition(current)?;
        authenticated_unary!(
            self,
            request,
            embedding_definitions,
            create_embedding_definition_version
        )
    }

    pub async fn get_managed_embedding_definition_version(
        &mut self,
        scope: mycel::common::v1::ResourceScope,
        embedding_definition_version_id: impl Into<String>,
    ) -> Result<EmbeddingDefinitionVersion> {
        let response = authenticated_unary!(
            self,
            GetEmbeddingDefinitionVersionRequest {
                scope: Some(scope),
                embedding_definition_version_id: embedding_definition_version_id.into(),
            },
            embedding_definitions,
            get_embedding_definition_version
        )?;
        response.embedding_definition_version.ok_or_else(|| {
            Error::Message(
                "embedding definition version response did not include a resource".into(),
            )
        })
    }

    pub async fn activate_managed_embedding_definition_version(
        &mut self,
        current: &EmbeddingDefinitionVersion,
        idempotency_key: impl Into<String>,
    ) -> Result<ActivateEmbeddingDefinitionVersionResponse> {
        authenticated_unary!(
            self,
            ActivateEmbeddingDefinitionVersionRequest {
                scope: current.scope.clone(),
                embedding_definition_version_id: current.embedding_definition_version_id.clone(),
                precondition: embedding_definition_version_precondition(current)?,
                idempotency_key: idempotency_key.into(),
            },
            embedding_definitions,
            activate_embedding_definition_version
        )
    }

    pub async fn deprecate_managed_embedding_definition_version(
        &mut self,
        current: &EmbeddingDefinitionVersion,
        reason: impl Into<String>,
        idempotency_key: impl Into<String>,
    ) -> Result<DeprecateEmbeddingDefinitionVersionResponse> {
        authenticated_unary!(
            self,
            DeprecateEmbeddingDefinitionVersionRequest {
                scope: current.scope.clone(),
                embedding_definition_version_id: current.embedding_definition_version_id.clone(),
                reason: reason.into(),
                precondition: embedding_definition_version_precondition(current)?,
                idempotency_key: idempotency_key.into(),
            },
            embedding_definitions,
            deprecate_embedding_definition_version
        )
    }

    pub async fn reactivate_managed_embedding_definition_version(
        &mut self,
        current: &EmbeddingDefinitionVersion,
        idempotency_key: impl Into<String>,
    ) -> Result<ReactivateEmbeddingDefinitionVersionResponse> {
        authenticated_unary!(
            self,
            ReactivateEmbeddingDefinitionVersionRequest {
                scope: current.scope.clone(),
                embedding_definition_version_id: current.embedding_definition_version_id.clone(),
                precondition: embedding_definition_version_precondition(current)?,
                idempotency_key: idempotency_key.into(),
            },
            embedding_definitions,
            reactivate_embedding_definition_version
        )
    }

    pub async fn retire_managed_embedding_definition_version(
        &mut self,
        current: &EmbeddingDefinitionVersion,
        idempotency_key: impl Into<String>,
    ) -> Result<RetireEmbeddingDefinitionVersionResponse> {
        authenticated_unary!(
            self,
            RetireEmbeddingDefinitionVersionRequest {
                scope: current.scope.clone(),
                embedding_definition_version_id: current.embedding_definition_version_id.clone(),
                precondition: embedding_definition_version_precondition(current)?,
                idempotency_key: idempotency_key.into(),
            },
            embedding_definitions,
            retire_embedding_definition_version
        )
    }

    pub async fn delete_managed_embedding_definition(
        &mut self,
        current: &EmbeddingDefinition,
        idempotency_key: impl Into<String>,
    ) -> Result<DeleteEmbeddingDefinitionResponse> {
        authenticated_unary!(
            self,
            DeleteEmbeddingDefinitionRequest {
                scope: current.scope.clone(),
                embedding_definition_id: current.embedding_definition_id.clone(),
                precondition: embedding_definition_precondition(current)?,
                idempotency_key: idempotency_key.into(),
            },
            embedding_definitions,
            delete_embedding_definition
        )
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
        list_all_embedding_definition_usage,
        ListEmbeddingDefinitionUsageRequest,
        mycel::common::v1::UsageReference,
        embedding_definitions,
        list_embedding_definition_usage,
        usage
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
        list_all_analyzer_usage,
        ListAnalyzerUsageRequest,
        mycel::common::v1::UsageReference,
        analyzers,
        list_analyzer_usage,
        usage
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

fn analyzer_precondition(
    current: &Analyzer,
) -> Result<Option<mycel::common::v1::EtagPrecondition>> {
    required_precondition(OpaqueEtag::from(current), "analyzer")
}

fn analyzer_version_precondition(
    current: &AnalyzerVersion,
) -> Result<Option<mycel::common::v1::EtagPrecondition>> {
    required_precondition(OpaqueEtag::from(current), "analyzer version")
}

fn embedding_definition_precondition(
    current: &EmbeddingDefinition,
) -> Result<Option<mycel::common::v1::EtagPrecondition>> {
    required_precondition(OpaqueEtag::from(current), "embedding definition")
}

fn embedding_definition_version_precondition(
    current: &EmbeddingDefinitionVersion,
) -> Result<Option<mycel::common::v1::EtagPrecondition>> {
    required_precondition(OpaqueEtag::from(current), "embedding definition version")
}

fn embedding_type_precondition(
    current: &EmbeddingType,
) -> Result<Option<mycel::common::v1::EtagPrecondition>> {
    required_precondition(OpaqueEtag::from(current), "embedding type")
}

fn required_precondition(
    etag: OpaqueEtag,
    resource: &str,
) -> Result<Option<mycel::common::v1::EtagPrecondition>> {
    etag.precondition()
        .map(Some)
        .ok_or_else(|| Error::Message(format!("{resource} did not include an etag")))
}

fn install_write_only_secret(target: &mut Vec<u8>, secret: &mut Vec<u8>) {
    target.fill(0);
    *target = std::mem::take(secret);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn analyzer_mutations_require_server_etags() {
        assert!(analyzer_precondition(&Analyzer::default()).is_err());
        assert!(analyzer_version_precondition(&AnalyzerVersion::default()).is_err());
        assert_eq!(
            analyzer_precondition(&Analyzer {
                etag: vec![7],
                ..Default::default()
            })
            .unwrap()
            .unwrap()
            .etag,
            vec![7]
        );
    }

    #[test]
    fn embedding_definition_mutations_require_server_etags() {
        assert!(embedding_definition_precondition(&EmbeddingDefinition::default()).is_err());
        assert!(
            embedding_definition_version_precondition(&EmbeddingDefinitionVersion::default())
                .is_err()
        );
        assert_eq!(
            embedding_definition_version_precondition(&EmbeddingDefinitionVersion {
                etag: vec![8],
                ..Default::default()
            })
            .unwrap()
            .unwrap()
            .etag,
            vec![8]
        );
    }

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
