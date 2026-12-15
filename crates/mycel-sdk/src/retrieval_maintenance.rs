use std::collections::HashSet;

use mycel::{
    admin::v1::{
        CancelRetrievalMaintenanceOperationRequest, GetRetrievalMaintenanceOperationRequest,
        InspectRetrievalMaintenanceRequest, ListRetrievalMaintenanceOperationsRequest,
        RetrievalMaintenanceStatus, RetryRetrievalMaintenanceOperationRequest,
        StartEmbeddingBackfillRequest, StartManagedEmbeddingGenerationRequest,
        StartRetrievalCompactionRequest, StartRetrievalRebuildRequest,
        StartRetrievalReconciliationRequest, ValidateRetrievalMaintenanceRequest,
        ValidateRetrievalMaintenanceResponse, WatchRetrievalMaintenanceOperationRequest,
        WatchRetrievalMaintenanceOperationResponse,
    },
    common::v1::{LongRunningOperation, ResourceScope},
};

use crate::{operation_is_terminal, AdminClient, Error, OperationWatchCursor, Result};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RetrievalMaintenanceWatchOptions {
    pub maximum_reconnects: usize,
}

impl AdminClient {
    pub async fn inspect_retrieval_maintenance(
        &mut self,
        request: InspectRetrievalMaintenanceRequest,
    ) -> Result<RetrievalMaintenanceStatus> {
        let response = self
            .authenticated_call(|client| {
                let request = request.clone();
                Box::pin(async move {
                    client
                        .retrieval_maintenance
                        .inspect_retrieval_maintenance(client.auth_request(request))
                        .await
                        .map(|response| response.into_inner())
                })
            })
            .await?;
        response
            .status
            .ok_or_else(|| Error::Message("inspect response is missing status".into()))
    }

    pub async fn validate_retrieval_maintenance(
        &mut self,
        request: ValidateRetrievalMaintenanceRequest,
    ) -> Result<ValidateRetrievalMaintenanceResponse> {
        self.authenticated_call(|client| {
            let request = request.clone();
            Box::pin(async move {
                client
                    .retrieval_maintenance
                    .validate_retrieval_maintenance(client.auth_request(request))
                    .await
                    .map(|response| response.into_inner())
            })
        })
        .await
    }

    pub async fn start_retrieval_rebuild(
        &mut self,
        request: StartRetrievalRebuildRequest,
    ) -> Result<LongRunningOperation> {
        let response = self
            .authenticated_call(|client| {
                let request = request.clone();
                Box::pin(async move {
                    client
                        .retrieval_maintenance
                        .start_retrieval_rebuild(client.auth_request(request))
                        .await
                        .map(|response| response.into_inner())
                })
            })
            .await?;
        response
            .operation
            .ok_or_else(|| Error::Message("rebuild response is missing operation".into()))
    }

    pub async fn start_retrieval_compaction(
        &mut self,
        request: StartRetrievalCompactionRequest,
    ) -> Result<LongRunningOperation> {
        let response = self
            .authenticated_call(|client| {
                let request = request.clone();
                Box::pin(async move {
                    client
                        .retrieval_maintenance
                        .start_retrieval_compaction(client.auth_request(request))
                        .await
                        .map(|response| response.into_inner())
                })
            })
            .await?;
        response
            .operation
            .ok_or_else(|| Error::Message("compaction response is missing operation".into()))
    }

    pub async fn start_managed_embedding_generation(
        &mut self,
        request: StartManagedEmbeddingGenerationRequest,
    ) -> Result<LongRunningOperation> {
        let response = self
            .authenticated_call(|client| {
                let request = request.clone();
                Box::pin(async move {
                    client
                        .retrieval_maintenance
                        .start_managed_embedding_generation(client.auth_request(request))
                        .await
                        .map(|response| response.into_inner())
                })
            })
            .await?;
        response.operation.ok_or_else(|| {
            Error::Message("managed embedding generation response is missing operation".into())
        })
    }

    pub async fn start_embedding_backfill(
        &mut self,
        request: StartEmbeddingBackfillRequest,
    ) -> Result<LongRunningOperation> {
        let response = self
            .authenticated_call(|client| {
                let request = request.clone();
                Box::pin(async move {
                    client
                        .retrieval_maintenance
                        .start_embedding_backfill(client.auth_request(request))
                        .await
                        .map(|response| response.into_inner())
                })
            })
            .await?;
        response.operation.ok_or_else(|| {
            Error::Message("embedding backfill response is missing operation".into())
        })
    }

    pub async fn start_retrieval_reconciliation(
        &mut self,
        request: StartRetrievalReconciliationRequest,
    ) -> Result<LongRunningOperation> {
        let response = self
            .authenticated_call(|client| {
                let request = request.clone();
                Box::pin(async move {
                    client
                        .retrieval_maintenance
                        .start_retrieval_reconciliation(client.auth_request(request))
                        .await
                        .map(|response| response.into_inner())
                })
            })
            .await?;
        response
            .operation
            .ok_or_else(|| Error::Message("reconciliation response is missing operation".into()))
    }

    pub async fn retry_retrieval_maintenance(
        &mut self,
        request: RetryRetrievalMaintenanceOperationRequest,
    ) -> Result<LongRunningOperation> {
        let response = self
            .authenticated_call(|client| {
                let request = request.clone();
                Box::pin(async move {
                    client
                        .retrieval_maintenance
                        .retry_retrieval_maintenance_operation(client.auth_request(request))
                        .await
                        .map(|response| response.into_inner())
                })
            })
            .await?;
        response
            .operation
            .ok_or_else(|| Error::Message("retry response is missing operation".into()))
    }

    pub async fn get_retrieval_maintenance_operation(
        &mut self,
        request: GetRetrievalMaintenanceOperationRequest,
    ) -> Result<LongRunningOperation> {
        let response = self
            .authenticated_call(|client| {
                let request = request.clone();
                Box::pin(async move {
                    client
                        .retrieval_maintenance
                        .get_retrieval_maintenance_operation(client.auth_request(request))
                        .await
                        .map(|response| response.into_inner())
                })
            })
            .await?;
        response
            .operation
            .ok_or_else(|| Error::Message("get response is missing operation".into()))
    }

    pub async fn list_all_retrieval_maintenance_operations(
        &mut self,
        request: Option<ListRetrievalMaintenanceOperationsRequest>,
    ) -> Result<Vec<LongRunningOperation>> {
        let mut request = request.unwrap_or_default();
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        loop {
            let response = self
                .authenticated_call(|client| {
                    let request = request.clone();
                    Box::pin(async move {
                        client
                            .retrieval_maintenance
                            .list_retrieval_maintenance_operations(client.auth_request(request))
                            .await
                            .map(|response| response.into_inner())
                    })
                })
                .await?;
            out.extend(response.operations);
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

    pub async fn watch_retrieval_maintenance_until_terminal<F>(
        &mut self,
        scope: ResourceScope,
        operation_id: impl Into<String>,
        cursor: Option<OperationWatchCursor>,
        options: RetrievalMaintenanceWatchOptions,
        mut on_event: F,
    ) -> Result<LongRunningOperation>
    where
        F: FnMut(&WatchRetrievalMaintenanceOperationResponse) -> Result<()>,
    {
        let operation_id = operation_id.into();
        if operation_id.trim().is_empty() {
            return Err(Error::Message("operation id is required".into()));
        }
        let mut current = cursor.map(|value| value.to_proto()).transpose()?;
        let mut seen = HashSet::<Vec<u8>>::new();
        let mut reconnects = 0usize;
        loop {
            let request = maintenance_watch_request(&scope, &operation_id, current.as_ref());
            let stream_result = self
                .authenticated_call(|client| {
                    let request = request.clone();
                    Box::pin(async move {
                        client
                            .retrieval_maintenance
                            .watch_retrieval_maintenance_operation(client.auth_request(request))
                            .await
                            .map(|response| response.into_inner())
                    })
                })
                .await;
            let mut stream = match stream_result {
                Ok(stream) => stream,
                Err(err)
                    if reconnects < options.maximum_reconnects
                        && retryable_sdk_watch_error(&err) =>
                {
                    reconnects += 1;
                    continue;
                }
                Err(err) => return Err(err),
            };
            loop {
                match stream.message().await {
                    Ok(Some(event)) => {
                        let event_cursor = event.cursor.clone().ok_or_else(|| {
                            Error::Message("maintenance watch event is missing a cursor".into())
                        })?;
                        if event_cursor.token.is_empty() {
                            return Err(Error::Message(
                                "maintenance watch event is missing an opaque cursor".into(),
                            ));
                        }
                        if !seen.insert(event_cursor.token.clone()) {
                            return Err(Error::Message(
                                "maintenance watch returned a repeated cursor".into(),
                            ));
                        }
                        current = Some(event_cursor);
                        on_event(&event)?;
                        if let Some(operation) = event.operation {
                            if operation_is_terminal(&operation) {
                                return Ok(operation);
                            }
                        }
                    }
                    Ok(None) if reconnects < options.maximum_reconnects => {
                        reconnects += 1;
                        break;
                    }
                    Ok(None) => {
                        return Err(Error::Message(
                            "maintenance watch ended before a terminal operation".into(),
                        ))
                    }
                    Err(status)
                        if reconnects < options.maximum_reconnects
                            && retryable_watch_code(status.code()) =>
                    {
                        reconnects += 1;
                        break;
                    }
                    Err(status) => return Err(status.into()),
                }
            }
        }
    }

    pub async fn cancel_retrieval_maintenance(
        &mut self,
        scope: ResourceScope,
        operation_id: impl Into<String>,
    ) -> Result<LongRunningOperation> {
        let operation_id = operation_id.into();
        if operation_id.trim().is_empty() {
            return Err(Error::Message("operation id is required".into()));
        }
        let response = self
            .authenticated_call(|client| {
                let request = CancelRetrievalMaintenanceOperationRequest {
                    scope: Some(scope.clone()),
                    operation_id: operation_id.clone(),
                };
                Box::pin(async move {
                    client
                        .retrieval_maintenance
                        .cancel_retrieval_maintenance_operation(client.auth_request(request))
                        .await
                        .map(|response| response.into_inner())
                })
            })
            .await?;
        response
            .operation
            .ok_or_else(|| Error::Message("cancel response is missing operation".into()))
    }
}

fn maintenance_watch_request(
    scope: &ResourceScope,
    operation_id: &str,
    cursor: Option<&mycel::common::v1::OperationWatchCursor>,
) -> WatchRetrievalMaintenanceOperationRequest {
    WatchRetrievalMaintenanceOperationRequest {
        scope: Some(scope.clone()),
        operation_id: operation_id.to_owned(),
        cursor: cursor.cloned(),
    }
}

fn retryable_sdk_watch_error(err: &Error) -> bool {
    match err {
        Error::Status(status) => retryable_watch_code(status.code()),
        _ => false,
    }
}

fn retryable_watch_code(code: tonic::Code) -> bool {
    matches!(
        code,
        tonic::Code::Unavailable | tonic::Code::DeadlineExceeded
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase13_fixture_preserves_opaque_maintenance_cursor() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../tests/testdata/phase13_sdk_interoperability_v1.json"
        ))
        .expect("fixture");
        let evidence = &fixture["maintenanceStorageEvidence"];
        let scope = ResourceScope {
            space_id: evidence["scope"]["spaceId"].as_str().unwrap().to_owned(),
            domain_id: evidence["scope"]["domainId"].as_str().unwrap().to_owned(),
        };
        let token = fixture_bytes(&evidence["watchCursorBytes"]);
        let cursor = mycel::common::v1::OperationWatchCursor {
            operation_id: evidence["operationId"].as_str().unwrap().to_owned(),
            event_sequence: 7,
            token: token.clone(),
            expire_time: None,
        };
        let request = maintenance_watch_request(
            &scope,
            evidence["operationId"].as_str().unwrap(),
            Some(&cursor),
        );
        assert_eq!(request.cursor.unwrap().token, token);
        assert_eq!(
            evidence["expected"]["watchCursorPreserved"].as_bool(),
            Some(true)
        );
    }

    fn fixture_bytes(value: &serde_json::Value) -> Vec<u8> {
        value
            .as_array()
            .expect("byte array")
            .iter()
            .map(|entry| entry.as_u64().expect("byte") as u8)
            .collect()
    }

    #[test]
    fn watch_reconnects_only_for_transient_codes() {
        assert!(retryable_watch_code(tonic::Code::Unavailable));
        assert!(retryable_watch_code(tonic::Code::DeadlineExceeded));
        assert!(!retryable_watch_code(tonic::Code::PermissionDenied));
        assert!(!retryable_watch_code(tonic::Code::FailedPrecondition));
    }
}
