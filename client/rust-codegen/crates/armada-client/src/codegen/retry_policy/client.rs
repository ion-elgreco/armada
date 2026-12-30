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
pub struct RetryPolicyServiceConnectClient<T = ::olai_http::connectrpc::CloudTransport>
where
    T: ::connectrpc::client::ClientTransport,
{
    pub(crate) inner: crate::connect::api::RetryPolicyServiceClient<T>,
}

impl<T> RetryPolicyServiceConnectClient<T>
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
    pub fn new(inner: crate::connect::api::RetryPolicyServiceClient<T>) -> Self {
        Self { inner }
    }

    /// Create a new client from a transport and ConnectRPC client configuration.
    pub fn from_transport(
        transport: T,
        config: ::connectrpc::client::ClientConfig,
    ) -> Self {
        Self {
            inner: crate::connect::api::RetryPolicyServiceClient::new(transport, config),
        }
    }

    pub async fn create_retry_policy(&self, request: &RetryPolicy) -> Result<()> {
        self.inner
            .create_retry_policy(request.clone())
            .await
            .map_err(crate::codegen::error::from_connect_error)?;
        Ok(())
    }

    pub async fn update_retry_policy(&self, request: &RetryPolicy) -> Result<()> {
        self.inner
            .update_retry_policy(request.clone())
            .await
            .map_err(crate::codegen::error::from_connect_error)?;
        Ok(())
    }

    pub async fn delete_retry_policy(
        &self,
        request: &RetryPolicyDeleteRequest,
    ) -> Result<()> {
        self.inner
            .delete_retry_policy(request.clone())
            .await
            .map_err(crate::codegen::error::from_connect_error)?;
        Ok(())
    }

    pub async fn get_retry_policy(
        &self,
        request: &RetryPolicyGetRequest,
    ) -> Result<RetryPolicy> {
        let response = self
            .inner
            .get_retry_policy(request.clone())
            .await
            .map_err(crate::codegen::error::from_connect_error)?;
        Ok(response.into_owned())
    }

    pub async fn get_retry_policies(
        &self,
        request: &RetryPolicyListRequest,
    ) -> Result<RetryPolicyList> {
        let response = self
            .inner
            .get_retry_policies(request.clone())
            .await
            .map_err(crate::codegen::error::from_connect_error)?;
        Ok(response.into_owned())
    }
}
