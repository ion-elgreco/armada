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

/// Builder for jobs
pub struct SubmitJobsBuilder {
    client: SubmitConnectClient,
    request: JobSubmitRequest,
}

impl SubmitJobsBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `SubmitConnectClient`.
    pub(crate) fn new(client: SubmitConnectClient) -> Self {
        let request = JobSubmitRequest {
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

    /// Set job_request_items
    pub fn with_job_request_items<I>(mut self, job_request_items: I) -> Self
    where
        I: IntoIterator<Item = JobSubmitRequestItem>,
    {
        self.request.job_request_items = job_request_items.into_iter().collect();
        self
    }
}

impl IntoFuture for SubmitJobsBuilder {
    type Output = Result<JobSubmitResponse>;
    type IntoFuture = BoxFut<'static, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        let client = self.client;
        let request = self.request;
        Box::pin(async move { client.submit_jobs(&request).await })
    }
}

/// Builder for jobs
pub struct CancelJobsBuilder {
    client: SubmitConnectClient,
    request: JobCancelRequest,
}

impl CancelJobsBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `SubmitConnectClient`.
    pub(crate) fn new(client: SubmitConnectClient) -> Self {
        let request = JobCancelRequest {
            ..Default::default()
        };
        Self { client, request }
    }

    /// Set job_id
    pub fn with_job_id(mut self, job_id: impl Into<Option<String>>) -> Self {
        if let Some(job_id) = job_id.into() {
            self.request.job_id = job_id.into();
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

    /// Set queue
    pub fn with_queue(mut self, queue: impl Into<Option<String>>) -> Self {
        if let Some(queue) = queue.into() {
            self.request.queue = queue.into();
        }
        self
    }

    /// Set job_ids
    pub fn with_job_ids<I>(mut self, job_ids: I) -> Self
    where
        I: IntoIterator<Item = String>,
    {
        self.request.job_ids = job_ids.into_iter().collect();
        self
    }

    /// Set reason
    pub fn with_reason(mut self, reason: impl Into<Option<String>>) -> Self {
        if let Some(reason) = reason.into() {
            self.request.reason = reason.into();
        }
        self
    }
}

impl IntoFuture for CancelJobsBuilder {
    type Output = Result<CancellationResult>;
    type IntoFuture = BoxFut<'static, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        let client = self.client;
        let request = self.request;
        Box::pin(async move { client.cancel_jobs(&request).await })
    }
}

/// Builder for job set
pub struct CancelJobSetBuilder {
    client: SubmitConnectClient,
    request: JobSetCancelRequest,
}

impl CancelJobSetBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `SubmitConnectClient`.
    pub(crate) fn new(client: SubmitConnectClient) -> Self {
        let request = JobSetCancelRequest {
            ..Default::default()
        };
        Self { client, request }
    }

    /// Set job_set_id
    pub fn with_job_set_id(mut self, job_set_id: impl Into<Option<String>>) -> Self {
        if let Some(job_set_id) = job_set_id.into() {
            self.request.job_set_id = job_set_id.into();
        }
        self
    }

    /// Set queue
    pub fn with_queue(mut self, queue: impl Into<Option<String>>) -> Self {
        if let Some(queue) = queue.into() {
            self.request.queue = queue.into();
        }
        self
    }

    /// Set filter
    pub fn with_filter(mut self, filter: impl Into<Option<JobSetFilter>>) -> Self {
        self.request.filter = {
            let filter: ::core::option::Option<_> = filter.into();
            buffa::MessageField::from(filter)
        };
        self
    }

    /// Set reason
    pub fn with_reason(mut self, reason: impl Into<Option<String>>) -> Self {
        if let Some(reason) = reason.into() {
            self.request.reason = reason.into();
        }
        self
    }
}

impl IntoFuture for CancelJobSetBuilder {
    type Output = Result<()>;
    type IntoFuture = BoxFut<'static, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        let client = self.client;
        let request = self.request;
        Box::pin(async move { client.cancel_job_set(&request).await })
    }
}

/// Builder for jobs
pub struct ReprioritizeJobsBuilder {
    client: SubmitConnectClient,
    request: JobReprioritizeRequest,
}

impl ReprioritizeJobsBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `SubmitConnectClient`.
    pub(crate) fn new(client: SubmitConnectClient) -> Self {
        let request = JobReprioritizeRequest {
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

    /// Set job_set_id
    pub fn with_job_set_id(mut self, job_set_id: impl Into<Option<String>>) -> Self {
        if let Some(job_set_id) = job_set_id.into() {
            self.request.job_set_id = job_set_id.into();
        }
        self
    }

    /// Set queue
    pub fn with_queue(mut self, queue: impl Into<Option<String>>) -> Self {
        if let Some(queue) = queue.into() {
            self.request.queue = queue.into();
        }
        self
    }

    /// Set new_priority
    pub fn with_new_priority(mut self, new_priority: impl Into<Option<f64>>) -> Self {
        if let Some(new_priority) = new_priority.into() {
            self.request.new_priority = new_priority;
        }
        self
    }
}

impl IntoFuture for ReprioritizeJobsBuilder {
    type Output = Result<JobReprioritizeResponse>;
    type IntoFuture = BoxFut<'static, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        let client = self.client;
        let request = self.request;
        Box::pin(async move { client.reprioritize_jobs(&request).await })
    }
}

/// Builder for jobs
pub struct PreemptJobsBuilder {
    client: SubmitConnectClient,
    request: JobPreemptRequest,
}

impl PreemptJobsBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `SubmitConnectClient`.
    pub(crate) fn new(client: SubmitConnectClient) -> Self {
        let request = JobPreemptRequest {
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

    /// Set job_ids
    pub fn with_job_ids<I>(mut self, job_ids: I) -> Self
    where
        I: IntoIterator<Item = String>,
    {
        self.request.job_ids = job_ids.into_iter().collect();
        self
    }

    /// Set reason
    pub fn with_reason(mut self, reason: impl Into<Option<String>>) -> Self {
        if let Some(reason) = reason.into() {
            self.request.reason = reason.into();
        }
        self
    }
}

impl IntoFuture for PreemptJobsBuilder {
    type Output = Result<PreemptionResult>;
    type IntoFuture = BoxFut<'static, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        let client = self.client;
        let request = self.request;
        Box::pin(async move { client.preempt_jobs(&request).await })
    }
}

/// Builder for queue
pub struct CreateQueueBuilder {
    client: SubmitConnectClient,
    request: Queue,
}

impl CreateQueueBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `SubmitConnectClient`.
    pub(crate) fn new(client: SubmitConnectClient) -> Self {
        let request = Queue { ..Default::default() };
        Self { client, request }
    }

    /// Set name
    pub fn with_name(mut self, name: impl Into<Option<String>>) -> Self {
        if let Some(name) = name.into() {
            self.request.name = name.into();
        }
        self
    }

    /// Set priority_factor
    pub fn with_priority_factor(
        mut self,
        priority_factor: impl Into<Option<f64>>,
    ) -> Self {
        if let Some(priority_factor) = priority_factor.into() {
            self.request.priority_factor = priority_factor;
        }
        self
    }

    /// Set user_owners
    pub fn with_user_owners<I>(mut self, user_owners: I) -> Self
    where
        I: IntoIterator<Item = String>,
    {
        self.request.user_owners = user_owners.into_iter().collect();
        self
    }

    /// Set group_owners
    pub fn with_group_owners<I>(mut self, group_owners: I) -> Self
    where
        I: IntoIterator<Item = String>,
    {
        self.request.group_owners = group_owners.into_iter().collect();
        self
    }

    /// These are ignored and should be removed
    pub fn with_resource_limits<I, K, V>(mut self, resource_limits: I) -> Self
    where
        I: IntoIterator<Item = (K, V)>,
        K: Into<String>,
        V: Into<f64>,
    {
        self.request.resource_limits = resource_limits
            .into_iter()
            .map(|(k, v)| (k.into(), v.into()))
            .collect();
        self
    }

    /// Map from priority class name to resource limit overrides for this queue and priority class.
    /// If provided for a priority class, global limits for that priority class do not apply to this queue.
    pub fn with_resource_limits_by_priority_class_name<I, K, V>(
        mut self,
        resource_limits_by_priority_class_name: I,
    ) -> Self
    where
        I: IntoIterator<Item = (K, V)>,
        K: Into<String>,
        V: Into<PriorityClassResourceLimits>,
    {
        self.request.resource_limits_by_priority_class_name = resource_limits_by_priority_class_name
            .into_iter()
            .map(|(k, v)| (k.into(), v.into()))
            .collect();
        self
    }

    /// Set permissions
    pub fn with_permissions<I>(mut self, permissions: I) -> Self
    where
        I: IntoIterator<Item = queue::Permissions>,
    {
        self.request.permissions = permissions.into_iter().collect();
        self
    }

    /// Determines whether scheduling is enabled for this queue.
    pub fn with_cordoned(mut self, cordoned: impl Into<Option<bool>>) -> Self {
        if let Some(cordoned) = cordoned.into() {
            self.request.cordoned = cordoned;
        }
        self
    }

    /// A list of Kubernetes-like key-value labels, e.g. armadaproject.io/priority=critical
    pub fn with_labels_deprecated<I>(mut self, labels_deprecated: I) -> Self
    where
        I: IntoIterator<Item = String>,
    {
        self.request.labels_deprecated = labels_deprecated.into_iter().collect();
        self
    }

    /// Set labels
    pub fn with_labels<I, K, V>(mut self, labels: I) -> Self
    where
        I: IntoIterator<Item = (K, V)>,
        K: Into<String>,
        V: Into<String>,
    {
        self.request.labels = labels
            .into_iter()
            .map(|(k, v)| (k.into(), v.into()))
            .collect();
        self
    }

    /// retry_policies are the names of the retry policies attached to this queue,
    /// in precedence order. The scheduler evaluates the first policy in the list.
    pub fn with_retry_policies<I>(mut self, retry_policies: I) -> Self
    where
        I: IntoIterator<Item = String>,
    {
        self.request.retry_policies = retry_policies.into_iter().collect();
        self
    }
}

impl IntoFuture for CreateQueueBuilder {
    type Output = Result<()>;
    type IntoFuture = BoxFut<'static, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        let client = self.client;
        let request = self.request;
        Box::pin(async move { client.create_queue(&request).await })
    }
}

/// Builder for queues
pub struct CreateQueuesBuilder {
    client: SubmitConnectClient,
    request: QueueList,
}

impl CreateQueuesBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `SubmitConnectClient`.
    pub(crate) fn new(client: SubmitConnectClient) -> Self {
        let request = QueueList { ..Default::default() };
        Self { client, request }
    }

    /// Set queues
    pub fn with_queues<I>(mut self, queues: I) -> Self
    where
        I: IntoIterator<Item = Queue>,
    {
        self.request.queues = queues.into_iter().collect();
        self
    }
}

impl IntoFuture for CreateQueuesBuilder {
    type Output = Result<BatchQueueCreateResponse>;
    type IntoFuture = BoxFut<'static, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        let client = self.client;
        let request = self.request;
        Box::pin(async move { client.create_queues(&request).await })
    }
}

/// Builder for queue
pub struct UpdateQueueBuilder {
    client: SubmitConnectClient,
    request: Queue,
}

impl UpdateQueueBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `SubmitConnectClient`.
    pub(crate) fn new(client: SubmitConnectClient, name: impl Into<String>) -> Self {
        let request = Queue {
            name: name.into(),
            ..Default::default()
        };
        Self { client, request }
    }

    /// Set priority_factor
    pub fn with_priority_factor(
        mut self,
        priority_factor: impl Into<Option<f64>>,
    ) -> Self {
        if let Some(priority_factor) = priority_factor.into() {
            self.request.priority_factor = priority_factor;
        }
        self
    }

    /// Set user_owners
    pub fn with_user_owners<I>(mut self, user_owners: I) -> Self
    where
        I: IntoIterator<Item = String>,
    {
        self.request.user_owners = user_owners.into_iter().collect();
        self
    }

    /// Set group_owners
    pub fn with_group_owners<I>(mut self, group_owners: I) -> Self
    where
        I: IntoIterator<Item = String>,
    {
        self.request.group_owners = group_owners.into_iter().collect();
        self
    }

    /// These are ignored and should be removed
    pub fn with_resource_limits<I, K, V>(mut self, resource_limits: I) -> Self
    where
        I: IntoIterator<Item = (K, V)>,
        K: Into<String>,
        V: Into<f64>,
    {
        self.request.resource_limits = resource_limits
            .into_iter()
            .map(|(k, v)| (k.into(), v.into()))
            .collect();
        self
    }

    /// Map from priority class name to resource limit overrides for this queue and priority class.
    /// If provided for a priority class, global limits for that priority class do not apply to this queue.
    pub fn with_resource_limits_by_priority_class_name<I, K, V>(
        mut self,
        resource_limits_by_priority_class_name: I,
    ) -> Self
    where
        I: IntoIterator<Item = (K, V)>,
        K: Into<String>,
        V: Into<PriorityClassResourceLimits>,
    {
        self.request.resource_limits_by_priority_class_name = resource_limits_by_priority_class_name
            .into_iter()
            .map(|(k, v)| (k.into(), v.into()))
            .collect();
        self
    }

    /// Set permissions
    pub fn with_permissions<I>(mut self, permissions: I) -> Self
    where
        I: IntoIterator<Item = queue::Permissions>,
    {
        self.request.permissions = permissions.into_iter().collect();
        self
    }

    /// Determines whether scheduling is enabled for this queue.
    pub fn with_cordoned(mut self, cordoned: impl Into<Option<bool>>) -> Self {
        if let Some(cordoned) = cordoned.into() {
            self.request.cordoned = cordoned;
        }
        self
    }

    /// A list of Kubernetes-like key-value labels, e.g. armadaproject.io/priority=critical
    pub fn with_labels_deprecated<I>(mut self, labels_deprecated: I) -> Self
    where
        I: IntoIterator<Item = String>,
    {
        self.request.labels_deprecated = labels_deprecated.into_iter().collect();
        self
    }

    /// Set labels
    pub fn with_labels<I, K, V>(mut self, labels: I) -> Self
    where
        I: IntoIterator<Item = (K, V)>,
        K: Into<String>,
        V: Into<String>,
    {
        self.request.labels = labels
            .into_iter()
            .map(|(k, v)| (k.into(), v.into()))
            .collect();
        self
    }

    /// retry_policies are the names of the retry policies attached to this queue,
    /// in precedence order. The scheduler evaluates the first policy in the list.
    pub fn with_retry_policies<I>(mut self, retry_policies: I) -> Self
    where
        I: IntoIterator<Item = String>,
    {
        self.request.retry_policies = retry_policies.into_iter().collect();
        self
    }
}

impl IntoFuture for UpdateQueueBuilder {
    type Output = Result<()>;
    type IntoFuture = BoxFut<'static, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        let client = self.client;
        let request = self.request;
        Box::pin(async move { client.update_queue(&request).await })
    }
}

/// Builder for queues
pub struct UpdateQueuesBuilder {
    client: SubmitConnectClient,
    request: QueueList,
}

impl UpdateQueuesBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `SubmitConnectClient`.
    pub(crate) fn new(client: SubmitConnectClient) -> Self {
        let request = QueueList { ..Default::default() };
        Self { client, request }
    }

    /// Set queues
    pub fn with_queues<I>(mut self, queues: I) -> Self
    where
        I: IntoIterator<Item = Queue>,
    {
        self.request.queues = queues.into_iter().collect();
        self
    }
}

impl IntoFuture for UpdateQueuesBuilder {
    type Output = Result<BatchQueueUpdateResponse>;
    type IntoFuture = BoxFut<'static, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        let client = self.client;
        let request = self.request;
        Box::pin(async move { client.update_queues(&request).await })
    }
}

/// Builder for queue
pub struct DeleteQueueBuilder {
    client: SubmitConnectClient,
    request: QueueDeleteRequest,
}

impl DeleteQueueBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `SubmitConnectClient`.
    pub(crate) fn new(client: SubmitConnectClient, name: impl Into<String>) -> Self {
        let request = QueueDeleteRequest {
            name: name.into(),
            ..Default::default()
        };
        Self { client, request }
    }
}

impl IntoFuture for DeleteQueueBuilder {
    type Output = Result<()>;
    type IntoFuture = BoxFut<'static, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        let client = self.client;
        let request = self.request;
        Box::pin(async move { client.delete_queue(&request).await })
    }
}

/// Builder for queue
pub struct GetQueueBuilder {
    client: SubmitConnectClient,
    request: QueueGetRequest,
}

impl GetQueueBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `SubmitConnectClient`.
    pub(crate) fn new(client: SubmitConnectClient, name: impl Into<String>) -> Self {
        let request = QueueGetRequest {
            name: name.into(),
            ..Default::default()
        };
        Self { client, request }
    }
}

impl IntoFuture for GetQueueBuilder {
    type Output = Result<Queue>;
    type IntoFuture = BoxFut<'static, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        let client = self.client;
        let request = self.request;
        Box::pin(async move { client.get_queue(&request).await })
    }
}

/// Builder for queues
pub struct GetQueuesBuilder {
    client: SubmitConnectClient,
    request: StreamingQueueGetRequest,
}

impl GetQueuesBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `SubmitConnectClient`.
    pub(crate) fn new(client: SubmitConnectClient, num: u32) -> Self {
        let request = StreamingQueueGetRequest {
            num,
            ..Default::default()
        };
        Self { client, request }
    }

    /// The messages as the server sends them, instead of all of them at the end.
    pub fn into_stream(self) -> BoxStr<'static, Result<StreamingQueueMessage>> {
        let client = self.client;
        let request = self.request;
        ::futures::stream::once(async move { client.get_queues(&request).await })
            .try_flatten()
            .boxed()
    }
}

impl IntoFuture for GetQueuesBuilder {
    type Output = Result<Vec<StreamingQueueMessage>>;
    type IntoFuture = BoxFut<'static, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        let client = self.client;
        let request = self.request;
        Box::pin(async move { client.get_queues(&request).await?.try_collect().await })
    }
}

/// Builder for health
pub struct HealthBuilder {
    client: SubmitConnectClient,
    request: Empty,
}

impl HealthBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `SubmitConnectClient`.
    pub(crate) fn new(client: SubmitConnectClient) -> Self {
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
