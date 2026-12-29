// @generated — do not edit by hand.
#![allow(unused_mut)]
#![allow(unused_imports)]

type BoxFut<'a, T> = ::futures::future::BoxFuture<'a, T>;
use std::future::IntoFuture;
use crate::codegen::error::Result;
use armada_client::models::api::*;
use super::client::*;

/// Builder for job status
pub struct GetJobStatusBuilder {
    client: JobsConnectClient,
    request: JobStatusRequest,
}

impl GetJobStatusBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `JobsConnectClient`.
    pub(crate) fn new(client: JobsConnectClient, job_ids: Vec<String>) -> Self {
        let request = JobStatusRequest {
            job_ids,
            ..Default::default()
        };
        Self { client, request }
    }
}

impl IntoFuture for GetJobStatusBuilder {
    type Output = Result<JobStatusResponse>;
    type IntoFuture = BoxFut<'static, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        let client = self.client;
        let request = self.request;
        Box::pin(async move { client.get_job_status(&request).await })
    }
}

/// Builder for job status using external job uri
pub struct GetJobStatusUsingExternalJobUriBuilder {
    client: JobsConnectClient,
    request: JobStatusUsingExternalJobUriRequest,
}

impl GetJobStatusUsingExternalJobUriBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `JobsConnectClient`.
    pub(crate) fn new(
        client: JobsConnectClient,
        queue: impl Into<String>,
        jobset: impl Into<String>,
        external_job_uri: impl Into<String>,
    ) -> Self {
        let request = JobStatusUsingExternalJobUriRequest {
            queue: queue.into(),
            jobset: jobset.into(),
            external_job_uri: external_job_uri.into(),
            ..Default::default()
        };
        Self { client, request }
    }
}

impl IntoFuture for GetJobStatusUsingExternalJobUriBuilder {
    type Output = Result<JobStatusResponse>;
    type IntoFuture = BoxFut<'static, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        let client = self.client;
        let request = self.request;
        Box::pin(async move {
            client.get_job_status_using_external_job_uri(&request).await
        })
    }
}

/// Builder for job details
pub struct GetJobDetailsBuilder {
    client: JobsConnectClient,
    request: JobDetailsRequest,
}

impl GetJobDetailsBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `JobsConnectClient`.
    pub(crate) fn new(client: JobsConnectClient, job_ids: Vec<String>) -> Self {
        let request = JobDetailsRequest {
            job_ids,
            ..Default::default()
        };
        Self { client, request }
    }

    /// Set expand_job_spec
    pub fn with_expand_job_spec(
        mut self,
        expand_job_spec: impl Into<Option<bool>>,
    ) -> Self {
        if let Some(expand_job_spec) = expand_job_spec.into() {
            self.request.expand_job_spec = expand_job_spec;
        }
        self
    }

    /// Set expand_job_run
    pub fn with_expand_job_run(
        mut self,
        expand_job_run: impl Into<Option<bool>>,
    ) -> Self {
        if let Some(expand_job_run) = expand_job_run.into() {
            self.request.expand_job_run = expand_job_run;
        }
        self
    }
}

impl IntoFuture for GetJobDetailsBuilder {
    type Output = Result<JobDetailsResponse>;
    type IntoFuture = BoxFut<'static, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        let client = self.client;
        let request = self.request;
        Box::pin(async move { client.get_job_details(&request).await })
    }
}

/// Builder for job errors
pub struct GetJobErrorsBuilder {
    client: JobsConnectClient,
    request: JobErrorsRequest,
}

impl GetJobErrorsBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `JobsConnectClient`.
    pub(crate) fn new(client: JobsConnectClient, job_ids: Vec<String>) -> Self {
        let request = JobErrorsRequest {
            job_ids,
            ..Default::default()
        };
        Self { client, request }
    }
}

impl IntoFuture for GetJobErrorsBuilder {
    type Output = Result<JobErrorsResponse>;
    type IntoFuture = BoxFut<'static, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        let client = self.client;
        let request = self.request;
        Box::pin(async move { client.get_job_errors(&request).await })
    }
}

/// Builder for job run details
pub struct GetJobRunDetailsBuilder {
    client: JobsConnectClient,
    request: JobRunDetailsRequest,
}

impl GetJobRunDetailsBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `JobsConnectClient`.
    pub(crate) fn new(client: JobsConnectClient, run_ids: Vec<String>) -> Self {
        let request = JobRunDetailsRequest {
            run_ids,
            ..Default::default()
        };
        Self { client, request }
    }
}

impl IntoFuture for GetJobRunDetailsBuilder {
    type Output = Result<JobRunDetailsResponse>;
    type IntoFuture = BoxFut<'static, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        let client = self.client;
        let request = self.request;
        Box::pin(async move { client.get_job_run_details(&request).await })
    }
}

/// Builder for active queues
pub struct GetActiveQueuesBuilder {
    client: JobsConnectClient,
    request: GetActiveQueuesRequest,
}

impl GetActiveQueuesBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `JobsConnectClient`.
    pub(crate) fn new(client: JobsConnectClient) -> Self {
        let request = GetActiveQueuesRequest {
            ..Default::default()
        };
        Self { client, request }
    }
}

impl IntoFuture for GetActiveQueuesBuilder {
    type Output = Result<GetActiveQueuesResponse>;
    type IntoFuture = BoxFut<'static, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        let client = self.client;
        let request = self.request;
        Box::pin(async move { client.get_active_queues(&request).await })
    }
}
