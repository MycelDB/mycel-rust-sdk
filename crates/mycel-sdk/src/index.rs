use std::collections::HashSet;

use mycel::{
    admin::v1::{
        ActivateIndexVersionRequest, ActivateIndexVersionResponse, CreateIndexVersionRequest,
        CreateIndexVersionResponse, DeleteIndexRequest, DeleteIndexResponse,
        DeprecateIndexVersionRequest, DeprecateIndexVersionResponse, GetIndexRequest,
        GetIndexVersionRequest, HnswConstructionConfiguration, Index, IndexGeneration,
        IndexVersion, ListIndexGenerationsRequest, ListIndexUsageRequest, ListIndexVersionsRequest,
        ListIndexesRequest, ReactivateIndexVersionRequest, ReactivateIndexVersionResponse,
        RetireIndexVersionRequest, RetireIndexVersionResponse,
    },
    common::v1::{EtagPrecondition, ResourceScope, UsageReference},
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
