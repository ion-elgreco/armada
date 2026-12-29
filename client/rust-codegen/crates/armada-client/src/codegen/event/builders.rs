// @generated — do not edit by hand.
#![allow(unused_mut)]
#![allow(unused_imports)]

type BoxFut<'a, T> = ::futures::future::BoxFuture<'a, T>;
type BoxStr<'a, T> = ::futures::stream::BoxStream<'a, T>;
use futures::{TryStreamExt, StreamExt};
use std::future::IntoFuture;
use crate::codegen::error::Result;
use armada_client::models::api::*;
use ::buffa_types::google::protobuf::Empty;
use super::client::*;

/// Builder for job set events
pub struct GetJobSetEventsBuilder {
    client: EventConnectClient,
    request: JobSetRequest,
}

impl GetJobSetEventsBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `EventConnectClient`.
    pub(crate) fn new(
        client: EventConnectClient,
        queue: impl Into<String>,
        id: impl Into<String>,
    ) -> Self {
        let request = JobSetRequest {
            queue: queue.into(),
            id: id.into(),
            ..Default::default()
        };
        Self { client, request }
    }

    /// Set watch
    pub fn with_watch(mut self, watch: impl Into<Option<bool>>) -> Self {
        if let Some(watch) = watch.into() {
            self.request.watch = watch;
        }
        self
    }

    /// Set from_message_id
    pub fn with_from_message_id(
        mut self,
        from_message_id: impl Into<Option<String>>,
    ) -> Self {
        if let Some(from_message_id) = from_message_id.into() {
            self.request.from_message_id = from_message_id.into();
        }
        self
    }

    /// Set errorIfMissing
    pub fn with_error_if_missing(
        mut self,
        error_if_missing: impl Into<Option<bool>>,
    ) -> Self {
        if let Some(error_if_missing) = error_if_missing.into() {
            self.request.errorIfMissing = error_if_missing;
        }
        self
    }

    /// The messages as the server sends them, instead of all of them at the end.
    pub fn into_stream(self) -> BoxStr<'static, Result<EventStreamMessage>> {
        let client = self.client;
        let request = self.request;
        ::futures::stream::once(async move { client.get_job_set_events(&request).await })
            .try_flatten()
            .boxed()
    }
}

impl IntoFuture for GetJobSetEventsBuilder {
    type Output = Result<Vec<EventStreamMessage>>;
    type IntoFuture = BoxFut<'static, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        let client = self.client;
        let request = self.request;
        Box::pin(async move {
            client.get_job_set_events(&request).await?.try_collect().await
        })
    }
}

/// Builder for watch
pub struct WatchBuilder {
    client: EventConnectClient,
    request: WatchRequest,
}

impl WatchBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `EventConnectClient`.
    pub(crate) fn new(client: EventConnectClient) -> Self {
        let request = WatchRequest {
            ..Default::default()
        };
        Self { client, request }
    }

    /// Set queue
    pub fn with_queue(mut self, queue: impl Into<Option<String>>) -> Self {
        if let Some(queue) = queue.into() {
            self.request.queue = queue.into();
        }
        self
    }

    /// Set job_set_id
    pub fn with_job_set_id(mut self, job_set_id: impl Into<Option<String>>) -> Self {
        if let Some(job_set_id) = job_set_id.into() {
            self.request.job_set_id = job_set_id.into();
        }
        self
    }

    /// Set from_id
    pub fn with_from_id(mut self, from_id: impl Into<Option<String>>) -> Self {
        if let Some(from_id) = from_id.into() {
            self.request.from_id = from_id.into();
        }
        self
    }

    /// The messages as the server sends them, instead of all of them at the end.
    pub fn into_stream(self) -> BoxStr<'static, Result<EventStreamMessage>> {
        let client = self.client;
        let request = self.request;
        ::futures::stream::once(async move { client.watch(&request).await })
            .try_flatten()
            .boxed()
    }
}

impl IntoFuture for WatchBuilder {
    type Output = Result<Vec<EventStreamMessage>>;
    type IntoFuture = BoxFut<'static, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        let client = self.client;
        let request = self.request;
        Box::pin(async move { client.watch(&request).await?.try_collect().await })
    }
}

/// Builder for health
pub struct HealthBuilder {
    client: EventConnectClient,
    request: Empty,
}

impl HealthBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `EventConnectClient`.
    pub(crate) fn new(client: EventConnectClient) -> Self {
        let request = Empty { ..Default::default() };
        Self { client, request }
    }
}

impl IntoFuture for HealthBuilder {
    type Output = Result<HealthCheckResponse>;
    type IntoFuture = BoxFut<'static, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        let client = self.client;
        let request = self.request;
        Box::pin(async move { client.health(&request).await })
    }
}
