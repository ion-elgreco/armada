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
    pub(crate) fn new(client: JobsConnectClient) -> Self {
        let request = JobStatusRequest {
            ..Default::default()
        };
        Self { client, request }
    }

    /// Set job_ids
    pub fn with_job_ids<I>(mut self, job_ids: I) -> Self
    where
        I: IntoIterator<Item = String>,
    {
        self.request.job_ids = job_ids.into_iter().collect();
        self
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
    pub(crate) fn new(client: JobsConnectClient) -> Self {
        let request = JobStatusUsingExternalJobUriRequest {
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

    /// Set jobset
    pub fn with_jobset(mut self, jobset: impl Into<Option<String>>) -> Self {
        if let Some(jobset) = jobset.into() {
            self.request.jobset = jobset.into();
        }
        self
    }

    /// Set external_job_uri
    pub fn with_external_job_uri(
        mut self,
        external_job_uri: impl Into<Option<String>>,
    ) -> Self {
        if let Some(external_job_uri) = external_job_uri.into() {
            self.request.external_job_uri = external_job_uri.into();
        }
        self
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
    pub(crate) fn new(client: JobsConnectClient) -> Self {
        let request = JobDetailsRequest {
            ..Default::default()
        };
        Self { client, request }
    }

    /// Set job_ids
    pub fn with_job_ids<I>(mut self, job_ids: I) -> Self
    where
        I: IntoIterator<Item = String>,
    {
        self.request.job_ids = job_ids.into_iter().collect();
        self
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
    pub(crate) fn new(client: JobsConnectClient) -> Self {
        let request = JobErrorsRequest {
            ..Default::default()
        };
        Self { client, request }
    }

    /// Set job_ids
    pub fn with_job_ids<I>(mut self, job_ids: I) -> Self
    where
        I: IntoIterator<Item = String>,
    {
        self.request.job_ids = job_ids.into_iter().collect();
        self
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
    pub(crate) fn new(client: JobsConnectClient) -> Self {
        let request = JobRunDetailsRequest {
            ..Default::default()
        };
        Self { client, request }
    }

    /// Set run_ids
    pub fn with_run_ids<I>(mut self, run_ids: I) -> Self
    where
        I: IntoIterator<Item = String>,
    {
        self.request.run_ids = run_ids.into_iter().collect();
        self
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
