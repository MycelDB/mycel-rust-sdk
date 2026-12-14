use std::{future::Future, pin::Pin, sync::Arc, time::SystemTime};

use mycel::client::v1::{
    automation_service_client::AutomationServiceClient, blob_service_client::BlobServiceClient,
    derived_data_service_client::DerivedDataServiceClient,
    domain_service_client::DomainServiceClient, embedding_service_client::EmbeddingServiceClient,
    graph_change_service_client::GraphChangeServiceClient,
    graph_service_client::GraphServiceClient,
    import_export_service_client::ImportExportServiceClient,
    metadata_catalog_service_client::MetadataCatalogServiceClient,
    query_service_client::QueryServiceClient, retrieval_service_client::RetrievalServiceClient,
    schema_service_client::SchemaServiceClient, search_service_client::SearchServiceClient,
    semantic_service_client::SemanticServiceClient, session_service_client::SessionServiceClient,
    space_service_client::SpaceServiceClient, transaction_service_client::TransactionServiceClient,
};
use mycel::common::v1::{
    auth_service_client::AuthServiceClient, AccessScope, AuthPrincipal, ClientInfo,
    GetMyAccessRequest, GetMyAccessResponse, GetServerCompatibilityRequest, LoginRequest,
    LoginResponse, LogoutRequest, LogoutResponse, RefreshRequest, RefreshResponse,
    ServerCompatibility, WhoAmIRequest,
};
use tokio::sync::Mutex;
use tonic::{service::interceptor::InterceptedService, transport::Channel, Request};

use crate::{
    auth::{
        is_expired_unauthenticated, refresh_generation_once, timestamp_to_system_time,
        AuthGeneration, AuthInterceptor, TokenSource,
    },
    config::Config,
    error::{Error, Result},
    transport::connect_channel,
};

pub type AuthenticatedService = InterceptedService<Channel, AuthInterceptor>;

#[derive(Debug, Clone)]
pub struct PrincipalInfo {
    pub user_id: String,
    pub principal_id: String,
    pub username: String,
}

#[derive(Clone)]
pub struct Client {
    pub auth: AuthServiceClient<AuthenticatedService>,
    pub space: SpaceServiceClient<AuthenticatedService>,
    pub domain: DomainServiceClient<AuthenticatedService>,
    pub session: SessionServiceClient<AuthenticatedService>,
    pub transaction: TransactionServiceClient<AuthenticatedService>,
    pub graph: GraphServiceClient<AuthenticatedService>,
    pub blob: BlobServiceClient<AuthenticatedService>,
    pub query: QueryServiceClient<AuthenticatedService>,
    pub schema: SchemaServiceClient<AuthenticatedService>,
    pub automation: AutomationServiceClient<AuthenticatedService>,
    pub import_export: ImportExportServiceClient<AuthenticatedService>,
    pub metadata: MetadataCatalogServiceClient<AuthenticatedService>,
    pub search: SearchServiceClient<AuthenticatedService>,
    pub semantic: SemanticServiceClient<AuthenticatedService>,
    pub graph_change: GraphChangeServiceClient<AuthenticatedService>,
    pub embedding: EmbeddingServiceClient<AuthenticatedService>,
    pub derived_data: DerivedDataServiceClient<AuthenticatedService>,
    pub retrieval: RetrievalServiceClient<AuthenticatedService>,

    channel: Channel,
    tokens: TokenSource,
    refresh_lock: Arc<Mutex<()>>,
    cfg: Config,
}

impl Client {
    pub async fn dial(cfg: Config) -> Result<Self> {
        let tokens = TokenSource::from_config(&cfg);
        let refresh_lock = Arc::new(Mutex::new(()));
        let mut client = Self::dial_with_auth(cfg, tokens, refresh_lock).await?;

        if !client.cfg.username.is_empty() || !client.cfg.password.is_empty() {
            let username = client.cfg.username.clone();
            let password = client.cfg.password.clone();
            client.login(username, password).await?;
        }

        Ok(client)
    }

    pub(crate) async fn dial_with_auth(
        cfg: Config,
        tokens: TokenSource,
        refresh_lock: Arc<Mutex<()>>,
    ) -> Result<Self> {
        let channel = connect_channel(&cfg).await?;
        Ok(Self::with_channel_and_auth(
            cfg,
            channel,
            tokens,
            refresh_lock,
        ))
    }

    pub(crate) fn with_channel_and_auth(
        cfg: Config,
        channel: Channel,
        tokens: TokenSource,
        refresh_lock: Arc<Mutex<()>>,
    ) -> Self {
        let interceptor = tokens.interceptor();
        Self {
            auth: AuthServiceClient::with_interceptor(channel.clone(), interceptor.clone()),
            space: SpaceServiceClient::with_interceptor(channel.clone(), interceptor.clone()),
            domain: DomainServiceClient::with_interceptor(channel.clone(), interceptor.clone()),
            session: SessionServiceClient::with_interceptor(channel.clone(), interceptor.clone()),
            transaction: TransactionServiceClient::with_interceptor(
                channel.clone(),
                interceptor.clone(),
            ),
            graph: GraphServiceClient::with_interceptor(channel.clone(), interceptor.clone()),
            blob: BlobServiceClient::with_interceptor(channel.clone(), interceptor.clone()),
            query: QueryServiceClient::with_interceptor(channel.clone(), interceptor.clone()),
            schema: SchemaServiceClient::with_interceptor(channel.clone(), interceptor.clone()),
            automation: AutomationServiceClient::with_interceptor(
                channel.clone(),
                interceptor.clone(),
            ),
            import_export: ImportExportServiceClient::with_interceptor(
                channel.clone(),
                interceptor.clone(),
            ),
            metadata: MetadataCatalogServiceClient::with_interceptor(
                channel.clone(),
                interceptor.clone(),
            ),
            search: SearchServiceClient::with_interceptor(channel.clone(), interceptor.clone()),
            semantic: SemanticServiceClient::with_interceptor(channel.clone(), interceptor.clone()),
            graph_change: GraphChangeServiceClient::with_interceptor(
                channel.clone(),
                interceptor.clone(),
            ),
            embedding: EmbeddingServiceClient::with_interceptor(
                channel.clone(),
                interceptor.clone(),
            ),
            derived_data: DerivedDataServiceClient::with_interceptor(
                channel.clone(),
                interceptor.clone(),
            ),
            retrieval: RetrievalServiceClient::with_interceptor(channel.clone(), interceptor),
            channel,
            tokens,
            refresh_lock,
            cfg,
        }
    }

    pub fn channel(&self) -> Channel {
        self.channel.clone()
    }

    pub fn access_token(&self) -> String {
        self.tokens.token()
    }

    pub fn refresh_token(&self) -> String {
        self.tokens.refresh_token()
    }

    pub fn access_token_expire_time(&self) -> Option<SystemTime> {
        self.tokens.access_token_expire_time()
    }

    pub fn set_access_token(&self, token: impl Into<String>) {
        self.tokens.set(token);
    }

    pub fn set_refresh_token(&self, token: impl Into<String>) {
        self.tokens.set_refresh_token(token);
    }

    pub fn set_auth_tokens(
        &self,
        access_token: impl Into<String>,
        expire_time: Option<SystemTime>,
        refresh_token: impl Into<String>,
    ) {
        self.tokens
            .set_tokens(access_token, expire_time, refresh_token);
    }

    pub async fn login(
        &mut self,
        username: impl Into<String>,
        password: impl Into<String>,
    ) -> Result<LoginResponse> {
        let req = self.request(LoginRequest {
            username: username.into(),
            password: password.into(),
            client: Some(self.client_info()),
        });
        let res = self.auth.login(req).await?.into_inner();
        self.set_auth_tokens(
            res.access_token.clone(),
            timestamp_to_system_time(res.access_token_expire_time),
            res.refresh_token.clone().unwrap_or_default(),
        );
        Ok(res)
    }

    pub async fn refresh(&mut self, refresh_token: Option<String>) -> Result<RefreshResponse> {
        let refresh_token = refresh_token.or_else(|| {
            let token = self.refresh_token();
            (!token.is_empty()).then_some(token)
        });
        let req = self.auth_request(RefreshRequest {
            refresh_token,
            client: Some(self.client_info()),
        });
        let res = self.auth.refresh(req).await?.into_inner();
        self.set_auth_tokens(
            res.access_token.clone(),
            timestamp_to_system_time(res.access_token_expire_time),
            res.refresh_token.clone().unwrap_or_default(),
        );
        Ok(res)
    }

    pub async fn logout(&mut self, auth_session_id: Option<String>) -> Result<LogoutResponse> {
        let req = self.auth_request(LogoutRequest {
            auth_session_id: auth_session_id.clone(),
        });
        let res = self.auth.logout(req).await?.into_inner();
        if auth_session_id.is_none() {
            self.tokens.clear();
        }
        Ok(res)
    }

    pub async fn who_am_i(&mut self) -> Result<PrincipalInfo> {
        self.refresh_if_needed().await?;
        let generation = self.tokens.generation();
        match self
            .auth
            .who_am_i(self.auth_request(WhoAmIRequest {}))
            .await
        {
            Ok(res) => Ok(principal_info(res.into_inner().principal)),
            Err(status) if is_expired_unauthenticated(&status) && self.tokens.can_refresh() => {
                self.refresh_after_expired(generation).await?;
                let res = self
                    .auth
                    .who_am_i(self.auth_request(WhoAmIRequest {}))
                    .await?
                    .into_inner();
                Ok(principal_info(res.principal))
            }
            Err(status) => Err(status.into()),
        }
    }

    pub async fn get_server_compatibility(&mut self) -> Result<ServerCompatibility> {
        self.refresh_if_needed().await?;
        let generation = self.tokens.generation();
        match self
            .auth
            .get_server_compatibility(self.auth_request(GetServerCompatibilityRequest {}))
            .await
        {
            Ok(res) => res
                .into_inner()
                .compatibility
                .ok_or_else(|| Error::Message("server compatibility response is missing".into())),
            Err(status) if is_expired_unauthenticated(&status) && self.tokens.can_refresh() => {
                self.refresh_after_expired(generation).await?;
                self.auth
                    .get_server_compatibility(self.auth_request(GetServerCompatibilityRequest {}))
                    .await?
                    .into_inner()
                    .compatibility
                    .ok_or_else(|| {
                        Error::Message("server compatibility response is missing".into())
                    })
            }
            Err(status) => Err(status.into()),
        }
    }

    pub async fn get_my_access(
        &mut self,
        scope: Option<AccessScope>,
    ) -> Result<GetMyAccessResponse> {
        self.refresh_if_needed().await?;
        let generation = self.tokens.generation();
        match self
            .auth
            .get_my_access(self.auth_request(GetMyAccessRequest {
                scope: scope.clone(),
            }))
            .await
        {
            Ok(res) => Ok(res.into_inner()),
            Err(status) if is_expired_unauthenticated(&status) && self.tokens.can_refresh() => {
                self.refresh_after_expired(generation).await?;
                Ok(self
                    .auth
                    .get_my_access(self.auth_request(GetMyAccessRequest { scope }))
                    .await?
                    .into_inner())
            }
            Err(status) => Err(status.into()),
        }
    }

    /// Invokes one generated data-plane RPC through the SDK refresh boundary.
    ///
    /// The call refreshes proactively and retries once only when the daemon
    /// rejects the first request as using an expired access token.
    pub async fn authenticated_call<T, F>(&mut self, mut call: F) -> Result<T>
    where
        F: for<'a> FnMut(
            &'a mut Self,
        ) -> Pin<
            Box<dyn Future<Output = std::result::Result<T, tonic::Status>> + Send + 'a>,
        >,
    {
        self.refresh_if_needed().await?;
        let generation = self.tokens.generation();
        match call(self).await {
            Ok(response) => Ok(response),
            Err(status) if is_expired_unauthenticated(&status) && self.tokens.can_refresh() => {
                self.refresh_after_expired(generation).await?;
                Ok(call(self).await?)
            }
            Err(status) => Err(status.into()),
        }
    }

    pub(crate) async fn refresh_if_needed(&mut self) -> Result<()> {
        if !self.tokens.needs_refresh(SystemTime::now()) {
            return Ok(());
        }
        let refresh_lock = self.refresh_lock.clone();
        let _guard = refresh_lock.lock().await;
        if !self.tokens.needs_refresh(SystemTime::now()) {
            return Ok(());
        }
        self.refresh(None).await.map(|_| ())
    }

    pub(crate) async fn refresh_after_expired(
        &mut self,
        rejected_generation: AuthGeneration,
    ) -> Result<()> {
        if !self.tokens.can_refresh() {
            return Ok(());
        }
        refresh_generation_once(
            self.tokens.clone(),
            self.refresh_lock.clone(),
            rejected_generation,
            || async { self.refresh(None).await.map(|_| ()) },
        )
        .await
    }

    pub(crate) fn request<T>(&self, message: T) -> Request<T> {
        let mut request = Request::new(message);
        if let Some(timeout) = self.cfg.call_timeout {
            request.set_timeout(timeout);
        }
        request
    }

    pub(crate) fn auth_request<T>(&self, message: T) -> Request<T> {
        self.request(message)
    }

    fn client_info(&self) -> ClientInfo {
        ClientInfo {
            name: non_empty(&self.cfg.client_name, "mycel-rust-sdk"),
            version: self.cfg.client_version.clone(),
            platform: non_empty(&self.cfg.platform, "rust"),
            device_label: self.cfg.device_label.clone(),
        }
    }
}

fn principal_info(principal: Option<AuthPrincipal>) -> PrincipalInfo {
    let principal = principal.unwrap_or_else(|| AuthPrincipal {
        principal_id: String::new(),
        username: String::new(),
        r#type: 0,
    });
    PrincipalInfo {
        user_id: principal.principal_id.clone(),
        principal_id: principal.principal_id,
        username: principal.username,
    }
}

fn non_empty(value: &str, default: &str) -> String {
    let value = value.trim();
    if value.is_empty() {
        default.to_string()
    } else {
        value.to_string()
    }
}

impl From<tonic::Status> for PrincipalInfo {
    fn from(_: tonic::Status) -> Self {
        Self {
            user_id: String::new(),
            principal_id: String::new(),
            username: String::new(),
        }
    }
}

impl From<String> for Error {
    fn from(value: String) -> Self {
        Error::Message(value)
    }
}

pub mod graph;
pub use graph::{ExecuteGqlOptions, ExecuteGqlScriptOptions};
pub mod graph_change;
pub mod session;
