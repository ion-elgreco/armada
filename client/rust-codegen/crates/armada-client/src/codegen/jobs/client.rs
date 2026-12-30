// @generated — do not edit by hand.
#![allow(unused_imports)]

use crate::codegen::error::Result;
use armada_client::models::api::*;

/// ConnectRPC client for service operations.
///
/// A thin ergonomic adapter over the connect-rust generated service client. Generic over the
/// ConnectRPC transport `T`, defaulting to [`olai_http::connectrpc::CloudTransport`] for
/// cloud-authenticated server-side use.
#[derive(Clone)]
pub struct JobsConnectClient<T = ::olai_http::connectrpc::CloudTransport>
where
    T: ::connectrpc::client::ClientTransport,
{
    pub(crate) inner: crate::connect::api::JobsClient<T>,
}

impl<T> JobsConnectClient<T>
where
    T: ::connectrpc::client::ClientTransport,
    <T::ResponseBody as ::http_body::Body>::Error: ::std::fmt::Display
        + ::std::convert::Into<
            ::std::boxed::Box<
                dyn ::std::error::Error + ::std::marker::Send + ::std::marker::Sync,
            >,
        >,
{
    /// Create a new client over a connect-rust generated service client.
    pub fn new(inner: crate::connect::api::JobsClient<T>) -> Self {
        Self { inner }
    }

    /// Create a new client from a transport and ConnectRPC client configuration.
    pub fn from_transport(
        transport: T,
        config: ::connectrpc::client::ClientConfig,
    ) -> Self {
        Self {
            inner: crate::connect::api::JobsClient::new(transport, config),
        }
    }

    pub async fn get_job_status(
        &self,
        request: &JobStatusRequest,
    ) -> Result<JobStatusResponse> {
        let response = self
            .inner
            .get_job_status(request.clone())
            .await
            .map_err(crate::codegen::error::from_connect_error)?;
        Ok(response.into_owned())
    }

    pub async fn get_job_status_using_external_job_uri(
        &self,
        request: &JobStatusUsingExternalJobUriRequest,
    ) -> Result<JobStatusResponse> {
        let response = self
            .inner
            .get_job_status_using_external_job_uri(request.clone())
            .await
            .map_err(crate::codegen::error::from_connect_error)?;
        Ok(response.into_owned())
    }

    pub async fn get_job_details(
        &self,
        request: &JobDetailsRequest,
    ) -> Result<JobDetailsResponse> {
        let response = self
            .inner
            .get_job_details(request.clone())
            .await
            .map_err(crate::codegen::error::from_connect_error)?;
        Ok(response.into_owned())
    }

    pub async fn get_job_errors(
        &self,
        request: &JobErrorsRequest,
    ) -> Result<JobErrorsResponse> {
        let response = self
            .inner
            .get_job_errors(request.clone())
            .await
            .map_err(crate::codegen::error::from_connect_error)?;
        Ok(response.into_owned())
    }

    pub async fn get_job_run_details(
        &self,
        request: &JobRunDetailsRequest,
    ) -> Result<JobRunDetailsResponse> {
        let response = self
            .inner
            .get_job_run_details(request.clone())
            .await
            .map_err(crate::codegen::error::from_connect_error)?;
        Ok(response.into_owned())
    }

    pub async fn get_active_queues(
        &self,
        request: &GetActiveQueuesRequest,
    ) -> Result<GetActiveQueuesResponse> {
        let response = self
            .inner
            .get_active_queues(request.clone())
            .await
            .map_err(crate::codegen::error::from_connect_error)?;
        Ok(response.into_owned())
    }
}
