use std::{
    collections::{HashMap, HashSet},
    time::Duration,
};

use mycel::{
    admin::v1::{
        ActivateSearchProfileVersionRequest, ActivateSearchProfileVersionResponse,
        CreateSearchProfileRequest, CreateSearchProfileResponse, CreateSearchProfileVersionRequest,
        CreateSearchProfileVersionResponse, DeleteSearchProfileRequest,
        DeleteSearchProfileResponse, DeprecateSearchProfileVersionRequest,
        DeprecateSearchProfileVersionResponse, GetSearchProfileRequest, GetSearchProfileResponse,
        GetSearchProfileVersionRequest, GetSearchProfileVersionResponse,
        ListSearchProfileUsageRequest, ListSearchProfileVersionsRequest, ListSearchProfilesRequest,
        ReactivateSearchProfileVersionRequest, ReactivateSearchProfileVersionResponse,
        RetireSearchProfileVersionRequest, RetireSearchProfileVersionResponse, SearchProfile,
        SearchProfileVersion, ValidateSearchProfileVersionRequest,
        ValidateSearchProfileVersionResponse,
    },
    client::v1::{
        composed_retrieval_path, retrieval_spec, search_profile_parameter_value,
        ComposedRetrievalFusionAlgorithm, ComposedRetrievalPath,
        ComposedRetrievalPathFailurePolicy, ComposedRetrievalSpec, ExecuteRetrievalRequest,
        ExecuteSearchProfileRequest, ExecuteSearchProfileResponse, ExplainSearchProfileRequest,
        ExplainSearchProfileResponse, RetrievalSpec, SearchProfileParameterValue, TypedQueryVector,
    },
    common::v1::{
        AccuracyPolicy, EtagPrecondition, ReadContext, ResourceScope, RetrievalExecutionLimits,
        UsageReference,
    },
};

use crate::{encode_float32_le, AdminClient, Client, Error, Result, RetrievalPolicyOptions};

pub const MAXIMUM_PROFILE_RETRIEVAL_PATHS: u64 = 32;
pub const MAXIMUM_PROFILE_TERM_EXPANSIONS: u64 = 100_000;
pub const MAXIMUM_PROFILE_POSTINGS_OR_INDEX_ENTRIES: u64 = 10_000_000;
pub const MAXIMUM_PROFILE_CANDIDATES_EXAMINED: u64 = 1_000_000;
pub const MAXIMUM_PROFILE_VECTORS_SCORED: u64 = 1_000_000;
pub const MAXIMUM_PROFILE_GRAPH_START_NODES: u64 = 100_000;
pub const MAXIMUM_PROFILE_NODES_LOADED: u64 = 1_000_000;
pub const MAXIMUM_PROFILE_EDGES_LOADED: u64 = 2_000_000;
pub const MAXIMUM_PROFILE_ADJACENCY_CALLS: u64 = 100_000;
pub const MAXIMUM_PROFILE_INTERMEDIATE_ROWS: u64 = 1_000_000;
pub const MAXIMUM_PROFILE_OUTPUT_ROWS: u64 = 100_000;
pub const MAXIMUM_PROFILE_RETAINED_MEMORY_BYTES: u64 = 64 << 20;
pub const MAXIMUM_PROFILE_PARALLEL_WORKERS: u32 = 16;
pub const MAXIMUM_PROFILE_TRAVERSAL_DEPTH: u32 = 32;
pub const MAXIMUM_PROFILE_EXECUTION_TIME: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RetrievalExecutionLimitOptions {
    pub maximum_retrieval_paths: Option<u64>,
    pub maximum_term_expansions: Option<u64>,
    pub maximum_postings_or_index_entries: Option<u64>,
    pub maximum_candidates_examined: Option<u64>,
    pub maximum_vectors_scored: Option<u64>,
    pub maximum_graph_start_nodes: Option<u64>,
    pub maximum_nodes_loaded: Option<u64>,
    pub maximum_edges_loaded: Option<u64>,
    pub maximum_adjacency_calls: Option<u64>,
    pub maximum_intermediate_rows: Option<u64>,
    pub maximum_output_rows: Option<u64>,
    pub maximum_retained_memory_bytes: Option<u64>,
    pub maximum_parallel_workers: Option<u32>,
    pub maximum_traversal_depth: Option<u32>,
    pub maximum_execution_time: Option<Duration>,
}

impl RetrievalExecutionLimitOptions {
    pub fn to_proto(&self) -> Result<RetrievalExecutionLimits> {
        for (name, value, maximum) in [
            (
                "maximum retrieval paths",
                self.maximum_retrieval_paths,
                MAXIMUM_PROFILE_RETRIEVAL_PATHS,
            ),
            (
                "maximum term expansions",
                self.maximum_term_expansions,
                MAXIMUM_PROFILE_TERM_EXPANSIONS,
            ),
            (
                "maximum postings or index entries",
                self.maximum_postings_or_index_entries,
                MAXIMUM_PROFILE_POSTINGS_OR_INDEX_ENTRIES,
            ),
            (
                "maximum candidates examined",
                self.maximum_candidates_examined,
                MAXIMUM_PROFILE_CANDIDATES_EXAMINED,
            ),
            (
                "maximum vectors scored",
                self.maximum_vectors_scored,
                MAXIMUM_PROFILE_VECTORS_SCORED,
            ),
            (
                "maximum graph start nodes",
                self.maximum_graph_start_nodes,
                MAXIMUM_PROFILE_GRAPH_START_NODES,
            ),
            (
                "maximum nodes loaded",
                self.maximum_nodes_loaded,
                MAXIMUM_PROFILE_NODES_LOADED,
            ),
            (
                "maximum edges loaded",
                self.maximum_edges_loaded,
                MAXIMUM_PROFILE_EDGES_LOADED,
            ),
            (
                "maximum adjacency calls",
                self.maximum_adjacency_calls,
                MAXIMUM_PROFILE_ADJACENCY_CALLS,
            ),
            (
                "maximum intermediate rows",
                self.maximum_intermediate_rows,
                MAXIMUM_PROFILE_INTERMEDIATE_ROWS,
            ),
            (
                "maximum output rows",
                self.maximum_output_rows,
                MAXIMUM_PROFILE_OUTPUT_ROWS,
            ),
            (
                "maximum retained memory bytes",
                self.maximum_retained_memory_bytes,
                MAXIMUM_PROFILE_RETAINED_MEMORY_BYTES,
            ),
        ] {
            if value.is_some_and(|value| value == 0 || value > maximum) {
                return Err(Error::Message(format!(
                    "retrieval {name} must be between 1 and {maximum}"
                )));
            }
        }
        for (name, value, maximum) in [
            (
                "maximum parallel workers",
                self.maximum_parallel_workers,
                MAXIMUM_PROFILE_PARALLEL_WORKERS,
            ),
            (
                "maximum traversal depth",
                self.maximum_traversal_depth,
                MAXIMUM_PROFILE_TRAVERSAL_DEPTH,
            ),
        ] {
            if value.is_some_and(|value| value == 0 || value > maximum) {
                return Err(Error::Message(format!(
                    "retrieval {name} must be between 1 and {maximum}"
                )));
            }
        }
        if self
            .maximum_execution_time
            .is_some_and(|value| value == Duration::ZERO || value > MAXIMUM_PROFILE_EXECUTION_TIME)
        {
            return Err(Error::Message(
                "retrieval maximum execution time must be between 1ns and 30s".into(),
            ));
        }
        Ok(RetrievalExecutionLimits {
            maximum_retrieval_paths: self.maximum_retrieval_paths,
            maximum_term_expansions: self.maximum_term_expansions,
            maximum_postings_or_index_entries: self.maximum_postings_or_index_entries,
            maximum_candidates_examined: self.maximum_candidates_examined,
            maximum_vectors_scored: self.maximum_vectors_scored,
            maximum_graph_start_nodes: self.maximum_graph_start_nodes,
            maximum_nodes_loaded: self.maximum_nodes_loaded,
            maximum_edges_loaded: self.maximum_edges_loaded,
            maximum_adjacency_calls: self.maximum_adjacency_calls,
            maximum_intermediate_rows: self.maximum_intermediate_rows,
            maximum_output_rows: self.maximum_output_rows,
            maximum_retained_memory_bytes: self.maximum_retained_memory_bytes,
            maximum_parallel_workers: self.maximum_parallel_workers,
            maximum_traversal_depth: self.maximum_traversal_depth,
            maximum_execution_time: self.maximum_execution_time.map(duration_proto),
        })
    }
}

fn duration_proto(value: Duration) -> prost_types::Duration {
    prost_types::Duration {
        seconds: value.as_secs().try_into().unwrap_or(i64::MAX),
        nanos: value.subsec_nanos() as i32,
    }
}

pub fn search_profile_parameter(value: prost_types::Value) -> SearchProfileParameterValue {
    SearchProfileParameterValue {
        value: Some(search_profile_parameter_value::Value::ScalarOrStructured(
            value,
        )),
    }
}

pub fn search_profile_text_parameter(value: impl Into<String>) -> SearchProfileParameterValue {
    search_profile_parameter(prost_types::Value {
        kind: Some(prost_types::value::Kind::StringValue(value.into())),
    })
}

pub fn search_profile_vector_parameter(
    embedding_type_id: impl Into<String>,
    values: &[f32],
) -> Result<SearchProfileParameterValue> {
    search_profile_vector_bytes_parameter(embedding_type_id, encode_float32_le(values)?)
}

pub fn search_profile_vector_bytes_parameter(
    embedding_type_id: impl Into<String>,
    vector_float32_le: Vec<u8>,
) -> Result<SearchProfileParameterValue> {
    let embedding_type_id = embedding_type_id.into().trim().to_owned();
    if embedding_type_id.is_empty() {
        return Err(Error::Message(
            "search profile vector embedding type id is required".into(),
        ));
    }
    crate::decode_float32_le(&vector_float32_le)?;
    Ok(SearchProfileParameterValue {
        value: Some(search_profile_parameter_value::Value::TypedVector(
            TypedQueryVector {
                embedding_type_id,
                vector_float32_le,
            },
        )),
    })
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SearchProfileExecutionOptions {
    pub scope: ResourceScope,
    pub read_context: Option<ReadContext>,
    pub search_profile_id: String,
    pub search_profile_version_id: String,
    pub parameters: HashMap<String, SearchProfileParameterValue>,
    pub retrieval_request_id: String,
    pub page_size: u32,
    pub execution_limits: Option<RetrievalExecutionLimits>,
}

pub fn search_profile_request(
    options: SearchProfileExecutionOptions,
) -> Result<ExecuteSearchProfileRequest> {
    validate_profile_options(&options, true)?;
    Ok(ExecuteSearchProfileRequest {
        scope: Some(options.scope),
        read_context: options.read_context,
        search_profile_id: options.search_profile_id.trim().into(),
        search_profile_version_id: options.search_profile_version_id.trim().into(),
        parameters: options.parameters,
        retrieval_request_id: options.retrieval_request_id.trim().into(),
        page_size: options.page_size,
        page_token: Vec::new(),
        execution_limits: options.execution_limits,
    })
}

pub fn explain_search_profile_request(
    options: SearchProfileExecutionOptions,
) -> Result<ExplainSearchProfileRequest> {
    validate_profile_options(&options, false)?;
    Ok(ExplainSearchProfileRequest {
        scope: Some(options.scope),
        read_context: options.read_context,
        search_profile_id: options.search_profile_id.trim().into(),
        search_profile_version_id: options.search_profile_version_id.trim().into(),
        parameters: options.parameters,
        execution_limits: options.execution_limits,
    })
}

fn validate_profile_options(
    options: &SearchProfileExecutionOptions,
    require_request_id: bool,
) -> Result<()> {
    if options.scope.space_id.trim().is_empty() || options.scope.domain_id.trim().is_empty() {
        return Err(Error::Message(
            "search profile scope requires space and domain ids".into(),
        ));
    }
    if options.search_profile_id.trim().is_empty() {
        return Err(Error::Message("search profile id is required".into()));
    }
    if require_request_id && options.retrieval_request_id.trim().is_empty() {
        return Err(Error::Message(
            "search profile retrieval request id is required".into(),
        ));
    }
    if options.page_size > crate::retrieval::MAXIMUM_RETRIEVAL_PAGE_SIZE {
        return Err(Error::Message(
            "search profile page size exceeds the accepted maximum".into(),
        ));
    }
    if options
        .parameters
        .iter()
        .any(|(name, value)| name.trim().is_empty() || value.value.is_none())
    {
        return Err(Error::Message(
            "search profile parameter names and values are required".into(),
        ));
    }
    Ok(())
}

#[derive(Debug, Clone)]
pub struct SearchProfilePager {
    first: ExecuteSearchProfileRequest,
    next: Vec<u8>,
    seen: HashSet<Vec<u8>>,
    started: bool,
    done: bool,
}

impl SearchProfilePager {
    pub fn new(request: ExecuteSearchProfileRequest) -> Result<Self> {
        if request.scope.is_none()
            || request.search_profile_id.trim().is_empty()
            || !request.page_token.is_empty()
        {
            return Err(Error::Message(
                "search profile pager requires a fresh profile request".into(),
            ));
        }
        Ok(Self {
            first: request,
            next: Vec::new(),
            seen: HashSet::new(),
            started: false,
            done: false,
        })
    }

    pub fn done(&self) -> bool {
        self.done
    }

    pub async fn next(&mut self, client: &mut Client) -> Result<ExecuteSearchProfileResponse> {
        if self.done {
            return Err(Error::Message(
                "search profile pagination is complete".into(),
            ));
        }
        let request = if !self.started {
            self.first.clone()
        } else {
            ExecuteSearchProfileRequest {
                scope: self.first.scope.clone(),
                read_context: self.first.read_context.clone(),
                search_profile_id: self.first.search_profile_id.clone(),
                search_profile_version_id: self.first.search_profile_version_id.clone(),
                parameters: HashMap::new(),
                retrieval_request_id: String::new(),
                page_size: self.first.page_size,
                page_token: self.next.clone(),
                execution_limits: None,
            }
        };
        let response = client.execute_search_profile(request).await?;
        self.started = true;
        self.first.parameters.clear();
        self.first.retrieval_request_id.clear();
        self.first.execution_limits = None;
        match response
            .next_page
            .as_ref()
            .filter(|next| !next.token.is_empty())
        {
            Some(next) => {
                if !self.seen.insert(next.token.clone()) {
                    self.done = true;
                    return Err(Error::Message(
                        "search profile pagination returned a repeated page token".into(),
                    ));
                }
                self.next = next.token.clone();
            }
            None => {
                self.next.clear();
                self.done = true;
            }
        }
        Ok(response)
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ComposedRetrievalOptions {
    pub scope: ResourceScope,
    pub read_context: Option<ReadContext>,
    pub paths: Vec<ComposedRetrievalPath>,
    pub graph_traversals: Vec<mycel::client::v1::ComposedRetrievalGraphTraversal>,
    pub projection: Option<mycel::client::v1::ComposedRetrievalProjection>,
    pub fusion: Option<mycel::client::v1::ComposedRetrievalFusion>,
    pub limit: u32,
    pub policy: RetrievalPolicyOptions,
    pub execution_limits: Option<RetrievalExecutionLimits>,
    pub retrieval_request_id: String,
    pub page_size: u32,
}

pub fn composed_retrieval_request(
    mut options: ComposedRetrievalOptions,
) -> Result<ExecuteRetrievalRequest> {
    if options.scope.space_id.trim().is_empty()
        || options.scope.domain_id.trim().is_empty()
        || options.paths.is_empty()
        || options.paths.len() as u64 > MAXIMUM_PROFILE_RETRIEVAL_PATHS
        || options.limit == 0
        || options.limit as u64 > MAXIMUM_PROFILE_OUTPUT_ROWS
    {
        return Err(Error::Message(
            "composed retrieval requires a scope, bounded paths, and result limit".into(),
        ));
    }
    if options.retrieval_request_id.trim().is_empty()
        || options.page_size > crate::retrieval::MAXIMUM_RETRIEVAL_PAGE_SIZE
        || options.projection.is_none()
        || options.fusion.is_none()
    {
        return Err(Error::Message("composed retrieval requires request identity, projection, fusion, and bounded page size".into()));
    }
    let policy = options.policy.to_proto()?;
    if AccuracyPolicy::try_from(policy.accuracy).unwrap_or(AccuracyPolicy::Unspecified)
        == AccuracyPolicy::Approximate
    {
        return Err(Error::Message(
            "composed retrieval production accuracy must be EXACT or AUTO".into(),
        ));
    }
    let mut seen = HashSet::new();
    for path in &mut options.paths {
        if path.path_id.trim().is_empty()
            || !seen.insert(path.path_id.trim().to_owned())
            || ComposedRetrievalPathFailurePolicy::try_from(path.failure_policy)
                .unwrap_or(ComposedRetrievalPathFailurePolicy::Unspecified)
                == ComposedRetrievalPathFailurePolicy::Unspecified
            || path.retrieval.is_none()
        {
            return Err(Error::Message(
                "composed retrieval path is invalid or duplicated".into(),
            ));
        }
        path.path_id = path.path_id.trim().into();
        match path.retrieval.as_mut() {
            Some(composed_retrieval_path::Retrieval::Vector(value)) => {
                value.policy = Some(policy.clone())
            }
            Some(composed_retrieval_path::Retrieval::Lexical(value)) => {
                value.policy = Some(policy.clone())
            }
            None => unreachable!(),
        }
    }
    let fusion = options.fusion.as_mut().expect("validated fusion");
    if ComposedRetrievalFusionAlgorithm::try_from(fusion.algorithm)
        .unwrap_or(ComposedRetrievalFusionAlgorithm::Unspecified)
        != ComposedRetrievalFusionAlgorithm::WeightedReciprocalRank
        || fusion.inputs.is_empty()
    {
        return Err(Error::Message(
            "composed retrieval requires weighted reciprocal-rank fusion".into(),
        ));
    }
    if fusion.reciprocal_rank_constant == 0 {
        fusion.reciprocal_rank_constant = 60;
    }
    let mut fused = HashSet::new();
    for input in &fusion.inputs {
        if !seen.contains(input.path_id.trim())
            || !input.weight.is_finite()
            || input.weight <= 0.0
            || !fused.insert(input.path_id.trim().to_owned())
        {
            return Err(Error::Message(
                "composed retrieval fusion input is invalid or duplicated".into(),
            ));
        }
    }
    let spec = ComposedRetrievalSpec {
        paths: options.paths,
        graph_traversals: options.graph_traversals,
        projection: options.projection,
        fusion: options.fusion,
        limit: options.limit,
        policy: Some(policy),
        execution_limits: options.execution_limits.clone(),
    };
    Ok(ExecuteRetrievalRequest {
        scope: Some(options.scope),
        read_context: options.read_context,
        retrieval: Some(RetrievalSpec {
            retrieval: Some(retrieval_spec::Retrieval::Composed(spec)),
        }),
        retrieval_request_id: options.retrieval_request_id.trim().into(),
        page_size: options.page_size,
        page_token: Vec::new(),
        execution_limits: options.execution_limits,
    })
}

pub fn search_profile_gql_clause(
    alias: &str,
    profile_id: &str,
    version_id: &str,
    bindings: &HashMap<String, String>,
    hit: &str,
) -> Result<String> {
    if !gql_identifier(alias)
        || !gql_identifier(hit)
        || bindings.is_empty()
        || profile_id.trim().is_empty()
        || [profile_id, version_id]
            .iter()
            .any(|value| value.contains(['\'', '\\', '\n', '\r']))
    {
        return Err(Error::Message(
            "search profile GQL structural identity is invalid".into(),
        ));
    }
    let mut names: Vec<_> = bindings.keys().collect();
    names.sort();
    let mut parts = Vec::with_capacity(names.len());
    for name in names {
        let parameter = &bindings[name];
        if !gql_identifier(name) || !gql_identifier(parameter) {
            return Err(Error::Message(
                "search profile GQL parameter binding is invalid".into(),
            ));
        }
        parts.push(format!("{name}: ${parameter}"));
    }
    let mut clause = format!("SEARCH {alias} USING PROFILE '{}'", profile_id.trim());
    if !version_id.trim().is_empty() {
        clause.push_str(&format!(" VERSION '{}'", version_id.trim()));
    }
    clause.push_str(&format!(" PARAMETERS {{{}}} AS {hit}", parts.join(", ")));
    Ok(clause)
}

fn gql_identifier(value: &str) -> bool {
    if value.is_empty() || value.trim() != value {
        return false;
    }
    value.chars().enumerate().all(|(index, value)| {
        value == '_' || value.is_ascii_alphabetic() || index > 0 && value.is_ascii_digit()
    })
}

impl Client {
    pub async fn execute_search_profile(
        &mut self,
        request: ExecuteSearchProfileRequest,
    ) -> Result<ExecuteSearchProfileResponse> {
        self.authenticated_call(|client| {
            let request = request.clone();
            Box::pin(async move {
                client
                    .retrieval
                    .execute_search_profile(client.auth_request(request))
                    .await
                    .map(|response| response.into_inner())
            })
        })
        .await
    }

    pub async fn explain_search_profile(
        &mut self,
        request: ExplainSearchProfileRequest,
    ) -> Result<ExplainSearchProfileResponse> {
        self.authenticated_call(|client| {
            let request = request.clone();
            Box::pin(async move {
                client
                    .retrieval
                    .explain_search_profile(client.auth_request(request))
                    .await
                    .map(|response| response.into_inner())
            })
        })
        .await
    }
}

impl AdminClient {
    pub async fn create_search_profile(
        &mut self,
        request: CreateSearchProfileRequest,
    ) -> Result<CreateSearchProfileResponse> {
        self.authenticated_call(|client| {
            let request = request.clone();
            Box::pin(async move {
                client
                    .search_profiles
                    .create_search_profile(client.auth_request(request))
                    .await
                    .map(|response| response.into_inner())
            })
        })
        .await
    }
    pub async fn get_search_profile(
        &mut self,
        request: GetSearchProfileRequest,
    ) -> Result<GetSearchProfileResponse> {
        self.authenticated_call(|client| {
            let request = request.clone();
            Box::pin(async move {
                client
                    .search_profiles
                    .get_search_profile(client.auth_request(request))
                    .await
                    .map(|response| response.into_inner())
            })
        })
        .await
    }
    pub async fn create_search_profile_version(
        &mut self,
        request: CreateSearchProfileVersionRequest,
    ) -> Result<CreateSearchProfileVersionResponse> {
        self.authenticated_call(|client| {
            let request = request.clone();
            Box::pin(async move {
                client
                    .search_profiles
                    .create_search_profile_version(client.auth_request(request))
                    .await
                    .map(|response| response.into_inner())
            })
        })
        .await
    }
    pub async fn get_search_profile_version(
        &mut self,
        request: GetSearchProfileVersionRequest,
    ) -> Result<GetSearchProfileVersionResponse> {
        self.authenticated_call(|client| {
            let request = request.clone();
            Box::pin(async move {
                client
                    .search_profiles
                    .get_search_profile_version(client.auth_request(request))
                    .await
                    .map(|response| response.into_inner())
            })
        })
        .await
    }
    pub async fn validate_search_profile_version(
        &mut self,
        request: ValidateSearchProfileVersionRequest,
    ) -> Result<ValidateSearchProfileVersionResponse> {
        self.authenticated_call(|client| {
            let request = request.clone();
            Box::pin(async move {
                client
                    .search_profiles
                    .validate_search_profile_version(client.auth_request(request))
                    .await
                    .map(|response| response.into_inner())
            })
        })
        .await
    }
    pub async fn activate_search_profile_version(
        &mut self,
        request: ActivateSearchProfileVersionRequest,
    ) -> Result<ActivateSearchProfileVersionResponse> {
        self.authenticated_call(|client| {
            let request = request.clone();
            Box::pin(async move {
                client
                    .search_profiles
                    .activate_search_profile_version(client.auth_request(request))
                    .await
                    .map(|response| response.into_inner())
            })
        })
        .await
    }
    pub async fn deprecate_search_profile_version(
        &mut self,
        request: DeprecateSearchProfileVersionRequest,
    ) -> Result<DeprecateSearchProfileVersionResponse> {
        self.authenticated_call(|client| {
            let request = request.clone();
            Box::pin(async move {
                client
                    .search_profiles
                    .deprecate_search_profile_version(client.auth_request(request))
                    .await
                    .map(|response| response.into_inner())
            })
        })
        .await
    }
    pub async fn reactivate_search_profile_version(
        &mut self,
        request: ReactivateSearchProfileVersionRequest,
    ) -> Result<ReactivateSearchProfileVersionResponse> {
        self.authenticated_call(|client| {
            let request = request.clone();
            Box::pin(async move {
                client
                    .search_profiles
                    .reactivate_search_profile_version(client.auth_request(request))
                    .await
                    .map(|response| response.into_inner())
            })
        })
        .await
    }
    pub async fn retire_search_profile_version(
        &mut self,
        request: RetireSearchProfileVersionRequest,
    ) -> Result<RetireSearchProfileVersionResponse> {
        self.authenticated_call(|client| {
            let request = request.clone();
            Box::pin(async move {
                client
                    .search_profiles
                    .retire_search_profile_version(client.auth_request(request))
                    .await
                    .map(|response| response.into_inner())
            })
        })
        .await
    }
    pub async fn delete_search_profile(
        &mut self,
        request: DeleteSearchProfileRequest,
    ) -> Result<DeleteSearchProfileResponse> {
        self.authenticated_call(|client| {
            let request = request.clone();
            Box::pin(async move {
                client
                    .search_profiles
                    .delete_search_profile(client.auth_request(request))
                    .await
                    .map(|response| response.into_inner())
            })
        })
        .await
    }

    pub async fn list_all_search_profiles(
        &mut self,
        request: Option<ListSearchProfilesRequest>,
    ) -> Result<Vec<SearchProfile>> {
        let mut request = request.unwrap_or_default();
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        loop {
            let response = self
                .authenticated_call(|client| {
                    let request = request.clone();
                    Box::pin(async move {
                        client
                            .search_profiles
                            .list_search_profiles(client.auth_request(request))
                            .await
                            .map(|response| response.into_inner())
                    })
                })
                .await?;
            out.extend(response.search_profiles);
            if response.next_page_token.is_empty() {
                return Ok(out);
            };
            if !seen.insert(response.next_page_token.clone()) {
                return Err(Error::Message(
                    "pagination returned a repeated page token".into(),
                ));
            };
            request.page_token = response.next_page_token;
        }
    }

    pub async fn list_all_search_profile_versions(
        &mut self,
        request: Option<ListSearchProfileVersionsRequest>,
    ) -> Result<Vec<SearchProfileVersion>> {
        let mut request = request.unwrap_or_default();
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        loop {
            let response = self
                .authenticated_call(|client| {
                    let request = request.clone();
                    Box::pin(async move {
                        client
                            .search_profiles
                            .list_search_profile_versions(client.auth_request(request))
                            .await
                            .map(|response| response.into_inner())
                    })
                })
                .await?;
            out.extend(response.search_profile_versions);
            if response.next_page_token.is_empty() {
                return Ok(out);
            };
            if !seen.insert(response.next_page_token.clone()) {
                return Err(Error::Message(
                    "pagination returned a repeated page token".into(),
                ));
            };
            request.page_token = response.next_page_token;
        }
    }

    pub async fn list_all_search_profile_usage(
        &mut self,
        request: Option<ListSearchProfileUsageRequest>,
    ) -> Result<Vec<UsageReference>> {
        let mut request = request.unwrap_or_default();
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        loop {
            let response = self
                .authenticated_call(|client| {
                    let request = request.clone();
                    Box::pin(async move {
                        client
                            .search_profiles
                            .list_search_profile_usage(client.auth_request(request))
                            .await
                            .map(|response| response.into_inner())
                    })
                })
                .await?;
            out.extend(response.usage);
            if response.next_page_token.is_empty() {
                return Ok(out);
            };
            if !seen.insert(response.next_page_token.clone()) {
                return Err(Error::Message(
                    "pagination returned a repeated page token".into(),
                ));
            };
            request.page_token = response.next_page_token;
        }
    }

    pub async fn validate_and_activate_search_profile_version(
        &mut self,
        scope: ResourceScope,
        version_id: impl Into<String>,
        idempotency_key: impl Into<String>,
    ) -> Result<ActivateSearchProfileVersionResponse> {
        let version_id = version_id.into().trim().to_owned();
        let idempotency_key = idempotency_key.into().trim().to_owned();
        if scope.space_id.trim().is_empty()
            || scope.domain_id.trim().is_empty()
            || version_id.is_empty()
            || idempotency_key.is_empty()
        {
            return Err(Error::Message(
                "search profile scope, version id, and idempotency key are required".into(),
            ));
        }
        let current = self
            .authenticated_call(|client| {
                let request = GetSearchProfileVersionRequest {
                    scope: Some(scope.clone()),
                    search_profile_version_id: version_id.clone(),
                };
                Box::pin(async move {
                    client
                        .search_profiles
                        .get_search_profile_version(client.auth_request(request))
                        .await
                        .map(|response| response.into_inner())
                })
            })
            .await?
            .search_profile_version
            .ok_or_else(|| Error::Message("search profile version response is missing".into()))?;
        let precondition = EtagPrecondition { etag: current.etag };
        let validation = self
            .authenticated_call(|client| {
                let request = ValidateSearchProfileVersionRequest {
                    scope: Some(scope.clone()),
                    search_profile_version_id: version_id.clone(),
                    precondition: Some(precondition.clone()),
                };
                Box::pin(async move {
                    client
                        .search_profiles
                        .validate_search_profile_version(client.auth_request(request))
                        .await
                        .map(|response| response.into_inner())
                })
            })
            .await?
            .validation_plan
            .ok_or_else(|| Error::Message("search profile validation plan is missing".into()))?;
        if !validation.valid {
            return Err(Error::Message(
                "search profile validation plan is not valid".into(),
            ));
        }
        self.authenticated_call(|client| {
            let request = ActivateSearchProfileVersionRequest {
                scope: Some(scope.clone()),
                search_profile_version_id: version_id.clone(),
                precondition: Some(precondition.clone()),
                validation_plan_id: validation.validation_plan_id.clone(),
                validation_digest: validation.validation_digest.clone(),
                idempotency_key: idempotency_key.clone(),
            };
            Box::pin(async move {
                client
                    .search_profiles
                    .activate_search_profile_version(client.auth_request(request))
                    .await
                    .map(|response| response.into_inner())
            })
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mycel::client::v1::{
        composed_retrieval_path, ComposedRetrievalFusion, ComposedRetrievalFusionInput,
        ComposedRetrievalProjection, LexicalRetrievalSpec,
    };

    fn scope() -> ResourceScope {
        ResourceScope {
            space_id: "space-1".into(),
            domain_id: "domain-1".into(),
        }
    }

    #[test]
    fn limits_reject_zero_and_hard_ceiling() {
        assert!(RetrievalExecutionLimitOptions {
            maximum_output_rows: Some(0),
            ..Default::default()
        }
        .to_proto()
        .is_err());
        assert!(RetrievalExecutionLimitOptions {
            maximum_edges_loaded: Some(MAXIMUM_PROFILE_EDGES_LOADED + 1),
            ..Default::default()
        }
        .to_proto()
        .is_err());
    }

    #[test]
    fn request_builders_keep_runtime_values_typed() {
        let mut parameters = HashMap::new();
        parameters.insert(
            "query".into(),
            search_profile_text_parameter("private query"),
        );
        let request = search_profile_request(SearchProfileExecutionOptions {
            scope: scope(),
            search_profile_id: "profile-1".into(),
            search_profile_version_id: "version-1".into(),
            parameters,
            retrieval_request_id: "request-1".into(),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(request.parameters.len(), 1);
        assert!(SearchProfilePager::new(request).is_ok());
        assert!(search_profile_vector_parameter("type-1", &[1.0, f32::NAN]).is_err());
    }

    #[test]
    fn composed_request_defaults_rrf_and_exact_policy() {
        let path = ComposedRetrievalPath {
            path_id: "lexical".into(),
            failure_policy: ComposedRetrievalPathFailurePolicy::Required as i32,
            retrieval: Some(composed_retrieval_path::Retrieval::Lexical(
                LexicalRetrievalSpec::default(),
            )),
        };
        let request = composed_retrieval_request(ComposedRetrievalOptions {
            scope: scope(),
            paths: vec![path],
            projection: Some(ComposedRetrievalProjection {
                target: 1,
                traversal_id: String::new(),
                deduplicate: true,
            }),
            fusion: Some(ComposedRetrievalFusion {
                algorithm: ComposedRetrievalFusionAlgorithm::WeightedReciprocalRank as i32,
                reciprocal_rank_constant: 0,
                inputs: vec![ComposedRetrievalFusionInput {
                    path_id: "lexical".into(),
                    weight: 1.0,
                }],
            }),
            limit: 10,
            retrieval_request_id: "request-1".into(),
            ..Default::default()
        })
        .unwrap();
        let retrieval = request.retrieval.unwrap().retrieval.unwrap();
        match retrieval {
            retrieval_spec::Retrieval::Composed(value) => {
                assert_eq!(value.fusion.unwrap().reciprocal_rank_constant, 60);
                assert_eq!(value.policy.unwrap().accuracy, AccuracyPolicy::Exact as i32)
            }
            _ => panic!("expected composed"),
        }
    }

    #[test]
    fn gql_clause_is_deterministic_and_structural() {
        let bindings =
            HashMap::from([("top".into(), "limit".into()), ("query".into(), "q".into())]);
        assert_eq!(search_profile_gql_clause("n","profile-1","version-1",&bindings,"hit").unwrap(),"SEARCH n USING PROFILE 'profile-1' VERSION 'version-1' PARAMETERS {query: $q, top: $limit} AS hit");
        assert!(search_profile_gql_clause("n", "bad'profile", "", &bindings, "hit").is_err());
    }
}
