use std::collections::{HashMap, HashSet};

use mycel::admin::v1::{
    create_inference_catalog_version_request, inference_catalog_version,
    ActivateAnalyzerVersionRequest, ActivateAnalyzerVersionResponse,
    ActivateEmbeddingDefinitionVersionRequest, ActivateEmbeddingDefinitionVersionResponse,
    ActivateInferenceBudgetPolicyVersionRequest, ActivateInferenceBudgetPolicyVersionResponse,
    ActivateInferenceCatalogVersionRequest, ActivateInferenceCatalogVersionResponse,
    ActivateInferenceProfileVersionRequest, ActivateInferenceProfileVersionResponse, Analyzer,
    AnalyzerVersion, ApplySchemaResponse, CreateAnalyzerRequest, CreateAnalyzerResponse,
    CreateAnalyzerVersionRequest, CreateAnalyzerVersionResponse, CreateEmbeddingDefinitionRequest,
    CreateEmbeddingDefinitionResponse, CreateEmbeddingDefinitionVersionRequest,
    CreateEmbeddingDefinitionVersionResponse, CreateEmbeddingTypeRequest,
    CreateEmbeddingTypeResponse, CreateInferenceAuthorizationPolicyRequest,
    CreateInferenceAuthorizationPolicyResponse, CreateInferenceBudgetPolicyRequest,
    CreateInferenceBudgetPolicyResponse, CreateInferenceBudgetPolicyVersionRequest,
    CreateInferenceBudgetPolicyVersionResponse, CreateInferenceCapabilityRequest,
    CreateInferenceCapabilityResponse, CreateInferenceCatalogVersionRequest,
    CreateInferenceCatalogVersionResponse, CreateInferenceCredentialGrantRequest,
    CreateInferenceCredentialGrantResponse, CreateInferenceCredentialRequest,
    CreateInferenceCredentialResponse, CreateInferenceEndpointRequest,
    CreateInferenceEndpointResponse, CreateInferenceModelRequest, CreateInferenceModelResponse,
    CreateInferencePriceDefinitionRequest, CreateInferencePriceDefinitionResponse,
    CreateInferenceProfileRequest, CreateInferenceProfileResponse,
    CreateInferenceProfileVersionRequest, CreateInferenceProfileVersionResponse,
    DeleteAnalyzerRequest, DeleteAnalyzerResponse, DeleteEmbeddingDefinitionRequest,
    DeleteEmbeddingDefinitionResponse, DeleteEmbeddingTypeRequest, DeleteEmbeddingTypeResponse,
    DeleteInferenceCredentialRequest, DeleteInferenceCredentialResponse,
    DeleteInferenceProfileRequest, DeleteInferenceProfileResponse, DeprecateAnalyzerVersionRequest,
    DeprecateAnalyzerVersionResponse, DeprecateEmbeddingDefinitionVersionRequest,
    DeprecateEmbeddingDefinitionVersionResponse, DeprecateEmbeddingTypeRequest,
    DeprecateEmbeddingTypeResponse, DeprecateInferenceProfileVersionRequest,
    DeprecateInferenceProfileVersionResponse, EmbeddingDefinition, EmbeddingDefinitionVersion,
    EmbeddingType, EmbeddingTypeUsageClaim, ExpireInferenceAuthorizationPolicyRequest,
    ExpireInferenceAuthorizationPolicyResponse, GetAnalyzerRequest, GetAnalyzerVersionRequest,
    GetEmbeddingDefinitionRequest, GetEmbeddingDefinitionVersionRequest, GetEmbeddingTypeRequest,
    GetInferenceAuthorizationPolicyRequest, GetInferenceBudgetPolicyRequest,
    GetInferenceBudgetPolicyVersionRequest, GetInferenceBudgetUsageRequest,
    GetInferenceBudgetUsageResponse, GetInferenceCapabilityRequest,
    GetInferenceCatalogVersionRequest, GetInferenceCredentialGrantRequest,
    GetInferenceCredentialMetadataRequest, GetInferenceEndpointRequest, GetInferenceModelRequest,
    GetInferencePriceDefinitionRequest, GetInferenceProfileRequest,
    GetInferenceProfileVersionRequest, InferenceAttempt, InferenceAuthorizationPolicy,
    InferenceBudgetPolicy, InferenceBudgetPolicyVersion, InferenceCapability,
    InferenceCatalogModel, InferenceCatalogResourceKind, InferenceCatalogVersion,
    InferenceCredentialGrant, InferenceCredentialMetadata, InferenceEndpoint,
    InferenceModelVersion, InferencePriceDefinition, InferenceProfile, InferenceProfileVersion,
    ListAnalyzerUsageRequest, ListAnalyzerVersionsRequest, ListAnalyzersRequest,
    ListEmbeddingDefinitionUsageRequest, ListEmbeddingDefinitionVersionsRequest,
    ListEmbeddingDefinitionsRequest, ListEmbeddingTypeUsageClaimsRequest,
    ListEmbeddingTypesRequest, ListInferenceAttemptsRequest,
    ListInferenceAuthorizationPoliciesRequest, ListInferenceBudgetPoliciesRequest,
    ListInferenceBudgetPolicyVersionsRequest, ListInferenceCapabilitiesRequest,
    ListInferenceCatalogVersionsRequest, ListInferenceCredentialGrantsRequest,
    ListInferenceCredentialsRequest, ListInferenceEndpointsRequest, ListInferenceModelsRequest,
    ListInferencePriceDefinitionsRequest, ListInferenceProfileUsageRequest,
    ListInferenceProfileVersionsRequest, ListInferenceProfilesRequest, PlanSchemaRequest,
    PlanSchemaResponse, ReactivateAnalyzerVersionRequest, ReactivateAnalyzerVersionResponse,
    ReactivateEmbeddingDefinitionVersionRequest, ReactivateEmbeddingDefinitionVersionResponse,
    ReactivateEmbeddingTypeRequest, ReactivateEmbeddingTypeResponse,
    ReactivateInferenceProfileVersionRequest, ReactivateInferenceProfileVersionResponse,
    ReconcileEmbeddingTypeUsageClaimsRequest, ReconcileEmbeddingTypeUsageClaimsResponse,
    RetireAnalyzerVersionRequest, RetireAnalyzerVersionResponse,
    RetireEmbeddingDefinitionVersionRequest, RetireEmbeddingDefinitionVersionResponse,
    RetireEmbeddingTypeRequest, RetireEmbeddingTypeResponse, RetireInferenceCatalogVersionRequest,
    RetireInferenceCatalogVersionResponse, RetireInferenceProfileVersionRequest,
    RetireInferenceProfileVersionResponse, RevokeInferenceCredentialGrantRequest,
    RevokeInferenceCredentialGrantResponse, RotateInferenceCredentialRequest,
    RotateInferenceCredentialResponse, SetInferenceCredentialStatusRequest,
    SetInferenceCredentialStatusResponse, UpdateEmbeddingTypeMetadataRequest,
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

fn next_page_token(
    seen_page_tokens: &mut HashSet<String>,
    next_page_token: String,
) -> Result<Option<String>> {
    if next_page_token.is_empty() {
        return Ok(None);
    }
    if !seen_page_tokens.insert(next_page_token.clone()) {
        return Err(crate::Error::Message(
            "pagination returned a repeated page token".into(),
        ));
    }
    Ok(Some(next_page_token))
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
                let Some(next_page_token) =
                    next_page_token(&mut seen_page_tokens, response.next_page_token)?
                else {
                    return Ok(items);
                };
                request.page_token = next_page_token;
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

    pub async fn create_managed_inference_endpoint(
        &mut self,
        request: CreateInferenceEndpointRequest,
    ) -> Result<CreateInferenceEndpointResponse> {
        authenticated_unary!(self, request, inference_catalog, create_inference_endpoint)
    }

    pub async fn create_managed_inference_model(
        &mut self,
        mut request: CreateInferenceModelRequest,
        contract_source_version_id: impl Into<String>,
    ) -> Result<CreateInferenceModelResponse> {
        let scope = request
            .scope
            .clone()
            .ok_or_else(|| Error::Message("inference model request requires a scope".into()))?;
        let source = self
            .get_managed_inference_catalog_version(scope, contract_source_version_id)
            .await?;
        install_catalog_model_contracts(
            request.initial_version.as_mut().ok_or_else(|| {
                Error::Message("inference model request requires an initial version".into())
            })?,
            source,
        )?;
        authenticated_unary!(self, request, inference_catalog, create_inference_model)
    }

    pub async fn create_managed_inference_capability(
        &mut self,
        request: CreateInferenceCapabilityRequest,
    ) -> Result<CreateInferenceCapabilityResponse> {
        authenticated_unary!(
            self,
            request,
            inference_catalog,
            create_inference_capability
        )
    }

    pub async fn create_managed_inference_price_definition(
        &mut self,
        request: CreateInferencePriceDefinitionRequest,
    ) -> Result<CreateInferencePriceDefinitionResponse> {
        authenticated_unary!(
            self,
            request,
            inference_catalog,
            create_inference_price_definition
        )
    }

    pub async fn get_managed_inference_endpoint(
        &mut self,
        scope: mycel::common::v1::ResourceScope,
        inference_endpoint_id: impl Into<String>,
    ) -> Result<InferenceEndpoint> {
        let inference_endpoint_id = inference_endpoint_id.into();
        let response = authenticated_unary!(
            self,
            GetInferenceEndpointRequest {
                scope: Some(scope.clone()),
                inference_endpoint_id: inference_endpoint_id.clone(),
            },
            inference_catalog,
            get_inference_endpoint
        )?;
        let resource = response.inference_endpoint.ok_or_else(|| {
            Error::Message("inference endpoint response did not include a resource".into())
        })?;
        require_scoped_catalog_resource(
            resource.scope.as_ref(),
            &scope,
            &resource.inference_endpoint_id,
            &inference_endpoint_id,
            "inference endpoint",
        )?;
        Ok(resource)
    }

    pub async fn get_managed_inference_model(
        &mut self,
        scope: mycel::common::v1::ResourceScope,
        inference_model_id: impl Into<String>,
    ) -> Result<InferenceCatalogModel> {
        let inference_model_id = inference_model_id.into();
        let response = authenticated_unary!(
            self,
            GetInferenceModelRequest {
                scope: Some(scope.clone()),
                inference_model_id: inference_model_id.clone(),
            },
            inference_catalog,
            get_inference_model
        )?;
        let resource = response.inference_model.ok_or_else(|| {
            Error::Message("inference model response did not include a resource".into())
        })?;
        require_scoped_catalog_resource(
            resource.scope.as_ref(),
            &scope,
            &resource.inference_model_id,
            &inference_model_id,
            "inference model",
        )?;
        Ok(resource)
    }

    pub async fn get_managed_inference_capability(
        &mut self,
        scope: mycel::common::v1::ResourceScope,
        inference_capability_id: impl Into<String>,
    ) -> Result<InferenceCapability> {
        let inference_capability_id = inference_capability_id.into();
        let response = authenticated_unary!(
            self,
            GetInferenceCapabilityRequest {
                scope: Some(scope.clone()),
                inference_capability_id: inference_capability_id.clone(),
            },
            inference_catalog,
            get_inference_capability
        )?;
        let resource = response.inference_capability.ok_or_else(|| {
            Error::Message("inference capability response did not include a resource".into())
        })?;
        require_scoped_catalog_resource(
            resource.scope.as_ref(),
            &scope,
            &resource.inference_capability_id,
            &inference_capability_id,
            "inference capability",
        )?;
        Ok(resource)
    }

    pub async fn get_managed_inference_price_definition(
        &mut self,
        scope: mycel::common::v1::ResourceScope,
        inference_price_definition_id: impl Into<String>,
    ) -> Result<InferencePriceDefinition> {
        let inference_price_definition_id = inference_price_definition_id.into();
        let response = authenticated_unary!(
            self,
            GetInferencePriceDefinitionRequest {
                scope: Some(scope.clone()),
                inference_price_definition_id: inference_price_definition_id.clone(),
            },
            inference_catalog,
            get_inference_price_definition
        )?;
        let resource = response.inference_price_definition.ok_or_else(|| {
            Error::Message("inference price definition response did not include a resource".into())
        })?;
        require_scoped_catalog_resource(
            resource.scope.as_ref(),
            &scope,
            &resource.inference_price_definition_id,
            &inference_price_definition_id,
            "inference price definition",
        )?;
        Ok(resource)
    }

    pub async fn create_managed_inference_endpoint_version(
        &mut self,
        current: &InferenceEndpoint,
        mut request: CreateInferenceCatalogVersionRequest,
    ) -> Result<CreateInferenceCatalogVersionResponse> {
        let scope = current
            .scope
            .clone()
            .ok_or_else(|| Error::Message("inference endpoint did not include a scope".into()))?;
        let current = self
            .get_managed_inference_endpoint(scope, current.inference_endpoint_id.clone())
            .await?;
        request.scope = current.scope.clone();
        request.resource_kind = InferenceCatalogResourceKind::Endpoint.into();
        request.resource_id = current.inference_endpoint_id.clone();
        request.resource_precondition = inference_endpoint_precondition(&current)?;
        require_catalog_contract(&request.contract, InferenceCatalogResourceKind::Endpoint)?;
        authenticated_unary!(
            self,
            request,
            inference_catalog,
            create_inference_catalog_version
        )
    }

    pub async fn create_managed_inference_model_version(
        &mut self,
        current: &InferenceCatalogModel,
        mut request: CreateInferenceCatalogVersionRequest,
        contract_source_version_id: impl Into<String>,
    ) -> Result<CreateInferenceCatalogVersionResponse> {
        let scope = current
            .scope
            .clone()
            .ok_or_else(|| Error::Message("inference model did not include a scope".into()))?;
        let current = self
            .get_managed_inference_model(scope.clone(), current.inference_model_id.clone())
            .await?;
        let source = self
            .get_managed_inference_catalog_version(scope.clone(), contract_source_version_id)
            .await?;
        let target = match request.contract.as_mut() {
            Some(create_inference_catalog_version_request::Contract::Model(model)) => model,
            _ => {
                return Err(Error::Message(
                    "inference model version request requires a model contract".into(),
                ))
            }
        };
        install_catalog_model_contracts(target, source)?;
        request.scope = Some(scope);
        request.resource_kind = InferenceCatalogResourceKind::Model.into();
        request.resource_id = current.inference_model_id.clone();
        request.resource_precondition = inference_model_precondition(&current)?;
        authenticated_unary!(
            self,
            request,
            inference_catalog,
            create_inference_catalog_version
        )
    }

    pub async fn create_managed_inference_capability_version(
        &mut self,
        current: &InferenceCapability,
        mut request: CreateInferenceCatalogVersionRequest,
    ) -> Result<CreateInferenceCatalogVersionResponse> {
        let scope = current
            .scope
            .clone()
            .ok_or_else(|| Error::Message("inference capability did not include a scope".into()))?;
        let current = self
            .get_managed_inference_capability(scope, current.inference_capability_id.clone())
            .await?;
        request.scope = current.scope.clone();
        request.resource_kind = InferenceCatalogResourceKind::Capability.into();
        request.resource_id = current.inference_capability_id.clone();
        request.resource_precondition = inference_capability_precondition(&current)?;
        require_catalog_contract(&request.contract, InferenceCatalogResourceKind::Capability)?;
        authenticated_unary!(
            self,
            request,
            inference_catalog,
            create_inference_catalog_version
        )
    }

    pub async fn create_managed_inference_price_definition_version(
        &mut self,
        current: &InferencePriceDefinition,
        mut request: CreateInferenceCatalogVersionRequest,
    ) -> Result<CreateInferenceCatalogVersionResponse> {
        let scope = current.scope.clone().ok_or_else(|| {
            Error::Message("inference price definition did not include a scope".into())
        })?;
        let current = self
            .get_managed_inference_price_definition(
                scope,
                current.inference_price_definition_id.clone(),
            )
            .await?;
        request.scope = current.scope.clone();
        request.resource_kind = InferenceCatalogResourceKind::PriceDefinition.into();
        request.resource_id = current.inference_price_definition_id.clone();
        request.resource_precondition = inference_price_definition_precondition(&current)?;
        require_catalog_contract(
            &request.contract,
            InferenceCatalogResourceKind::PriceDefinition,
        )?;
        authenticated_unary!(
            self,
            request,
            inference_catalog,
            create_inference_catalog_version
        )
    }

    pub async fn activate_managed_inference_catalog_version(
        &mut self,
        current: &InferenceCatalogVersion,
        idempotency_key: impl Into<String>,
    ) -> Result<ActivateInferenceCatalogVersionResponse> {
        let scope = current.scope.clone().ok_or_else(|| {
            Error::Message("inference catalog version did not include a scope".into())
        })?;
        let current = self
            .get_managed_inference_catalog_version(
                scope,
                current.inference_catalog_version_id.clone(),
            )
            .await?;
        authenticated_unary!(
            self,
            ActivateInferenceCatalogVersionRequest {
                scope: current.scope.clone(),
                inference_catalog_version_id: current.inference_catalog_version_id.clone(),
                precondition: inference_catalog_version_precondition(&current)?,
                idempotency_key: idempotency_key.into(),
            },
            inference_catalog,
            activate_inference_catalog_version
        )
    }

    pub async fn retire_managed_inference_catalog_version(
        &mut self,
        current: &InferenceCatalogVersion,
        idempotency_key: impl Into<String>,
    ) -> Result<RetireInferenceCatalogVersionResponse> {
        let scope = current.scope.clone().ok_or_else(|| {
            Error::Message("inference catalog version did not include a scope".into())
        })?;
        let current = self
            .get_managed_inference_catalog_version(
                scope,
                current.inference_catalog_version_id.clone(),
            )
            .await?;
        authenticated_unary!(
            self,
            RetireInferenceCatalogVersionRequest {
                scope: current.scope.clone(),
                inference_catalog_version_id: current.inference_catalog_version_id.clone(),
                precondition: inference_catalog_version_precondition(&current)?,
                idempotency_key: idempotency_key.into(),
            },
            inference_catalog,
            retire_inference_catalog_version
        )
    }

    pub async fn create_managed_inference_profile(
        &mut self,
        request: CreateInferenceProfileRequest,
    ) -> Result<CreateInferenceProfileResponse> {
        authenticated_unary!(
            self,
            request,
            managed_inference_profiles,
            create_inference_profile
        )
    }

    pub async fn get_managed_inference_profile(
        &mut self,
        scope: mycel::common::v1::ResourceScope,
        inference_profile_id: impl Into<String>,
    ) -> Result<InferenceProfile> {
        let response = authenticated_unary!(
            self,
            GetInferenceProfileRequest {
                scope: Some(scope),
                inference_profile_id: inference_profile_id.into(),
            },
            managed_inference_profiles,
            get_inference_profile
        )?;
        response.inference_profile.ok_or_else(|| {
            Error::Message("inference profile response did not include a resource".into())
        })
    }

    pub async fn get_managed_inference_catalog_version(
        &mut self,
        scope: mycel::common::v1::ResourceScope,
        inference_catalog_version_id: impl Into<String>,
    ) -> Result<InferenceCatalogVersion> {
        let inference_catalog_version_id = inference_catalog_version_id.into();
        let response = authenticated_unary!(
            self,
            GetInferenceCatalogVersionRequest {
                scope: Some(scope.clone()),
                inference_catalog_version_id: inference_catalog_version_id.clone(),
            },
            inference_catalog,
            get_inference_catalog_version
        )?;
        let version = response.inference_catalog_version.ok_or_else(|| {
            Error::Message("inference catalog version response did not include a resource".into())
        })?;
        require_scoped_catalog_resource(
            version.scope.as_ref(),
            &scope,
            &version.inference_catalog_version_id,
            &inference_catalog_version_id,
            "inference catalog version",
        )?;
        Ok(version)
    }

    pub async fn create_managed_inference_profile_version(
        &mut self,
        current: &InferenceProfile,
        mut request: CreateInferenceProfileVersionRequest,
    ) -> Result<CreateInferenceProfileVersionResponse> {
        let scope = current
            .scope
            .clone()
            .ok_or_else(|| Error::Message("inference profile did not include a scope".into()))?;
        request.scope = Some(scope.clone());
        request.inference_profile_id = current.inference_profile_id.clone();
        request.profile_precondition = inference_profile_precondition(current)?;
        let model_version = self
            .get_managed_inference_catalog_version(scope, request.model_version_id.clone())
            .await?;
        install_profile_model_contracts(&mut request, model_version)?;
        authenticated_unary!(
            self,
            request,
            managed_inference_profiles,
            create_inference_profile_version
        )
    }

    pub async fn get_managed_inference_profile_version(
        &mut self,
        scope: mycel::common::v1::ResourceScope,
        inference_profile_version_id: impl Into<String>,
    ) -> Result<InferenceProfileVersion> {
        let response = authenticated_unary!(
            self,
            GetInferenceProfileVersionRequest {
                scope: Some(scope),
                inference_profile_version_id: inference_profile_version_id.into(),
            },
            managed_inference_profiles,
            get_inference_profile_version
        )?;
        response.inference_profile_version.ok_or_else(|| {
            Error::Message("inference profile version response did not include a resource".into())
        })
    }

    pub async fn activate_managed_inference_profile_version(
        &mut self,
        current: &InferenceProfileVersion,
        idempotency_key: impl Into<String>,
    ) -> Result<ActivateInferenceProfileVersionResponse> {
        authenticated_unary!(
            self,
            ActivateInferenceProfileVersionRequest {
                scope: current.scope.clone(),
                inference_profile_version_id: current.inference_profile_version_id.clone(),
                precondition: inference_profile_version_precondition(current)?,
                idempotency_key: idempotency_key.into(),
            },
            managed_inference_profiles,
            activate_inference_profile_version
        )
    }

    pub async fn deprecate_managed_inference_profile_version(
        &mut self,
        current: &InferenceProfileVersion,
        reason: impl Into<String>,
        idempotency_key: impl Into<String>,
    ) -> Result<DeprecateInferenceProfileVersionResponse> {
        authenticated_unary!(
            self,
            DeprecateInferenceProfileVersionRequest {
                scope: current.scope.clone(),
                inference_profile_version_id: current.inference_profile_version_id.clone(),
                reason: reason.into(),
                precondition: inference_profile_version_precondition(current)?,
                idempotency_key: idempotency_key.into(),
            },
            managed_inference_profiles,
            deprecate_inference_profile_version
        )
    }

    pub async fn reactivate_managed_inference_profile_version(
        &mut self,
        current: &InferenceProfileVersion,
        idempotency_key: impl Into<String>,
    ) -> Result<ReactivateInferenceProfileVersionResponse> {
        authenticated_unary!(
            self,
            ReactivateInferenceProfileVersionRequest {
                scope: current.scope.clone(),
                inference_profile_version_id: current.inference_profile_version_id.clone(),
                precondition: inference_profile_version_precondition(current)?,
                idempotency_key: idempotency_key.into(),
            },
            managed_inference_profiles,
            reactivate_inference_profile_version
        )
    }

    pub async fn retire_managed_inference_profile_version(
        &mut self,
        current: &InferenceProfileVersion,
        idempotency_key: impl Into<String>,
    ) -> Result<RetireInferenceProfileVersionResponse> {
        authenticated_unary!(
            self,
            RetireInferenceProfileVersionRequest {
                scope: current.scope.clone(),
                inference_profile_version_id: current.inference_profile_version_id.clone(),
                precondition: inference_profile_version_precondition(current)?,
                idempotency_key: idempotency_key.into(),
            },
            managed_inference_profiles,
            retire_inference_profile_version
        )
    }

    pub async fn delete_managed_inference_profile(
        &mut self,
        current: &InferenceProfile,
        idempotency_key: impl Into<String>,
    ) -> Result<DeleteInferenceProfileResponse> {
        authenticated_unary!(
            self,
            DeleteInferenceProfileRequest {
                scope: current.scope.clone(),
                inference_profile_id: current.inference_profile_id.clone(),
                precondition: inference_profile_precondition(current)?,
                idempotency_key: idempotency_key.into(),
            },
            managed_inference_profiles,
            delete_inference_profile
        )
    }

    pub async fn create_managed_inference_budget_policy(
        &mut self,
        request: CreateInferenceBudgetPolicyRequest,
    ) -> Result<CreateInferenceBudgetPolicyResponse> {
        authenticated_unary!(
            self,
            request,
            inference_budgets,
            create_inference_budget_policy
        )
    }

    pub async fn get_managed_inference_budget_policy(
        &mut self,
        scope: mycel::common::v1::ResourceScope,
        inference_budget_policy_id: impl Into<String>,
    ) -> Result<InferenceBudgetPolicy> {
        let response = authenticated_unary!(
            self,
            GetInferenceBudgetPolicyRequest {
                scope: Some(scope),
                inference_budget_policy_id: inference_budget_policy_id.into(),
            },
            inference_budgets,
            get_inference_budget_policy
        )?;
        response.inference_budget_policy.ok_or_else(|| {
            Error::Message("inference budget policy response did not include a resource".into())
        })
    }

    pub async fn create_managed_inference_budget_policy_version(
        &mut self,
        current: &InferenceBudgetPolicy,
        mut request: CreateInferenceBudgetPolicyVersionRequest,
    ) -> Result<CreateInferenceBudgetPolicyVersionResponse> {
        request.scope = current.scope.clone();
        request.inference_budget_policy_id = current.inference_budget_policy_id.clone();
        request.policy_precondition = inference_budget_policy_precondition(current)?;
        authenticated_unary!(
            self,
            request,
            inference_budgets,
            create_inference_budget_policy_version
        )
    }

    pub async fn get_managed_inference_budget_policy_version(
        &mut self,
        scope: mycel::common::v1::ResourceScope,
        inference_budget_policy_version_id: impl Into<String>,
    ) -> Result<InferenceBudgetPolicyVersion> {
        let response = authenticated_unary!(
            self,
            GetInferenceBudgetPolicyVersionRequest {
                scope: Some(scope),
                inference_budget_policy_version_id: inference_budget_policy_version_id.into(),
            },
            inference_budgets,
            get_inference_budget_policy_version
        )?;
        response.inference_budget_policy_version.ok_or_else(|| {
            Error::Message(
                "inference budget policy version response did not include a resource".into(),
            )
        })
    }

    pub async fn activate_managed_inference_budget_policy_version(
        &mut self,
        current: &InferenceBudgetPolicyVersion,
        idempotency_key: impl Into<String>,
    ) -> Result<ActivateInferenceBudgetPolicyVersionResponse> {
        authenticated_unary!(
            self,
            ActivateInferenceBudgetPolicyVersionRequest {
                scope: current.scope.clone(),
                inference_budget_policy_version_id: current
                    .inference_budget_policy_version_id
                    .clone(),
                precondition: inference_budget_policy_version_precondition(current)?,
                idempotency_key: idempotency_key.into(),
            },
            inference_budgets,
            activate_inference_budget_policy_version
        )
    }

    pub async fn get_managed_inference_budget_usage(
        &mut self,
        request: GetInferenceBudgetUsageRequest,
    ) -> Result<GetInferenceBudgetUsageResponse> {
        authenticated_unary!(self, request, inference_budgets, get_inference_budget_usage)
    }

    pub async fn create_inference_credential_grant(
        &mut self,
        request: CreateInferenceCredentialGrantRequest,
    ) -> Result<CreateInferenceCredentialGrantResponse> {
        authenticated_unary!(
            self,
            request,
            inference_authorization,
            create_inference_credential_grant
        )
    }

    pub async fn get_inference_credential_grant(
        &mut self,
        resource_scope: mycel::common::v1::ResourceScope,
        inference_credential_grant_id: impl Into<String>,
    ) -> Result<InferenceCredentialGrant> {
        let response = authenticated_unary!(
            self,
            GetInferenceCredentialGrantRequest {
                resource_scope: Some(resource_scope),
                inference_credential_grant_id: inference_credential_grant_id.into(),
            },
            inference_authorization,
            get_inference_credential_grant
        )?;
        response.grant.ok_or_else(|| {
            Error::Message("inference credential grant response did not include a resource".into())
        })
    }

    pub async fn revoke_inference_credential_grant(
        &mut self,
        current: &InferenceCredentialGrant,
        reason: impl Into<String>,
        idempotency_key: impl Into<String>,
    ) -> Result<RevokeInferenceCredentialGrantResponse> {
        authenticated_unary!(
            self,
            RevokeInferenceCredentialGrantRequest {
                resource_scope: current.resource_scope.clone(),
                inference_credential_grant_id: current.inference_credential_grant_id.clone(),
                reason: reason.into(),
                precondition: inference_credential_grant_precondition(current)?,
                idempotency_key: idempotency_key.into(),
            },
            inference_authorization,
            revoke_inference_credential_grant
        )
    }

    pub async fn create_inference_authorization_policy(
        &mut self,
        request: CreateInferenceAuthorizationPolicyRequest,
    ) -> Result<CreateInferenceAuthorizationPolicyResponse> {
        authenticated_unary!(
            self,
            request,
            inference_authorization,
            create_inference_authorization_policy
        )
    }

    pub async fn get_inference_authorization_policy(
        &mut self,
        resource_scope: mycel::common::v1::ResourceScope,
        inference_authorization_policy_id: impl Into<String>,
    ) -> Result<InferenceAuthorizationPolicy> {
        let response = authenticated_unary!(
            self,
            GetInferenceAuthorizationPolicyRequest {
                resource_scope: Some(resource_scope),
                inference_authorization_policy_id: inference_authorization_policy_id.into(),
            },
            inference_authorization,
            get_inference_authorization_policy
        )?;
        response.policy.ok_or_else(|| {
            Error::Message(
                "inference authorization policy response did not include a resource".into(),
            )
        })
    }

    pub async fn expire_inference_authorization_policy(
        &mut self,
        current: &InferenceAuthorizationPolicy,
        reason: impl Into<String>,
        idempotency_key: impl Into<String>,
    ) -> Result<ExpireInferenceAuthorizationPolicyResponse> {
        authenticated_unary!(
            self,
            ExpireInferenceAuthorizationPolicyRequest {
                resource_scope: current.resource_scope.clone(),
                inference_authorization_policy_id: current
                    .inference_authorization_policy_id
                    .clone(),
                reason: reason.into(),
                precondition: inference_authorization_policy_precondition(current)?,
                idempotency_key: idempotency_key.into(),
            },
            inference_authorization,
            expire_inference_authorization_policy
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
        list_all_managed_inference_profile_usage,
        ListInferenceProfileUsageRequest,
        mycel::common::v1::UsageReference,
        managed_inference_profiles,
        list_inference_profile_usage,
        usage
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

    pub async fn get_managed_inference_credential(
        &mut self,
        scope: mycel::common::v1::ResourceScope,
        inference_credential_id: impl Into<String>,
    ) -> Result<InferenceCredentialMetadata> {
        let inference_credential_id = inference_credential_id.into();
        let response = authenticated_unary!(
            self,
            GetInferenceCredentialMetadataRequest {
                scope: Some(scope.clone()),
                inference_credential_id: inference_credential_id.clone(),
            },
            managed_inference_credentials,
            get_inference_credential_metadata
        )?;
        let credential = response.credential.ok_or_else(|| {
            Error::Message("inference credential response did not include metadata".into())
        })?;
        if credential.inference_credential_id != inference_credential_id
            || credential.scope.as_ref() != Some(&scope)
        {
            return Err(Error::Message(
                "inference credential response did not include matching scoped metadata".into(),
            ));
        }
        Ok(credential)
    }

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
        current: &InferenceCredentialMetadata,
        mut request: RotateInferenceCredentialRequest,
        secret: &mut Vec<u8>,
    ) -> Result<RotateInferenceCredentialResponse> {
        request.scope = current.scope.clone();
        request.inference_credential_id = current.inference_credential_id.clone();
        request.precondition = inference_credential_precondition(current)?;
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

    pub async fn set_managed_inference_credential_status(
        &mut self,
        current: &InferenceCredentialMetadata,
        status: mycel::common::v1::InferenceCredentialStatus,
        reason: impl Into<String>,
        idempotency_key: impl Into<String>,
    ) -> Result<SetInferenceCredentialStatusResponse> {
        authenticated_unary!(
            self,
            SetInferenceCredentialStatusRequest {
                scope: current.scope.clone(),
                inference_credential_id: current.inference_credential_id.clone(),
                status: status.into(),
                reason: reason.into(),
                precondition: inference_credential_precondition(current)?,
                idempotency_key: idempotency_key.into(),
            },
            managed_inference_credentials,
            set_inference_credential_status
        )
    }

    pub async fn delete_managed_inference_credential(
        &mut self,
        current: &InferenceCredentialMetadata,
        idempotency_key: impl Into<String>,
    ) -> Result<DeleteInferenceCredentialResponse> {
        authenticated_unary!(
            self,
            DeleteInferenceCredentialRequest {
                scope: current.scope.clone(),
                inference_credential_id: current.inference_credential_id.clone(),
                precondition: inference_credential_precondition(current)?,
                idempotency_key: idempotency_key.into(),
            },
            managed_inference_credentials,
            delete_inference_credential
        )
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

fn inference_authorization_policy_precondition(
    current: &InferenceAuthorizationPolicy,
) -> Result<Option<mycel::common::v1::EtagPrecondition>> {
    required_precondition(OpaqueEtag::from(current), "inference authorization policy")
}

fn inference_credential_grant_precondition(
    current: &InferenceCredentialGrant,
) -> Result<Option<mycel::common::v1::EtagPrecondition>> {
    required_precondition(OpaqueEtag::from(current), "inference credential grant")
}

fn inference_credential_precondition(
    current: &InferenceCredentialMetadata,
) -> Result<Option<mycel::common::v1::EtagPrecondition>> {
    if current.scope.is_none() || current.inference_credential_id.trim().is_empty() {
        return Err(Error::Message(
            "inference credential metadata requires scope and identity".into(),
        ));
    }
    required_precondition(OpaqueEtag::from(current), "inference credential")
}

fn inference_endpoint_precondition(
    current: &InferenceEndpoint,
) -> Result<Option<mycel::common::v1::EtagPrecondition>> {
    require_catalog_identity(
        current.scope.as_ref(),
        &current.inference_endpoint_id,
        "inference endpoint",
    )?;
    required_precondition(OpaqueEtag::from(current), "inference endpoint")
}

fn inference_model_precondition(
    current: &InferenceCatalogModel,
) -> Result<Option<mycel::common::v1::EtagPrecondition>> {
    require_catalog_identity(
        current.scope.as_ref(),
        &current.inference_model_id,
        "inference model",
    )?;
    required_precondition(OpaqueEtag::from(current), "inference model")
}

fn inference_capability_precondition(
    current: &InferenceCapability,
) -> Result<Option<mycel::common::v1::EtagPrecondition>> {
    require_catalog_identity(
        current.scope.as_ref(),
        &current.inference_capability_id,
        "inference capability",
    )?;
    required_precondition(OpaqueEtag::from(current), "inference capability")
}

fn inference_price_definition_precondition(
    current: &InferencePriceDefinition,
) -> Result<Option<mycel::common::v1::EtagPrecondition>> {
    require_catalog_identity(
        current.scope.as_ref(),
        &current.inference_price_definition_id,
        "inference price definition",
    )?;
    required_precondition(OpaqueEtag::from(current), "inference price definition")
}

fn inference_catalog_version_precondition(
    current: &InferenceCatalogVersion,
) -> Result<Option<mycel::common::v1::EtagPrecondition>> {
    require_catalog_identity(
        current.scope.as_ref(),
        &current.inference_catalog_version_id,
        "inference catalog version",
    )?;
    required_precondition(OpaqueEtag::from(current), "inference catalog version")
}

fn require_catalog_identity(
    scope: Option<&mycel::common::v1::ResourceScope>,
    identity: &str,
    resource: &str,
) -> Result<()> {
    if scope.is_none() || identity.trim().is_empty() {
        return Err(Error::Message(format!(
            "{resource} metadata requires scope and identity"
        )));
    }
    Ok(())
}

fn require_scoped_catalog_resource(
    actual_scope: Option<&mycel::common::v1::ResourceScope>,
    expected_scope: &mycel::common::v1::ResourceScope,
    actual_id: &str,
    expected_id: &str,
    resource: &str,
) -> Result<()> {
    if actual_scope != Some(expected_scope) || actual_id != expected_id {
        return Err(Error::Message(format!(
            "{resource} response did not include matching scoped metadata"
        )));
    }
    Ok(())
}

fn require_catalog_contract(
    contract: &Option<create_inference_catalog_version_request::Contract>,
    expected: InferenceCatalogResourceKind,
) -> Result<()> {
    let matches = matches!(
        (contract, expected),
        (
            Some(create_inference_catalog_version_request::Contract::Endpoint(_)),
            InferenceCatalogResourceKind::Endpoint
        ) | (
            Some(create_inference_catalog_version_request::Contract::Model(_)),
            InferenceCatalogResourceKind::Model
        ) | (
            Some(create_inference_catalog_version_request::Contract::Capability(_)),
            InferenceCatalogResourceKind::Capability
        ) | (
            Some(create_inference_catalog_version_request::Contract::PriceDefinition(_)),
            InferenceCatalogResourceKind::PriceDefinition
        )
    );
    if !matches {
        return Err(Error::Message(
            "inference catalog version contract did not match the resource kind".into(),
        ));
    }
    Ok(())
}

fn install_catalog_model_contracts(
    target: &mut InferenceModelVersion,
    source: InferenceCatalogVersion,
) -> Result<()> {
    let source = match source.contract {
        Some(inference_catalog_version::Contract::Model(model)) => model,
        _ => {
            return Err(Error::Message(
                "model contract source did not contain a model contract".into(),
            ))
        }
    };
    target.kind = source.kind;
    target.embedding_type_id = source.embedding_type_id;
    target.embedding_type_fingerprint = source.embedding_type_fingerprint;
    target.preprocessing_contract = source.preprocessing_contract;
    target.output_contract = source.output_contract;
    Ok(())
}

fn inference_budget_policy_precondition(
    current: &InferenceBudgetPolicy,
) -> Result<Option<mycel::common::v1::EtagPrecondition>> {
    required_precondition(OpaqueEtag::from(current), "inference budget policy")
}

fn inference_budget_policy_version_precondition(
    current: &InferenceBudgetPolicyVersion,
) -> Result<Option<mycel::common::v1::EtagPrecondition>> {
    required_precondition(OpaqueEtag::from(current), "inference budget policy version")
}

fn inference_profile_precondition(
    current: &InferenceProfile,
) -> Result<Option<mycel::common::v1::EtagPrecondition>> {
    required_precondition(OpaqueEtag::from(current), "inference profile")
}

fn inference_profile_version_precondition(
    current: &InferenceProfileVersion,
) -> Result<Option<mycel::common::v1::EtagPrecondition>> {
    required_precondition(OpaqueEtag::from(current), "inference profile version")
}

fn install_profile_model_contracts(
    request: &mut CreateInferenceProfileVersionRequest,
    model_version: InferenceCatalogVersion,
) -> Result<()> {
    if model_version.inference_catalog_version_id != request.model_version_id {
        return Err(Error::Message(
            "profile model version response did not match the requested identity".into(),
        ));
    }
    let model = match model_version.contract {
        Some(inference_catalog_version::Contract::Model(model)) => model,
        _ => {
            return Err(Error::Message(
                "profile model version did not contain a model contract".into(),
            ))
        }
    };
    request.preprocessing_contract = model.preprocessing_contract;
    request.output_contract = model.output_contract;
    Ok(())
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
    fn pagination_rejects_repeated_page_tokens() {
        let mut seen = HashSet::new();
        assert_eq!(
            next_page_token(&mut seen, "opaque-1".into()).unwrap(),
            Some("opaque-1".into())
        );
        assert!(matches!(
            next_page_token(&mut seen, "opaque-1".into()),
            Err(Error::Message(message)) if message == "pagination returned a repeated page token"
        ));
        assert_eq!(next_page_token(&mut seen, String::new()).unwrap(), None);
    }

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
    fn inference_catalog_mutations_require_server_etags() {
        assert!(inference_endpoint_precondition(&InferenceEndpoint::default()).is_err());
        assert!(
            inference_catalog_version_precondition(&InferenceCatalogVersion::default()).is_err()
        );
        assert_eq!(
            inference_endpoint_precondition(&InferenceEndpoint {
                scope: Some(Default::default()),
                inference_endpoint_id: "endpoint-1".into(),
                etag: vec![11],
                ..Default::default()
            })
            .unwrap()
            .unwrap()
            .etag,
            vec![11]
        );
        assert_eq!(
            inference_catalog_version_precondition(&InferenceCatalogVersion {
                scope: Some(Default::default()),
                inference_catalog_version_id: "version-1".into(),
                etag: vec![12],
                ..Default::default()
            })
            .unwrap()
            .unwrap()
            .etag,
            vec![12]
        );
    }

    #[test]
    fn catalog_model_contracts_are_installed_from_the_server_version() {
        let mut target = InferenceModelVersion {
            kind: 999,
            provider_model_name: "provider-model".into(),
            embedding_type_id: "client-type".into(),
            embedding_type_fingerprint: vec![1],
            ..Default::default()
        };
        install_catalog_model_contracts(
            &mut target,
            InferenceCatalogVersion {
                contract: Some(inference_catalog_version::Contract::Model(
                    InferenceModelVersion {
                        kind: 2,
                        embedding_type_id: "server-type".into(),
                        embedding_type_fingerprint: vec![2],
                        preprocessing_contract: Some(Default::default()),
                        output_contract: Some(Default::default()),
                        ..Default::default()
                    },
                )),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(target.kind, 2);
        assert_eq!(target.provider_model_name, "provider-model");
        assert_eq!(target.embedding_type_id, "server-type");
        assert_eq!(target.embedding_type_fingerprint, vec![2]);
        assert!(target.preprocessing_contract.is_some());
        assert!(target.output_contract.is_some());
    }

    #[test]
    fn inference_credential_mutations_require_server_etags() {
        assert!(
            inference_credential_precondition(&InferenceCredentialMetadata::default()).is_err()
        );
        assert_eq!(
            inference_credential_precondition(&InferenceCredentialMetadata {
                scope: Some(Default::default()),
                inference_credential_id: "credential-1".into(),
                etag: vec![13],
                ..Default::default()
            })
            .unwrap()
            .unwrap()
            .etag,
            vec![13]
        );
    }

    #[test]
    fn inference_authorization_mutations_require_server_etags() {
        assert!(
            inference_credential_grant_precondition(&InferenceCredentialGrant::default()).is_err()
        );
        assert!(inference_authorization_policy_precondition(
            &InferenceAuthorizationPolicy::default()
        )
        .is_err());
        assert_eq!(
            inference_credential_grant_precondition(&InferenceCredentialGrant {
                etag: vec![11],
                ..Default::default()
            })
            .unwrap()
            .unwrap()
            .etag,
            vec![11]
        );
        assert_eq!(
            inference_authorization_policy_precondition(&InferenceAuthorizationPolicy {
                etag: vec![12],
                ..Default::default()
            })
            .unwrap()
            .unwrap()
            .etag,
            vec![12]
        );
    }

    #[test]
    fn inference_budget_mutations_require_server_etags() {
        assert!(inference_budget_policy_precondition(&InferenceBudgetPolicy::default()).is_err());
        assert!(inference_budget_policy_version_precondition(
            &InferenceBudgetPolicyVersion::default()
        )
        .is_err());
        assert_eq!(
            inference_budget_policy_version_precondition(&InferenceBudgetPolicyVersion {
                etag: vec![10],
                ..Default::default()
            })
            .unwrap()
            .unwrap()
            .etag,
            vec![10]
        );
    }

    #[test]
    fn inference_profile_mutations_require_server_etags() {
        assert!(inference_profile_precondition(&InferenceProfile::default()).is_err());
        assert!(
            inference_profile_version_precondition(&InferenceProfileVersion::default()).is_err()
        );
        assert_eq!(
            inference_profile_version_precondition(&InferenceProfileVersion {
                etag: vec![9],
                ..Default::default()
            })
            .unwrap()
            .unwrap()
            .etag,
            vec![9]
        );
    }

    #[test]
    fn profile_model_contracts_are_installed_from_the_server_version() {
        let mut request = CreateInferenceProfileVersionRequest {
            model_version_id: "model-version-1".into(),
            preprocessing_contract: Some(Default::default()),
            output_contract: Some(Default::default()),
            ..Default::default()
        };
        let preprocessing = mycel::common::v1::InferencePreprocessingContract {
            contract_id: "preprocessing-1".into(),
            structural_fingerprint: vec![1, 2],
            ..Default::default()
        };
        let output = mycel::common::v1::InferenceOutputContract {
            output_schema_id: "output-1".into(),
            structural_fingerprint: vec![3, 4],
            ..Default::default()
        };
        install_profile_model_contracts(
            &mut request,
            InferenceCatalogVersion {
                inference_catalog_version_id: "model-version-1".into(),
                contract: Some(inference_catalog_version::Contract::Model(
                    mycel::admin::v1::InferenceModelVersion {
                        preprocessing_contract: Some(preprocessing.clone()),
                        output_contract: Some(output.clone()),
                        ..Default::default()
                    },
                )),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(request.preprocessing_contract, Some(preprocessing));
        assert_eq!(request.output_contract, Some(output));
        assert!(install_profile_model_contracts(
            &mut request,
            InferenceCatalogVersion {
                inference_catalog_version_id: "other".into(),
                ..Default::default()
            },
        )
        .is_err());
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
