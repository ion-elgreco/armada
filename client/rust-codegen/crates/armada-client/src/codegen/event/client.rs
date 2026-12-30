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
pub struct EventConnectClient<T = ::olai_http::connectrpc::CloudTransport>
where
    T: ::connectrpc::client::ClientTransport,
{
    pub(crate) inner: crate::connect::api::EventClient<T>,
}

impl<T> EventConnectClient<T>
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
    pub fn new(inner: crate::connect::api::EventClient<T>) -> Self {
        Self { inner }
    }

    /// Create a new client from a transport and ConnectRPC client configuration.
    pub fn from_transport(
        transport: T,
        config: ::connectrpc::client::ClientConfig,
    ) -> Self {
        Self {
            inner: crate::connect::api::EventClient::new(transport, config),
        }
    }

    pub async fn get_job_set_events(
        &self,
        request: &JobSetRequest,
    ) -> Result<::futures::stream::BoxStream<'static, Result<EventStreamMessage>>>
    where
        T::ResponseBody: ::core::marker::Unpin,
    {
        let stream = self
            .inner
            .get_job_set_events(request.clone())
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

    pub async fn watch(
        &self,
        request: &WatchRequest,
    ) -> Result<::futures::stream::BoxStream<'static, Result<EventStreamMessage>>>
    where
        T::ResponseBody: ::core::marker::Unpin,
    {
        let stream = self
            .inner
            .watch(request.clone())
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
