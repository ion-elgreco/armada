// @generated — do not edit by hand.
#![allow(unused_imports)]

use olai_http::CloudClient;
use url::Url;
use crate::codegen::event::*;
use crate::codegen::jobs::*;
use crate::codegen::queue::*;
use crate::codegen::retry_policy::*;
use crate::codegen::submit::*;
use armada_client::models::api::*;

#[derive(Clone)]
pub struct ArmadaClient {
    pub(crate) client: CloudClient,
    pub(crate) base_url: Url,
}

impl ArmadaClient {
    /// Create a new aggregate client from a cloud client and base URL.
    ///
    /// Per-service clients are constructed on demand (they only hold a cheaply-cloneable
    /// `CloudClient` + `Url`), so nothing is allocated per service here.
    pub fn new(client: CloudClient, mut base_url: Url) -> Self {
        if !base_url.path().ends_with('/') {
            base_url.set_path(&format!("{}/", base_url.path()));
        }
        Self { client, base_url }
    }

    /// Create a new aggregate client with no authentication.
    pub fn new_unauthenticated(base_url: Url) -> Self {
        Self::new(
            CloudClient::new_unauthenticated_with_options(
                    &Self::client_options(),
                    ::olai_http::RetryConfig::default(),
                    None,
                )
                .expect("the HTTP client of the default options"),
            base_url,
        )
    }

    /// Create a new aggregate client authenticating with a bearer token.
    pub fn new_with_token(base_url: Url, token: impl ToString) -> Self {
        Self::new(
            CloudClient::new_with_bearer(
                    ::olai_http::bearer::BearerAuth::static_token(token.to_string()),
                    &Self::client_options(),
                    ::olai_http::RetryConfig::default(),
                    None,
                )
                .expect("the HTTP client of the default options"),
            base_url,
        )
    }

    /// The HTTP settings of the constructors that make the `CloudClient`: plain
    /// `http` URLs are allowed, and no timeout ends a request.
    pub fn client_options() -> ::olai_http::ClientOptions {
        ::olai_http::ClientOptions::new()
            .with_allow_http(true)
            .with_timeout_disabled()
            .with_http2_only()
    }

    /// Create a new aggregate client whose bearer token comes from `provider`, such as
    /// one of [`olai_http::bearer::BearerAuth`], which keeps and refreshes its tokens.
    pub fn new_with_bearer(
        base_url: Url,
        provider: ::olai_http::bearer::BearerCredentialProvider,
    ) -> ::olai_http::Result<Self> {
        let client = CloudClient::new_with_bearer(
            provider,
            &Self::client_options(),
            ::olai_http::RetryConfig::default(),
            None,
        )?;
        Ok(Self::new(client, base_url))
    }

    /// Create a new aggregate client that signs its requests with `signer`, for
    /// authentication that a bearer provider does not cover.
    pub fn new_with_signer(
        base_url: Url,
        signer: ::std::sync::Arc<dyn ::olai_http::RequestSigner>,
    ) -> ::olai_http::Result<Self> {
        let client = CloudClient::new_with_request_signer(
            signer,
            &Self::client_options(),
            ::olai_http::RetryConfig::default(),
            None,
        )?;
        Ok(Self::new(client, base_url))
    }

    /// The ConnectRPC settings of the per-service clients: the base URL and the wire
    /// protocol.
    pub fn connect_config(&self) -> ::connectrpc::client::ClientConfig {
        let base_uri = self
            .base_url
            .as_str()
            .trim_end_matches('/')
            .parse()
            .expect("a URL is a URI");
        ::connectrpc::client::ClientConfig::new(base_uri)
            .with_protocol(::connectrpc::Protocol::Grpc)
    }

    ///Low-level `event` client exposing request/response passthrough methods.
    pub fn event_client(&self) -> crate::codegen::event::EventConnectClient {
        crate::codegen::event::EventConnectClient::from_transport(
            ::olai_http::connectrpc::CloudTransport::new(self.client.clone()),
            self.connect_config(),
        )
    }

    ///Low-level `jobs` client exposing request/response passthrough methods.
    pub fn jobs_client(&self) -> crate::codegen::jobs::JobsConnectClient {
        crate::codegen::jobs::JobsConnectClient::from_transport(
            ::olai_http::connectrpc::CloudTransport::new(self.client.clone()),
            self.connect_config(),
        )
    }

    ///Low-level `queue` client exposing request/response passthrough methods.
    pub fn queue_client(&self) -> crate::codegen::queue::QueueServiceConnectClient {
        crate::codegen::queue::QueueServiceConnectClient::from_transport(
            ::olai_http::connectrpc::CloudTransport::new(self.client.clone()),
            self.connect_config(),
        )
    }

    ///Low-level `retry_policy` client exposing request/response passthrough methods.
    pub fn retry_policy_client(
        &self,
    ) -> crate::codegen::retry_policy::RetryPolicyServiceConnectClient {
        crate::codegen::retry_policy::RetryPolicyServiceConnectClient::from_transport(
            ::olai_http::connectrpc::CloudTransport::new(self.client.clone()),
            self.connect_config(),
        )
    }

    ///Low-level `submit` client exposing request/response passthrough methods.
    pub fn submit_client(&self) -> crate::codegen::submit::SubmitConnectClient {
        crate::codegen::submit::SubmitConnectClient::from_transport(
            ::olai_http::connectrpc::CloudTransport::new(self.client.clone()),
            self.connect_config(),
        )
    }
}

/// The requests of the `Event` service.
#[derive(Clone)]
pub struct EventService {
    pub(crate) client: crate::codegen::event::EventConnectClient,
}

impl EventService {
    pub fn get_job_set_events(
        &self,
        queue: impl Into<String>,
        id: impl Into<String>,
    ) -> crate::codegen::event::GetJobSetEventsBuilder {
        crate::codegen::event::GetJobSetEventsBuilder::new(
            self.client.clone(),
            queue,
            id,
        )
    }

    pub fn watch(
        &self,
        queue: impl Into<String>,
        job_set_id: impl Into<String>,
    ) -> crate::codegen::event::WatchBuilder {
        crate::codegen::event::WatchBuilder::new(self.client.clone(), queue, job_set_id)
    }

    pub fn health(&self) -> crate::codegen::event::HealthBuilder {
        crate::codegen::event::HealthBuilder::new(self.client.clone())
    }
}

impl ArmadaClient {
    /// The requests of the `Event` service.
    pub fn event(&self) -> EventService {
        EventService {
            client: crate::codegen::event::EventConnectClient::from_transport(
                ::olai_http::connectrpc::CloudTransport::new(self.client.clone()),
                self.connect_config(),
            ),
        }
    }
}

/// The requests of the `Jobs` service.
#[derive(Clone)]
pub struct JobsService {
    pub(crate) client: crate::codegen::jobs::JobsConnectClient,
}

impl JobsService {
    pub fn get_job_status(
        &self,
        job_ids: Vec<String>,
    ) -> crate::codegen::jobs::GetJobStatusBuilder {
        crate::codegen::jobs::GetJobStatusBuilder::new(self.client.clone(), job_ids)
    }

    pub fn get_job_status_using_external_job_uri(
        &self,
        queue: impl Into<String>,
        jobset: impl Into<String>,
        external_job_uri: impl Into<String>,
    ) -> crate::codegen::jobs::GetJobStatusUsingExternalJobUriBuilder {
        crate::codegen::jobs::GetJobStatusUsingExternalJobUriBuilder::new(
            self.client.clone(),
            queue,
            jobset,
            external_job_uri,
        )
    }

    pub fn get_job_details(
        &self,
        job_ids: Vec<String>,
    ) -> crate::codegen::jobs::GetJobDetailsBuilder {
        crate::codegen::jobs::GetJobDetailsBuilder::new(self.client.clone(), job_ids)
    }

    pub fn get_job_errors(
        &self,
        job_ids: Vec<String>,
    ) -> crate::codegen::jobs::GetJobErrorsBuilder {
        crate::codegen::jobs::GetJobErrorsBuilder::new(self.client.clone(), job_ids)
    }

    pub fn get_job_run_details(
        &self,
        run_ids: Vec<String>,
    ) -> crate::codegen::jobs::GetJobRunDetailsBuilder {
        crate::codegen::jobs::GetJobRunDetailsBuilder::new(self.client.clone(), run_ids)
    }

    pub fn get_active_queues(&self) -> crate::codegen::jobs::GetActiveQueuesBuilder {
        crate::codegen::jobs::GetActiveQueuesBuilder::new(self.client.clone())
    }
}

impl ArmadaClient {
    /// The requests of the `Jobs` service.
    pub fn jobs(&self) -> JobsService {
        JobsService {
            client: crate::codegen::jobs::JobsConnectClient::from_transport(
                ::olai_http::connectrpc::CloudTransport::new(self.client.clone()),
                self.connect_config(),
            ),
        }
    }
}

/// The requests of the `QueueService` service.
#[derive(Clone)]
pub struct QueueService {
    pub(crate) client: crate::codegen::queue::QueueServiceConnectClient,
}

impl QueueService {
    pub fn create_queue(
        &self,
        name: impl Into<String>,
        priority_factor: f64,
    ) -> crate::codegen::queue::CreateQueueBuilder {
        crate::codegen::queue::CreateQueueBuilder::new(
            self.client.clone(),
            name,
            priority_factor,
        )
    }

    pub fn create_queues(
        &self,
        queues: Vec<Queue>,
    ) -> crate::codegen::queue::CreateQueuesBuilder {
        crate::codegen::queue::CreateQueuesBuilder::new(self.client.clone(), queues)
    }

    pub fn update_queue(
        &self,
        name: impl Into<String>,
        priority_factor: f64,
    ) -> crate::codegen::queue::UpdateQueueBuilder {
        crate::codegen::queue::UpdateQueueBuilder::new(
            self.client.clone(),
            name,
            priority_factor,
        )
    }

    pub fn update_queues(
        &self,
        queues: Vec<Queue>,
    ) -> crate::codegen::queue::UpdateQueuesBuilder {
        crate::codegen::queue::UpdateQueuesBuilder::new(self.client.clone(), queues)
    }

    pub fn delete_queue(
        &self,
        name: impl Into<String>,
    ) -> crate::codegen::queue::DeleteQueueBuilder {
        crate::codegen::queue::DeleteQueueBuilder::new(self.client.clone(), name)
    }

    pub fn get_queue(
        &self,
        name: impl Into<String>,
    ) -> crate::codegen::queue::GetQueueBuilder {
        crate::codegen::queue::GetQueueBuilder::new(self.client.clone(), name)
    }

    pub fn get_queues(&self) -> crate::codegen::queue::GetQueuesBuilder {
        crate::codegen::queue::GetQueuesBuilder::new(self.client.clone())
    }

    pub fn cordon_queue(
        &self,
        name: impl Into<String>,
    ) -> crate::codegen::queue::CordonQueueBuilder {
        crate::codegen::queue::CordonQueueBuilder::new(self.client.clone(), name)
    }

    pub fn uncordon_queue(
        &self,
        name: impl Into<String>,
    ) -> crate::codegen::queue::UncordonQueueBuilder {
        crate::codegen::queue::UncordonQueueBuilder::new(self.client.clone(), name)
    }

    pub fn preempt_on_queue(
        &self,
        name: impl Into<String>,
    ) -> crate::codegen::queue::PreemptOnQueueBuilder {
        crate::codegen::queue::PreemptOnQueueBuilder::new(self.client.clone(), name)
    }

    pub fn cancel_on_queue(
        &self,
        name: impl Into<String>,
    ) -> crate::codegen::queue::CancelOnQueueBuilder {
        crate::codegen::queue::CancelOnQueueBuilder::new(self.client.clone(), name)
    }
}

impl ArmadaClient {
    /// The requests of the `QueueService` service.
    pub fn queue(&self) -> QueueService {
        QueueService {
            client: crate::codegen::queue::QueueServiceConnectClient::from_transport(
                ::olai_http::connectrpc::CloudTransport::new(self.client.clone()),
                self.connect_config(),
            ),
        }
    }
}

/// The requests of the `RetryPolicyService` service.
#[derive(Clone)]
pub struct RetryPolicyService {
    pub(crate) client: crate::codegen::retry_policy::RetryPolicyServiceConnectClient,
}

impl RetryPolicyService {
    pub fn create_retry_policy(
        &self,
        name: impl Into<String>,
    ) -> crate::codegen::retry_policy::CreateRetryPolicyBuilder {
        crate::codegen::retry_policy::CreateRetryPolicyBuilder::new(
            self.client.clone(),
            name,
        )
    }

    pub fn update_retry_policy(
        &self,
        name: impl Into<String>,
    ) -> crate::codegen::retry_policy::UpdateRetryPolicyBuilder {
        crate::codegen::retry_policy::UpdateRetryPolicyBuilder::new(
            self.client.clone(),
            name,
        )
    }

    pub fn delete_retry_policy(
        &self,
        name: impl Into<String>,
    ) -> crate::codegen::retry_policy::DeleteRetryPolicyBuilder {
        crate::codegen::retry_policy::DeleteRetryPolicyBuilder::new(
            self.client.clone(),
            name,
        )
    }

    pub fn get_retry_policy(
        &self,
        name: impl Into<String>,
    ) -> crate::codegen::retry_policy::GetRetryPolicyBuilder {
        crate::codegen::retry_policy::GetRetryPolicyBuilder::new(
            self.client.clone(),
            name,
        )
    }

    pub fn get_retry_policies(
        &self,
    ) -> crate::codegen::retry_policy::GetRetryPoliciesBuilder {
        crate::codegen::retry_policy::GetRetryPoliciesBuilder::new(self.client.clone())
    }
}

impl ArmadaClient {
    /// The requests of the `RetryPolicyService` service.
    pub fn retry_policy(&self) -> RetryPolicyService {
        RetryPolicyService {
            client: crate::codegen::retry_policy::RetryPolicyServiceConnectClient::from_transport(
                ::olai_http::connectrpc::CloudTransport::new(self.client.clone()),
                self.connect_config(),
            ),
        }
    }
}

/// The requests of the `Submit` service.
#[derive(Clone)]
pub struct SubmitService {
    pub(crate) client: crate::codegen::submit::SubmitConnectClient,
}

impl SubmitService {
    pub fn submit_jobs(
        &self,
        queue: impl Into<String>,
        job_set_id: impl Into<String>,
        job_request_items: Vec<JobSubmitRequestItem>,
    ) -> crate::codegen::submit::SubmitJobsBuilder {
        crate::codegen::submit::SubmitJobsBuilder::new(
            self.client.clone(),
            queue,
            job_set_id,
            job_request_items,
        )
    }

    pub fn cancel_jobs(
        &self,
        job_set_id: impl Into<String>,
        queue: impl Into<String>,
    ) -> crate::codegen::submit::CancelJobsBuilder {
        crate::codegen::submit::CancelJobsBuilder::new(
            self.client.clone(),
            job_set_id,
            queue,
        )
    }

    pub fn cancel_job_set(
        &self,
        job_set_id: impl Into<String>,
        queue: impl Into<String>,
    ) -> crate::codegen::submit::CancelJobSetBuilder {
        crate::codegen::submit::CancelJobSetBuilder::new(
            self.client.clone(),
            job_set_id,
            queue,
        )
    }

    pub fn reprioritize_jobs(
        &self,
        job_set_id: impl Into<String>,
        queue: impl Into<String>,
        new_priority: f64,
    ) -> crate::codegen::submit::ReprioritizeJobsBuilder {
        crate::codegen::submit::ReprioritizeJobsBuilder::new(
            self.client.clone(),
            job_set_id,
            queue,
            new_priority,
        )
    }

    pub fn preempt_jobs(
        &self,
        queue: impl Into<String>,
        job_set_id: impl Into<String>,
        job_ids: Vec<String>,
    ) -> crate::codegen::submit::PreemptJobsBuilder {
        crate::codegen::submit::PreemptJobsBuilder::new(
            self.client.clone(),
            queue,
            job_set_id,
            job_ids,
        )
    }

    pub fn create_queue(
        &self,
        name: impl Into<String>,
        priority_factor: f64,
    ) -> crate::codegen::submit::CreateQueueBuilder {
        crate::codegen::submit::CreateQueueBuilder::new(
            self.client.clone(),
            name,
            priority_factor,
        )
    }

    pub fn create_queues(
        &self,
        queues: Vec<Queue>,
    ) -> crate::codegen::submit::CreateQueuesBuilder {
        crate::codegen::submit::CreateQueuesBuilder::new(self.client.clone(), queues)
    }

    pub fn update_queue(
        &self,
        name: impl Into<String>,
        priority_factor: f64,
    ) -> crate::codegen::submit::UpdateQueueBuilder {
        crate::codegen::submit::UpdateQueueBuilder::new(
            self.client.clone(),
            name,
            priority_factor,
        )
    }

    pub fn update_queues(
        &self,
        queues: Vec<Queue>,
    ) -> crate::codegen::submit::UpdateQueuesBuilder {
        crate::codegen::submit::UpdateQueuesBuilder::new(self.client.clone(), queues)
    }

    pub fn delete_queue(
        &self,
        name: impl Into<String>,
    ) -> crate::codegen::submit::DeleteQueueBuilder {
        crate::codegen::submit::DeleteQueueBuilder::new(self.client.clone(), name)
    }

    pub fn get_queue(
        &self,
        name: impl Into<String>,
    ) -> crate::codegen::submit::GetQueueBuilder {
        crate::codegen::submit::GetQueueBuilder::new(self.client.clone(), name)
    }

    pub fn get_queues(&self, num: u32) -> crate::codegen::submit::GetQueuesBuilder {
        crate::codegen::submit::GetQueuesBuilder::new(self.client.clone(), num)
    }

    pub fn health(&self) -> crate::codegen::submit::HealthBuilder {
        crate::codegen::submit::HealthBuilder::new(self.client.clone())
    }
}

impl ArmadaClient {
    /// The requests of the `Submit` service.
    pub fn submit(&self) -> SubmitService {
        SubmitService {
            client: crate::codegen::submit::SubmitConnectClient::from_transport(
                ::olai_http::connectrpc::CloudTransport::new(self.client.clone()),
                self.connect_config(),
            ),
        }
    }
}
