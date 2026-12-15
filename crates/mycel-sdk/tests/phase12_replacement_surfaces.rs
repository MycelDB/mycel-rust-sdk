use mycel_sdk::proto::{
    admin::v1::{
        admin_inference_authorization_service_client::AdminInferenceAuthorizationServiceClient,
        admin_inference_credential_service_client::AdminInferenceCredentialServiceClient,
        admin_inference_profile_service_client::AdminInferenceProfileServiceClient,
        admin_retrieval_maintenance_service_client::AdminRetrievalMaintenanceServiceClient,
        admin_retrieval_storage_service_client::AdminRetrievalStorageServiceClient,
        admin_search_profile_service_client::AdminSearchProfileServiceClient,
    },
    client::v1::retrieval_service_client::RetrievalServiceClient,
};
use tonic::transport::Channel;

#[test]
fn phase12_replacement_clients_are_generated() {
    fn accepts<T>() {}

    accepts::<RetrievalServiceClient<Channel>>();
    accepts::<AdminInferenceProfileServiceClient<Channel>>();
    accepts::<AdminInferenceCredentialServiceClient<Channel>>();
    accepts::<AdminInferenceAuthorizationServiceClient<Channel>>();
    accepts::<AdminRetrievalMaintenanceServiceClient<Channel>>();
    accepts::<AdminRetrievalStorageServiceClient<Channel>>();
    accepts::<AdminSearchProfileServiceClient<Channel>>();
}
