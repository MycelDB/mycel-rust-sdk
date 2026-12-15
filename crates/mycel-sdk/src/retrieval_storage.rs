use std::collections::HashSet;

use mycel::{
    admin::v1::{
        ApplyRetrievalStorageActionRequest, CancelRetrievalStorageOperationRequest,
        GetRetrievalStorageOperationRequest, InspectRetrievalStorageRequest,
        ListRetrievalStorageOperationsRequest, PlanRetrievalStorageActionRequest,
        RetrievalStorageAction, RetrievalStorageActionPlan, RetrievalStorageInspection,
        WatchRetrievalStorageOperationRequest, WatchRetrievalStorageOperationResponse,
    },
    common::v1::{LongRunningOperation, ResourceScope},
};

use crate::{operation_is_terminal, AdminClient, Error, OperationWatchCursor, Result};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RetrievalStorageApplyOptions {
    pub idempotency_key: String,
    pub verified_backup_set_id: String,
    pub acknowledge_external_data_cannot_be_regenerated: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RetrievalStorageWatchOptions {
    pub maximum_reconnects: usize,
}

impl AdminClient {
    pub async fn inspect_retrieval_storage(
        &mut self,
        scope: ResourceScope,
    ) -> Result<RetrievalStorageInspection> {
        validate_scope(&scope)?;
        let response = self
            .authenticated_call(|client| {
                let request = InspectRetrievalStorageRequest {
                    scope: Some(scope.clone()),
                };
                Box::pin(async move {
                    client
                        .retrieval_storage
                        .inspect_retrieval_storage(client.auth_request(request))
                        .await
                        .map(|response| response.into_inner())
                })
            })
            .await?;
        let inspection = response.inspection.ok_or_else(|| {
            Error::Message("retrieval storage inspection response is missing inventory".into())
        })?;
        if inspection.inventory_digest.len() != 32 {
            return Err(Error::Message(
                "retrieval storage inspection is missing its inventory digest".into(),
            ));
        }
        Ok(inspection)
    }

    /// Planning is read-only and binds the action to the daemon-issued complete
    /// inventory digest. The SDK never constructs inventory evidence.
    pub async fn plan_retrieval_storage_action(
        &mut self,
        inspection: &RetrievalStorageInspection,
        action: RetrievalStorageAction,
        selected_item_ids: Vec<String>,
    ) -> Result<RetrievalStorageActionPlan> {
        let scope = inspection.scope.clone().ok_or_else(|| {
            Error::Message("retrieval storage inspection scope is required".into())
        })?;
        validate_scope(&scope)?;
        if inspection.inventory_digest.len() != 32 {
            return Err(Error::Message(
                "retrieval storage inspection digest must be 32 bytes".into(),
            ));
        }
        if action == RetrievalStorageAction::Unspecified {
            return Err(Error::Message(
                "retrieval storage action is required".into(),
            ));
        }
        let selected_item_ids = normalize_item_ids(selected_item_ids)?;
        let response = self
            .authenticated_call(|client| {
                let request = storage_plan_request(
                    &scope,
                    action,
                    &inspection.inventory_digest,
                    &selected_item_ids,
                );
                Box::pin(async move {
                    client
                        .retrieval_storage
                        .plan_retrieval_storage_action(client.auth_request(request))
                        .await
                        .map(|response| response.into_inner())
                })
            })
            .await?;
        let plan = response.plan.ok_or_else(|| {
            Error::Message("retrieval storage plan response is missing plan".into())
        })?;
        validate_plan_evidence(&plan)?;
        Ok(plan)
    }

    /// Apply is explicit and confirmation-gated. Opaque plan evidence is copied
    /// exactly from the daemon response and is never synthesized by the SDK.
    pub async fn apply_retrieval_storage_action(
        &mut self,
        plan: &RetrievalStorageActionPlan,
        options: RetrievalStorageApplyOptions,
    ) -> Result<LongRunningOperation> {
        validate_plan_evidence(plan)?;
        if !plan.applicable {
            return Err(Error::Message(
                "retrieval storage plan is not applicable".into(),
            ));
        }
        if options.idempotency_key.trim().is_empty() {
            return Err(Error::Message(
                "retrieval storage apply requires an idempotency key".into(),
            ));
        }
        if let Some(requirements) = &plan.requirements {
            if requirements.requires_verified_backup
                && options.verified_backup_set_id.trim().is_empty()
            {
                return Err(Error::Message(
                    "retrieval storage plan requires a verified backup set id".into(),
                ));
            }
            if requirements.requires_external_data_acknowledgement
                && !options.acknowledge_external_data_cannot_be_regenerated
            {
                return Err(Error::Message(
                    "retrieval storage plan requires explicit external-data acknowledgement".into(),
                ));
            }
        }
        let response = self
            .authenticated_call(|client| {
                let request = storage_apply_request(plan, &options);
                Box::pin(async move {
                    client
                        .retrieval_storage
                        .apply_retrieval_storage_action(client.auth_request(request))
                        .await
                        .map(|response| response.into_inner())
                })
            })
            .await?;
        response.operation.ok_or_else(|| {
            Error::Message("retrieval storage apply response is missing operation".into())
        })
    }

    pub async fn get_retrieval_storage_operation(
        &mut self,
        scope: ResourceScope,
        operation_id: impl Into<String>,
    ) -> Result<LongRunningOperation> {
        validate_scope(&scope)?;
        let operation_id = operation_id.into();
        if operation_id.trim().is_empty() {
            return Err(Error::Message("operation id is required".into()));
        }
        let response = self
            .authenticated_call(|client| {
                let request = GetRetrievalStorageOperationRequest {
                    scope: Some(scope.clone()),
                    operation_id: operation_id.clone(),
                };
                Box::pin(async move {
                    client
                        .retrieval_storage
                        .get_retrieval_storage_operation(client.auth_request(request))
                        .await
                        .map(|response| response.into_inner())
                })
            })
            .await?;
        response.operation.ok_or_else(|| {
            Error::Message("retrieval storage get response is missing operation".into())
        })
    }

    pub async fn list_all_retrieval_storage_operations(
        &mut self,
        request: ListRetrievalStorageOperationsRequest,
    ) -> Result<Vec<LongRunningOperation>> {
        let scope = request.scope.as_ref().ok_or_else(|| {
            Error::Message("retrieval storage operation scope is required".into())
        })?;
        validate_scope(scope)?;
        let mut request = request;
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        loop {
            let response = self
                .authenticated_call(|client| {
                    let request = request.clone();
                    Box::pin(async move {
                        client
                            .retrieval_storage
                            .list_retrieval_storage_operations(client.auth_request(request))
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

    pub async fn watch_retrieval_storage_until_terminal<F>(
        &mut self,
        scope: ResourceScope,
        operation_id: impl Into<String>,
        cursor: Option<OperationWatchCursor>,
        options: RetrievalStorageWatchOptions,
        mut on_event: F,
    ) -> Result<LongRunningOperation>
    where
        F: FnMut(&WatchRetrievalStorageOperationResponse) -> Result<()>,
    {
        validate_scope(&scope)?;
        let operation_id = operation_id.into();
        if operation_id.trim().is_empty() {
            return Err(Error::Message("operation id is required".into()));
        }
        let mut current = cursor.map(|value| value.to_proto()).transpose()?;
        let mut seen = HashSet::<Vec<u8>>::new();
        let mut reconnects = 0usize;
        loop {
            let request = WatchRetrievalStorageOperationRequest {
                scope: Some(scope.clone()),
                operation_id: operation_id.clone(),
                cursor: current.clone(),
            };
            let stream_result = self
                .authenticated_call(|client| {
                    let request = request.clone();
                    Box::pin(async move {
                        client
                            .retrieval_storage
                            .watch_retrieval_storage_operation(client.auth_request(request))
                            .await
                            .map(|response| response.into_inner())
                    })
                })
                .await;
            let mut stream = match stream_result {
                Ok(stream) => stream,
                Err(err)
                    if reconnects < options.maximum_reconnects
                        && retryable_storage_watch_error(&err) =>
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
                            Error::Message("storage watch event is missing a cursor".into())
                        })?;
                        if event_cursor.token.is_empty() {
                            return Err(Error::Message(
                                "storage watch event is missing an opaque cursor".into(),
                            ));
                        }
                        if !seen.insert(event_cursor.token.clone()) {
                            return Err(Error::Message(
                                "storage watch returned a repeated cursor".into(),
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
                            "storage watch ended before a terminal operation".into(),
                        ));
                    }
                    Err(status)
                        if reconnects < options.maximum_reconnects
                            && retryable_storage_watch_code(status.code()) =>
                    {
                        reconnects += 1;
                        break;
                    }
                    Err(status) => return Err(status.into()),
                }
            }
        }
    }

    pub async fn cancel_retrieval_storage_operation(
        &mut self,
        scope: ResourceScope,
        operation_id: impl Into<String>,
    ) -> Result<LongRunningOperation> {
        validate_scope(&scope)?;
        let operation_id = operation_id.into();
        if operation_id.trim().is_empty() {
            return Err(Error::Message("operation id is required".into()));
        }
        let response = self
            .authenticated_call(|client| {
                let request = CancelRetrievalStorageOperationRequest {
                    scope: Some(scope.clone()),
                    operation_id: operation_id.clone(),
                };
                Box::pin(async move {
                    client
                        .retrieval_storage
                        .cancel_retrieval_storage_operation(client.auth_request(request))
                        .await
                        .map(|response| response.into_inner())
                })
            })
            .await?;
        response.operation.ok_or_else(|| {
            Error::Message("retrieval storage cancel response is missing operation".into())
        })
    }
}

fn validate_scope(scope: &ResourceScope) -> Result<()> {
    if scope.space_id.trim().is_empty() || scope.domain_id.trim().is_empty() {
        return Err(Error::Message(
            "retrieval storage scope requires space and domain ids".into(),
        ));
    }
    Ok(())
}

fn storage_plan_request(
    scope: &ResourceScope,
    action: RetrievalStorageAction,
    inventory_digest: &[u8],
    selected_item_ids: &[String],
) -> PlanRetrievalStorageActionRequest {
    PlanRetrievalStorageActionRequest {
        scope: Some(scope.clone()),
        action: action as i32,
        inventory_digest: inventory_digest.to_vec(),
        selected_item_ids: selected_item_ids.to_vec(),
    }
}

fn storage_apply_request(
    plan: &RetrievalStorageActionPlan,
    options: &RetrievalStorageApplyOptions,
) -> ApplyRetrievalStorageActionRequest {
    ApplyRetrievalStorageActionRequest {
        scope: plan.scope.clone(),
        plan_id: plan.plan_id.clone(),
        plan_digest: plan.plan_digest.clone(),
        confirmation_token: plan.confirmation_token.clone(),
        verified_backup_set_id: options.verified_backup_set_id.trim().to_owned(),
        acknowledge_external_data_cannot_be_regenerated: options
            .acknowledge_external_data_cannot_be_regenerated,
        idempotency_key: options.idempotency_key.trim().to_owned(),
    }
}

fn validate_plan_evidence(plan: &RetrievalStorageActionPlan) -> Result<()> {
    let scope = plan
        .scope
        .as_ref()
        .ok_or_else(|| Error::Message("retrieval storage plan scope is required".into()))?;
    validate_scope(scope)?;
    if plan.plan_id.trim().is_empty()
        || plan.inventory_digest.len() != 32
        || plan.plan_digest.len() != 32
        || plan.confirmation_token.is_empty()
    {
        return Err(Error::Message(
            "retrieval storage plan is missing required opaque evidence".into(),
        ));
    }
    Ok(())
}

fn normalize_item_ids(values: Vec<String>) -> Result<Vec<String>> {
    let mut seen = HashSet::new();
    let mut out = Vec::with_capacity(values.len());
    for value in values {
        let value = value.trim().to_owned();
        if value.is_empty() {
            return Err(Error::Message(
                "selected retrieval storage item ids must not be empty".into(),
            ));
        }
        if seen.insert(value.clone()) {
            out.push(value);
        }
    }
    Ok(out)
}

fn retryable_storage_watch_error(err: &Error) -> bool {
    match err {
        Error::Status(status) => retryable_storage_watch_code(status.code()),
        _ => false,
    }
}

fn retryable_storage_watch_code(code: tonic::Code) -> bool {
    matches!(
        code,
        tonic::Code::Unavailable | tonic::Code::DeadlineExceeded
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use mycel::admin::v1::RetrievalStorageActionRequirements;

    fn plan() -> RetrievalStorageActionPlan {
        RetrievalStorageActionPlan {
            plan_id: "plan-1".into(),
            scope: Some(ResourceScope {
                space_id: "space-1".into(),
                domain_id: "domain-1".into(),
            }),
            inventory_digest: vec![1; 32],
            plan_digest: vec![2; 32],
            confirmation_token: b"opaque".to_vec(),
            applicable: true,
            requirements: Some(RetrievalStorageActionRequirements {
                requires_domain_quiescence: true,
                requires_verified_backup: true,
                requires_external_data_acknowledgement: true,
                development_only: false,
            }),
            ..Default::default()
        }
    }

    #[test]
    fn phase13_fixture_preserves_storage_evidence_without_synthesis() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../tests/testdata/phase13_sdk_interoperability_v1.json"
        ))
        .expect("fixture");
        let evidence = &fixture["maintenanceStorageEvidence"];
        let scope = ResourceScope {
            space_id: evidence["scope"]["spaceId"].as_str().unwrap().to_owned(),
            domain_id: evidence["scope"]["domainId"].as_str().unwrap().to_owned(),
        };
        let inventory_digest = fixture_bytes(&evidence["inventoryDigestBytes"]);
        let selected_item_ids: Vec<String> = evidence["selectedItemIds"]
            .as_array()
            .unwrap()
            .iter()
            .map(|value| value.as_str().unwrap().to_owned())
            .collect();
        let plan_request = storage_plan_request(
            &scope,
            RetrievalStorageAction::try_from(evidence["action"].as_i64().unwrap() as i32).unwrap(),
            &inventory_digest,
            &selected_item_ids,
        );
        let plan_digest = fixture_bytes(&evidence["planDigestBytes"]);
        let confirmation_token = fixture_bytes(&evidence["confirmationTokenBytes"]);
        let plan = RetrievalStorageActionPlan {
            scope: Some(scope),
            plan_id: evidence["planId"].as_str().unwrap().to_owned(),
            inventory_digest: inventory_digest.clone(),
            plan_digest: plan_digest.clone(),
            confirmation_token: confirmation_token.clone(),
            applicable: true,
            ..Default::default()
        };
        let apply = &evidence["apply"];
        let apply_request = storage_apply_request(
            &plan,
            &RetrievalStorageApplyOptions {
                idempotency_key: apply["idempotencyKey"].as_str().unwrap().to_owned(),
                verified_backup_set_id: apply["verifiedBackupSetId"].as_str().unwrap().to_owned(),
                acknowledge_external_data_cannot_be_regenerated: apply
                    ["acknowledgeExternalDataCannotBeRegenerated"]
                    .as_bool()
                    .unwrap(),
            },
        );
        let expected = &evidence["expected"];
        assert_eq!(plan_request.inventory_digest, inventory_digest);
        assert_eq!(plan_request.selected_item_ids, selected_item_ids);
        assert_eq!(apply_request.plan_id, plan.plan_id);
        assert_eq!(apply_request.plan_digest, plan_digest);
        assert_eq!(apply_request.confirmation_token, confirmation_token);
        assert_eq!(expected["inventoryDigestPreserved"].as_bool(), Some(true));
        assert_eq!(expected["selectedItemOrderPreserved"].as_bool(), Some(true));
        assert_eq!(expected["planIdPreserved"].as_bool(), Some(true));
        assert_eq!(expected["planDigestPreserved"].as_bool(), Some(true));
        assert_eq!(expected["confirmationTokenPreserved"].as_bool(), Some(true));
        assert_eq!(expected["evidenceSynthesizedBySdk"].as_bool(), Some(false));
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
    fn plan_validation_requires_daemon_opaque_evidence() {
        assert!(validate_plan_evidence(&plan()).is_ok());
        let mut invalid = plan();
        invalid.confirmation_token.clear();
        assert!(validate_plan_evidence(&invalid).is_err());
        invalid = plan();
        invalid.plan_digest.pop();
        assert!(validate_plan_evidence(&invalid).is_err());
    }

    #[test]
    fn selected_item_ids_are_trimmed_and_deduplicated() {
        assert_eq!(
            normalize_item_ids(vec![" item-1 ".into(), "item-1".into(), "item-2".into()]).unwrap(),
            vec!["item-1", "item-2"]
        );
        assert!(normalize_item_ids(vec![" ".into()]).is_err());
    }

    #[test]
    fn watch_reconnects_only_for_transient_codes() {
        assert!(retryable_storage_watch_code(tonic::Code::Unavailable));
        assert!(retryable_storage_watch_code(tonic::Code::DeadlineExceeded));
        assert!(!retryable_storage_watch_code(tonic::Code::PermissionDenied));
        assert!(!retryable_storage_watch_code(
            tonic::Code::FailedPrecondition
        ));
    }
}
