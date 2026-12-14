use std::collections::HashSet;

use mycel::{
    admin::v1::{
        ActivateIndexVersionRequest, ActivateIndexVersionResponse, CreateIndexVersionRequest,
        CreateIndexVersionResponse, DeleteIndexRequest, DeleteIndexResponse,
        DeprecateIndexVersionRequest, DeprecateIndexVersionResponse, GetIndexRequest,
        GetIndexVersionRequest, HnswConstructionConfiguration, Index, IndexGeneration,
        IndexMembershipDefinition, IndexVersion, LexicalDocumentProjection,
        LexicalFieldConfiguration, LexicalIndexConfiguration, ListIndexGenerationsRequest,
        ListIndexUsageRequest, ListIndexVersionsRequest, ListIndexesRequest,
        ReactivateIndexVersionRequest, ReactivateIndexVersionResponse, RetireIndexVersionRequest,
        RetireIndexVersionResponse,
    },
    common::v1::{
        lexical_expression, EntityKind, EtagPrecondition, LexicalBooleanExpression,
        LexicalExpression, LexicalFieldExpression, LexicalFieldRanking, LexicalKeywordExpression,
        LexicalNotExpression, LexicalPhraseExpression, LexicalRankingAlgorithm,
        LexicalRankingConfiguration, LexicalTermExpression, ResourceScope, UsageReference,
    },
};

use crate::{AdminClient, Error, Result};

pub const MINIMUM_HNSW_MAXIMUM_CONNECTIONS: u32 = 4;
pub const MAXIMUM_HNSW_MAXIMUM_CONNECTIONS: u32 = 64;
pub const DEFAULT_HNSW_MAXIMUM_CONNECTIONS: u32 = 16;
pub const MINIMUM_HNSW_CONSTRUCTION_EFFORT: u32 = 16;
pub const MAXIMUM_HNSW_CONSTRUCTION_EFFORT: u32 = 4_096;
pub const DEFAULT_HNSW_CONSTRUCTION_EFFORT: u32 = 200;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HnswConstructionOptions {
    pub maximum_connections: Option<u32>,
    pub construction_effort: Option<u32>,
}

impl HnswConstructionOptions {
    pub fn to_proto(&self) -> Result<HnswConstructionConfiguration> {
        let maximum_connections = self
            .maximum_connections
            .unwrap_or(DEFAULT_HNSW_MAXIMUM_CONNECTIONS);
        let construction_effort = self
            .construction_effort
            .unwrap_or(DEFAULT_HNSW_CONSTRUCTION_EFFORT);
        if !(MINIMUM_HNSW_MAXIMUM_CONNECTIONS..=MAXIMUM_HNSW_MAXIMUM_CONNECTIONS)
            .contains(&maximum_connections)
        {
            return Err(Error::Message(format!(
                "HNSW maximum connections must be between {MINIMUM_HNSW_MAXIMUM_CONNECTIONS} and {MAXIMUM_HNSW_MAXIMUM_CONNECTIONS}"
            )));
        }
        if !(MINIMUM_HNSW_CONSTRUCTION_EFFORT..=MAXIMUM_HNSW_CONSTRUCTION_EFFORT)
            .contains(&construction_effort)
            || construction_effort < maximum_connections
        {
            return Err(Error::Message(format!(
                "HNSW construction effort must be between {MINIMUM_HNSW_CONSTRUCTION_EFFORT} and {MAXIMUM_HNSW_CONSTRUCTION_EFFORT} and at least maximum connections"
            )));
        }
        Ok(HnswConstructionConfiguration {
            maximum_connections: self.maximum_connections,
            construction_effort: self.construction_effort,
        })
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LexicalRankingKind {
    #[default]
    Default,
    Bm25,
    Bm25f,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LexicalFieldRankingOptions {
    pub lexical_field_id: String,
    pub weight: f64,
    pub b: Option<f64>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct LexicalRankingOptions {
    pub algorithm: LexicalRankingKind,
    pub k1: Option<f64>,
    pub b: Option<f64>,
    pub fields: Vec<LexicalFieldRankingOptions>,
}

impl LexicalRankingOptions {
    pub fn to_proto(&self) -> Result<LexicalRankingConfiguration> {
        if let Some(k1) = self.k1 {
            if !k1.is_finite() || k1 <= 0.0 {
                return Err(Error::Message(
                    "lexical ranking k1 must be finite and greater than zero".into(),
                ));
            }
        }
        if let Some(b) = self.b {
            validate_lexical_b(b)?;
        }
        if self.algorithm != LexicalRankingKind::Bm25f && !self.fields.is_empty() {
            return Err(Error::Message(
                "lexical field rankings require BM25F".into(),
            ));
        }
        if self.algorithm == LexicalRankingKind::Bm25f && self.fields.is_empty() {
            return Err(Error::Message(
                "BM25F requires at least one lexical field ranking".into(),
            ));
        }
        let mut seen = HashSet::new();
        let mut positive_weight = false;
        let mut fields = Vec::with_capacity(self.fields.len());
        for field in &self.fields {
            let field_id = required_value(field.lexical_field_id.clone(), "lexical field id")?;
            if !seen.insert(field_id.clone()) {
                return Err(Error::Message(format!(
                    "duplicate lexical field ranking {field_id:?}"
                )));
            }
            if !field.weight.is_finite() || field.weight < 0.0 {
                return Err(Error::Message(
                    "lexical field ranking weight must be finite and nonnegative".into(),
                ));
            }
            positive_weight |= field.weight > 0.0;
            if let Some(b) = field.b {
                validate_lexical_b(b)?;
            }
            fields.push(LexicalFieldRanking {
                lexical_field_id: field_id,
                weight: field.weight,
                b: field.b,
            });
        }
        if self.algorithm == LexicalRankingKind::Bm25f && !positive_weight {
            return Err(Error::Message(
                "BM25F requires at least one positive lexical field weight".into(),
            ));
        }
        let algorithm = match self.algorithm {
            LexicalRankingKind::Default => LexicalRankingAlgorithm::Unspecified,
            LexicalRankingKind::Bm25 => LexicalRankingAlgorithm::Bm25,
            LexicalRankingKind::Bm25f => LexicalRankingAlgorithm::Bm25f,
        };
        Ok(LexicalRankingConfiguration {
            algorithm: algorithm as i32,
            k1: self.k1,
            b: self.b,
            fields,
        })
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct LexicalIndexConfigurationOptions {
    pub default_ranking: LexicalRankingOptions,
}

impl LexicalIndexConfigurationOptions {
    pub fn to_proto(&self) -> Result<LexicalIndexConfiguration> {
        Ok(LexicalIndexConfiguration {
            default_ranking: Some(self.default_ranking.to_proto()?),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexicalFieldConfigurationOptions {
    pub lexical_field_id: String,
    pub source_field_id: String,
    pub index_analyzer_version_id: String,
    pub search_analyzer_version_id: String,
    pub emit_positions: bool,
    pub emit_offsets: bool,
}

impl LexicalFieldConfigurationOptions {
    pub fn to_proto(&self) -> Result<LexicalFieldConfiguration> {
        Ok(LexicalFieldConfiguration {
            lexical_field_id: required_value(self.lexical_field_id.clone(), "lexical field id")?,
            source_field_id: required_value(self.source_field_id.clone(), "source field id")?,
            index_analyzer_version_id: required_value(
                self.index_analyzer_version_id.clone(),
                "index analyzer version id",
            )?,
            search_analyzer_version_id: required_value(
                self.search_analyzer_version_id.clone(),
                "search analyzer version id",
            )?,
            emit_positions: self.emit_positions,
            emit_offsets: self.emit_offsets,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexicalDocumentProjectionOptions {
    pub projection_id: String,
    pub entity_kind: EntityKind,
    pub fields: Vec<LexicalFieldConfigurationOptions>,
}

impl LexicalDocumentProjectionOptions {
    pub fn to_proto(&self) -> Result<LexicalDocumentProjection> {
        let projection_id = required_value(self.projection_id.clone(), "projection id")?;
        if self.entity_kind != EntityKind::Node && self.entity_kind != EntityKind::Edge {
            return Err(Error::Message(
                "lexical document projection requires node or edge entity kind".into(),
            ));
        }
        if self.fields.is_empty() {
            return Err(Error::Message(
                "lexical document projection requires at least one field".into(),
            ));
        }
        let mut seen = HashSet::new();
        let mut fields = Vec::with_capacity(self.fields.len());
        for field in &self.fields {
            let field = field.to_proto()?;
            if !seen.insert(field.lexical_field_id.clone()) {
                return Err(Error::Message(format!(
                    "duplicate lexical field id {:?}",
                    field.lexical_field_id
                )));
            }
            fields.push(field);
        }
        Ok(LexicalDocumentProjection {
            projection_id,
            entity_kind: self.entity_kind as i32,
            fields,
        })
    }
}

pub fn lexical_index_membership(
    projections: Vec<LexicalDocumentProjectionOptions>,
) -> Result<IndexMembershipDefinition> {
    if projections.is_empty() {
        return Err(Error::Message(
            "lexical index membership requires at least one projection".into(),
        ));
    }
    let mut projection_ids = HashSet::new();
    let mut field_ids = HashSet::new();
    let mut mapped = Vec::with_capacity(projections.len());
    for projection in projections {
        let projection = projection.to_proto()?;
        if !projection_ids.insert(projection.projection_id.clone()) {
            return Err(Error::Message(format!(
                "duplicate lexical projection id {:?}",
                projection.projection_id
            )));
        }
        for field in &projection.fields {
            if !field_ids.insert(field.lexical_field_id.clone()) {
                return Err(Error::Message(format!(
                    "duplicate lexical field id {:?} across projections",
                    field.lexical_field_id
                )));
            }
        }
        mapped.push(projection);
    }
    Ok(IndexMembershipDefinition {
        embedding_definition_version_ids: Vec::new(),
        lexical_projections: mapped,
    })
}

pub fn lexical_term(value: impl Into<String>) -> Result<LexicalExpression> {
    let value = required_nonempty_preserved(value, "lexical term value")?;
    Ok(LexicalExpression {
        expression: Some(lexical_expression::Expression::Term(
            LexicalTermExpression { value },
        )),
    })
}

pub fn lexical_phrase(value: impl Into<String>) -> Result<LexicalExpression> {
    let value = required_nonempty_preserved(value, "lexical phrase value")?;
    Ok(LexicalExpression {
        expression: Some(lexical_expression::Expression::Phrase(
            LexicalPhraseExpression { value },
        )),
    })
}

pub fn lexical_and(children: Vec<LexicalExpression>) -> Result<LexicalExpression> {
    lexical_boolean(children, true)
}

pub fn lexical_or(children: Vec<LexicalExpression>) -> Result<LexicalExpression> {
    lexical_boolean(children, false)
}

pub fn lexical_not(child: LexicalExpression) -> Result<LexicalExpression> {
    validate_lexical_expression(&child)?;
    Ok(LexicalExpression {
        expression: Some(lexical_expression::Expression::NotExpression(Box::new(
            LexicalNotExpression {
                child: Some(Box::new(child)),
            },
        ))),
    })
}

pub fn lexical_field(
    lexical_field_id: impl Into<String>,
    child: LexicalExpression,
) -> Result<LexicalExpression> {
    let lexical_field_id = required_value(lexical_field_id, "lexical field id")?;
    validate_lexical_expression(&child)?;
    Ok(LexicalExpression {
        expression: Some(lexical_expression::Expression::Field(Box::new(
            LexicalFieldExpression {
                lexical_field_id,
                child: Some(Box::new(child)),
            },
        ))),
    })
}

pub fn lexical_keyword(
    lexical_field_id: impl Into<String>,
    value: impl Into<String>,
) -> Result<LexicalExpression> {
    let lexical_field_id = required_value(lexical_field_id, "lexical field id")?;
    let value = required_nonempty_preserved(value, "lexical keyword value")?;
    Ok(LexicalExpression {
        expression: Some(lexical_expression::Expression::Keyword(
            LexicalKeywordExpression {
                lexical_field_id,
                value,
            },
        )),
    })
}

pub fn validate_lexical_expression(expression: &LexicalExpression) -> Result<()> {
    match expression.expression.as_ref() {
        Some(lexical_expression::Expression::Term(value)) => {
            required_nonempty_preserved(value.value.clone(), "lexical term value")?;
        }
        Some(lexical_expression::Expression::Phrase(value)) => {
            required_nonempty_preserved(value.value.clone(), "lexical phrase value")?;
        }
        Some(lexical_expression::Expression::AndExpression(value)) => {
            validate_lexical_children(&value.children, "lexical AND")?;
        }
        Some(lexical_expression::Expression::OrExpression(value)) => {
            validate_lexical_children(&value.children, "lexical OR")?;
        }
        Some(lexical_expression::Expression::NotExpression(value)) => {
            let child = value
                .child
                .as_deref()
                .ok_or_else(|| Error::Message("lexical NOT child is required".into()))?;
            validate_lexical_expression(child)?;
        }
        Some(lexical_expression::Expression::Field(value)) => {
            required_value(value.lexical_field_id.clone(), "lexical field id")?;
            let child = value
                .child
                .as_deref()
                .ok_or_else(|| Error::Message("lexical field child is required".into()))?;
            validate_lexical_expression(child)?;
        }
        Some(lexical_expression::Expression::Keyword(value)) => {
            required_value(value.lexical_field_id.clone(), "lexical field id")?;
            required_nonempty_preserved(value.value.clone(), "lexical keyword value")?;
        }
        None => return Err(Error::Message("lexical expression kind is required".into())),
    }
    Ok(())
}

fn lexical_boolean(children: Vec<LexicalExpression>, and: bool) -> Result<LexicalExpression> {
    validate_lexical_children(&children, "lexical boolean expression")?;
    let value = LexicalBooleanExpression { children };
    let expression = if and {
        lexical_expression::Expression::AndExpression(value)
    } else {
        lexical_expression::Expression::OrExpression(value)
    };
    Ok(LexicalExpression {
        expression: Some(expression),
    })
}

fn validate_lexical_children(children: &[LexicalExpression], name: &str) -> Result<()> {
    if children.len() < 2 {
        return Err(Error::Message(format!(
            "{name} requires at least two children"
        )));
    }
    for child in children {
        validate_lexical_expression(child)?;
    }
    Ok(())
}

fn required_nonempty_preserved(value: impl Into<String>, name: &str) -> Result<String> {
    let value = value.into();
    if value.trim().is_empty() {
        return Err(Error::Message(format!("{name} is required")));
    }
    Ok(value)
}

fn validate_lexical_b(value: f64) -> Result<()> {
    if !value.is_finite() || !(0.0..=1.0).contains(&value) {
        return Err(Error::Message(
            "lexical ranking b must be finite and between zero and one".into(),
        ));
    }
    Ok(())
}

impl AdminClient {
    pub async fn list_all_indexes(
        &mut self,
        request: Option<ListIndexesRequest>,
    ) -> Result<Vec<Index>> {
        let mut request = request.unwrap_or_default();
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        loop {
            let response = self
                .authenticated_call(|client| {
                    let request = request.clone();
                    Box::pin(async move {
                        client
                            .indexes
                            .list_indexes(client.auth_request(request))
                            .await
                            .map(|response| response.into_inner())
                    })
                })
                .await?;
            out.extend(response.indexes);
            if response.next_page_token.is_empty() {
                return Ok(out);
            }
            if !seen.insert(response.next_page_token.clone()) {
                return Err(Error::Message(
                    "pagination returned a repeated page token".into(),
                ));
            }
            request.page_token = response.next_page_token;
        }
    }

    pub async fn list_all_index_versions(
        &mut self,
        request: Option<ListIndexVersionsRequest>,
    ) -> Result<Vec<IndexVersion>> {
        let mut request = request.unwrap_or_default();
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        loop {
            let response = self
                .authenticated_call(|client| {
                    let request = request.clone();
                    Box::pin(async move {
                        client
                            .indexes
                            .list_index_versions(client.auth_request(request))
                            .await
                            .map(|response| response.into_inner())
                    })
                })
                .await?;
            out.extend(response.index_versions);
            if response.next_page_token.is_empty() {
                return Ok(out);
            }
            if !seen.insert(response.next_page_token.clone()) {
                return Err(Error::Message(
                    "pagination returned a repeated page token".into(),
                ));
            }
            request.page_token = response.next_page_token;
        }
    }

    pub async fn list_all_index_usage(
        &mut self,
        request: Option<ListIndexUsageRequest>,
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
                            .indexes
                            .list_index_usage(client.auth_request(request))
                            .await
                            .map(|response| response.into_inner())
                    })
                })
                .await?;
            out.extend(response.usage);
            if response.next_page_token.is_empty() {
                return Ok(out);
            }
            if !seen.insert(response.next_page_token.clone()) {
                return Err(Error::Message(
                    "pagination returned a repeated page token".into(),
                ));
            }
            request.page_token = response.next_page_token;
        }
    }

    pub async fn list_all_index_generations(
        &mut self,
        request: Option<ListIndexGenerationsRequest>,
    ) -> Result<Vec<IndexGeneration>> {
        let mut request = request.unwrap_or_default();
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        loop {
            let response = self
                .authenticated_call(|client| {
                    let request = request.clone();
                    Box::pin(async move {
                        client
                            .indexes
                            .list_index_generations(client.auth_request(request))
                            .await
                            .map(|response| response.into_inner())
                    })
                })
                .await?;
            out.extend(response.index_generations);
            if response.next_page_token.is_empty() {
                return Ok(out);
            }
            if !seen.insert(response.next_page_token.clone()) {
                return Err(Error::Message(
                    "pagination returned a repeated page token".into(),
                ));
            }
            request.page_token = response.next_page_token;
        }
    }

    pub async fn create_index_version_with_current_precondition(
        &mut self,
        mut request: CreateIndexVersionRequest,
    ) -> Result<CreateIndexVersionResponse> {
        let scope = request
            .scope
            .clone()
            .ok_or_else(|| Error::Message("index version scope is required".into()))?;
        if request.index_id.trim().is_empty() {
            return Err(Error::Message("index id is required".into()));
        }
        if request.idempotency_key.trim().is_empty() {
            return Err(Error::Message("idempotency key is required".into()));
        }
        let index_id = request.index_id.clone();
        let current = self
            .authenticated_call(|client| {
                let request = GetIndexRequest {
                    scope: Some(scope.clone()),
                    index_id: index_id.clone(),
                };
                Box::pin(async move {
                    client
                        .indexes
                        .get_index(client.auth_request(request))
                        .await
                        .map(|response| response.into_inner())
                })
            })
            .await?
            .index
            .ok_or_else(|| Error::Message("index response is missing".into()))?;
        request.index_precondition = Some(server_precondition(&current.etag)?);
        self.authenticated_call(|client| {
            let request = request.clone();
            Box::pin(async move {
                client
                    .indexes
                    .create_index_version(client.auth_request(request))
                    .await
                    .map(|response| response.into_inner())
            })
        })
        .await
    }

    pub async fn activate_index_version(
        &mut self,
        scope: ResourceScope,
        version_id: impl Into<String>,
        idempotency_key: impl Into<String>,
    ) -> Result<ActivateIndexVersionResponse> {
        let version_id = required_value(version_id, "index version id")?;
        let idempotency_key = required_value(idempotency_key, "idempotency key")?;
        let current = self
            .current_index_version(scope.clone(), version_id.clone())
            .await?;
        let request = ActivateIndexVersionRequest {
            scope: Some(scope),
            index_version_id: version_id,
            precondition: Some(EtagPrecondition { etag: current.etag }),
            idempotency_key,
        };
        self.authenticated_call(|client| {
            let request = request.clone();
            Box::pin(async move {
                client
                    .indexes
                    .activate_index_version(client.auth_request(request))
                    .await
                    .map(|response| response.into_inner())
            })
        })
        .await
    }

    pub async fn deprecate_index_version(
        &mut self,
        scope: ResourceScope,
        version_id: impl Into<String>,
        reason: impl Into<String>,
        idempotency_key: impl Into<String>,
    ) -> Result<DeprecateIndexVersionResponse> {
        let version_id = required_value(version_id, "index version id")?;
        let idempotency_key = required_value(idempotency_key, "idempotency key")?;
        let current = self
            .current_index_version(scope.clone(), version_id.clone())
            .await?;
        let request = DeprecateIndexVersionRequest {
            scope: Some(scope),
            index_version_id: version_id,
            reason: reason.into(),
            precondition: Some(EtagPrecondition { etag: current.etag }),
            idempotency_key,
        };
        self.authenticated_call(|client| {
            let request = request.clone();
            Box::pin(async move {
                client
                    .indexes
                    .deprecate_index_version(client.auth_request(request))
                    .await
                    .map(|response| response.into_inner())
            })
        })
        .await
    }

    pub async fn reactivate_index_version(
        &mut self,
        scope: ResourceScope,
        version_id: impl Into<String>,
        idempotency_key: impl Into<String>,
    ) -> Result<ReactivateIndexVersionResponse> {
        let version_id = required_value(version_id, "index version id")?;
        let idempotency_key = required_value(idempotency_key, "idempotency key")?;
        let current = self
            .current_index_version(scope.clone(), version_id.clone())
            .await?;
        let request = ReactivateIndexVersionRequest {
            scope: Some(scope),
            index_version_id: version_id,
            precondition: Some(EtagPrecondition { etag: current.etag }),
            idempotency_key,
        };
        self.authenticated_call(|client| {
            let request = request.clone();
            Box::pin(async move {
                client
                    .indexes
                    .reactivate_index_version(client.auth_request(request))
                    .await
                    .map(|response| response.into_inner())
            })
        })
        .await
    }

    pub async fn retire_index_version(
        &mut self,
        scope: ResourceScope,
        version_id: impl Into<String>,
        idempotency_key: impl Into<String>,
    ) -> Result<RetireIndexVersionResponse> {
        let version_id = required_value(version_id, "index version id")?;
        let idempotency_key = required_value(idempotency_key, "idempotency key")?;
        let current = self
            .current_index_version(scope.clone(), version_id.clone())
            .await?;
        let request = RetireIndexVersionRequest {
            scope: Some(scope),
            index_version_id: version_id,
            precondition: Some(EtagPrecondition { etag: current.etag }),
            idempotency_key,
        };
        self.authenticated_call(|client| {
            let request = request.clone();
            Box::pin(async move {
                client
                    .indexes
                    .retire_index_version(client.auth_request(request))
                    .await
                    .map(|response| response.into_inner())
            })
        })
        .await
    }

    pub async fn delete_index(
        &mut self,
        scope: ResourceScope,
        index_id: impl Into<String>,
        idempotency_key: impl Into<String>,
    ) -> Result<DeleteIndexResponse> {
        let index_id = required_value(index_id, "index id")?;
        let idempotency_key = required_value(idempotency_key, "idempotency key")?;
        let current = self
            .authenticated_call(|client| {
                let request = GetIndexRequest {
                    scope: Some(scope.clone()),
                    index_id: index_id.clone(),
                };
                Box::pin(async move {
                    client
                        .indexes
                        .get_index(client.auth_request(request))
                        .await
                        .map(|response| response.into_inner())
                })
            })
            .await?
            .index
            .ok_or_else(|| Error::Message("index response is missing".into()))?;
        let request = DeleteIndexRequest {
            scope: Some(scope),
            index_id,
            precondition: Some(server_precondition(&current.etag)?),
            idempotency_key,
        };
        self.authenticated_call(|client| {
            let request = request.clone();
            Box::pin(async move {
                client
                    .indexes
                    .delete_index(client.auth_request(request))
                    .await
                    .map(|response| response.into_inner())
            })
        })
        .await
    }

    async fn current_index_version(
        &mut self,
        scope: ResourceScope,
        version_id: String,
    ) -> Result<IndexVersion> {
        if version_id.trim().is_empty() {
            return Err(Error::Message("index version id is required".into()));
        }
        let response = self
            .authenticated_call(|client| {
                let request = GetIndexVersionRequest {
                    scope: Some(scope.clone()),
                    index_version_id: version_id.clone(),
                };
                Box::pin(async move {
                    client
                        .indexes
                        .get_index_version(client.auth_request(request))
                        .await
                        .map(|response| response.into_inner())
                })
            })
            .await?;
        let version = response
            .index_version
            .ok_or_else(|| Error::Message("index version response is missing".into()))?;
        server_precondition(&version.etag)?;
        Ok(version)
    }
}

fn required_value(value: impl Into<String>, name: &str) -> Result<String> {
    let value = value.into();
    let value = value.trim();
    if value.is_empty() {
        return Err(Error::Message(format!("{name} is required")));
    }
    Ok(value.to_string())
}

fn server_precondition(value: &[u8]) -> Result<EtagPrecondition> {
    if value.is_empty() {
        return Err(Error::Message(
            "index response is missing etag evidence".into(),
        ));
    }
    Ok(EtagPrecondition {
        etag: value.to_vec(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hnsw_construction_options_validate_bounds_and_preserve_omission() {
        let defaults = HnswConstructionOptions::default().to_proto().unwrap();
        assert_eq!(defaults.maximum_connections, None);
        assert_eq!(defaults.construction_effort, None);
        let configured = HnswConstructionOptions {
            maximum_connections: Some(32),
            construction_effort: Some(400),
        }
        .to_proto()
        .unwrap();
        assert_eq!(configured.maximum_connections, Some(32));
        assert_eq!(configured.construction_effort, Some(400));
        assert!(HnswConstructionOptions {
            maximum_connections: Some(32),
            construction_effort: Some(16),
        }
        .to_proto()
        .is_err());
    }

    #[test]
    fn lexical_ranking_validates_and_preserves_omission() {
        let defaults = LexicalRankingOptions::default().to_proto().unwrap();
        assert_eq!(
            defaults.algorithm,
            LexicalRankingAlgorithm::Unspecified as i32
        );
        assert_eq!(defaults.k1, None);
        assert_eq!(defaults.b, None);

        let configured = LexicalRankingOptions {
            algorithm: LexicalRankingKind::Bm25f,
            k1: Some(1.4),
            b: Some(0.0),
            fields: vec![
                LexicalFieldRankingOptions {
                    lexical_field_id: "field-title".into(),
                    weight: 2.0,
                    b: Some(0.0),
                },
                LexicalFieldRankingOptions {
                    lexical_field_id: "field-body".into(),
                    weight: 1.0,
                    b: None,
                },
            ],
        }
        .to_proto()
        .unwrap();
        assert_eq!(configured.algorithm, LexicalRankingAlgorithm::Bm25f as i32);
        assert_eq!(configured.b, Some(0.0));
        assert_eq!(configured.fields[0].b, Some(0.0));
        assert!(LexicalRankingOptions {
            k1: Some(f64::NAN),
            ..Default::default()
        }
        .to_proto()
        .is_err());
        assert!(LexicalRankingOptions {
            algorithm: LexicalRankingKind::Bm25f,
            fields: vec![LexicalFieldRankingOptions {
                lexical_field_id: "field-title".into(),
                weight: 0.0,
                b: None,
            }],
            ..Default::default()
        }
        .to_proto()
        .is_err());
    }

    #[test]
    fn lexical_membership_rejects_duplicate_fields_across_projections() {
        let field = LexicalFieldConfigurationOptions {
            lexical_field_id: "field-title".into(),
            source_field_id: "source-title".into(),
            index_analyzer_version_id: "analyzer-index".into(),
            search_analyzer_version_id: "analyzer-search".into(),
            emit_positions: true,
            emit_offsets: false,
        };
        let membership = lexical_index_membership(vec![LexicalDocumentProjectionOptions {
            projection_id: "projection-node".into(),
            entity_kind: EntityKind::Node,
            fields: vec![field.clone()],
        }])
        .unwrap();
        assert_eq!(membership.lexical_projections.len(), 1);
        assert_eq!(
            membership.lexical_projections[0].fields[0].lexical_field_id,
            "field-title"
        );
        assert!(lexical_index_membership(vec![
            LexicalDocumentProjectionOptions {
                projection_id: "projection-node".into(),
                entity_kind: EntityKind::Node,
                fields: vec![field.clone()],
            },
            LexicalDocumentProjectionOptions {
                projection_id: "projection-edge".into(),
                entity_kind: EntityKind::Edge,
                fields: vec![field],
            },
        ])
        .is_err());
    }

    #[test]
    fn lexical_expression_builders_validate_structure() {
        let term = lexical_term("graph").unwrap();
        let phrase = lexical_phrase("graph memory").unwrap();
        let expression = lexical_field(
            "field-title",
            lexical_and(vec![term.clone(), phrase]).unwrap(),
        )
        .unwrap();
        validate_lexical_expression(&expression).unwrap();
        let lexical_expression::Expression::Field(field) = expression.expression.unwrap() else {
            panic!("expected field expression");
        };
        let lexical_expression::Expression::AndExpression(boolean) =
            field.child.unwrap().expression.unwrap()
        else {
            panic!("expected AND expression");
        };
        assert_eq!(boolean.children.len(), 2);
        let lexical_expression::Expression::Term(original) = term.expression.unwrap() else {
            panic!("expected term expression");
        };
        assert_eq!(original.value, "graph");
        assert!(lexical_keyword("", "value").is_err());
        assert!(lexical_and(Vec::new()).is_err());
    }

    #[test]
    fn server_precondition_bytes_are_preserved_opaquely() {
        let bytes = vec![0, 255, 7, 42];
        let value = server_precondition(&bytes).unwrap();
        assert_eq!(value.etag, bytes);
        assert!(server_precondition(&[]).is_err());
    }

    #[test]
    fn lifecycle_identities_fail_closed_before_transport() {
        assert_eq!(
            required_value("  version-1  ", "index version id").unwrap(),
            "version-1"
        );
        assert!(required_value("   ", "idempotency key").is_err());
    }
}
