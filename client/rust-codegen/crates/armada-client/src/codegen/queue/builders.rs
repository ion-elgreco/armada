// @generated — do not edit by hand.
#![allow(unused_mut)]
#![allow(unused_imports)]

type BoxFut<'a, T> = ::futures::future::BoxFuture<'a, T>;
type BoxStr<'a, T> = ::futures::stream::BoxStream<'a, T>;
use futures::{TryStreamExt, StreamExt};
use std::future::IntoFuture;
use crate::codegen::error::Result;
use armada_client::models::api::*;
use super::client::*;

/// Builder for queue
pub struct CreateQueueBuilder {
    client: QueueServiceConnectClient,
    request: Queue,
}

impl CreateQueueBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `QueueServiceConnectClient`.
    pub(crate) fn new(client: QueueServiceConnectClient) -> Self {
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
    client: QueueServiceConnectClient,
    request: QueueList,
}

impl CreateQueuesBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `QueueServiceConnectClient`.
    pub(crate) fn new(client: QueueServiceConnectClient) -> Self {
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
    client: QueueServiceConnectClient,
    request: Queue,
}

impl UpdateQueueBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `QueueServiceConnectClient`.
    pub(crate) fn new(client: QueueServiceConnectClient) -> Self {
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
    client: QueueServiceConnectClient,
    request: QueueList,
}

impl UpdateQueuesBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `QueueServiceConnectClient`.
    pub(crate) fn new(client: QueueServiceConnectClient) -> Self {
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
    client: QueueServiceConnectClient,
    request: QueueDeleteRequest,
}

impl DeleteQueueBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `QueueServiceConnectClient`.
    pub(crate) fn new(client: QueueServiceConnectClient) -> Self {
        let request = QueueDeleteRequest {
            ..Default::default()
        };
        Self { client, request }
    }

    /// Set name
    pub fn with_name(mut self, name: impl Into<Option<String>>) -> Self {
        if let Some(name) = name.into() {
            self.request.name = name.into();
        }
        self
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
    client: QueueServiceConnectClient,
    request: QueueGetRequest,
}

impl GetQueueBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `QueueServiceConnectClient`.
    pub(crate) fn new(client: QueueServiceConnectClient) -> Self {
        let request = QueueGetRequest {
            ..Default::default()
        };
        Self { client, request }
    }

    /// Set name
    pub fn with_name(mut self, name: impl Into<Option<String>>) -> Self {
        if let Some(name) = name.into() {
            self.request.name = name.into();
        }
        self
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
    client: QueueServiceConnectClient,
    request: StreamingQueueGetRequest,
}

impl GetQueuesBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `QueueServiceConnectClient`.
    pub(crate) fn new(client: QueueServiceConnectClient) -> Self {
        let request = StreamingQueueGetRequest {
            ..Default::default()
        };
        Self { client, request }
    }

    /// Set num
    pub fn with_num(mut self, num: impl Into<Option<u32>>) -> Self {
        if let Some(num) = num.into() {
            self.request.num = num;
        }
        self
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

/// Builder for queue
pub struct CordonQueueBuilder {
    client: QueueServiceConnectClient,
    request: QueueCordonRequest,
}

impl CordonQueueBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `QueueServiceConnectClient`.
    pub(crate) fn new(client: QueueServiceConnectClient) -> Self {
        let request = QueueCordonRequest {
            ..Default::default()
        };
        Self { client, request }
    }

    /// Set name
    pub fn with_name(mut self, name: impl Into<Option<String>>) -> Self {
        if let Some(name) = name.into() {
            self.request.name = name.into();
        }
        self
    }
}

impl IntoFuture for CordonQueueBuilder {
    type Output = Result<()>;
    type IntoFuture = BoxFut<'static, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        let client = self.client;
        let request = self.request;
        Box::pin(async move { client.cordon_queue(&request).await })
    }
}

/// Builder for queue
pub struct UncordonQueueBuilder {
    client: QueueServiceConnectClient,
    request: QueueUncordonRequest,
}

impl UncordonQueueBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `QueueServiceConnectClient`.
    pub(crate) fn new(client: QueueServiceConnectClient) -> Self {
        let request = QueueUncordonRequest {
            ..Default::default()
        };
        Self { client, request }
    }

    /// Set name
    pub fn with_name(mut self, name: impl Into<Option<String>>) -> Self {
        if let Some(name) = name.into() {
            self.request.name = name.into();
        }
        self
    }
}

impl IntoFuture for UncordonQueueBuilder {
    type Output = Result<()>;
    type IntoFuture = BoxFut<'static, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        let client = self.client;
        let request = self.request;
        Box::pin(async move { client.uncordon_queue(&request).await })
    }
}

/// Builder for on queue
pub struct PreemptOnQueueBuilder {
    client: QueueServiceConnectClient,
    request: QueuePreemptRequest,
}

impl PreemptOnQueueBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `QueueServiceConnectClient`.
    pub(crate) fn new(client: QueueServiceConnectClient) -> Self {
        let request = QueuePreemptRequest {
            ..Default::default()
        };
        Self { client, request }
    }

    /// Set name
    pub fn with_name(mut self, name: impl Into<Option<String>>) -> Self {
        if let Some(name) = name.into() {
            self.request.name = name.into();
        }
        self
    }

    /// Set priorityClasses
    pub fn with_priority_classes<I>(mut self, priority_classes: I) -> Self
    where
        I: IntoIterator<Item = String>,
    {
        self.request.priorityClasses = priority_classes.into_iter().collect();
        self
    }

    /// If empty, jobs on all pools will be preempted
    pub fn with_pools<I>(mut self, pools: I) -> Self
    where
        I: IntoIterator<Item = String>,
    {
        self.request.pools = pools.into_iter().collect();
        self
    }
}

impl IntoFuture for PreemptOnQueueBuilder {
    type Output = Result<()>;
    type IntoFuture = BoxFut<'static, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        let client = self.client;
        let request = self.request;
        Box::pin(async move { client.preempt_on_queue(&request).await })
    }
}

/// Builder for on queue
pub struct CancelOnQueueBuilder {
    client: QueueServiceConnectClient,
    request: QueueCancelRequest,
}

impl CancelOnQueueBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `QueueServiceConnectClient`.
    pub(crate) fn new(client: QueueServiceConnectClient) -> Self {
        let request = QueueCancelRequest {
            ..Default::default()
        };
        Self { client, request }
    }

    /// Set name
    pub fn with_name(mut self, name: impl Into<Option<String>>) -> Self {
        if let Some(name) = name.into() {
            self.request.name = name.into();
        }
        self
    }

    /// Set priorityClasses
    pub fn with_priority_classes<I>(mut self, priority_classes: I) -> Self
    where
        I: IntoIterator<Item = String>,
    {
        self.request.priorityClasses = priority_classes.into_iter().collect();
        self
    }

    /// In practice jobs are only cancellable from non-terminal states
    pub fn with_job_states<I>(mut self, job_states: I) -> Self
    where
        I: IntoIterator<Item = JobState>,
    {
        self.request.jobStates = job_states
            .into_iter()
            .map(|job_states| buffa::EnumValue::Known(job_states))
            .collect();
        self
    }

    /// If empty, jobs on all pools will be cancelled
    pub fn with_pools<I>(mut self, pools: I) -> Self
    where
        I: IntoIterator<Item = String>,
    {
        self.request.pools = pools.into_iter().collect();
        self
    }
}

impl IntoFuture for CancelOnQueueBuilder {
    type Output = Result<()>;
    type IntoFuture = BoxFut<'static, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        let client = self.client;
        let request = self.request;
        Box::pin(async move { client.cancel_on_queue(&request).await })
    }
}
