// @generated — do not edit by hand.
#![allow(unused_imports)]

use crate::codegen::error::Result;
use armada_client::models::api::*;
use ::buffa_types::google::protobuf::Empty;

/// ConnectRPC client for service operations.
///
/// A thin ergonomic adapter over the connect-rust generated service client. Generic over the
/// ConnectRPC transport `T`, defaulting to [`olai_http::connectrpc::CloudTransport`] for
/// cloud-authenticated server-side use.
#[derive(Clone)]
pub struct SubmitConnectClient<T = ::olai_http::connectrpc::CloudTransport>
where
    T: ::connectrpc::client::ClientTransport,
{
    pub(crate) inner: crate::connect::api::SubmitClient<T>,
}

impl<T> SubmitConnectClient<T>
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
    pub fn new(inner: crate::connect::api::SubmitClient<T>) -> Self {
        Self { inner }
    }

    /// Create a new client from a transport and ConnectRPC client configuration.
    pub fn from_transport(
        transport: T,
        config: ::connectrpc::client::ClientConfig,
    ) -> Self {
        Self {
            inner: crate::connect::api::SubmitClient::new(transport, config),
        }
    }

    pub async fn submit_jobs(
        &self,
        request: &JobSubmitRequest,
    ) -> Result<JobSubmitResponse> {
        let response = self
            .inner
            .submit_jobs(request.clone())
            .await
            .map_err(crate::codegen::error::from_connect_error)?;
        Ok(response.into_owned())
    }

    pub async fn cancel_jobs(
        &self,
        request: &JobCancelRequest,
    ) -> Result<CancellationResult> {
        let response = self
            .inner
            .cancel_jobs(request.clone())
            .await
            .map_err(crate::codegen::error::from_connect_error)?;
        Ok(response.into_owned())
    }

    pub async fn cancel_job_set(&self, request: &JobSetCancelRequest) -> Result<()> {
        self.inner
            .cancel_job_set(request.clone())
            .await
            .map_err(crate::codegen::error::from_connect_error)?;
        Ok(())
    }

    pub async fn reprioritize_jobs(
        &self,
        request: &JobReprioritizeRequest,
    ) -> Result<JobReprioritizeResponse> {
        let response = self
            .inner
            .reprioritize_jobs(request.clone())
            .await
            .map_err(crate::codegen::error::from_connect_error)?;
        Ok(response.into_owned())
    }

    pub async fn preempt_jobs(
        &self,
        request: &JobPreemptRequest,
    ) -> Result<PreemptionResult> {
        let response = self
            .inner
            .preempt_jobs(request.clone())
            .await
            .map_err(crate::codegen::error::from_connect_error)?;
        Ok(response.into_owned())
    }

    pub async fn create_queue(&self, request: &Queue) -> Result<()> {
        self.inner
            .create_queue(request.clone())
            .await
            .map_err(crate::codegen::error::from_connect_error)?;
        Ok(())
    }

    pub async fn create_queues(
        &self,
        request: &QueueList,
    ) -> Result<BatchQueueCreateResponse> {
        let response = self
            .inner
            .create_queues(request.clone())
            .await
            .map_err(crate::codegen::error::from_connect_error)?;
        Ok(response.into_owned())
    }

    pub async fn update_queue(&self, request: &Queue) -> Result<()> {
        self.inner
            .update_queue(request.clone())
            .await
            .map_err(crate::codegen::error::from_connect_error)?;
        Ok(())
    }

    pub async fn update_queues(
        &self,
        request: &QueueList,
    ) -> Result<BatchQueueUpdateResponse> {
        let response = self
            .inner
            .update_queues(request.clone())
            .await
            .map_err(crate::codegen::error::from_connect_error)?;
        Ok(response.into_owned())
    }

    pub async fn delete_queue(&self, request: &QueueDeleteRequest) -> Result<()> {
        self.inner
            .delete_queue(request.clone())
            .await
            .map_err(crate::codegen::error::from_connect_error)?;
        Ok(())
    }

    pub async fn get_queue(&self, request: &QueueGetRequest) -> Result<Queue> {
        let response = self
            .inner
            .get_queue(request.clone())
            .await
            .map_err(crate::codegen::error::from_connect_error)?;
        Ok(response.into_owned())
    }

    pub async fn get_queues(
        &self,
        request: &StreamingQueueGetRequest,
    ) -> Result<::futures::stream::BoxStream<'static, Result<StreamingQueueMessage>>>
    where
        T::ResponseBody: ::core::marker::Unpin,
    {
        let stream = self
            .inner
            .get_queues(request.clone())
            .await
            .map_err(crate::codegen::error::from_connect_error)?;
        Ok(
            ::std::boxed::Box::pin(
                ::futures::stream::try_unfold(
                    stream,
                    |mut stream| async move {
                        match stream.message().await {
                            Ok(Some(message)) => {
                                Ok(Some((message.to_owned_message(), stream)))
                            }
                            Ok(None) => Ok(None),
                            Err(error) => {
                                Err(crate::codegen::error::from_connect_error(error))
                            }
                        }
                    },
                ),
            ),
        )
    }

    pub async fn health(&self, request: &Empty) -> Result<HealthCheckResponse> {
        let response = self
            .inner
            .health(request.clone())
            .await
            .map_err(crate::codegen::error::from_connect_error)?;
        Ok(response.into_owned())
    }
}
