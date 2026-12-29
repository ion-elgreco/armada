// @generated — do not edit by hand.
#![allow(unused_mut)]
#![allow(unused_imports)]

type BoxFut<'a, T> = ::futures::future::BoxFuture<'a, T>;
use std::future::IntoFuture;
use crate::codegen::error::Result;
use armada_client::models::api::*;
use super::client::*;

/// Builder for retry policy
pub struct CreateRetryPolicyBuilder {
    client: RetryPolicyServiceConnectClient,
    request: RetryPolicy,
}

impl CreateRetryPolicyBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `RetryPolicyServiceConnectClient`.
    pub(crate) fn new(client: RetryPolicyServiceConnectClient) -> Self {
        let request = RetryPolicy {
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

    /// retry_limit is the maximum number of retries after the initial failure.
    /// A retry_limit of 0 means the policy never retries.
    pub fn with_retry_limit(mut self, retry_limit: impl Into<Option<u32>>) -> Self {
        if let Some(retry_limit) = retry_limit.into() {
            self.request.retry_limit = retry_limit;
        }
        self
    }

    /// Set default_action
    pub fn with_default_action(
        mut self,
        default_action: impl Into<Option<RetryAction>>,
    ) -> Self {
        if let Some(default_action) = default_action.into() {
            self.request.default_action = buffa::EnumValue::Known(default_action);
        }
        self
    }

    /// Set rules
    pub fn with_rules<I>(mut self, rules: I) -> Self
    where
        I: IntoIterator<Item = RetryRule>,
    {
        self.request.rules = rules.into_iter().collect();
        self
    }
}

impl IntoFuture for CreateRetryPolicyBuilder {
    type Output = Result<()>;
    type IntoFuture = BoxFut<'static, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        let client = self.client;
        let request = self.request;
        Box::pin(async move { client.create_retry_policy(&request).await })
    }
}

/// Builder for retry policy
pub struct UpdateRetryPolicyBuilder {
    client: RetryPolicyServiceConnectClient,
    request: RetryPolicy,
}

impl UpdateRetryPolicyBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `RetryPolicyServiceConnectClient`.
    pub(crate) fn new(
        client: RetryPolicyServiceConnectClient,
        name: impl Into<String>,
    ) -> Self {
        let request = RetryPolicy {
            name: name.into(),
            ..Default::default()
        };
        Self { client, request }
    }

    /// retry_limit is the maximum number of retries after the initial failure.
    /// A retry_limit of 0 means the policy never retries.
    pub fn with_retry_limit(mut self, retry_limit: impl Into<Option<u32>>) -> Self {
        if let Some(retry_limit) = retry_limit.into() {
            self.request.retry_limit = retry_limit;
        }
        self
    }

    /// Set default_action
    pub fn with_default_action(
        mut self,
        default_action: impl Into<Option<RetryAction>>,
    ) -> Self {
        if let Some(default_action) = default_action.into() {
            self.request.default_action = buffa::EnumValue::Known(default_action);
        }
        self
    }

    /// Set rules
    pub fn with_rules<I>(mut self, rules: I) -> Self
    where
        I: IntoIterator<Item = RetryRule>,
    {
        self.request.rules = rules.into_iter().collect();
        self
    }
}

impl IntoFuture for UpdateRetryPolicyBuilder {
    type Output = Result<()>;
    type IntoFuture = BoxFut<'static, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        let client = self.client;
        let request = self.request;
        Box::pin(async move { client.update_retry_policy(&request).await })
    }
}

/// Builder for retry policy
pub struct DeleteRetryPolicyBuilder {
    client: RetryPolicyServiceConnectClient,
    request: RetryPolicyDeleteRequest,
}

impl DeleteRetryPolicyBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `RetryPolicyServiceConnectClient`.
    pub(crate) fn new(
        client: RetryPolicyServiceConnectClient,
        name: impl Into<String>,
    ) -> Self {
        let request = RetryPolicyDeleteRequest {
            name: name.into(),
            ..Default::default()
        };
        Self { client, request }
    }
}

impl IntoFuture for DeleteRetryPolicyBuilder {
    type Output = Result<()>;
    type IntoFuture = BoxFut<'static, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        let client = self.client;
        let request = self.request;
        Box::pin(async move { client.delete_retry_policy(&request).await })
    }
}

/// Builder for retry policy
pub struct GetRetryPolicyBuilder {
    client: RetryPolicyServiceConnectClient,
    request: RetryPolicyGetRequest,
}

impl GetRetryPolicyBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `RetryPolicyServiceConnectClient`.
    pub(crate) fn new(
        client: RetryPolicyServiceConnectClient,
        name: impl Into<String>,
    ) -> Self {
        let request = RetryPolicyGetRequest {
            name: name.into(),
            ..Default::default()
        };
        Self { client, request }
    }
}

impl IntoFuture for GetRetryPolicyBuilder {
    type Output = Result<RetryPolicy>;
    type IntoFuture = BoxFut<'static, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        let client = self.client;
        let request = self.request;
        Box::pin(async move { client.get_retry_policy(&request).await })
    }
}

/// Builder for retry policies
pub struct GetRetryPoliciesBuilder {
    client: RetryPolicyServiceConnectClient,
    request: RetryPolicyListRequest,
}

impl GetRetryPoliciesBuilder {
    /// Create a new builder instance.
    /// Obtain via the corresponding method on `RetryPolicyServiceConnectClient`.
    pub(crate) fn new(client: RetryPolicyServiceConnectClient) -> Self {
        let request = RetryPolicyListRequest {
            ..Default::default()
        };
        Self { client, request }
    }
}

impl IntoFuture for GetRetryPoliciesBuilder {
    type Output = Result<RetryPolicyList>;
    type IntoFuture = BoxFut<'static, Self::Output>;
    fn into_future(self) -> Self::IntoFuture {
        let client = self.client;
        let request = self.request;
        Box::pin(async move { client.get_retry_policies(&request).await })
    }
}
