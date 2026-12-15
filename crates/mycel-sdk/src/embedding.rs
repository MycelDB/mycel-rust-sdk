use std::collections::HashSet;

use mycel::{
    client::v1::{
        export_embedding_set_response, AbortEmbeddingSetRequest, AbortEmbeddingSetResponse,
        CreateEmbeddingSetRequest, CreateEmbeddingSetResponse, DeleteEmbeddingSetRequest,
        DeleteEmbeddingSetResponse, DerivedSourceSnapshot, EmbeddingBatchProgress, EmbeddingSet,
        EmbeddingSetPrecondition, EmbeddingSourceSegment, EmbeddingVectorInput,
        ExportEmbeddingSetRequest, ExportEmbeddingSetResponse, FinalizeEmbeddingSetRequest,
        FinalizeEmbeddingSetResponse, GetDerivedSourceSnapshotRequest,
        GetDerivedSourceSnapshotResponse, GetEmbeddingSetRequest, GetEmbeddingSetResponse,
        ListDerivedDataWorkRequest, ListEmbeddingSetsRequest, PublishDerivedDataRequest,
        PublishDerivedDataResponse, PublishEmbeddingSetRequest, PutEmbeddingBatchRequest,
        SubscribeDerivedDataInvalidationsRequest, SubscribeDerivedDataInvalidationsResponse,
    },
    common::v1::{DataKind, DataRef, EntityKind, ResourceScope},
};
use sha2::{Digest, Sha256};
use tonic::Streaming;
use uuid::Uuid;

use crate::{error::structured_error, Client, Error, Result};

pub const MAXIMUM_EMBEDDING_DIMENSIONS: usize = 8192;
pub const EMBEDDING_REASON_OBSOLETE_PUBLICATION: &str = "OBSOLETE_PUBLICATION";
pub const EMBEDDING_REASON_SOURCE_PRECONDITION_FAILED: &str = "SOURCE_PRECONDITION_FAILED";

/// Returns exact little-endian IEEE-754 binary32 bytes. Finite subnormals and
/// signed zero are preserved.
pub fn encode_float32_le(values: &[f32]) -> Result<Vec<u8>> {
    validate_dimensions(values.len())?;
    let mut out = Vec::with_capacity(values.len() * 4);
    for (index, value) in values.iter().copied().enumerate() {
        if !value.is_finite() {
            return Err(Error::Message(format!(
                "vector component {index} is not finite"
            )));
        }
        out.extend_from_slice(&value.to_bits().to_le_bytes());
    }
    Ok(out)
}

/// Explicitly rounds each finite Float64 component once to Float32. Float32
/// overflow is rejected.
pub fn encode_float64_le(values: &[f64]) -> Result<Vec<u8>> {
    validate_dimensions(values.len())?;
    let mut out = Vec::with_capacity(values.len() * 4);
    for (index, value) in values.iter().copied().enumerate() {
        if !value.is_finite() {
            return Err(Error::Message(format!(
                "vector component {index} is not finite"
            )));
        }
        let converted = value as f32;
        if converted.is_infinite() {
            return Err(Error::Message(format!(
                "vector component {index} overflows Float32"
            )));
        }
        out.extend_from_slice(&converted.to_bits().to_le_bytes());
    }
    Ok(out)
}

pub fn decode_float32_le(raw: &[u8]) -> Result<Vec<f32>> {
    if raw.is_empty() || !raw.len().is_multiple_of(4) {
        return Err(Error::Message(
            "vector bytes must contain complete Float32 components".into(),
        ));
    }
    validate_dimensions(raw.len() / 4)?;
    raw.chunks_exact(4)
        .enumerate()
        .map(|(index, chunk)| {
            let value = f32::from_bits(u32::from_le_bytes(chunk.try_into().unwrap()));
            if value.is_finite() {
                Ok(value)
            } else {
                Err(Error::Message(format!(
                    "vector component {index} is not finite"
                )))
            }
        })
        .collect()
}

fn validate_dimensions(dimensions: usize) -> Result<()> {
    if dimensions == 0 || dimensions > MAXIMUM_EMBEDDING_DIMENSIONS {
        return Err(Error::Message(format!(
            "vector dimensions must be between 1 and {MAXIMUM_EMBEDDING_DIMENSIONS}"
        )));
    }
    Ok(())
}

pub fn canonical_batch_digest(set_id: &str, vectors: &[EmbeddingVectorInput]) -> Result<Vec<u8>> {
    canonical_digest("myceldb.embedding-batch.v1", set_id, vectors)
}

pub fn canonical_set_digest(set_id: &str, vectors: &[EmbeddingVectorInput]) -> Result<Vec<u8>> {
    canonical_digest("myceldb.embedding-set.v1", set_id, vectors)
}

fn canonical_digest(
    domain: &str,
    set_id: &str,
    vectors: &[EmbeddingVectorInput],
) -> Result<Vec<u8>> {
    let set_id = set_id.trim();
    if set_id.is_empty() {
        return Err(Error::Message("embedding set id is required".into()));
    }
    let mut ordered = vectors.to_vec();
    ordered.sort_by(|left, right| {
        left.instance_key
            .cmp(&right.instance_key)
            .then_with(|| left.embedding_id.cmp(&right.embedding_id))
    });
    let mut out = Vec::new();
    write_bytes(&mut out, domain.as_bytes());
    write_bytes(&mut out, set_id.as_bytes());
    write_u64(&mut out, ordered.len() as u64);
    for (index, vector) in ordered.iter().enumerate() {
        if vector.embedding_id.trim().is_empty() || vector.instance_key.trim().is_empty() {
            return Err(Error::Message(format!(
                "embedding vector {index} requires embedding and instance identities"
            )));
        }
        decode_float32_le(&vector.vector_float32_le)?;
        write_bytes(&mut out, vector.embedding_id.as_bytes());
        write_bytes(&mut out, vector.instance_key.as_bytes());
        write_source_segment(&mut out, vector.source_segment.as_ref())?;
        write_data_refs(&mut out, &vector.represented_sources)?;
        write_bytes(&mut out, &vector.vector_float32_le);
    }
    Ok(Sha256::digest(out).to_vec())
}

fn write_source_segment(out: &mut Vec<u8>, segment: Option<&EmbeddingSourceSegment>) -> Result<()> {
    let Some(segment) = segment else {
        out.push(0);
        return Ok(());
    };
    out.push(1);
    write_bytes(out, segment.segment_key.as_bytes());
    write_u64(out, segment.ordinal);
    write_data_refs(out, &segment.sources)?;
    write_bytes(out, &segment.source_fingerprint);
    Ok(())
}

fn write_data_refs(out: &mut Vec<u8>, refs: &[DataRef]) -> Result<()> {
    let mut keys = refs.iter().map(data_ref_key).collect::<Result<Vec<_>>>()?;
    keys.sort();
    write_u64(out, keys.len() as u64);
    for key in keys {
        write_bytes(out, key.as_bytes());
    }
    Ok(())
}

fn data_ref_key(value: &DataRef) -> Result<String> {
    let entity_kind =
        match EntityKind::try_from(value.entity_kind).unwrap_or(EntityKind::Unspecified) {
            EntityKind::Node => "node",
            EntityKind::Edge => "edge",
            EntityKind::Unspecified => "",
        };
    let data_kind = match DataKind::try_from(value.kind).unwrap_or(DataKind::Unspecified) {
        DataKind::Entity => "entity",
        DataKind::Labels => "labels",
        DataKind::Endpoints => "endpoints",
        DataKind::Property => "property",
        DataKind::Payload => "payload",
        DataKind::Meta => "meta",
        DataKind::CollectionMembership => "collection_membership",
        DataKind::Unspecified => "",
    };
    if data_kind.is_empty() || (data_kind != "collection_membership" && entity_kind.is_empty()) {
        return Err(Error::Message(
            "data reference has an unsupported kind".into(),
        ));
    }
    serde_json::to_string(&[
        entity_kind,
        value.entity_id.trim(),
        data_kind,
        value.field_id.trim(),
        value.dynamic_path.trim(),
        value.subpath.trim(),
        value.collection_id.trim(),
    ])
    .map_err(|error| Error::Message(error.to_string()))
}

fn write_bytes(out: &mut Vec<u8>, value: &[u8]) {
    write_u64(out, value.len() as u64);
    out.extend_from_slice(value);
}

fn write_u64(out: &mut Vec<u8>, value: u64) {
    out.extend_from_slice(&value.to_be_bytes());
}

/// Retains server-issued mutation/publication evidence without exposing raw
/// token accessors or allowing caller construction.
#[derive(Clone, Debug)]
pub struct EmbeddingSetHandle {
    scope: ResourceScope,
    set_id: String,
    work_epoch_id: String,
    revision_token: Vec<u8>,
    publication_token: Vec<u8>,
}

impl EmbeddingSetHandle {
    pub fn from_set(value: &EmbeddingSet) -> Result<Self> {
        let scope = value
            .scope
            .clone()
            .ok_or_else(|| Error::Message("embedding set requires a scope".into()))?;
        if value.embedding_set_id.trim().is_empty() || value.revision_token.is_empty() {
            return Err(Error::Message(
                "embedding set requires identity and revision evidence".into(),
            ));
        }
        Ok(Self {
            scope,
            set_id: value.embedding_set_id.clone(),
            work_epoch_id: value.work_epoch_id.clone(),
            revision_token: value.revision_token.clone(),
            publication_token: value.publication_token.clone(),
        })
    }

    pub fn set_id(&self) -> &str {
        &self.set_id
    }

    pub fn work_epoch_id(&self) -> &str {
        &self.work_epoch_id
    }

    fn precondition(&self) -> EmbeddingSetPrecondition {
        EmbeddingSetPrecondition {
            revision_token: self.revision_token.clone(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct DerivedSourceSnapshotHandle {
    scope: ResourceScope,
    work_epoch_id: String,
    source_snapshot_token: Vec<u8>,
}

impl DerivedSourceSnapshotHandle {
    pub fn from_snapshot(value: &DerivedSourceSnapshot) -> Result<Self> {
        let work = value
            .work
            .as_ref()
            .ok_or_else(|| Error::Message("derived source snapshot requires work".into()))?;
        let scope = work
            .scope
            .clone()
            .ok_or_else(|| Error::Message("derived source snapshot requires a scope".into()))?;
        if work.work_epoch_id.trim().is_empty() || value.source_snapshot_token.is_empty() {
            return Err(Error::Message(
                "derived source snapshot requires publication evidence".into(),
            ));
        }
        Ok(Self {
            scope,
            work_epoch_id: work.work_epoch_id.clone(),
            source_snapshot_token: value.source_snapshot_token.clone(),
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct EmbeddingUploadBatch {
    pub batch_id: String,
    pub idempotency_key: String,
    pub content_digest: Vec<u8>,
    pub vectors: Vec<EmbeddingVectorInput>,
}

pub fn prepare_upload_batches(
    set_id: &str,
    upload_id: &str,
    vectors: &[EmbeddingVectorInput],
    maximum_vectors_per_batch: usize,
) -> Result<Vec<EmbeddingUploadBatch>> {
    let set_id = set_id.trim();
    let upload_id = upload_id.trim();
    if set_id.is_empty() || upload_id.is_empty() {
        return Err(Error::Message(
            "embedding set id and stable upload identity are required".into(),
        ));
    }
    if maximum_vectors_per_batch == 0 || maximum_vectors_per_batch > 1024 {
        return Err(Error::Message(
            "maximum vectors per batch must be between 1 and 1024".into(),
        ));
    }
    if vectors.is_empty() {
        return Err(Error::Message(
            "at least one embedding vector is required".into(),
        ));
    }
    vectors
        .chunks(maximum_vectors_per_batch)
        .enumerate()
        .map(|(index, chunk)| {
            let content_digest = canonical_batch_digest(set_id, chunk)?;
            let mut identity = Sha256::new();
            identity.update(b"myceldb.sdk.embedding-upload-batch.v1\0");
            identity.update(set_id.as_bytes());
            identity.update(b"\0");
            identity.update(upload_id.as_bytes());
            identity.update(b"\0");
            identity.update((index as u64).to_be_bytes());
            identity.update(&content_digest);
            let mut uuid_bytes = [0u8; 16];
            uuid_bytes.copy_from_slice(&identity.finalize()[..16]);
            uuid_bytes[6] = (uuid_bytes[6] & 0x0f) | 0x50;
            uuid_bytes[8] = (uuid_bytes[8] & 0x3f) | 0x80;
            let batch_id = Uuid::from_bytes(uuid_bytes).to_string();
            let mut key = Sha256::new();
            key.update(b"myceldb.sdk.embedding-upload-key.v1\0");
            key.update(set_id.as_bytes());
            key.update(b"\0");
            key.update(upload_id.as_bytes());
            key.update(b"\0");
            key.update(batch_id.as_bytes());
            let key = key.finalize();
            Ok(EmbeddingUploadBatch {
                batch_id,
                idempotency_key: format!("embedding-upload-{}", hex_prefix(&key, 20)),
                content_digest,
                vectors: chunk.to_vec(),
            })
        })
        .collect()
}

fn hex_prefix(value: &[u8], length: usize) -> String {
    value
        .iter()
        .take(length)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub fn finalize_request(
    handle: &EmbeddingSetHandle,
    vectors: &[EmbeddingVectorInput],
    expected_count: Option<u64>,
    idempotency_key: impl Into<String>,
) -> Result<FinalizeEmbeddingSetRequest> {
    let idempotency_key = idempotency_key.into().trim().to_owned();
    if idempotency_key.is_empty() {
        return Err(Error::Message(
            "finalize idempotency key is required".into(),
        ));
    }
    Ok(FinalizeEmbeddingSetRequest {
        scope: Some(handle.scope.clone()),
        embedding_set_id: handle.set_id.clone(),
        precondition: Some(handle.precondition()),
        expected_count,
        expected_set_digest: canonical_set_digest(&handle.set_id, vectors)?,
        idempotency_key,
    })
}

pub fn abort_request(
    handle: &EmbeddingSetHandle,
    reason: impl Into<String>,
    idempotency_key: impl Into<String>,
) -> Result<AbortEmbeddingSetRequest> {
    let reason = reason.into().trim().to_owned();
    let idempotency_key = idempotency_key.into().trim().to_owned();
    if reason.is_empty() || idempotency_key.is_empty() {
        return Err(Error::Message(
            "abort reason and idempotency key are required".into(),
        ));
    }
    Ok(AbortEmbeddingSetRequest {
        scope: Some(handle.scope.clone()),
        embedding_set_id: handle.set_id.clone(),
        precondition: Some(handle.precondition()),
        reason,
        idempotency_key,
    })
}

pub fn delete_request(
    handle: &EmbeddingSetHandle,
    idempotency_key: impl Into<String>,
) -> Result<DeleteEmbeddingSetRequest> {
    let idempotency_key = idempotency_key.into().trim().to_owned();
    if idempotency_key.is_empty() {
        return Err(Error::Message("delete idempotency key is required".into()));
    }
    Ok(DeleteEmbeddingSetRequest {
        scope: Some(handle.scope.clone()),
        embedding_set_id: handle.set_id.clone(),
        precondition: Some(handle.precondition()),
        idempotency_key,
    })
}

pub fn publish_request(
    handle: &EmbeddingSetHandle,
    source: Option<&DerivedSourceSnapshotHandle>,
    idempotency_key: impl Into<String>,
) -> Result<PublishEmbeddingSetRequest> {
    let idempotency_key = idempotency_key.into().trim().to_owned();
    if idempotency_key.is_empty() || handle.publication_token.is_empty() {
        return Err(Error::Message(
            "publish idempotency key and server publication evidence are required".into(),
        ));
    }
    let source_snapshot_token = match source {
        Some(source)
            if source.scope == handle.scope && source.work_epoch_id == handle.work_epoch_id =>
        {
            source.source_snapshot_token.clone()
        }
        Some(_) => {
            return Err(Error::Message(
                "derived source evidence does not match the embedding set".into(),
            ))
        }
        None => Vec::new(),
    };
    Ok(PublishEmbeddingSetRequest {
        scope: Some(handle.scope.clone()),
        embedding_set_id: handle.set_id.clone(),
        precondition: Some(handle.precondition()),
        publication_token: handle.publication_token.clone(),
        source_snapshot_token,
        idempotency_key,
    })
}

pub fn publish_derived_request(
    handle: &EmbeddingSetHandle,
    source: &DerivedSourceSnapshotHandle,
    idempotency_key: impl Into<String>,
) -> Result<PublishDerivedDataRequest> {
    let idempotency_key = idempotency_key.into().trim().to_owned();
    if idempotency_key.is_empty()
        || handle.publication_token.is_empty()
        || source.scope != handle.scope
        || source.work_epoch_id != handle.work_epoch_id
    {
        return Err(Error::Message(
            "matching set/source evidence and idempotency key are required".into(),
        ));
    }
    Ok(PublishDerivedDataRequest {
        scope: Some(handle.scope.clone()),
        work_epoch_id: source.work_epoch_id.clone(),
        embedding_set_id: handle.set_id.clone(),
        precondition: Some(handle.precondition()),
        publication_token: handle.publication_token.clone(),
        source_snapshot_token: source.source_snapshot_token.clone(),
        idempotency_key,
    })
}

impl Client {
    pub async fn create_embedding_set(
        &mut self,
        request: CreateEmbeddingSetRequest,
    ) -> Result<CreateEmbeddingSetResponse> {
        self.authenticated_call(|client| {
            let request = request.clone();
            Box::pin(async move {
                client
                    .embedding
                    .create_embedding_set(client.auth_request(request))
                    .await
                    .map(|response| response.into_inner())
            })
        })
        .await
    }

    pub async fn get_embedding_set(
        &mut self,
        request: GetEmbeddingSetRequest,
    ) -> Result<GetEmbeddingSetResponse> {
        self.authenticated_call(|client| {
            let request = request.clone();
            Box::pin(async move {
                client
                    .embedding
                    .get_embedding_set(client.auth_request(request))
                    .await
                    .map(|response| response.into_inner())
            })
        })
        .await
    }

    pub async fn list_all_embedding_sets(
        &mut self,
        request: Option<ListEmbeddingSetsRequest>,
    ) -> Result<Vec<EmbeddingSet>> {
        let mut request = request.unwrap_or_default();
        let mut seen = HashSet::new();
        if !request.page_token.is_empty() {
            seen.insert(request.page_token.clone());
        }
        let mut items = Vec::new();
        loop {
            let response = self
                .authenticated_call(|client| {
                    let request = request.clone();
                    Box::pin(async move {
                        client
                            .embedding
                            .list_embedding_sets(client.auth_request(request))
                            .await
                            .map(|response| response.into_inner())
                    })
                })
                .await?;
            items.extend(response.embedding_sets);
            if response.next_page_token.is_empty() {
                return Ok(items);
            }
            if !seen.insert(response.next_page_token.clone()) {
                return Err(Error::Message(
                    "embedding pagination returned a repeated page token".into(),
                ));
            }
            request.page_token = response.next_page_token;
        }
    }

    pub async fn list_all_derived_data_work(
        &mut self,
        request: Option<ListDerivedDataWorkRequest>,
    ) -> Result<Vec<mycel::client::v1::DerivedDataWork>> {
        let mut request = request.unwrap_or_default();
        let mut seen = HashSet::new();
        if !request.page_token.is_empty() {
            seen.insert(request.page_token.clone());
        }
        let mut items = Vec::new();
        loop {
            let response = self
                .authenticated_call(|client| {
                    let request = request.clone();
                    Box::pin(async move {
                        client
                            .derived_data
                            .list_derived_data_work(client.auth_request(request))
                            .await
                            .map(|response| response.into_inner())
                    })
                })
                .await?;
            items.extend(response.work);
            if response.next_page_token.is_empty() {
                return Ok(items);
            }
            if !seen.insert(response.next_page_token.clone()) {
                return Err(Error::Message(
                    "derived-work pagination returned a repeated page token".into(),
                ));
            }
            request.page_token = response.next_page_token;
        }
    }

    pub async fn get_derived_source_snapshot(
        &mut self,
        request: GetDerivedSourceSnapshotRequest,
    ) -> Result<GetDerivedSourceSnapshotResponse> {
        self.authenticated_call(|client| {
            let request = request.clone();
            Box::pin(async move {
                client
                    .derived_data
                    .get_derived_source_snapshot(client.auth_request(request))
                    .await
                    .map(|response| response.into_inner())
            })
        })
        .await
    }

    pub async fn upload_embedding_batches(
        &mut self,
        handle: &EmbeddingSetHandle,
        batches: &[EmbeddingUploadBatch],
        start_batch: usize,
    ) -> Result<(EmbeddingSetHandle, Vec<EmbeddingBatchProgress>)> {
        if start_batch > batches.len() {
            return Err(Error::Message(
                "start batch is outside the prepared upload".into(),
            ));
        }
        let mut current = handle.clone();
        let mut progress = Vec::new();
        for batch in &batches[start_batch..] {
            let request = PutEmbeddingBatchRequest {
                scope: Some(current.scope.clone()),
                embedding_set_id: current.set_id.clone(),
                precondition: Some(current.precondition()),
                batch_id: batch.batch_id.clone(),
                content_digest: batch.content_digest.clone(),
                vectors: batch.vectors.clone(),
                idempotency_key: batch.idempotency_key.clone(),
            };
            let response = self
                .authenticated_call(|client| {
                    let request = request.clone();
                    Box::pin(async move {
                        client
                            .embedding
                            .put_embedding_batch(client.auth_request(request))
                            .await
                            .map(|response| response.into_inner())
                    })
                })
                .await?;
            let set = response.embedding_set.ok_or_else(|| {
                Error::Message("embedding batch response did not include a set".into())
            })?;
            current = EmbeddingSetHandle::from_set(&set)?;
            progress.push(response.progress.ok_or_else(|| {
                Error::Message("embedding batch response did not include progress".into())
            })?);
        }
        Ok((current, progress))
    }

    pub async fn finalize_embedding_set(
        &mut self,
        request: FinalizeEmbeddingSetRequest,
    ) -> Result<FinalizeEmbeddingSetResponse> {
        self.authenticated_call(|client| {
            let request = request.clone();
            Box::pin(async move {
                client
                    .embedding
                    .finalize_embedding_set(client.auth_request(request))
                    .await
                    .map(|response| response.into_inner())
            })
        })
        .await
    }

    pub async fn publish_derived_data(
        &mut self,
        request: PublishDerivedDataRequest,
    ) -> Result<PublishDerivedDataResponse> {
        self.authenticated_call(|client| {
            let request = request.clone();
            Box::pin(async move {
                client
                    .derived_data
                    .publish_derived_data(client.auth_request(request))
                    .await
                    .map(|response| response.into_inner())
            })
        })
        .await
    }

    pub async fn abort_embedding_set(
        &mut self,
        request: AbortEmbeddingSetRequest,
    ) -> Result<AbortEmbeddingSetResponse> {
        self.authenticated_call(|client| {
            let request = request.clone();
            Box::pin(async move {
                client
                    .embedding
                    .abort_embedding_set(client.auth_request(request))
                    .await
                    .map(|response| response.into_inner())
            })
        })
        .await
    }

    pub async fn delete_embedding_set(
        &mut self,
        request: DeleteEmbeddingSetRequest,
    ) -> Result<DeleteEmbeddingSetResponse> {
        self.authenticated_call(|client| {
            let request = request.clone();
            Box::pin(async move {
                client
                    .embedding
                    .delete_embedding_set(client.auth_request(request))
                    .await
                    .map(|response| response.into_inner())
            })
        })
        .await
    }

    pub async fn open_derived_data_invalidations(
        &mut self,
        request: SubscribeDerivedDataInvalidationsRequest,
    ) -> Result<DerivedInvalidationStream> {
        let mut seen_sequences = HashSet::new();
        if let Some(cursor) = request.cursor.as_ref() {
            if cursor.sequence != 0 {
                seen_sequences.insert(cursor.sequence);
            }
        }
        let stream = self
            .authenticated_call(|client| {
                let request = request.clone();
                Box::pin(async move {
                    client
                        .derived_data
                        .subscribe_derived_data_invalidations(client.auth_request(request))
                        .await
                        .map(|response| response.into_inner())
                })
            })
            .await?;
        Ok(DerivedInvalidationStream {
            stream,
            seen_sequences,
        })
    }

    pub async fn open_embedding_set_export(
        &mut self,
        request: ExportEmbeddingSetRequest,
    ) -> Result<EmbeddingExportStream> {
        let set_id = request.embedding_set_id.clone();
        let last_instance_key = request.start_after_instance_key.clone();
        let stream = self
            .authenticated_call(|client| {
                let request = request.clone();
                Box::pin(async move {
                    client
                        .embedding
                        .export_embedding_set(client.auth_request(request))
                        .await
                        .map(|response| response.into_inner())
                })
            })
            .await?;
        Ok(EmbeddingExportStream {
            stream,
            set_id,
            header_received: false,
            final_received: false,
            last_sequence: 0,
            last_instance_key,
        })
    }
}

pub struct DerivedInvalidationStream {
    stream: Streaming<SubscribeDerivedDataInvalidationsResponse>,
    seen_sequences: HashSet<u64>,
}

impl DerivedInvalidationStream {
    pub async fn message(&mut self) -> Result<Option<SubscribeDerivedDataInvalidationsResponse>> {
        let Some(response) = self.stream.message().await? else {
            return Ok(None);
        };
        let cursor = response.cursor.as_ref().ok_or_else(|| {
            Error::Message("derived invalidation response is missing cursor evidence".into())
        })?;
        accept_invalidation_cursor(&mut self.seen_sequences, cursor)?;
        Ok(Some(response))
    }
}

fn accept_invalidation_cursor(
    seen_sequences: &mut HashSet<u64>,
    cursor: &mycel::client::v1::DerivedDataInvalidationCursor,
) -> Result<()> {
    if cursor.sequence == 0 || cursor.token.is_empty() {
        return Err(Error::Message(
            "derived invalidation response is missing cursor evidence".into(),
        ));
    }
    if !seen_sequences.insert(cursor.sequence) {
        return Err(Error::Message(
            "derived invalidation stream returned a repeated cursor".into(),
        ));
    }
    Ok(())
}

pub struct EmbeddingExportStream {
    stream: Streaming<ExportEmbeddingSetResponse>,
    set_id: String,
    header_received: bool,
    final_received: bool,
    last_sequence: u64,
    last_instance_key: String,
}

impl EmbeddingExportStream {
    pub async fn message(&mut self) -> Result<Option<ExportEmbeddingSetResponse>> {
        if self.final_received {
            return Ok(None);
        }
        let Some(response) = self.stream.message().await? else {
            return Ok(None);
        };
        match response.part.as_ref() {
            Some(export_embedding_set_response::Part::Header(header)) => {
                let matches = header
                    .embedding_set
                    .as_ref()
                    .map(|set| set.embedding_set_id.as_str())
                    == Some(self.set_id.as_str());
                if self.header_received || self.last_sequence != 0 || !matches {
                    return Err(Error::Message(
                        "embedding export returned an invalid or repeated header".into(),
                    ));
                }
                self.header_received = true;
            }
            Some(export_embedding_set_response::Part::Chunk(chunk)) => {
                if !self.header_received || chunk.sequence != self.last_sequence + 1 {
                    return Err(Error::Message(
                        "embedding export returned an invalid chunk sequence".into(),
                    ));
                }
                let vectors = chunk
                    .vectors
                    .iter()
                    .map(|record| EmbeddingVectorInput {
                        embedding_id: record.embedding_id.clone(),
                        instance_key: record.instance_key.clone(),
                        vector_float32_le: record.vector_float32_le.clone(),
                        source_segment: record.source_segment.clone(),
                        represented_sources: record.represented_sources.clone(),
                    })
                    .collect::<Vec<_>>();
                let digest = canonical_batch_digest(&self.set_id, &vectors)?;
                if digest != chunk.content_digest
                    || vectors
                        .last()
                        .map(|vector| vector.instance_key.as_str())
                        .unwrap_or("")
                        != chunk.last_instance_key
                {
                    return Err(Error::Message(
                        "embedding export chunk validation failed".into(),
                    ));
                }
                self.last_sequence = chunk.sequence;
                if !chunk.last_instance_key.is_empty() {
                    self.last_instance_key = chunk.last_instance_key.clone();
                }
                self.final_received = chunk.final_chunk;
            }
            None => {
                return Err(Error::Message(
                    "embedding export returned an unknown part".into(),
                ))
            }
        }
        Ok(Some(response))
    }

    pub fn last_instance_key(&self) -> &str {
        &self.last_instance_key
    }
}

pub fn is_obsolete_publication(error: &Error) -> bool {
    structured_error(error)
        .map(|value| value.reason == EMBEDDING_REASON_OBSOLETE_PUBLICATION)
        .unwrap_or(false)
}

pub fn is_source_precondition_failed(error: &Error) -> bool {
    structured_error(error)
        .map(|value| value.reason == EMBEDDING_REASON_SOURCE_PRECONDITION_FAILED)
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vector(id: &str, key: &str, values: &[f32]) -> EmbeddingVectorInput {
        EmbeddingVectorInput {
            embedding_id: id.into(),
            instance_key: key.into(),
            vector_float32_le: encode_float32_le(values).unwrap(),
            represented_sources: vec![DataRef {
                entity_kind: EntityKind::Node as i32,
                entity_id: "eb59acb7-d816-466b-ab2b-c710f470f90b".into(),
                kind: DataKind::Property as i32,
                dynamic_path: "title".into(),
                ..Default::default()
            }],
            ..Default::default()
        }
    }

    #[test]
    fn float32_helpers_preserve_signed_zero_and_subnormals() {
        let values = [f32::from_bits(0x8000_0000), f32::from_bits(1), 1.25];
        let raw = encode_float32_le(&values).unwrap();
        assert_eq!(raw, vec![0, 0, 0, 128, 1, 0, 0, 0, 0, 0, 160, 63]);
        let decoded = decode_float32_le(&raw).unwrap();
        assert_eq!(decoded[0].to_bits(), 0x8000_0000);
        assert_eq!(decoded[1].to_bits(), 1);
        assert!(encode_float64_le(&[f64::MAX]).is_err());
    }

    #[test]
    fn digest_and_prepared_batches_are_stable() {
        let set_id = "58e07a1e-b944-4eb0-8293-a106e0be29ad";
        let left = vector(
            "34bfc60c-a31a-4a9b-b618-ddf12d08bc48",
            "left",
            &[f32::from_bits(0x8000_0000), 1.0],
        );
        let right = vector(
            "5922477c-e666-42e9-a799-d1cc5f73aa71",
            "right",
            &[2.0, f32::from_bits(1)],
        );
        let digest = canonical_batch_digest(set_id, &[left.clone(), right.clone()]).unwrap();
        assert_eq!(
            digest,
            canonical_batch_digest(set_id, &[right.clone(), left.clone()]).unwrap()
        );
        assert_eq!(
            hex_prefix(&digest, 32),
            "92d037969a47bf3175a7fdc6cf6dc12357da07535d2d3cad9268fc5fa7b2b673"
        );
        let first = prepare_upload_batches(
            set_id,
            "persisted-upload-1",
            &[left.clone(), right.clone()],
            1,
        )
        .unwrap();
        let second =
            prepare_upload_batches(set_id, "persisted-upload-1", &[left, right], 1).unwrap();
        assert_eq!(first, second);
        assert_ne!(first[0].batch_id, first[1].batch_id);
        assert_ne!(first[0].idempotency_key, first[1].idempotency_key);
        assert_eq!(first[0].batch_id, "81b21e11-8778-57c1-983d-ff05fda6fba1");
        assert_eq!(first[1].batch_id, "f6ef2278-bdc8-56b8-bce5-478a05511aeb");
    }

    #[test]
    fn repeated_invalidation_cursor_sequence_is_rejected() {
        let mut seen = HashSet::new();
        let mut cursor = mycel::client::v1::DerivedDataInvalidationCursor {
            sequence: 7,
            token: vec![1, 2, 3],
            ..Default::default()
        };
        accept_invalidation_cursor(&mut seen, &cursor).unwrap();
        cursor.token[0] = 9;
        assert!(accept_invalidation_cursor(&mut seen, &cursor).is_err());
    }

    #[test]
    fn evidence_handles_build_fenced_requests() {
        let set = EmbeddingSet {
            embedding_set_id: "58e07a1e-b944-4eb0-8293-a106e0be29ad".into(),
            scope: Some(ResourceScope {
                space_id: "space".into(),
                domain_id: "domain".into(),
            }),
            work_epoch_id: "work-1".into(),
            revision_token: vec![1, 2, 3],
            publication_token: vec![4, 5, 6],
            ..Default::default()
        };
        let handle = EmbeddingSetHandle::from_set(&set).unwrap();
        let snapshot = DerivedSourceSnapshot {
            work: Some(mycel::client::v1::DerivedDataWork {
                work_epoch_id: "work-1".into(),
                scope: set.scope.clone(),
                ..Default::default()
            }),
            source_snapshot_token: vec![7, 8, 9],
            ..Default::default()
        };
        let source = DerivedSourceSnapshotHandle::from_snapshot(&snapshot).unwrap();
        let request = publish_derived_request(&handle, &source, "publish-1").unwrap();
        assert_eq!(request.precondition.unwrap().revision_token, vec![1, 2, 3]);
        assert_eq!(request.publication_token, vec![4, 5, 6]);
        assert_eq!(request.source_snapshot_token, vec![7, 8, 9]);
    }
}
