use std::{collections::HashSet, time::Duration};

use mycel::{
    client::v1::{
        retrieval_spec, vector_query_input, ExecuteRetrievalRequest, ExecuteRetrievalResponse,
        ExplainRetrievalRequest, ExplainRetrievalResponse, LexicalPopulationSelector,
        LexicalRetrievalEvidence, LexicalRetrievalSpec, NaturalLanguageVectorQuery,
        RetrievalEntityRef, RetrievalResult, RetrievalSpec, TypedQueryVector,
        VectorPopulationSelector, VectorQueryInput, VectorRetrievalSpec,
    },
    common::v1::{
        AccuracyPolicy, CoverageBudget, EntityKind, FreshnessPolicy, IndexCoveragePolicy,
        LexicalExpression, PartialResultPolicy, ReadContext, ResourceScope,
        RetrievalAccessPathKind, RetrievalPathEvidence, RetrievalPolicy,
    },
};

use crate::{decode_float32_le, Client, Error, LexicalRankingOptions, Result};

pub const LEXICAL_REASON_INDEX_COVERAGE_UNAVAILABLE: &str = "INDEX_COVERAGE_UNAVAILABLE";
pub const LEXICAL_REASON_INDEX_NOT_READY: &str = "INDEX_NOT_READY";
pub const LEXICAL_REASON_INDEX_VERSION_INCOMPATIBLE: &str = "INDEX_VERSION_INCOMPATIBLE";
pub const LEXICAL_REASON_INDEX_WAIT_TIMEOUT: &str = "INDEX_WAIT_TIMEOUT";
pub const LEXICAL_REASON_SNAPSHOT_EXPIRED: &str = "SNAPSHOT_EXPIRED";
pub const LEXICAL_REASON_CURSOR_EXPIRED: &str = "CURSOR_EXPIRED";
pub const LEXICAL_REASON_SECURITY_POPULATION_UNSUPPORTED: &str = "SECURITY_POPULATION_UNSUPPORTED";
pub const LEXICAL_REASON_AUTHORIZATION_CHANGED: &str = "AUTHORIZATION_CHANGED";
pub const LEXICAL_REASON_MISSING_DERIVED_DATA: &str = "MISSING_DERIVED_DATA";
pub const LEXICAL_REASON_PENDING_REVISION_SPAN_LIMIT_EXCEEDED: &str =
    "PENDING_REVISION_SPAN_LIMIT_EXCEEDED";
pub const LEXICAL_REASON_COVERAGE_MEMORY_LIMIT_EXCEEDED: &str = "COVERAGE_MEMORY_LIMIT_EXCEEDED";
pub const LEXICAL_REASON_FALLBACK_POPULATION_LIMIT_EXCEEDED: &str =
    "AUTHORIZED_FALLBACK_POPULATION_LIMIT_EXCEEDED";
pub const LEXICAL_REASON_CATCHUP_DOCUMENT_LIMIT_EXCEEDED: &str =
    "LEXICAL_CATCHUP_DOCUMENT_LIMIT_EXCEEDED";
pub const LEXICAL_REASON_CATCHUP_BYTE_LIMIT_EXCEEDED: &str = "LEXICAL_CATCHUP_BYTE_LIMIT_EXCEEDED";
pub const LEXICAL_REASON_FALLBACK_DOCUMENT_LIMIT_EXCEEDED: &str =
    "LEXICAL_FALLBACK_DOCUMENT_LIMIT_EXCEEDED";
pub const LEXICAL_REASON_QUERY_RESOURCE_LIMIT_EXCEEDED: &str = "QUERY_RESOURCE_LIMIT_EXCEEDED";

pub const MAXIMUM_RETRIEVAL_PAGE_SIZE: u32 = 10_000;
pub const MAXIMUM_RETRIEVAL_PENDING_REVISION_SPAN: u64 = 100_000;
pub const MAXIMUM_RETRIEVAL_PENDING_EXACT_VECTORS: u64 = 200_000;
pub const MAXIMUM_RETRIEVAL_FALLBACK_POPULATION: u64 = 500_000;
pub const MAXIMUM_RETRIEVAL_AUTHORITATIVE_BYTES: u64 = 2 * 1024 * 1024 * 1024;
pub const MAXIMUM_RETRIEVAL_WORKING_MEMORY_BYTES: u64 = 512 * 1024 * 1024;
pub const MAXIMUM_RETRIEVAL_QUERY_LOCAL_LEXICAL_DOCUMENTS: u64 = 50_000;
pub const MAXIMUM_RETRIEVAL_LEXICAL_SOURCE_BYTES: u64 = 256 * 1024 * 1024;
pub const MAXIMUM_RETRIEVAL_LEXICAL_FALLBACK_DOCUMENTS: u64 = 200_000;
pub const MAXIMUM_RETRIEVAL_WAIT: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CoverageBudgetOptions {
    pub maximum_pending_revision_span: Option<u64>,
    pub maximum_pending_exact_vectors: Option<u64>,
    pub maximum_full_fallback_population: Option<u64>,
    pub maximum_authoritative_vector_bytes: Option<u64>,
    pub maximum_working_memory_bytes: Option<u64>,
    pub maximum_query_local_lexical_documents: Option<u64>,
    pub maximum_lexical_source_bytes: Option<u64>,
    pub maximum_lexical_fallback_documents: Option<u64>,
    pub maximum_wait: Option<Duration>,
}

impl CoverageBudgetOptions {
    pub fn to_proto(&self) -> Result<CoverageBudget> {
        for (name, value, maximum) in [
            (
                "maximum pending revision span",
                self.maximum_pending_revision_span,
                MAXIMUM_RETRIEVAL_PENDING_REVISION_SPAN,
            ),
            (
                "maximum pending exact vectors",
                self.maximum_pending_exact_vectors,
                MAXIMUM_RETRIEVAL_PENDING_EXACT_VECTORS,
            ),
            (
                "maximum full fallback population",
                self.maximum_full_fallback_population,
                MAXIMUM_RETRIEVAL_FALLBACK_POPULATION,
            ),
            (
                "maximum authoritative vector bytes",
                self.maximum_authoritative_vector_bytes,
                MAXIMUM_RETRIEVAL_AUTHORITATIVE_BYTES,
            ),
            (
                "maximum working memory bytes",
                self.maximum_working_memory_bytes,
                MAXIMUM_RETRIEVAL_WORKING_MEMORY_BYTES,
            ),
            (
                "maximum query-local lexical documents",
                self.maximum_query_local_lexical_documents,
                MAXIMUM_RETRIEVAL_QUERY_LOCAL_LEXICAL_DOCUMENTS,
            ),
            (
                "maximum lexical source bytes",
                self.maximum_lexical_source_bytes,
                MAXIMUM_RETRIEVAL_LEXICAL_SOURCE_BYTES,
            ),
            (
                "maximum lexical fallback documents",
                self.maximum_lexical_fallback_documents,
                MAXIMUM_RETRIEVAL_LEXICAL_FALLBACK_DOCUMENTS,
            ),
        ] {
            if value.is_some_and(|value| value == 0 || value > maximum) {
                return Err(Error::Message(format!(
                    "retrieval {name} must be between 1 and {maximum}"
                )));
            }
        }
        if self
            .maximum_wait
            .is_some_and(|value| value == Duration::ZERO || value > MAXIMUM_RETRIEVAL_WAIT)
        {
            return Err(Error::Message(
                "retrieval maximum wait must be between 1ns and 30s".into(),
            ));
        }
        let maximum_wait = self.maximum_wait.map(|value| prost_types::Duration {
            seconds: value.as_secs().try_into().unwrap_or(i64::MAX),
            nanos: value.subsec_nanos() as i32,
        });
        Ok(CoverageBudget {
            maximum_pending_revision_span: self.maximum_pending_revision_span,
            maximum_pending_exact_vectors: self.maximum_pending_exact_vectors,
            maximum_full_fallback_population: self.maximum_full_fallback_population,
            maximum_authoritative_vector_bytes: self.maximum_authoritative_vector_bytes,
            maximum_working_memory_bytes: self.maximum_working_memory_bytes,
            maximum_wait,
            maximum_query_local_lexical_documents: self.maximum_query_local_lexical_documents,
            maximum_lexical_source_bytes: self.maximum_lexical_source_bytes,
            maximum_lexical_fallback_documents: self.maximum_lexical_fallback_documents,
        })
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RetrievalPolicyOptions {
    pub freshness: FreshnessPolicy,
    pub coverage: IndexCoveragePolicy,
    pub accuracy: AccuracyPolicy,
    pub partial_results: PartialResultPolicy,
    pub budget: Option<CoverageBudgetOptions>,
}

impl RetrievalPolicyOptions {
    pub fn to_proto(&self) -> Result<RetrievalPolicy> {
        let accuracy = match self.accuracy {
            AccuracyPolicy::Unspecified => AccuracyPolicy::Exact,
            AccuracyPolicy::Exact | AccuracyPolicy::Approximate | AccuracyPolicy::Auto => {
                self.accuracy
            }
        };
        Ok(RetrievalPolicy {
            freshness: self.freshness as i32,
            coverage: self.coverage as i32,
            accuracy: accuracy as i32,
            partial_results: self.partial_results as i32,
            coverage_budget: self
                .budget
                .as_ref()
                .map(CoverageBudgetOptions::to_proto)
                .transpose()?,
        })
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct VectorPopulationOptions {
    pub index_id: String,
    pub index_version_id: String,
    pub embedding_definition_version_ids: Vec<String>,
    pub eligible_entities: Vec<RetrievalEntityRef>,
}

impl VectorPopulationOptions {
    fn to_proto(&self) -> Result<VectorPopulationSelector> {
        if self
            .embedding_definition_version_ids
            .iter()
            .any(|value| value.trim().is_empty())
        {
            return Err(Error::Message(
                "embedding definition version ids must be non-empty".into(),
            ));
        }
        if self.eligible_entities.iter().any(|value| {
            value.entity_id.trim().is_empty()
                || EntityKind::try_from(value.entity_kind).unwrap_or(EntityKind::Unspecified)
                    == EntityKind::Unspecified
        }) {
            return Err(Error::Message("eligible entity is invalid".into()));
        }
        if self.index_id.trim().is_empty()
            && self.index_version_id.trim().is_empty()
            && self.embedding_definition_version_ids.is_empty()
        {
            return Err(Error::Message(
                "retrieval population requires an index or embedding definition version".into(),
            ));
        }
        Ok(VectorPopulationSelector {
            index_id: self.index_id.trim().into(),
            index_version_id: self.index_version_id.trim().into(),
            embedding_definition_version_ids: self
                .embedding_definition_version_ids
                .iter()
                .map(|value| value.trim().to_string())
                .collect(),
            eligible_entities: self.eligible_entities.clone(),
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct VectorRetrievalOptions {
    pub scope: ResourceScope,
    pub read_context: Option<ReadContext>,
    pub population: VectorPopulationOptions,
    pub limit: u32,
    pub minimum_score: Option<f64>,
    pub policy: RetrievalPolicyOptions,
    pub retrieval_request_id: String,
    pub page_size: u32,
}

pub fn typed_vector_request(
    options: VectorRetrievalOptions,
    embedding_type_id: impl Into<String>,
    vector_float32_le: Vec<u8>,
) -> Result<ExecuteRetrievalRequest> {
    let embedding_type_id = embedding_type_id.into();
    if embedding_type_id.trim().is_empty() {
        return Err(Error::Message("embedding type id is required".into()));
    }
    decode_float32_le(&vector_float32_le)?;
    build_request(
        options,
        VectorQueryInput {
            query_input: Some(vector_query_input::QueryInput::TypedVector(
                TypedQueryVector {
                    embedding_type_id: embedding_type_id.trim().into(),
                    vector_float32_le,
                },
            )),
        },
        false,
    )
}

pub fn natural_language_request(
    options: VectorRetrievalOptions,
    query_text: impl Into<String>,
    embedding_definition_version_id: impl Into<String>,
    inference_profile_version_id: impl Into<String>,
) -> Result<ExecuteRetrievalRequest> {
    let query_text = query_text.into();
    let definition_id = embedding_definition_version_id.into();
    let profile_id = inference_profile_version_id.into();
    if query_text.trim().is_empty()
        || definition_id.trim().is_empty()
        || profile_id.trim().is_empty()
    {
        return Err(Error::Message(
            "query text, embedding definition version, and inference profile version are required"
                .into(),
        ));
    }
    if options.population.embedding_definition_version_ids.len() != 1
        || options.population.embedding_definition_version_ids[0].trim() != definition_id.trim()
    {
        return Err(Error::Message(
            "natural-language retrieval requires one matching population definition version".into(),
        ));
    }
    build_request(
        options,
        VectorQueryInput {
            query_input: Some(vector_query_input::QueryInput::Text(
                NaturalLanguageVectorQuery {
                    query_text,
                    embedding_definition_version_id: definition_id.trim().into(),
                    inference_profile_version_id: profile_id.trim().into(),
                },
            )),
        },
        true,
    )
}

fn build_request(
    options: VectorRetrievalOptions,
    query: VectorQueryInput,
    natural: bool,
) -> Result<ExecuteRetrievalRequest> {
    if options.scope.space_id.trim().is_empty() || options.scope.domain_id.trim().is_empty() {
        return Err(Error::Message(
            "retrieval scope requires space and domain ids".into(),
        ));
    }
    if options.limit == 0 || options.limit > 100_000 {
        return Err(Error::Message(
            "retrieval limit must be between 1 and 100000".into(),
        ));
    }
    if options.retrieval_request_id.trim().is_empty() {
        return Err(Error::Message("retrieval request id is required".into()));
    }
    if options
        .minimum_score
        .is_some_and(|minimum_score| !minimum_score.is_finite())
    {
        return Err(Error::Message(
            "retrieval minimum score must be finite".into(),
        ));
    }
    if options.page_size > MAXIMUM_RETRIEVAL_PAGE_SIZE {
        return Err(Error::Message(format!(
            "retrieval page size cannot exceed {MAXIMUM_RETRIEVAL_PAGE_SIZE}"
        )));
    }
    let population = options.population.to_proto()?;
    if natural && population.embedding_definition_version_ids.len() != 1 {
        return Err(Error::Message(
            "natural-language retrieval requires exactly one embedding definition version".into(),
        ));
    }
    Ok(ExecuteRetrievalRequest {
        scope: Some(options.scope),
        read_context: options.read_context,
        retrieval: Some(RetrievalSpec {
            retrieval: Some(retrieval_spec::Retrieval::Vector(VectorRetrievalSpec {
                query: Some(query),
                population: Some(population),
                limit: options.limit,
                minimum_score: options.minimum_score,
                policy: Some(options.policy.to_proto()?),
            })),
        }),
        retrieval_request_id: options.retrieval_request_id.trim().into(),
        page_size: options.page_size,
        page_token: Vec::new(),
        execution_limits: None,
    })
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct LexicalPopulationOptions {
    pub index_id: String,
    pub index_version_id: String,
    pub projection_ids: Vec<String>,
    pub eligible_entities: Vec<RetrievalEntityRef>,
}

impl LexicalPopulationOptions {
    fn to_proto(&self) -> Result<LexicalPopulationSelector> {
        if self.index_id.trim().is_empty() && self.index_version_id.trim().is_empty() {
            return Err(Error::Message(
                "lexical retrieval population requires index id or index version id".into(),
            ));
        }
        if self
            .projection_ids
            .iter()
            .any(|value| value.trim().is_empty())
        {
            return Err(Error::Message(
                "lexical projection ids must be non-empty".into(),
            ));
        }
        let mut projections = HashSet::new();
        if self
            .projection_ids
            .iter()
            .any(|value| !projections.insert(value.trim().to_string()))
        {
            return Err(Error::Message(
                "lexical projection ids must be unique".into(),
            ));
        }
        if self.eligible_entities.iter().any(|value| {
            value.entity_id.trim().is_empty()
                || EntityKind::try_from(value.entity_kind).unwrap_or(EntityKind::Unspecified)
                    == EntityKind::Unspecified
        }) {
            return Err(Error::Message("eligible entity is invalid".into()));
        }
        Ok(LexicalPopulationSelector {
            index_id: self.index_id.trim().into(),
            index_version_id: self.index_version_id.trim().into(),
            projection_ids: self
                .projection_ids
                .iter()
                .map(|value| value.trim().to_string())
                .collect(),
            eligible_entities: self.eligible_entities.clone(),
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LexicalRetrievalOptions {
    pub scope: ResourceScope,
    pub read_context: Option<ReadContext>,
    pub population: LexicalPopulationOptions,
    pub expression: LexicalExpression,
    pub ranking: LexicalRankingOptions,
    pub limit: u32,
    pub minimum_score: Option<f64>,
    pub policy: RetrievalPolicyOptions,
    pub retrieval_request_id: String,
    pub page_size: u32,
}

pub fn lexical_request(options: LexicalRetrievalOptions) -> Result<ExecuteRetrievalRequest> {
    if options.scope.space_id.trim().is_empty() || options.scope.domain_id.trim().is_empty() {
        return Err(Error::Message(
            "retrieval scope requires space and domain ids".into(),
        ));
    }
    crate::validate_lexical_expression(&options.expression)?;
    if options.limit == 0 || options.limit > 100_000 {
        return Err(Error::Message(
            "lexical retrieval limit must be between 1 and 100000".into(),
        ));
    }
    if options.retrieval_request_id.trim().is_empty() {
        return Err(Error::Message("retrieval request id is required".into()));
    }
    if options
        .minimum_score
        .is_some_and(|minimum_score| !minimum_score.is_finite())
    {
        return Err(Error::Message(
            "lexical minimum score must be finite".into(),
        ));
    }
    if options.page_size > MAXIMUM_RETRIEVAL_PAGE_SIZE {
        return Err(Error::Message(format!(
            "retrieval page size cannot exceed {MAXIMUM_RETRIEVAL_PAGE_SIZE}"
        )));
    }
    let policy = options.policy.to_proto()?;
    if AccuracyPolicy::try_from(policy.accuracy).unwrap_or(AccuracyPolicy::Unspecified)
        == AccuracyPolicy::Approximate
    {
        return Err(Error::Message(
            "lexical retrieval does not support approximate accuracy".into(),
        ));
    }
    Ok(ExecuteRetrievalRequest {
        scope: Some(options.scope),
        read_context: options.read_context,
        retrieval: Some(RetrievalSpec {
            retrieval: Some(retrieval_spec::Retrieval::Lexical(LexicalRetrievalSpec {
                expression: Some(options.expression),
                population: Some(options.population.to_proto()?),
                ranking: Some(options.ranking.to_proto()?),
                limit: options.limit,
                minimum_score: options.minimum_score,
                policy: Some(policy),
            })),
        }),
        retrieval_request_id: options.retrieval_request_id.trim().into(),
        page_size: options.page_size,
        page_token: Vec::new(),
        execution_limits: None,
    })
}

pub fn lexical_explain_request(
    mut options: LexicalRetrievalOptions,
) -> Result<ExplainRetrievalRequest> {
    if options.retrieval_request_id.trim().is_empty() {
        options.retrieval_request_id = "explain-validation-only".into();
    }
    let request = lexical_request(options)?;
    Ok(ExplainRetrievalRequest {
        scope: request.scope,
        read_context: request.read_context,
        retrieval: request.retrieval,
    })
}

pub fn lexical_retrieval_reason(err: &Error) -> Option<&'static str> {
    let reason = crate::structured_error(err)?.reason;
    match reason.as_str() {
        LEXICAL_REASON_INDEX_COVERAGE_UNAVAILABLE => {
            Some(LEXICAL_REASON_INDEX_COVERAGE_UNAVAILABLE)
        }
        LEXICAL_REASON_INDEX_NOT_READY => Some(LEXICAL_REASON_INDEX_NOT_READY),
        LEXICAL_REASON_INDEX_VERSION_INCOMPATIBLE => {
            Some(LEXICAL_REASON_INDEX_VERSION_INCOMPATIBLE)
        }
        LEXICAL_REASON_INDEX_WAIT_TIMEOUT => Some(LEXICAL_REASON_INDEX_WAIT_TIMEOUT),
        LEXICAL_REASON_SNAPSHOT_EXPIRED => Some(LEXICAL_REASON_SNAPSHOT_EXPIRED),
        LEXICAL_REASON_CURSOR_EXPIRED => Some(LEXICAL_REASON_CURSOR_EXPIRED),
        LEXICAL_REASON_SECURITY_POPULATION_UNSUPPORTED => {
            Some(LEXICAL_REASON_SECURITY_POPULATION_UNSUPPORTED)
        }
        LEXICAL_REASON_AUTHORIZATION_CHANGED => Some(LEXICAL_REASON_AUTHORIZATION_CHANGED),
        LEXICAL_REASON_MISSING_DERIVED_DATA => Some(LEXICAL_REASON_MISSING_DERIVED_DATA),
        LEXICAL_REASON_PENDING_REVISION_SPAN_LIMIT_EXCEEDED => {
            Some(LEXICAL_REASON_PENDING_REVISION_SPAN_LIMIT_EXCEEDED)
        }
        LEXICAL_REASON_COVERAGE_MEMORY_LIMIT_EXCEEDED => {
            Some(LEXICAL_REASON_COVERAGE_MEMORY_LIMIT_EXCEEDED)
        }
        LEXICAL_REASON_FALLBACK_POPULATION_LIMIT_EXCEEDED => {
            Some(LEXICAL_REASON_FALLBACK_POPULATION_LIMIT_EXCEEDED)
        }
        LEXICAL_REASON_CATCHUP_DOCUMENT_LIMIT_EXCEEDED => {
            Some(LEXICAL_REASON_CATCHUP_DOCUMENT_LIMIT_EXCEEDED)
        }
        LEXICAL_REASON_CATCHUP_BYTE_LIMIT_EXCEEDED => {
            Some(LEXICAL_REASON_CATCHUP_BYTE_LIMIT_EXCEEDED)
        }
        LEXICAL_REASON_FALLBACK_DOCUMENT_LIMIT_EXCEEDED => {
            Some(LEXICAL_REASON_FALLBACK_DOCUMENT_LIMIT_EXCEEDED)
        }
        LEXICAL_REASON_QUERY_RESOURCE_LIMIT_EXCEEDED => {
            Some(LEXICAL_REASON_QUERY_RESOURCE_LIMIT_EXCEEDED)
        }
        _ => None,
    }
}

pub fn lexical_evidence(result: &RetrievalResult) -> Option<LexicalRetrievalEvidence> {
    result.lexical_evidence.clone()
}

pub fn lexical_access_paths(response: &ExecuteRetrievalResponse) -> Vec<RetrievalPathEvidence> {
    response
        .read_evidence
        .as_ref()
        .map(|evidence| {
            evidence
                .access_paths
                .iter()
                .filter(|path| {
                    RetrievalAccessPathKind::try_from(path.kind)
                        .unwrap_or(RetrievalAccessPathKind::Unspecified)
                        == RetrievalAccessPathKind::Lexical
                })
                .cloned()
                .collect()
        })
        .unwrap_or_default()
}

#[derive(Debug, Clone)]
pub struct RetrievalPager {
    first: ExecuteRetrievalRequest,
    next: Vec<u8>,
    seen: HashSet<Vec<u8>>,
    started: bool,
    done: bool,
}

impl RetrievalPager {
    pub fn new(request: ExecuteRetrievalRequest) -> Result<Self> {
        if request.scope.is_none() || request.retrieval.is_none() || !request.page_token.is_empty()
        {
            return Err(Error::Message(
                "retrieval pager requires a fresh retrieval request".into(),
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

    pub async fn next(&mut self, client: &mut Client) -> Result<ExecuteRetrievalResponse> {
        if self.done {
            return Err(Error::Message("retrieval pagination is complete".into()));
        }
        let response = client.execute_retrieval(self.next_request()).await?;
        self.record_response(&response)?;
        Ok(response)
    }

    fn next_request(&self) -> ExecuteRetrievalRequest {
        if !self.started {
            return self.first.clone();
        }
        ExecuteRetrievalRequest {
            scope: self.first.scope.clone(),
            read_context: self.first.read_context.clone(),
            retrieval: None,
            retrieval_request_id: String::new(),
            page_size: self.first.page_size,
            page_token: self.next.clone(),
            execution_limits: None,
        }
    }

    fn record_response(&mut self, response: &ExecuteRetrievalResponse) -> Result<()> {
        self.started = true;
        self.first.retrieval = None;
        self.first.retrieval_request_id.clear();
        match response
            .next_page
            .as_ref()
            .filter(|value| !value.token.is_empty())
        {
            Some(next) => {
                if !self.seen.insert(next.token.clone()) {
                    self.done = true;
                    return Err(Error::Message(
                        "retrieval pagination returned a repeated page token".into(),
                    ));
                }
                self.next = next.token.clone();
            }
            None => {
                self.next.clear();
                self.done = true;
            }
        }
        Ok(())
    }
}

impl Client {
    pub async fn execute_retrieval(
        &mut self,
        request: ExecuteRetrievalRequest,
    ) -> Result<ExecuteRetrievalResponse> {
        self.authenticated_call(|client| {
            let request = request.clone();
            Box::pin(async move {
                client
                    .retrieval
                    .execute_retrieval(client.auth_request(request))
                    .await
                    .map(|response| response.into_inner())
            })
        })
        .await
    }

    pub async fn explain_retrieval(
        &mut self,
        request: ExplainRetrievalRequest,
    ) -> Result<ExplainRetrievalResponse> {
        self.authenticated_call(|client| {
            let request = request.clone();
            Box::pin(async move {
                client
                    .retrieval
                    .explain_retrieval(client.auth_request(request))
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
    use crate::encode_float32_le;

    fn options() -> VectorRetrievalOptions {
        VectorRetrievalOptions {
            scope: ResourceScope {
                space_id: "space-1".into(),
                domain_id: "domain-1".into(),
            },
            read_context: None,
            population: VectorPopulationOptions {
                embedding_definition_version_ids: vec!["definition-1".into()],
                ..Default::default()
            },
            limit: 10,
            minimum_score: None,
            policy: RetrievalPolicyOptions::default(),
            retrieval_request_id: "request-1".into(),
            page_size: 5,
        }
    }

    #[test]
    fn policies_keep_accuracy_coverage_and_partial_results_independent() {
        let policy = RetrievalPolicyOptions {
            freshness: FreshnessPolicy::AllowStale,
            coverage: IndexCoveragePolicy::WaitForIndex,
            accuracy: AccuracyPolicy::Unspecified,
            partial_results: PartialResultPolicy::Disallow,
            budget: Some(CoverageBudgetOptions {
                maximum_pending_revision_span: Some(12),
                maximum_query_local_lexical_documents: Some(500),
                maximum_lexical_source_bytes: Some(1024 * 1024),
                maximum_lexical_fallback_documents: Some(1000),
                ..Default::default()
            }),
        }
        .to_proto()
        .unwrap();
        assert_eq!(policy.accuracy, AccuracyPolicy::Exact as i32);
        assert_eq!(policy.coverage, IndexCoveragePolicy::WaitForIndex as i32);
        for accuracy in [AccuracyPolicy::Approximate, AccuracyPolicy::Auto] {
            let mapped = RetrievalPolicyOptions {
                accuracy,
                ..Default::default()
            }
            .to_proto()
            .unwrap();
            assert_eq!(mapped.accuracy, accuracy as i32);
        }
        let budget = policy.coverage_budget.unwrap();
        assert_eq!(budget.maximum_pending_revision_span, Some(12));
        assert_eq!(budget.maximum_query_local_lexical_documents, Some(500));
        assert_eq!(budget.maximum_lexical_source_bytes, Some(1024 * 1024));
        assert_eq!(budget.maximum_lexical_fallback_documents, Some(1000));
        assert!(CoverageBudgetOptions {
            maximum_working_memory_bytes: Some(MAXIMUM_RETRIEVAL_WORKING_MEMORY_BYTES + 1),
            ..Default::default()
        }
        .to_proto()
        .is_err());
        assert!(CoverageBudgetOptions {
            maximum_lexical_source_bytes: Some(MAXIMUM_RETRIEVAL_LEXICAL_SOURCE_BYTES + 1),
            ..Default::default()
        }
        .to_proto()
        .is_err());
        assert!(CoverageBudgetOptions {
            maximum_wait: Some(MAXIMUM_RETRIEVAL_WAIT + Duration::from_nanos(1)),
            ..Default::default()
        }
        .to_proto()
        .is_err());
    }

    #[test]
    fn lexical_request_and_explain_bind_exact_typed_contracts() {
        let options = LexicalRetrievalOptions {
            scope: ResourceScope {
                space_id: "space-1".into(),
                domain_id: "domain-1".into(),
            },
            read_context: None,
            population: LexicalPopulationOptions {
                index_version_id: "index-version-1".into(),
                projection_ids: vec!["projection-1".into()],
                ..Default::default()
            },
            expression: crate::lexical_term("Graph").unwrap(),
            ranking: LexicalRankingOptions::default(),
            limit: 10,
            minimum_score: None,
            policy: RetrievalPolicyOptions::default(),
            retrieval_request_id: "request-1".into(),
            page_size: 5,
        };
        let request = lexical_request(options.clone()).unwrap();
        match request.retrieval.unwrap().retrieval.unwrap() {
            retrieval_spec::Retrieval::Lexical(value) => {
                assert_eq!(
                    value.population.unwrap().index_version_id,
                    "index-version-1"
                );
                assert_eq!(value.policy.unwrap().accuracy, AccuracyPolicy::Exact as i32);
            }
            _ => panic!("expected lexical retrieval"),
        }
        assert!(lexical_explain_request(options)
            .unwrap()
            .retrieval
            .is_some());
    }

    #[test]
    fn phase13_interoperability_fixture_preserves_opaque_continuation() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../tests/testdata/phase13_sdk_interoperability_v1.json"
        ))
        .unwrap();
        assert_eq!(
            fixture["contract"].as_str(),
            Some("semantic-refactoring-phase13-sdk-interoperability-v1")
        );
        let continuation = &fixture["continuation"];
        let token = fixture_bytes(&continuation["tokenBytes"]);
        let mut opts = options();
        opts.scope.space_id = continuation["scope"]["spaceId"]
            .as_str()
            .unwrap()
            .to_owned();
        opts.scope.domain_id = continuation["scope"]["domainId"]
            .as_str()
            .unwrap()
            .to_owned();
        opts.page_size = continuation["pageSize"].as_u64().unwrap() as u32;
        let mut request =
            natural_language_request(opts, "must-not-be-repeated", "definition-1", "profile-1")
                .unwrap();
        request.execution_limits = Some(mycel::common::v1::RetrievalExecutionLimits::default());
        let mut pager = RetrievalPager::new(request).unwrap();
        pager
            .record_response(&ExecuteRetrievalResponse {
                next_page: Some(mycel::client::v1::RetrievalCursorEvidence {
                    token: token.clone(),
                    ..Default::default()
                }),
                ..Default::default()
            })
            .unwrap();
        let next = pager.next_request();
        assert_eq!(
            next.scope.as_ref().unwrap().space_id,
            continuation["scope"]["spaceId"].as_str().unwrap()
        );
        assert_eq!(
            next.scope.as_ref().unwrap().domain_id,
            continuation["scope"]["domainId"].as_str().unwrap()
        );
        assert_eq!(
            next.page_size,
            continuation["pageSize"].as_u64().unwrap() as u32
        );
        assert_eq!(next.page_token, token);
        assert!(next.retrieval.is_none());
        assert!(next.retrieval_request_id.is_empty());
        assert!(next.execution_limits.is_none());
    }

    fn fixture_bytes(value: &serde_json::Value) -> Vec<u8> {
        value
            .as_array()
            .unwrap()
            .iter()
            .map(|value| u8::try_from(value.as_u64().unwrap()).unwrap())
            .collect()
    }

    #[test]
    fn request_builders_validate_float32_and_exclusive_input() {
        let request =
            typed_vector_request(options(), "type-1", encode_float32_le(&[1.0, 0.0]).unwrap())
                .unwrap();
        assert!(request.retrieval.is_some());
        assert!(typed_vector_request(options(), "type-1", vec![0, 1]).is_err());
        let mut non_finite = options();
        non_finite.minimum_score = Some(f64::NAN);
        assert!(typed_vector_request(
            non_finite,
            "type-1",
            encode_float32_le(&[1.0, 0.0]).unwrap()
        )
        .is_err());
        assert!(
            natural_language_request(options(), "private query", "definition-1", "profile-1")
                .is_ok()
        );
    }
}
