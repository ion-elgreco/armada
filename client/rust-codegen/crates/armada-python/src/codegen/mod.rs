// @generated — do not edit by hand.
#![allow(dead_code, unused_imports, clippy::too_many_arguments)]

pub mod error;
pub mod py_future;
pub mod py_stream;
pub mod runtime;
use std::collections::HashMap;
use futures::stream::TryStreamExt;
use pyo3::prelude::*;
use armada_client::ArmadaClient;
use crate::codegen::error::{PyArmadaError, PyArmadaResult};
use armada_client::models::api::*;
use armada_client::models::*;

/// A client of the API at one base URL.
#[pyclass(name = "ArmadaClient", module = "armada_client._core")]
pub struct PyArmadaClient {
    pub(crate) client: ArmadaClient,
}

#[pymethods]
impl PyArmadaClient {
    /// A client of the API at `base_url`. `token`, when set, goes in every request as
    /// the bearer token. `token_provider` is asked for the token instead: a
    /// `TokenProvider`, or a callable that returns the token, or a pair of the token
    /// and the time it expires, in seconds since the epoch; a token with its expiry is
    /// kept until a minute before it, a bare token is asked for at every request.
    #[new]
    #[pyo3(signature = (base_url, token = None, token_provider = None))]
    pub fn new(
        py: Python<'_>,
        base_url: String,
        token: Option<String>,
        token_provider: Option<::pyo3::Py<::pyo3::PyAny>>,
    ) -> PyResult<Self> {
        let base_url: ::url::Url = base_url.parse().map_err(PyArmadaError::from)?;
        let signer: Option<::std::sync::Arc<dyn ::olai_http::RequestSigner>> = match (
            token,
            token_provider,
        ) {
            (Some(_), Some(_)) => {
                return Err(
                    ::pyo3::exceptions::PyValueError::new_err(
                        "token and token_provider cannot both be set",
                    ),
                );
            }
            (Some(token), None) => {
                Some(
                    ::std::sync::Arc::new(
                        ::olai_http::bearer::BearerProviderSigner(
                            ::olai_http::bearer::BearerAuth::static_token(token),
                        ),
                    ),
                )
            }
            (None, Some(provider)) => {
                Some(
                    match provider.bind(py).cast::<RustTokenProvider>() {
                        Ok(provider) => provider.get().signer.clone(),
                        Err(_) => ::std::sync::Arc::new(PyTokenProvider::new(provider)),
                    },
                )
            }
            (None, None) => None,
        };
        let options = ArmadaClient::client_options();
        let retry = ::olai_http::RetryConfig::default();
        let client = match signer {
            Some(signer) => {
                ::olai_http::CloudClient::new_with_request_signer(
                    signer,
                    &options,
                    retry,
                    None,
                )
            }
            None => {
                ::olai_http::CloudClient::new_unauthenticated_with_options(
                    &options,
                    retry,
                    None,
                )
            }
        }
            .map_err(|e: ::olai_http::Error| PyArmadaError::from(
                armada_client::error::Error::from(e),
            ))?;
        Ok(Self {
            client: ArmadaClient::new(client, base_url),
        })
    }

    /// The requests of the `Event` service.
    #[getter]
    pub fn event(&self) -> PyEventService {
        PyEventService {
            client: self.client.event(),
        }
    }

    /// The requests of the `Jobs` service.
    #[getter]
    pub fn jobs(&self) -> PyJobsService {
        PyJobsService {
            client: self.client.jobs(),
        }
    }

    /// The requests of the `QueueService` service.
    #[getter]
    pub fn queue(&self) -> PyQueueService {
        PyQueueService {
            client: self.client.queue(),
        }
    }

    /// The requests of the `RetryPolicyService` service.
    #[getter]
    pub fn retry_policy(&self) -> PyRetryPolicyService {
        PyRetryPolicyService {
            client: self.client.retry_policy(),
        }
    }

    /// The requests of the `Submit` service.
    #[getter]
    pub fn submit(&self) -> PySubmitService {
        PySubmitService {
            client: self.client.submit(),
        }
    }
}

/// The requests of the `Event` service.
#[pyclass(name = "EventService", module = "armada_client._core.models")]
pub struct PyEventService {
    pub(crate) client: armada_client::EventService,
}

#[pymethods]
impl PyEventService {
    /// Returns:
    ///     swagger:model
    #[pyo3(
        signature = (
            queue,
            id,
            *,
            watch = None,
            from_message_id = None,
            error_if_missing = None
        )
    )]
    pub fn get_job_set_events(
        &self,
        queue: String,
        id: String,
        watch: Option<bool>,
        from_message_id: Option<String>,
        error_if_missing: Option<bool>,
    ) -> ::pyo3::PyResult<crate::codegen::py_stream::PyStream<PyEventStreamMessage>> {
        let request = self
            .client
            .get_job_set_events(queue, id)
            .with_watch(watch)
            .with_from_message_id(from_message_id)
            .with_error_if_missing(error_if_missing);
        let messages = ::futures::StreamExt::map(
            request.into_stream(),
            |message| {
                message
                    .map(PyEventStreamMessage::from)
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))
            },
        );
        Ok(crate::codegen::py_stream::PyStream::new(messages))
    }

    /// Like `get_job_set_events`, but returns an async iterator. Read it in a running event loop.
    #[pyo3(
        signature = (
            queue,
            id,
            *,
            watch = None,
            from_message_id = None,
            error_if_missing = None
        )
    )]
    pub fn get_job_set_events_async(
        &self,
        queue: String,
        id: String,
        watch: Option<bool>,
        from_message_id: Option<String>,
        error_if_missing: Option<bool>,
    ) -> ::pyo3::PyResult<
        crate::codegen::py_stream::PyAsyncStream<PyEventStreamMessage>,
    > {
        let request = self
            .client
            .get_job_set_events(queue, id)
            .with_watch(watch)
            .with_from_message_id(from_message_id)
            .with_error_if_missing(error_if_missing);
        let messages = ::futures::StreamExt::map(
            request.into_stream(),
            |message| {
                message
                    .map(PyEventStreamMessage::from)
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))
            },
        );
        Ok(
            crate::codegen::py_stream::PyAsyncStream(
                crate::codegen::py_stream::PyStream::new(messages),
            ),
        )
    }

    /// Returns:
    ///     swagger:model
    #[pyo3(signature = (*, queue = None, job_set_id = None, from_id = None))]
    pub fn watch(
        &self,
        queue: Option<String>,
        job_set_id: Option<String>,
        from_id: Option<String>,
    ) -> ::pyo3::PyResult<crate::codegen::py_stream::PyStream<PyEventStreamMessage>> {
        let request = self
            .client
            .watch()
            .with_queue(queue)
            .with_job_set_id(job_set_id)
            .with_from_id(from_id);
        let messages = ::futures::StreamExt::map(
            request.into_stream(),
            |message| {
                message
                    .map(PyEventStreamMessage::from)
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))
            },
        );
        Ok(crate::codegen::py_stream::PyStream::new(messages))
    }

    /// Like `watch`, but returns an async iterator. Read it in a running event loop.
    #[pyo3(signature = (*, queue = None, job_set_id = None, from_id = None))]
    pub fn watch_async(
        &self,
        queue: Option<String>,
        job_set_id: Option<String>,
        from_id: Option<String>,
    ) -> ::pyo3::PyResult<
        crate::codegen::py_stream::PyAsyncStream<PyEventStreamMessage>,
    > {
        let request = self
            .client
            .watch()
            .with_queue(queue)
            .with_job_set_id(job_set_id)
            .with_from_id(from_id);
        let messages = ::futures::StreamExt::map(
            request.into_stream(),
            |message| {
                message
                    .map(PyEventStreamMessage::from)
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))
            },
        );
        Ok(
            crate::codegen::py_stream::PyAsyncStream(
                crate::codegen::py_stream::PyStream::new(messages),
            ),
        )
    }

    /// Returns:
    ///     The requested resource
    pub fn health(&self, py: Python) -> PyArmadaResult<PyHealthCheckResponse> {
        let request = self.client.health();
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(PyHealthCheckResponse::from(result))
    }

    /// Like `health`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    pub fn health_async<'py>(
        &self,
        py: Python<'py>,
    ) -> ::pyo3::PyResult<
        crate::codegen::py_future::PyFuture<'py, PyHealthCheckResponse>,
    > {
        let request = self.client.health();
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(PyHealthCheckResponse::from(result))
            },
        )
    }
}

/// The requests of the `Jobs` service.
#[pyclass(name = "JobsService", module = "armada_client._core.models")]
pub struct PyJobsService {
    pub(crate) client: armada_client::JobsService,
}

#[pymethods]
impl PyJobsService {
    /// Returns:
    ///     The requested resource
    #[pyo3(signature = (*, job_ids = None))]
    pub fn get_job_status(
        &self,
        py: Python,
        job_ids: Option<Vec<String>>,
    ) -> PyArmadaResult<PyJobStatusResponse> {
        let request = self
            .client
            .get_job_status()
            .with_job_ids(job_ids.unwrap_or_default());
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(PyJobStatusResponse::from(result))
    }

    /// Like `get_job_status`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    #[pyo3(signature = (*, job_ids = None))]
    pub fn get_job_status_async<'py>(
        &self,
        py: Python<'py>,
        job_ids: Option<Vec<String>>,
    ) -> ::pyo3::PyResult<
        crate::codegen::py_future::PyFuture<'py, PyJobStatusResponse>,
    > {
        let request = self
            .client
            .get_job_status()
            .with_job_ids(job_ids.unwrap_or_default());
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(PyJobStatusResponse::from(result))
            },
        )
    }

    /// Returns:
    ///     The requested resource
    #[pyo3(signature = (*, queue = None, jobset = None, external_job_uri = None))]
    pub fn get_job_status_using_external_job_uri(
        &self,
        py: Python,
        queue: Option<String>,
        jobset: Option<String>,
        external_job_uri: Option<String>,
    ) -> PyArmadaResult<PyJobStatusResponse> {
        let request = self
            .client
            .get_job_status_using_external_job_uri()
            .with_queue(queue)
            .with_jobset(jobset)
            .with_external_job_uri(external_job_uri);
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(PyJobStatusResponse::from(result))
    }

    /// Like `get_job_status_using_external_job_uri`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    #[pyo3(signature = (*, queue = None, jobset = None, external_job_uri = None))]
    pub fn get_job_status_using_external_job_uri_async<'py>(
        &self,
        py: Python<'py>,
        queue: Option<String>,
        jobset: Option<String>,
        external_job_uri: Option<String>,
    ) -> ::pyo3::PyResult<
        crate::codegen::py_future::PyFuture<'py, PyJobStatusResponse>,
    > {
        let request = self
            .client
            .get_job_status_using_external_job_uri()
            .with_queue(queue)
            .with_jobset(jobset)
            .with_external_job_uri(external_job_uri);
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(PyJobStatusResponse::from(result))
            },
        )
    }

    /// Returns:
    ///     The requested resource
    #[pyo3(
        signature = (*, job_ids = None, expand_job_spec = None, expand_job_run = None)
    )]
    pub fn get_job_details(
        &self,
        py: Python,
        job_ids: Option<Vec<String>>,
        expand_job_spec: Option<bool>,
        expand_job_run: Option<bool>,
    ) -> PyArmadaResult<PyJobDetailsResponse> {
        let request = self
            .client
            .get_job_details()
            .with_job_ids(job_ids.unwrap_or_default())
            .with_expand_job_spec(expand_job_spec)
            .with_expand_job_run(expand_job_run);
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(PyJobDetailsResponse::from(result))
    }

    /// Like `get_job_details`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    #[pyo3(
        signature = (*, job_ids = None, expand_job_spec = None, expand_job_run = None)
    )]
    pub fn get_job_details_async<'py>(
        &self,
        py: Python<'py>,
        job_ids: Option<Vec<String>>,
        expand_job_spec: Option<bool>,
        expand_job_run: Option<bool>,
    ) -> ::pyo3::PyResult<
        crate::codegen::py_future::PyFuture<'py, PyJobDetailsResponse>,
    > {
        let request = self
            .client
            .get_job_details()
            .with_job_ids(job_ids.unwrap_or_default())
            .with_expand_job_spec(expand_job_spec)
            .with_expand_job_run(expand_job_run);
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(PyJobDetailsResponse::from(result))
            },
        )
    }

    /// Returns:
    ///     The requested resource
    #[pyo3(signature = (*, job_ids = None))]
    pub fn get_job_errors(
        &self,
        py: Python,
        job_ids: Option<Vec<String>>,
    ) -> PyArmadaResult<PyJobErrorsResponse> {
        let request = self
            .client
            .get_job_errors()
            .with_job_ids(job_ids.unwrap_or_default());
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(PyJobErrorsResponse::from(result))
    }

    /// Like `get_job_errors`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    #[pyo3(signature = (*, job_ids = None))]
    pub fn get_job_errors_async<'py>(
        &self,
        py: Python<'py>,
        job_ids: Option<Vec<String>>,
    ) -> ::pyo3::PyResult<
        crate::codegen::py_future::PyFuture<'py, PyJobErrorsResponse>,
    > {
        let request = self
            .client
            .get_job_errors()
            .with_job_ids(job_ids.unwrap_or_default());
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(PyJobErrorsResponse::from(result))
            },
        )
    }

    /// Returns:
    ///     The requested resource
    #[pyo3(signature = (*, run_ids = None))]
    pub fn get_job_run_details(
        &self,
        py: Python,
        run_ids: Option<Vec<String>>,
    ) -> PyArmadaResult<PyJobRunDetailsResponse> {
        let request = self
            .client
            .get_job_run_details()
            .with_run_ids(run_ids.unwrap_or_default());
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(PyJobRunDetailsResponse::from(result))
    }

    /// Like `get_job_run_details`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    #[pyo3(signature = (*, run_ids = None))]
    pub fn get_job_run_details_async<'py>(
        &self,
        py: Python<'py>,
        run_ids: Option<Vec<String>>,
    ) -> ::pyo3::PyResult<
        crate::codegen::py_future::PyFuture<'py, PyJobRunDetailsResponse>,
    > {
        let request = self
            .client
            .get_job_run_details()
            .with_run_ids(run_ids.unwrap_or_default());
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(PyJobRunDetailsResponse::from(result))
            },
        )
    }

    /// Returns:
    ///     The requested resource
    pub fn get_active_queues(
        &self,
        py: Python,
    ) -> PyArmadaResult<PyGetActiveQueuesResponse> {
        let request = self.client.get_active_queues();
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(PyGetActiveQueuesResponse::from(result))
    }

    /// Like `get_active_queues`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    pub fn get_active_queues_async<'py>(
        &self,
        py: Python<'py>,
    ) -> ::pyo3::PyResult<
        crate::codegen::py_future::PyFuture<'py, PyGetActiveQueuesResponse>,
    > {
        let request = self.client.get_active_queues();
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(PyGetActiveQueuesResponse::from(result))
            },
        )
    }
}

/// The requests of the `QueueService` service.
#[pyclass(name = "QueueService", module = "armada_client._core.models")]
pub struct PyQueueService {
    pub(crate) client: armada_client::QueueService,
}

#[pymethods]
impl PyQueueService {
    /// Args:
    ///     resource_limits: These are ignored and should be removed
    ///     resource_limits_by_priority_class_name: Map from priority class name to resource limit overrides
    ///                                             for this queue and priority class. If provided for a
    ///                                             priority class, global limits for that priority class do
    ///                                             not apply to this queue.
    ///     cordoned: Determines whether scheduling is enabled for this queue.
    ///     labels_deprecated: A list of Kubernetes-like key-value labels, e.g. armadaproject.io/
    ///                        priority=critical
    ///     retry_policies: retry_policies are the names of the retry policies attached to this queue, in
    ///                     precedence order. The scheduler evaluates the first policy in the list.
    #[pyo3(
        signature = (
            *,
            name = None,
            priority_factor = None,
            user_owners = None,
            group_owners = None,
            resource_limits = None,
            resource_limits_by_priority_class_name = None,
            permissions = None,
            cordoned = None,
            labels_deprecated = None,
            labels = None,
            retry_policies = None
        )
    )]
    pub fn create_queue(
        &self,
        py: Python,
        name: Option<String>,
        priority_factor: Option<f64>,
        user_owners: Option<Vec<String>>,
        group_owners: Option<Vec<String>>,
        resource_limits: Option<HashMap<String, f64>>,
        resource_limits_by_priority_class_name: ::core::option::Option<
            ::std::collections::HashMap<
                ::std::string::String,
                PyPriorityClassResourceLimits,
            >,
        >,
        permissions: ::core::option::Option<::std::vec::Vec<PyQueuePermissions>>,
        cordoned: Option<bool>,
        labels_deprecated: Option<Vec<String>>,
        labels: Option<HashMap<String, String>>,
        retry_policies: Option<Vec<String>>,
    ) -> PyArmadaResult<()> {
        let request = self
            .client
            .create_queue()
            .with_name(name)
            .with_priority_factor(priority_factor)
            .with_user_owners(user_owners.unwrap_or_default())
            .with_group_owners(group_owners.unwrap_or_default())
            .with_resource_limits(resource_limits.unwrap_or_default())
            .with_resource_limits_by_priority_class_name(
                resource_limits_by_priority_class_name
                    .unwrap_or_default()
                    .into_iter()
                    .map(|(k, v)| (k, v.0))
                    .collect::<::std::collections::HashMap<_, _>>(),
            )
            .with_permissions(
                permissions
                    .unwrap_or_default()
                    .into_iter()
                    .map(::core::convert::Into::into)
                    .collect::<::std::vec::Vec<_>>(),
            )
            .with_cordoned(cordoned)
            .with_labels_deprecated(labels_deprecated.unwrap_or_default())
            .with_labels(labels.unwrap_or_default())
            .with_retry_policies(retry_policies.unwrap_or_default());
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(result)
    }

    /// Like `create_queue`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    #[pyo3(
        signature = (
            *,
            name = None,
            priority_factor = None,
            user_owners = None,
            group_owners = None,
            resource_limits = None,
            resource_limits_by_priority_class_name = None,
            permissions = None,
            cordoned = None,
            labels_deprecated = None,
            labels = None,
            retry_policies = None
        )
    )]
    pub fn create_queue_async<'py>(
        &self,
        py: Python<'py>,
        name: Option<String>,
        priority_factor: Option<f64>,
        user_owners: Option<Vec<String>>,
        group_owners: Option<Vec<String>>,
        resource_limits: Option<HashMap<String, f64>>,
        resource_limits_by_priority_class_name: ::core::option::Option<
            ::std::collections::HashMap<
                ::std::string::String,
                PyPriorityClassResourceLimits,
            >,
        >,
        permissions: ::core::option::Option<::std::vec::Vec<PyQueuePermissions>>,
        cordoned: Option<bool>,
        labels_deprecated: Option<Vec<String>>,
        labels: Option<HashMap<String, String>>,
        retry_policies: Option<Vec<String>>,
    ) -> ::pyo3::PyResult<
        crate::codegen::py_future::PyFuture<'py, crate::codegen::py_future::NoResult>,
    > {
        let request = self
            .client
            .create_queue()
            .with_name(name)
            .with_priority_factor(priority_factor)
            .with_user_owners(user_owners.unwrap_or_default())
            .with_group_owners(group_owners.unwrap_or_default())
            .with_resource_limits(resource_limits.unwrap_or_default())
            .with_resource_limits_by_priority_class_name(
                resource_limits_by_priority_class_name
                    .unwrap_or_default()
                    .into_iter()
                    .map(|(k, v)| (k, v.0))
                    .collect::<::std::collections::HashMap<_, _>>(),
            )
            .with_permissions(
                permissions
                    .unwrap_or_default()
                    .into_iter()
                    .map(::core::convert::Into::into)
                    .collect::<::std::vec::Vec<_>>(),
            )
            .with_cordoned(cordoned)
            .with_labels_deprecated(labels_deprecated.unwrap_or_default())
            .with_labels(labels.unwrap_or_default())
            .with_retry_policies(retry_policies.unwrap_or_default());
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(crate::codegen::py_future::NoResult)
            },
        )
    }

    /// Returns:
    ///     The requested resource
    #[pyo3(signature = (*, queues = None))]
    pub fn create_queues(
        &self,
        py: Python,
        queues: ::core::option::Option<::std::vec::Vec<PyQueue>>,
    ) -> PyArmadaResult<PyBatchQueueCreateResponse> {
        let request = self
            .client
            .create_queues()
            .with_queues(
                queues
                    .unwrap_or_default()
                    .into_iter()
                    .map(::core::convert::Into::into)
                    .collect::<::std::vec::Vec<_>>(),
            );
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(PyBatchQueueCreateResponse::from(result))
    }

    /// Like `create_queues`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    #[pyo3(signature = (*, queues = None))]
    pub fn create_queues_async<'py>(
        &self,
        py: Python<'py>,
        queues: ::core::option::Option<::std::vec::Vec<PyQueue>>,
    ) -> ::pyo3::PyResult<
        crate::codegen::py_future::PyFuture<'py, PyBatchQueueCreateResponse>,
    > {
        let request = self
            .client
            .create_queues()
            .with_queues(
                queues
                    .unwrap_or_default()
                    .into_iter()
                    .map(::core::convert::Into::into)
                    .collect::<::std::vec::Vec<_>>(),
            );
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(PyBatchQueueCreateResponse::from(result))
            },
        )
    }

    /// Args:
    ///     resource_limits: These are ignored and should be removed
    ///     resource_limits_by_priority_class_name: Map from priority class name to resource limit overrides
    ///                                             for this queue and priority class. If provided for a
    ///                                             priority class, global limits for that priority class do
    ///                                             not apply to this queue.
    ///     cordoned: Determines whether scheduling is enabled for this queue.
    ///     labels_deprecated: A list of Kubernetes-like key-value labels, e.g. armadaproject.io/
    ///                        priority=critical
    ///     retry_policies: retry_policies are the names of the retry policies attached to this queue, in
    ///                     precedence order. The scheduler evaluates the first policy in the list.
    #[pyo3(
        signature = (
            *,
            name = None,
            priority_factor = None,
            user_owners = None,
            group_owners = None,
            resource_limits = None,
            resource_limits_by_priority_class_name = None,
            permissions = None,
            cordoned = None,
            labels_deprecated = None,
            labels = None,
            retry_policies = None
        )
    )]
    pub fn update_queue(
        &self,
        py: Python,
        name: Option<String>,
        priority_factor: Option<f64>,
        user_owners: Option<Vec<String>>,
        group_owners: Option<Vec<String>>,
        resource_limits: Option<HashMap<String, f64>>,
        resource_limits_by_priority_class_name: ::core::option::Option<
            ::std::collections::HashMap<
                ::std::string::String,
                PyPriorityClassResourceLimits,
            >,
        >,
        permissions: ::core::option::Option<::std::vec::Vec<PyQueuePermissions>>,
        cordoned: Option<bool>,
        labels_deprecated: Option<Vec<String>>,
        labels: Option<HashMap<String, String>>,
        retry_policies: Option<Vec<String>>,
    ) -> PyArmadaResult<()> {
        let request = self
            .client
            .update_queue()
            .with_name(name)
            .with_priority_factor(priority_factor)
            .with_user_owners(user_owners.unwrap_or_default())
            .with_group_owners(group_owners.unwrap_or_default())
            .with_resource_limits(resource_limits.unwrap_or_default())
            .with_resource_limits_by_priority_class_name(
                resource_limits_by_priority_class_name
                    .unwrap_or_default()
                    .into_iter()
                    .map(|(k, v)| (k, v.0))
                    .collect::<::std::collections::HashMap<_, _>>(),
            )
            .with_permissions(
                permissions
                    .unwrap_or_default()
                    .into_iter()
                    .map(::core::convert::Into::into)
                    .collect::<::std::vec::Vec<_>>(),
            )
            .with_cordoned(cordoned)
            .with_labels_deprecated(labels_deprecated.unwrap_or_default())
            .with_labels(labels.unwrap_or_default())
            .with_retry_policies(retry_policies.unwrap_or_default());
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(result)
    }

    /// Like `update_queue`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    #[pyo3(
        signature = (
            *,
            name = None,
            priority_factor = None,
            user_owners = None,
            group_owners = None,
            resource_limits = None,
            resource_limits_by_priority_class_name = None,
            permissions = None,
            cordoned = None,
            labels_deprecated = None,
            labels = None,
            retry_policies = None
        )
    )]
    pub fn update_queue_async<'py>(
        &self,
        py: Python<'py>,
        name: Option<String>,
        priority_factor: Option<f64>,
        user_owners: Option<Vec<String>>,
        group_owners: Option<Vec<String>>,
        resource_limits: Option<HashMap<String, f64>>,
        resource_limits_by_priority_class_name: ::core::option::Option<
            ::std::collections::HashMap<
                ::std::string::String,
                PyPriorityClassResourceLimits,
            >,
        >,
        permissions: ::core::option::Option<::std::vec::Vec<PyQueuePermissions>>,
        cordoned: Option<bool>,
        labels_deprecated: Option<Vec<String>>,
        labels: Option<HashMap<String, String>>,
        retry_policies: Option<Vec<String>>,
    ) -> ::pyo3::PyResult<
        crate::codegen::py_future::PyFuture<'py, crate::codegen::py_future::NoResult>,
    > {
        let request = self
            .client
            .update_queue()
            .with_name(name)
            .with_priority_factor(priority_factor)
            .with_user_owners(user_owners.unwrap_or_default())
            .with_group_owners(group_owners.unwrap_or_default())
            .with_resource_limits(resource_limits.unwrap_or_default())
            .with_resource_limits_by_priority_class_name(
                resource_limits_by_priority_class_name
                    .unwrap_or_default()
                    .into_iter()
                    .map(|(k, v)| (k, v.0))
                    .collect::<::std::collections::HashMap<_, _>>(),
            )
            .with_permissions(
                permissions
                    .unwrap_or_default()
                    .into_iter()
                    .map(::core::convert::Into::into)
                    .collect::<::std::vec::Vec<_>>(),
            )
            .with_cordoned(cordoned)
            .with_labels_deprecated(labels_deprecated.unwrap_or_default())
            .with_labels(labels.unwrap_or_default())
            .with_retry_policies(retry_policies.unwrap_or_default());
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(crate::codegen::py_future::NoResult)
            },
        )
    }

    /// Returns:
    ///     The requested resource
    #[pyo3(signature = (*, queues = None))]
    pub fn update_queues(
        &self,
        py: Python,
        queues: ::core::option::Option<::std::vec::Vec<PyQueue>>,
    ) -> PyArmadaResult<PyBatchQueueUpdateResponse> {
        let request = self
            .client
            .update_queues()
            .with_queues(
                queues
                    .unwrap_or_default()
                    .into_iter()
                    .map(::core::convert::Into::into)
                    .collect::<::std::vec::Vec<_>>(),
            );
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(PyBatchQueueUpdateResponse::from(result))
    }

    /// Like `update_queues`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    #[pyo3(signature = (*, queues = None))]
    pub fn update_queues_async<'py>(
        &self,
        py: Python<'py>,
        queues: ::core::option::Option<::std::vec::Vec<PyQueue>>,
    ) -> ::pyo3::PyResult<
        crate::codegen::py_future::PyFuture<'py, PyBatchQueueUpdateResponse>,
    > {
        let request = self
            .client
            .update_queues()
            .with_queues(
                queues
                    .unwrap_or_default()
                    .into_iter()
                    .map(::core::convert::Into::into)
                    .collect::<::std::vec::Vec<_>>(),
            );
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(PyBatchQueueUpdateResponse::from(result))
            },
        )
    }

    #[pyo3(signature = (*, name = None))]
    pub fn delete_queue(&self, py: Python, name: Option<String>) -> PyArmadaResult<()> {
        let request = self.client.delete_queue().with_name(name);
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(result)
    }

    /// Like `delete_queue`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    #[pyo3(signature = (*, name = None))]
    pub fn delete_queue_async<'py>(
        &self,
        py: Python<'py>,
        name: Option<String>,
    ) -> ::pyo3::PyResult<
        crate::codegen::py_future::PyFuture<'py, crate::codegen::py_future::NoResult>,
    > {
        let request = self.client.delete_queue().with_name(name);
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(crate::codegen::py_future::NoResult)
            },
        )
    }

    /// Returns:
    ///     swagger:model
    #[pyo3(signature = (*, name = None))]
    pub fn get_queue(
        &self,
        py: Python,
        name: Option<String>,
    ) -> PyArmadaResult<PyQueue> {
        let request = self.client.get_queue().with_name(name);
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(PyQueue::from(result))
    }

    /// Like `get_queue`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    #[pyo3(signature = (*, name = None))]
    pub fn get_queue_async<'py>(
        &self,
        py: Python<'py>,
        name: Option<String>,
    ) -> ::pyo3::PyResult<crate::codegen::py_future::PyFuture<'py, PyQueue>> {
        let request = self.client.get_queue().with_name(name);
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(PyQueue::from(result))
            },
        )
    }

    /// Returns:
    ///     The requested resource
    #[pyo3(signature = (*, num = None))]
    pub fn get_queues(
        &self,
        num: Option<u32>,
    ) -> ::pyo3::PyResult<crate::codegen::py_stream::PyStream<PyStreamingQueueMessage>> {
        let request = self.client.get_queues().with_num(num);
        let messages = ::futures::StreamExt::map(
            request.into_stream(),
            |message| {
                message
                    .map(PyStreamingQueueMessage::from)
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))
            },
        );
        Ok(crate::codegen::py_stream::PyStream::new(messages))
    }

    /// Like `get_queues`, but returns an async iterator. Read it in a running event loop.
    #[pyo3(signature = (*, num = None))]
    pub fn get_queues_async(
        &self,
        num: Option<u32>,
    ) -> ::pyo3::PyResult<
        crate::codegen::py_stream::PyAsyncStream<PyStreamingQueueMessage>,
    > {
        let request = self.client.get_queues().with_num(num);
        let messages = ::futures::StreamExt::map(
            request.into_stream(),
            |message| {
                message
                    .map(PyStreamingQueueMessage::from)
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))
            },
        );
        Ok(
            crate::codegen::py_stream::PyAsyncStream(
                crate::codegen::py_stream::PyStream::new(messages),
            ),
        )
    }

    #[pyo3(signature = (*, name = None))]
    pub fn cordon_queue(&self, py: Python, name: Option<String>) -> PyArmadaResult<()> {
        let request = self.client.cordon_queue().with_name(name);
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(result)
    }

    /// Like `cordon_queue`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    #[pyo3(signature = (*, name = None))]
    pub fn cordon_queue_async<'py>(
        &self,
        py: Python<'py>,
        name: Option<String>,
    ) -> ::pyo3::PyResult<
        crate::codegen::py_future::PyFuture<'py, crate::codegen::py_future::NoResult>,
    > {
        let request = self.client.cordon_queue().with_name(name);
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(crate::codegen::py_future::NoResult)
            },
        )
    }

    #[pyo3(signature = (*, name = None))]
    pub fn uncordon_queue(
        &self,
        py: Python,
        name: Option<String>,
    ) -> PyArmadaResult<()> {
        let request = self.client.uncordon_queue().with_name(name);
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(result)
    }

    /// Like `uncordon_queue`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    #[pyo3(signature = (*, name = None))]
    pub fn uncordon_queue_async<'py>(
        &self,
        py: Python<'py>,
        name: Option<String>,
    ) -> ::pyo3::PyResult<
        crate::codegen::py_future::PyFuture<'py, crate::codegen::py_future::NoResult>,
    > {
        let request = self.client.uncordon_queue().with_name(name);
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(crate::codegen::py_future::NoResult)
            },
        )
    }

    /// Args:
    ///     pools: If empty, jobs on all pools will be preempted
    #[pyo3(signature = (*, name = None, priority_classes = None, pools = None))]
    pub fn preempt_on_queue(
        &self,
        py: Python,
        name: Option<String>,
        priority_classes: Option<Vec<String>>,
        pools: Option<Vec<String>>,
    ) -> PyArmadaResult<()> {
        let request = self
            .client
            .preempt_on_queue()
            .with_name(name)
            .with_priority_classes(priority_classes.unwrap_or_default())
            .with_pools(pools.unwrap_or_default());
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(result)
    }

    /// Like `preempt_on_queue`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    #[pyo3(signature = (*, name = None, priority_classes = None, pools = None))]
    pub fn preempt_on_queue_async<'py>(
        &self,
        py: Python<'py>,
        name: Option<String>,
        priority_classes: Option<Vec<String>>,
        pools: Option<Vec<String>>,
    ) -> ::pyo3::PyResult<
        crate::codegen::py_future::PyFuture<'py, crate::codegen::py_future::NoResult>,
    > {
        let request = self
            .client
            .preempt_on_queue()
            .with_name(name)
            .with_priority_classes(priority_classes.unwrap_or_default())
            .with_pools(pools.unwrap_or_default());
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(crate::codegen::py_future::NoResult)
            },
        )
    }

    /// Args:
    ///     jobStates: In practice jobs are only cancellable from non-terminal states
    ///     pools: If empty, jobs on all pools will be cancelled
    #[pyo3(
        signature = (
            *,
            name = None,
            priority_classes = None,
            job_states = None,
            pools = None
        )
    )]
    pub fn cancel_on_queue(
        &self,
        py: Python,
        name: Option<String>,
        priority_classes: Option<Vec<String>>,
        job_states: ::core::option::Option<::std::vec::Vec<PyJobState>>,
        pools: Option<Vec<String>>,
    ) -> PyArmadaResult<()> {
        let request = self
            .client
            .cancel_on_queue()
            .with_name(name)
            .with_priority_classes(priority_classes.unwrap_or_default())
            .with_job_states(
                job_states
                    .unwrap_or_default()
                    .into_iter()
                    .map(::core::convert::Into::into)
                    .collect::<::std::vec::Vec<_>>(),
            )
            .with_pools(pools.unwrap_or_default());
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(result)
    }

    /// Like `cancel_on_queue`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    #[pyo3(
        signature = (
            *,
            name = None,
            priority_classes = None,
            job_states = None,
            pools = None
        )
    )]
    pub fn cancel_on_queue_async<'py>(
        &self,
        py: Python<'py>,
        name: Option<String>,
        priority_classes: Option<Vec<String>>,
        job_states: ::core::option::Option<::std::vec::Vec<PyJobState>>,
        pools: Option<Vec<String>>,
    ) -> ::pyo3::PyResult<
        crate::codegen::py_future::PyFuture<'py, crate::codegen::py_future::NoResult>,
    > {
        let request = self
            .client
            .cancel_on_queue()
            .with_name(name)
            .with_priority_classes(priority_classes.unwrap_or_default())
            .with_job_states(
                job_states
                    .unwrap_or_default()
                    .into_iter()
                    .map(::core::convert::Into::into)
                    .collect::<::std::vec::Vec<_>>(),
            )
            .with_pools(pools.unwrap_or_default());
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(crate::codegen::py_future::NoResult)
            },
        )
    }
}

/// The requests of the `RetryPolicyService` service.
#[pyclass(name = "RetryPolicyService", module = "armada_client._core.models")]
pub struct PyRetryPolicyService {
    pub(crate) client: armada_client::RetryPolicyService,
}

#[pymethods]
impl PyRetryPolicyService {
    /// Args:
    ///     retry_limit: retry_limit is the maximum number of retries after the initial failure. A
    ///                  retry_limit of 0 means the policy never retries.
    #[pyo3(
        signature = (
            *,
            name = None,
            retry_limit = None,
            default_action = None,
            rules = None
        )
    )]
    pub fn create_retry_policy(
        &self,
        py: Python,
        name: Option<String>,
        retry_limit: Option<u32>,
        default_action: ::core::option::Option<PyRetryAction>,
        rules: ::core::option::Option<::std::vec::Vec<PyRetryRule>>,
    ) -> PyArmadaResult<()> {
        let request = self
            .client
            .create_retry_policy()
            .with_name(name)
            .with_retry_limit(retry_limit)
            .with_default_action(default_action.map(::core::convert::Into::into))
            .with_rules(
                rules
                    .unwrap_or_default()
                    .into_iter()
                    .map(::core::convert::Into::into)
                    .collect::<::std::vec::Vec<_>>(),
            );
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(result)
    }

    /// Like `create_retry_policy`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    #[pyo3(
        signature = (
            *,
            name = None,
            retry_limit = None,
            default_action = None,
            rules = None
        )
    )]
    pub fn create_retry_policy_async<'py>(
        &self,
        py: Python<'py>,
        name: Option<String>,
        retry_limit: Option<u32>,
        default_action: ::core::option::Option<PyRetryAction>,
        rules: ::core::option::Option<::std::vec::Vec<PyRetryRule>>,
    ) -> ::pyo3::PyResult<
        crate::codegen::py_future::PyFuture<'py, crate::codegen::py_future::NoResult>,
    > {
        let request = self
            .client
            .create_retry_policy()
            .with_name(name)
            .with_retry_limit(retry_limit)
            .with_default_action(default_action.map(::core::convert::Into::into))
            .with_rules(
                rules
                    .unwrap_or_default()
                    .into_iter()
                    .map(::core::convert::Into::into)
                    .collect::<::std::vec::Vec<_>>(),
            );
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(crate::codegen::py_future::NoResult)
            },
        )
    }

    /// Args:
    ///     retry_limit: retry_limit is the maximum number of retries after the initial failure. A
    ///                  retry_limit of 0 means the policy never retries.
    #[pyo3(
        signature = (name, *, retry_limit = None, default_action = None, rules = None)
    )]
    pub fn update_retry_policy(
        &self,
        py: Python,
        name: String,
        retry_limit: Option<u32>,
        default_action: ::core::option::Option<PyRetryAction>,
        rules: ::core::option::Option<::std::vec::Vec<PyRetryRule>>,
    ) -> PyArmadaResult<()> {
        let request = self
            .client
            .update_retry_policy(name)
            .with_retry_limit(retry_limit)
            .with_default_action(default_action.map(::core::convert::Into::into))
            .with_rules(
                rules
                    .unwrap_or_default()
                    .into_iter()
                    .map(::core::convert::Into::into)
                    .collect::<::std::vec::Vec<_>>(),
            );
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(result)
    }

    /// Like `update_retry_policy`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    #[pyo3(
        signature = (name, *, retry_limit = None, default_action = None, rules = None)
    )]
    pub fn update_retry_policy_async<'py>(
        &self,
        py: Python<'py>,
        name: String,
        retry_limit: Option<u32>,
        default_action: ::core::option::Option<PyRetryAction>,
        rules: ::core::option::Option<::std::vec::Vec<PyRetryRule>>,
    ) -> ::pyo3::PyResult<
        crate::codegen::py_future::PyFuture<'py, crate::codegen::py_future::NoResult>,
    > {
        let request = self
            .client
            .update_retry_policy(name)
            .with_retry_limit(retry_limit)
            .with_default_action(default_action.map(::core::convert::Into::into))
            .with_rules(
                rules
                    .unwrap_or_default()
                    .into_iter()
                    .map(::core::convert::Into::into)
                    .collect::<::std::vec::Vec<_>>(),
            );
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(crate::codegen::py_future::NoResult)
            },
        )
    }

    #[pyo3(signature = (name))]
    pub fn delete_retry_policy(&self, py: Python, name: String) -> PyArmadaResult<()> {
        let request = self.client.delete_retry_policy(name);
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(result)
    }

    /// Like `delete_retry_policy`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    #[pyo3(signature = (name))]
    pub fn delete_retry_policy_async<'py>(
        &self,
        py: Python<'py>,
        name: String,
    ) -> ::pyo3::PyResult<
        crate::codegen::py_future::PyFuture<'py, crate::codegen::py_future::NoResult>,
    > {
        let request = self.client.delete_retry_policy(name);
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(crate::codegen::py_future::NoResult)
            },
        )
    }

    /// Returns:
    ///     RetryPolicy defines rules that determine whether failed jobs should be retried. Operators
    ///     create
    ///     policies and assign them to queues by name.
    #[pyo3(signature = (name))]
    pub fn get_retry_policy(
        &self,
        py: Python,
        name: String,
    ) -> PyArmadaResult<PyRetryPolicy> {
        let request = self.client.get_retry_policy(name);
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(PyRetryPolicy::from(result))
    }

    /// Like `get_retry_policy`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    #[pyo3(signature = (name))]
    pub fn get_retry_policy_async<'py>(
        &self,
        py: Python<'py>,
        name: String,
    ) -> ::pyo3::PyResult<crate::codegen::py_future::PyFuture<'py, PyRetryPolicy>> {
        let request = self.client.get_retry_policy(name);
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(PyRetryPolicy::from(result))
            },
        )
    }

    /// Returns:
    ///     The requested resource
    pub fn get_retry_policies(&self, py: Python) -> PyArmadaResult<PyRetryPolicyList> {
        let request = self.client.get_retry_policies();
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(PyRetryPolicyList::from(result))
    }

    /// Like `get_retry_policies`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    pub fn get_retry_policies_async<'py>(
        &self,
        py: Python<'py>,
    ) -> ::pyo3::PyResult<crate::codegen::py_future::PyFuture<'py, PyRetryPolicyList>> {
        let request = self.client.get_retry_policies();
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(PyRetryPolicyList::from(result))
            },
        )
    }
}

/// The requests of the `Submit` service.
#[pyclass(name = "SubmitService", module = "armada_client._core.models")]
pub struct PySubmitService {
    pub(crate) client: armada_client::SubmitService,
}

#[pymethods]
impl PySubmitService {
    /// Returns:
    ///     swagger:model
    #[pyo3(signature = (*, queue = None, job_set_id = None, job_request_items = None))]
    pub fn submit_jobs(
        &self,
        py: Python,
        queue: Option<String>,
        job_set_id: Option<String>,
        job_request_items: ::core::option::Option<
            ::std::vec::Vec<PyJobSubmitRequestItem>,
        >,
    ) -> PyArmadaResult<PyJobSubmitResponse> {
        let request = self
            .client
            .submit_jobs()
            .with_queue(queue)
            .with_job_set_id(job_set_id)
            .with_job_request_items(
                job_request_items
                    .unwrap_or_default()
                    .into_iter()
                    .map(::core::convert::Into::into)
                    .collect::<::std::vec::Vec<_>>(),
            );
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(PyJobSubmitResponse::from(result))
    }

    /// Like `submit_jobs`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    #[pyo3(signature = (*, queue = None, job_set_id = None, job_request_items = None))]
    pub fn submit_jobs_async<'py>(
        &self,
        py: Python<'py>,
        queue: Option<String>,
        job_set_id: Option<String>,
        job_request_items: ::core::option::Option<
            ::std::vec::Vec<PyJobSubmitRequestItem>,
        >,
    ) -> ::pyo3::PyResult<
        crate::codegen::py_future::PyFuture<'py, PyJobSubmitResponse>,
    > {
        let request = self
            .client
            .submit_jobs()
            .with_queue(queue)
            .with_job_set_id(job_set_id)
            .with_job_request_items(
                job_request_items
                    .unwrap_or_default()
                    .into_iter()
                    .map(::core::convert::Into::into)
                    .collect::<::std::vec::Vec<_>>(),
            );
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(PyJobSubmitResponse::from(result))
            },
        )
    }

    /// Returns:
    ///     swagger:model
    #[pyo3(
        signature = (
            *,
            job_id = None,
            job_set_id = None,
            queue = None,
            job_ids = None,
            reason = None
        )
    )]
    pub fn cancel_jobs(
        &self,
        py: Python,
        job_id: Option<String>,
        job_set_id: Option<String>,
        queue: Option<String>,
        job_ids: Option<Vec<String>>,
        reason: Option<String>,
    ) -> PyArmadaResult<PyCancellationResult> {
        let request = self
            .client
            .cancel_jobs()
            .with_job_id(job_id)
            .with_job_set_id(job_set_id)
            .with_queue(queue)
            .with_job_ids(job_ids.unwrap_or_default())
            .with_reason(reason);
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(PyCancellationResult::from(result))
    }

    /// Like `cancel_jobs`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    #[pyo3(
        signature = (
            *,
            job_id = None,
            job_set_id = None,
            queue = None,
            job_ids = None,
            reason = None
        )
    )]
    pub fn cancel_jobs_async<'py>(
        &self,
        py: Python<'py>,
        job_id: Option<String>,
        job_set_id: Option<String>,
        queue: Option<String>,
        job_ids: Option<Vec<String>>,
        reason: Option<String>,
    ) -> ::pyo3::PyResult<
        crate::codegen::py_future::PyFuture<'py, PyCancellationResult>,
    > {
        let request = self
            .client
            .cancel_jobs()
            .with_job_id(job_id)
            .with_job_set_id(job_set_id)
            .with_queue(queue)
            .with_job_ids(job_ids.unwrap_or_default())
            .with_reason(reason);
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(PyCancellationResult::from(result))
            },
        )
    }

    #[pyo3(
        signature = (*, job_set_id = None, queue = None, filter = None, reason = None)
    )]
    pub fn cancel_job_set(
        &self,
        py: Python,
        job_set_id: Option<String>,
        queue: Option<String>,
        filter: ::core::option::Option<PyJobSetFilter>,
        reason: Option<String>,
    ) -> PyArmadaResult<()> {
        let request = self
            .client
            .cancel_job_set()
            .with_job_set_id(job_set_id)
            .with_queue(queue)
            .with_filter(filter.map(::core::convert::Into::into))
            .with_reason(reason);
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(result)
    }

    /// Like `cancel_job_set`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    #[pyo3(
        signature = (*, job_set_id = None, queue = None, filter = None, reason = None)
    )]
    pub fn cancel_job_set_async<'py>(
        &self,
        py: Python<'py>,
        job_set_id: Option<String>,
        queue: Option<String>,
        filter: ::core::option::Option<PyJobSetFilter>,
        reason: Option<String>,
    ) -> ::pyo3::PyResult<
        crate::codegen::py_future::PyFuture<'py, crate::codegen::py_future::NoResult>,
    > {
        let request = self
            .client
            .cancel_job_set()
            .with_job_set_id(job_set_id)
            .with_queue(queue)
            .with_filter(filter.map(::core::convert::Into::into))
            .with_reason(reason);
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(crate::codegen::py_future::NoResult)
            },
        )
    }

    /// Returns:
    ///     swagger:model
    #[pyo3(
        signature = (
            *,
            job_ids = None,
            job_set_id = None,
            queue = None,
            new_priority = None
        )
    )]
    pub fn reprioritize_jobs(
        &self,
        py: Python,
        job_ids: Option<Vec<String>>,
        job_set_id: Option<String>,
        queue: Option<String>,
        new_priority: Option<f64>,
    ) -> PyArmadaResult<PyJobReprioritizeResponse> {
        let request = self
            .client
            .reprioritize_jobs()
            .with_job_ids(job_ids.unwrap_or_default())
            .with_job_set_id(job_set_id)
            .with_queue(queue)
            .with_new_priority(new_priority);
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(PyJobReprioritizeResponse::from(result))
    }

    /// Like `reprioritize_jobs`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    #[pyo3(
        signature = (
            *,
            job_ids = None,
            job_set_id = None,
            queue = None,
            new_priority = None
        )
    )]
    pub fn reprioritize_jobs_async<'py>(
        &self,
        py: Python<'py>,
        job_ids: Option<Vec<String>>,
        job_set_id: Option<String>,
        queue: Option<String>,
        new_priority: Option<f64>,
    ) -> ::pyo3::PyResult<
        crate::codegen::py_future::PyFuture<'py, PyJobReprioritizeResponse>,
    > {
        let request = self
            .client
            .reprioritize_jobs()
            .with_job_ids(job_ids.unwrap_or_default())
            .with_job_set_id(job_set_id)
            .with_queue(queue)
            .with_new_priority(new_priority);
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(PyJobReprioritizeResponse::from(result))
            },
        )
    }

    /// Returns:
    ///     swagger:model
    #[pyo3(
        signature = (*, queue = None, job_set_id = None, job_ids = None, reason = None)
    )]
    pub fn preempt_jobs(
        &self,
        py: Python,
        queue: Option<String>,
        job_set_id: Option<String>,
        job_ids: Option<Vec<String>>,
        reason: Option<String>,
    ) -> PyArmadaResult<PyPreemptionResult> {
        let request = self
            .client
            .preempt_jobs()
            .with_queue(queue)
            .with_job_set_id(job_set_id)
            .with_job_ids(job_ids.unwrap_or_default())
            .with_reason(reason);
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(PyPreemptionResult::from(result))
    }

    /// Like `preempt_jobs`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    #[pyo3(
        signature = (*, queue = None, job_set_id = None, job_ids = None, reason = None)
    )]
    pub fn preempt_jobs_async<'py>(
        &self,
        py: Python<'py>,
        queue: Option<String>,
        job_set_id: Option<String>,
        job_ids: Option<Vec<String>>,
        reason: Option<String>,
    ) -> ::pyo3::PyResult<crate::codegen::py_future::PyFuture<'py, PyPreemptionResult>> {
        let request = self
            .client
            .preempt_jobs()
            .with_queue(queue)
            .with_job_set_id(job_set_id)
            .with_job_ids(job_ids.unwrap_or_default())
            .with_reason(reason);
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(PyPreemptionResult::from(result))
            },
        )
    }

    /// Args:
    ///     resource_limits: These are ignored and should be removed
    ///     resource_limits_by_priority_class_name: Map from priority class name to resource limit overrides
    ///                                             for this queue and priority class. If provided for a
    ///                                             priority class, global limits for that priority class do
    ///                                             not apply to this queue.
    ///     cordoned: Determines whether scheduling is enabled for this queue.
    ///     labels_deprecated: A list of Kubernetes-like key-value labels, e.g. armadaproject.io/
    ///                        priority=critical
    ///     retry_policies: retry_policies are the names of the retry policies attached to this queue, in
    ///                     precedence order. The scheduler evaluates the first policy in the list.
    #[pyo3(
        signature = (
            *,
            name = None,
            priority_factor = None,
            user_owners = None,
            group_owners = None,
            resource_limits = None,
            resource_limits_by_priority_class_name = None,
            permissions = None,
            cordoned = None,
            labels_deprecated = None,
            labels = None,
            retry_policies = None
        )
    )]
    pub fn create_queue(
        &self,
        py: Python,
        name: Option<String>,
        priority_factor: Option<f64>,
        user_owners: Option<Vec<String>>,
        group_owners: Option<Vec<String>>,
        resource_limits: Option<HashMap<String, f64>>,
        resource_limits_by_priority_class_name: ::core::option::Option<
            ::std::collections::HashMap<
                ::std::string::String,
                PyPriorityClassResourceLimits,
            >,
        >,
        permissions: ::core::option::Option<::std::vec::Vec<PyQueuePermissions>>,
        cordoned: Option<bool>,
        labels_deprecated: Option<Vec<String>>,
        labels: Option<HashMap<String, String>>,
        retry_policies: Option<Vec<String>>,
    ) -> PyArmadaResult<()> {
        let request = self
            .client
            .create_queue()
            .with_name(name)
            .with_priority_factor(priority_factor)
            .with_user_owners(user_owners.unwrap_or_default())
            .with_group_owners(group_owners.unwrap_or_default())
            .with_resource_limits(resource_limits.unwrap_or_default())
            .with_resource_limits_by_priority_class_name(
                resource_limits_by_priority_class_name
                    .unwrap_or_default()
                    .into_iter()
                    .map(|(k, v)| (k, v.0))
                    .collect::<::std::collections::HashMap<_, _>>(),
            )
            .with_permissions(
                permissions
                    .unwrap_or_default()
                    .into_iter()
                    .map(::core::convert::Into::into)
                    .collect::<::std::vec::Vec<_>>(),
            )
            .with_cordoned(cordoned)
            .with_labels_deprecated(labels_deprecated.unwrap_or_default())
            .with_labels(labels.unwrap_or_default())
            .with_retry_policies(retry_policies.unwrap_or_default());
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(result)
    }

    /// Like `create_queue`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    #[pyo3(
        signature = (
            *,
            name = None,
            priority_factor = None,
            user_owners = None,
            group_owners = None,
            resource_limits = None,
            resource_limits_by_priority_class_name = None,
            permissions = None,
            cordoned = None,
            labels_deprecated = None,
            labels = None,
            retry_policies = None
        )
    )]
    pub fn create_queue_async<'py>(
        &self,
        py: Python<'py>,
        name: Option<String>,
        priority_factor: Option<f64>,
        user_owners: Option<Vec<String>>,
        group_owners: Option<Vec<String>>,
        resource_limits: Option<HashMap<String, f64>>,
        resource_limits_by_priority_class_name: ::core::option::Option<
            ::std::collections::HashMap<
                ::std::string::String,
                PyPriorityClassResourceLimits,
            >,
        >,
        permissions: ::core::option::Option<::std::vec::Vec<PyQueuePermissions>>,
        cordoned: Option<bool>,
        labels_deprecated: Option<Vec<String>>,
        labels: Option<HashMap<String, String>>,
        retry_policies: Option<Vec<String>>,
    ) -> ::pyo3::PyResult<
        crate::codegen::py_future::PyFuture<'py, crate::codegen::py_future::NoResult>,
    > {
        let request = self
            .client
            .create_queue()
            .with_name(name)
            .with_priority_factor(priority_factor)
            .with_user_owners(user_owners.unwrap_or_default())
            .with_group_owners(group_owners.unwrap_or_default())
            .with_resource_limits(resource_limits.unwrap_or_default())
            .with_resource_limits_by_priority_class_name(
                resource_limits_by_priority_class_name
                    .unwrap_or_default()
                    .into_iter()
                    .map(|(k, v)| (k, v.0))
                    .collect::<::std::collections::HashMap<_, _>>(),
            )
            .with_permissions(
                permissions
                    .unwrap_or_default()
                    .into_iter()
                    .map(::core::convert::Into::into)
                    .collect::<::std::vec::Vec<_>>(),
            )
            .with_cordoned(cordoned)
            .with_labels_deprecated(labels_deprecated.unwrap_or_default())
            .with_labels(labels.unwrap_or_default())
            .with_retry_policies(retry_policies.unwrap_or_default());
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(crate::codegen::py_future::NoResult)
            },
        )
    }

    /// Returns:
    ///     The requested resource
    #[pyo3(signature = (*, queues = None))]
    pub fn create_queues(
        &self,
        py: Python,
        queues: ::core::option::Option<::std::vec::Vec<PyQueue>>,
    ) -> PyArmadaResult<PyBatchQueueCreateResponse> {
        let request = self
            .client
            .create_queues()
            .with_queues(
                queues
                    .unwrap_or_default()
                    .into_iter()
                    .map(::core::convert::Into::into)
                    .collect::<::std::vec::Vec<_>>(),
            );
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(PyBatchQueueCreateResponse::from(result))
    }

    /// Like `create_queues`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    #[pyo3(signature = (*, queues = None))]
    pub fn create_queues_async<'py>(
        &self,
        py: Python<'py>,
        queues: ::core::option::Option<::std::vec::Vec<PyQueue>>,
    ) -> ::pyo3::PyResult<
        crate::codegen::py_future::PyFuture<'py, PyBatchQueueCreateResponse>,
    > {
        let request = self
            .client
            .create_queues()
            .with_queues(
                queues
                    .unwrap_or_default()
                    .into_iter()
                    .map(::core::convert::Into::into)
                    .collect::<::std::vec::Vec<_>>(),
            );
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(PyBatchQueueCreateResponse::from(result))
            },
        )
    }

    /// Args:
    ///     resource_limits: These are ignored and should be removed
    ///     resource_limits_by_priority_class_name: Map from priority class name to resource limit overrides
    ///                                             for this queue and priority class. If provided for a
    ///                                             priority class, global limits for that priority class do
    ///                                             not apply to this queue.
    ///     cordoned: Determines whether scheduling is enabled for this queue.
    ///     labels_deprecated: A list of Kubernetes-like key-value labels, e.g. armadaproject.io/
    ///                        priority=critical
    ///     retry_policies: retry_policies are the names of the retry policies attached to this queue, in
    ///                     precedence order. The scheduler evaluates the first policy in the list.
    #[pyo3(
        signature = (
            name,
            *,
            priority_factor = None,
            user_owners = None,
            group_owners = None,
            resource_limits = None,
            resource_limits_by_priority_class_name = None,
            permissions = None,
            cordoned = None,
            labels_deprecated = None,
            labels = None,
            retry_policies = None
        )
    )]
    pub fn update_queue(
        &self,
        py: Python,
        name: String,
        priority_factor: Option<f64>,
        user_owners: Option<Vec<String>>,
        group_owners: Option<Vec<String>>,
        resource_limits: Option<HashMap<String, f64>>,
        resource_limits_by_priority_class_name: ::core::option::Option<
            ::std::collections::HashMap<
                ::std::string::String,
                PyPriorityClassResourceLimits,
            >,
        >,
        permissions: ::core::option::Option<::std::vec::Vec<PyQueuePermissions>>,
        cordoned: Option<bool>,
        labels_deprecated: Option<Vec<String>>,
        labels: Option<HashMap<String, String>>,
        retry_policies: Option<Vec<String>>,
    ) -> PyArmadaResult<()> {
        let request = self
            .client
            .update_queue(name)
            .with_priority_factor(priority_factor)
            .with_user_owners(user_owners.unwrap_or_default())
            .with_group_owners(group_owners.unwrap_or_default())
            .with_resource_limits(resource_limits.unwrap_or_default())
            .with_resource_limits_by_priority_class_name(
                resource_limits_by_priority_class_name
                    .unwrap_or_default()
                    .into_iter()
                    .map(|(k, v)| (k, v.0))
                    .collect::<::std::collections::HashMap<_, _>>(),
            )
            .with_permissions(
                permissions
                    .unwrap_or_default()
                    .into_iter()
                    .map(::core::convert::Into::into)
                    .collect::<::std::vec::Vec<_>>(),
            )
            .with_cordoned(cordoned)
            .with_labels_deprecated(labels_deprecated.unwrap_or_default())
            .with_labels(labels.unwrap_or_default())
            .with_retry_policies(retry_policies.unwrap_or_default());
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(result)
    }

    /// Like `update_queue`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    #[pyo3(
        signature = (
            name,
            *,
            priority_factor = None,
            user_owners = None,
            group_owners = None,
            resource_limits = None,
            resource_limits_by_priority_class_name = None,
            permissions = None,
            cordoned = None,
            labels_deprecated = None,
            labels = None,
            retry_policies = None
        )
    )]
    pub fn update_queue_async<'py>(
        &self,
        py: Python<'py>,
        name: String,
        priority_factor: Option<f64>,
        user_owners: Option<Vec<String>>,
        group_owners: Option<Vec<String>>,
        resource_limits: Option<HashMap<String, f64>>,
        resource_limits_by_priority_class_name: ::core::option::Option<
            ::std::collections::HashMap<
                ::std::string::String,
                PyPriorityClassResourceLimits,
            >,
        >,
        permissions: ::core::option::Option<::std::vec::Vec<PyQueuePermissions>>,
        cordoned: Option<bool>,
        labels_deprecated: Option<Vec<String>>,
        labels: Option<HashMap<String, String>>,
        retry_policies: Option<Vec<String>>,
    ) -> ::pyo3::PyResult<
        crate::codegen::py_future::PyFuture<'py, crate::codegen::py_future::NoResult>,
    > {
        let request = self
            .client
            .update_queue(name)
            .with_priority_factor(priority_factor)
            .with_user_owners(user_owners.unwrap_or_default())
            .with_group_owners(group_owners.unwrap_or_default())
            .with_resource_limits(resource_limits.unwrap_or_default())
            .with_resource_limits_by_priority_class_name(
                resource_limits_by_priority_class_name
                    .unwrap_or_default()
                    .into_iter()
                    .map(|(k, v)| (k, v.0))
                    .collect::<::std::collections::HashMap<_, _>>(),
            )
            .with_permissions(
                permissions
                    .unwrap_or_default()
                    .into_iter()
                    .map(::core::convert::Into::into)
                    .collect::<::std::vec::Vec<_>>(),
            )
            .with_cordoned(cordoned)
            .with_labels_deprecated(labels_deprecated.unwrap_or_default())
            .with_labels(labels.unwrap_or_default())
            .with_retry_policies(retry_policies.unwrap_or_default());
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(crate::codegen::py_future::NoResult)
            },
        )
    }

    /// Returns:
    ///     The requested resource
    #[pyo3(signature = (*, queues = None))]
    pub fn update_queues(
        &self,
        py: Python,
        queues: ::core::option::Option<::std::vec::Vec<PyQueue>>,
    ) -> PyArmadaResult<PyBatchQueueUpdateResponse> {
        let request = self
            .client
            .update_queues()
            .with_queues(
                queues
                    .unwrap_or_default()
                    .into_iter()
                    .map(::core::convert::Into::into)
                    .collect::<::std::vec::Vec<_>>(),
            );
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(PyBatchQueueUpdateResponse::from(result))
    }

    /// Like `update_queues`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    #[pyo3(signature = (*, queues = None))]
    pub fn update_queues_async<'py>(
        &self,
        py: Python<'py>,
        queues: ::core::option::Option<::std::vec::Vec<PyQueue>>,
    ) -> ::pyo3::PyResult<
        crate::codegen::py_future::PyFuture<'py, PyBatchQueueUpdateResponse>,
    > {
        let request = self
            .client
            .update_queues()
            .with_queues(
                queues
                    .unwrap_or_default()
                    .into_iter()
                    .map(::core::convert::Into::into)
                    .collect::<::std::vec::Vec<_>>(),
            );
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(PyBatchQueueUpdateResponse::from(result))
            },
        )
    }

    #[pyo3(signature = (name))]
    pub fn delete_queue(&self, py: Python, name: String) -> PyArmadaResult<()> {
        let request = self.client.delete_queue(name);
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(result)
    }

    /// Like `delete_queue`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    #[pyo3(signature = (name))]
    pub fn delete_queue_async<'py>(
        &self,
        py: Python<'py>,
        name: String,
    ) -> ::pyo3::PyResult<
        crate::codegen::py_future::PyFuture<'py, crate::codegen::py_future::NoResult>,
    > {
        let request = self.client.delete_queue(name);
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(crate::codegen::py_future::NoResult)
            },
        )
    }

    /// Returns:
    ///     swagger:model
    #[pyo3(signature = (name))]
    pub fn get_queue(&self, py: Python, name: String) -> PyArmadaResult<PyQueue> {
        let request = self.client.get_queue(name);
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(PyQueue::from(result))
    }

    /// Like `get_queue`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    #[pyo3(signature = (name))]
    pub fn get_queue_async<'py>(
        &self,
        py: Python<'py>,
        name: String,
    ) -> ::pyo3::PyResult<crate::codegen::py_future::PyFuture<'py, PyQueue>> {
        let request = self.client.get_queue(name);
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(PyQueue::from(result))
            },
        )
    }

    /// Returns:
    ///     The requested resource
    #[pyo3(signature = (num))]
    pub fn get_queues(
        &self,
        num: u32,
    ) -> ::pyo3::PyResult<crate::codegen::py_stream::PyStream<PyStreamingQueueMessage>> {
        let request = self.client.get_queues(num);
        let messages = ::futures::StreamExt::map(
            request.into_stream(),
            |message| {
                message
                    .map(PyStreamingQueueMessage::from)
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))
            },
        );
        Ok(crate::codegen::py_stream::PyStream::new(messages))
    }

    /// Like `get_queues`, but returns an async iterator. Read it in a running event loop.
    #[pyo3(signature = (num))]
    pub fn get_queues_async(
        &self,
        num: u32,
    ) -> ::pyo3::PyResult<
        crate::codegen::py_stream::PyAsyncStream<PyStreamingQueueMessage>,
    > {
        let request = self.client.get_queues(num);
        let messages = ::futures::StreamExt::map(
            request.into_stream(),
            |message| {
                message
                    .map(PyStreamingQueueMessage::from)
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))
            },
        );
        Ok(
            crate::codegen::py_stream::PyAsyncStream(
                crate::codegen::py_stream::PyStream::new(messages),
            ),
        )
    }

    /// Returns:
    ///     The requested resource
    pub fn health(&self, py: Python) -> PyArmadaResult<PyHealthCheckResponse> {
        let request = self.client.health();
        #[allow(clippy::let_unit_value)]
        let result = crate::codegen::runtime::block_on(py, request.into_future())??;
        Ok(PyHealthCheckResponse::from(result))
    }

    /// Like `health`, but returns an `asyncio.Future` of the result. Call it in a running event loop.
    pub fn health_async<'py>(
        &self,
        py: Python<'py>,
    ) -> ::pyo3::PyResult<
        crate::codegen::py_future::PyFuture<'py, PyHealthCheckResponse>,
    > {
        let request = self.client.health();
        crate::codegen::py_future::PyFuture::new(
            py,
            async move {
                #[allow(clippy::let_unit_value, unused_variables)]
                let result = request
                    .into_future()
                    .await
                    .map_err(|e| ::pyo3::PyErr::from(PyArmadaError::from(e)))?;
                Ok(PyHealthCheckResponse::from(result))
            },
        )
    }
}

/// A token provider made in Rust, for `token_provider=`. The binding crate makes one
/// from any `olai_http::RequestSigner`, such as a bearer provider in a
/// `BearerProviderSigner`.
#[pyclass(name = "TokenProvider", frozen, module = "armada_client._core")]
pub struct RustTokenProvider {
    pub(crate) signer: ::std::sync::Arc<dyn ::olai_http::RequestSigner>,
}

impl RustTokenProvider {
    pub fn new(signer: ::std::sync::Arc<dyn ::olai_http::RequestSigner>) -> Self {
        Self { signer }
    }
}

/// The bearer tokens of a `token_provider` callable: the token, or a
/// `(token, expires_at)` pair with the expiry in seconds since the epoch, kept until a
/// minute before it. The callable runs on a blocking thread, one call at a time: it may
/// block, and call the blocking methods of this module.
pub struct PyTokenProvider {
    provider: ::std::sync::Arc<::pyo3::Py<::pyo3::PyAny>>,
    kept: ::futures::lock::Mutex<Option<(String, ::std::time::Instant)>>,
}

impl PyTokenProvider {
    fn new(provider: ::pyo3::Py<::pyo3::PyAny>) -> Self {
        Self {
            provider: ::std::sync::Arc::new(provider),
            kept: ::futures::lock::Mutex::new(None),
        }
    }

    /// Ask the callable: the token, and its expiry when it gives one.
    fn ask(provider: &::pyo3::Py<::pyo3::PyAny>) -> PyResult<(String, Option<f64>)> {
        ::pyo3::Python::attach(|py| {
            let value = provider.bind(py).call0()?;
            if let Ok(token) = value.extract::<String>() {
                return Ok((token, None));
            }
            let (token, expires_at) = value
                .extract::<(String, f64)>()
                .map_err(|_| {
                    ::pyo3::exceptions::PyTypeError::new_err(
                        "token_provider must return the token, or a (token, \
                                 expires_at) pair with the expiry in seconds since the epoch",
                    )
                })?;
            Ok((token, Some(expires_at)))
        })
    }

    /// The token: the kept one, else the callable's.
    async fn token(&self) -> ::olai_http::Result<String> {
        let failed = |source: Box<dyn ::std::error::Error + Send + Sync>| {
            ::olai_http::Error::Generic {
                source,
            }
        };
        let mut kept = self.kept.lock().await;
        if let Some((token, until)) = kept.as_ref()
            && ::std::time::Instant::now() < *until
        {
            return Ok(token.clone());
        }
        let provider = self.provider.clone();
        let (token, expires_at) = ::tokio::task::spawn_blocking(move || Self::ask(
                &provider,
            ))
            .await
            .map_err(|e| failed(Box::new(e)))?
            .map_err(|e| failed(Box::new(e)))?;
        if let Some(expires_at) = expires_at {
            let now = ::std::time::SystemTime::now()
                .duration_since(::std::time::UNIX_EPOCH)
                .map_or(0.0, |d| d.as_secs_f64());
            let left = expires_at - now - 60.0;
            let left = if left.is_finite() { left.clamp(0.0, 1e9) } else { 0.0 };
            let until = ::std::time::Instant::now()
                + ::std::time::Duration::from_secs_f64(left);
            *kept = Some((token.clone(), until));
        }
        Ok(token)
    }
}

impl ::std::fmt::Debug for PyTokenProvider {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.debug_struct("PyTokenProvider").finish_non_exhaustive()
    }
}

impl ::olai_http::RequestSigner for PyTokenProvider {
    fn sign<'a>(
        &'a self,
        request: ::olai_http::reqwest::RequestBuilder,
    ) -> ::futures::future::BoxFuture<
        'a,
        ::olai_http::Result<::olai_http::reqwest::RequestBuilder>,
    > {
        Box::pin(async move { Ok(request.bearer_auth(self.token().await?)) })
    }
}

/// The extension module, as Python imports it.
pub const CORE_MODULE: &str = "armada_client._core";
/// The submodules of the extension module.
const SUBMODULES: &[&str] = &[
    "core",
    "intstr",
    "meta",
    "models",
    "networking",
    "resource",
    "auth",
];
/// The extension module `armada_client._core`.
#[::pyo3::pymodule]
#[pyo3(name = "_core", module = "armada_client")]
pub mod extension_module {
    use ::pyo3::prelude::*;

    /// The version of the bindings crate.
    #[pymodule_export]
    #[allow(non_upper_case_globals)]
    const __version__: &str = env!("CARGO_PKG_VERSION");
    #[pymodule_export]
    use super::PyArmadaClient;

    #[pymodule_export]
    use super::RustTokenProvider;

    #[pymodule_export]
    use crate::codegen::py_stream::MessageStream;

    #[pymodule_export]
    use crate::codegen::error::{
        ApiError, BadRequestError, UnauthenticatedError, PermissionDeniedError,
        NotFoundError, ConflictError, RateLimitError, ServerError,
    };

    /// The classes of the `core` API.
    #[pymodule]
    pub mod core {
        #[pymodule_export]
        use super::super::{
            PyAWSElasticBlockStoreVolumeSource, PyAffinity, PyAppArmorProfile,
            PyAzureDiskVolumeSource, PyAzureFileVolumeSource, PyCSIVolumeSource,
            PyCapabilities, PyCephFSVolumeSource, PyCinderVolumeSource, PyClientIPConfig,
            PyClusterTrustBundleProjection, PyConfigMapEnvSource, PyConfigMapKeySelector,
            PyConfigMapProjection, PyConfigMapVolumeSource, PyContainer, PyContainerPort,
            PyContainerResizePolicy, PyContainerRestartRule,
            PyContainerRestartRuleOnExitCodes, PyDownwardAPIProjection,
            PyDownwardAPIVolumeFile, PyDownwardAPIVolumeSource, PyEmptyDirVolumeSource,
            PyEnvFromSource, PyEnvVar, PyEnvVarSource, PyEphemeralContainer,
            PyEphemeralContainerCommon, PyEphemeralVolumeSource, PyExecAction,
            PyFCVolumeSource, PyFileKeySelector, PyFlexVolumeSource,
            PyFlockerVolumeSource, PyGCEPersistentDiskVolumeSource, PyGRPCAction,
            PyGitRepoVolumeSource, PyGlusterfsVolumeSource, PyHTTPGetAction,
            PyHTTPHeader, PyHostAlias, PyHostPathVolumeSource, PyISCSIVolumeSource,
            PyImageVolumeSource, PyKeyToPath, PyLifecycle, PyLifecycleHandler,
            PyLoadBalancerIngress, PyLoadBalancerStatus, PyLocalObjectReference,
            PyNFSVolumeSource, PyNodeAffinity, PyNodeSelector, PyNodeSelectorRequirement,
            PyNodeSelectorTerm, PyObjectFieldSelector, PyPersistentVolumeClaimSpec,
            PyPersistentVolumeClaimTemplate, PyPersistentVolumeClaimVolumeSource,
            PyPhotonPersistentDiskVolumeSource, PyPodAffinity, PyPodAffinityTerm,
            PyPodAntiAffinity, PyPodCertificateProjection, PyPodDNSConfig,
            PyPodDNSConfigOption, PyPodOS, PyPodReadinessGate, PyPodResourceClaim,
            PyPodSchedulingGate, PyPodSchedulingGroup, PyPodSecurityContext, PyPodSpec,
            PyPortStatus, PyPortworxVolumeSource, PyPreferredSchedulingTerm, PyProbe,
            PyProbeHandler, PyProjectedVolumeSource, PyQuobyteVolumeSource,
            PyRBDVolumeSource, PyResourceClaim, PyResourceFieldSelector,
            PyResourceRequirements, PySELinuxOptions, PyScaleIOVolumeSource,
            PySeccompProfile, PySecretEnvSource, PySecretKeySelector, PySecretProjection,
            PySecretVolumeSource, PySecurityContext, PyService,
            PyServiceAccountTokenProjection, PyServicePort, PyServiceSpec,
            PyServiceStatus, PySessionAffinityConfig, PySleepAction,
            PyStorageOSVolumeSource, PySysctl, PyTCPSocketAction, PyToleration,
            PyTopologySpreadConstraint, PyTypedLocalObjectReference,
            PyTypedObjectReference, PyVolume, PyVolumeDevice, PyVolumeMount,
            PyVolumeProjection, PyVolumeResourceRequirements, PyVolumeSource,
            PyVsphereVirtualDiskVolumeSource, PyWeightedPodAffinityTerm,
            PyWindowsSecurityContextOptions,
        };
    }

    /// The classes of the `intstr` API.
    #[pymodule]
    pub mod intstr {
        #[pymodule_export]
        use super::super::PyIntOrString;
    }

    /// The classes of the `meta` API.
    #[pymodule]
    pub mod meta {
        #[pymodule_export]
        use super::super::{
            PyCondition, PyFieldsV1, PyLabelSelector, PyLabelSelectorRequirement,
            PyManagedFieldsEntry, PyObjectMeta, PyOwnerReference, PyTime,
        };
    }

    /// The classes of the `models` API.
    #[pymodule]
    pub mod models {
        #[pymodule_export]
        use super::super::{
            PyActiveQueues, PyBatchQueueCreateResponse, PyBatchQueueUpdateResponse,
            PyCancellationResult, PyContainerStatus, PyEndMarker, PyEventMessage,
            PyEventStreamMessage, PyGetActiveQueuesResponse, PyHealthCheckResponse,
            PyIngressConfig, PyJob, PyJobCancelledEvent, PyJobCancellingEvent,
            PyJobDetails, PyJobDetailsResponse, PyJobErrorsResponse, PyJobFailedEvent,
            PyJobIngressInfoEvent, PyJobLeaseExpiredEvent, PyJobLeaseReturnedEvent,
            PyJobLeasedEvent, PyJobPendingEvent, PyJobPreemptedEvent,
            PyJobPreemptingEvent, PyJobQueuedEvent, PyJobReprioritizeResponse,
            PyJobReprioritizedEvent, PyJobReprioritizingEvent, PyJobRunDetails,
            PyJobRunDetailsResponse, PyJobRunningEvent, PyJobSetFilter,
            PyJobStatusResponse, PyJobSubmitRequestItem, PyJobSubmitResponse,
            PyJobSubmitResponseItem, PyJobSubmittedEvent, PyJobSucceededEvent,
            PyJobUtilisationEvent, PyPreemptionResult, PyPriorityClassPoolResourceLimits,
            PyPriorityClassResourceLimits, PyQueue, PyQueuePermissions,
            PyQueuePermissionsSubject, PyQueueCreateResponse, PyQueueUpdateResponse,
            PyRetryAffinityMutation, PyRetryMutation, PyRetryPolicy, PyRetryPolicyList,
            PyRetryResourceBump, PyRetryResourceMutation, PyRetryRule, PyServiceConfig,
            PyStreamingQueueMessage, PyEventService, PyJobsService, PyQueueService,
            PyRetryPolicyService, PySubmitService,
        };
    }

    /// The classes of the `networking` API.
    #[pymodule]
    pub mod networking {
        #[pymodule_export]
        use super::super::{
            PyHTTPIngressPath, PyHTTPIngressRuleValue, PyIngress, PyIngressBackend,
            PyIngressLoadBalancerIngress, PyIngressLoadBalancerStatus,
            PyIngressPortStatus, PyIngressRule, PyIngressRuleValue,
            PyIngressServiceBackend, PyIngressSpec, PyIngressStatus, PyIngressTLS,
            PyServiceBackendPort,
        };
    }

    /// The classes of the `resource` API.
    #[pymodule]
    pub mod resource {
        #[pymodule_export]
        use super::super::PyQuantity;
    }

    #[pymodule_export]
    use crate::auth::auth;

    /// Put the submodules in `sys.modules`. The import system puts the module there
    /// before it runs this. Not handed the module, so the stubs still describe the
    /// module in full.
    #[pymodule_init]
    fn init(py: Python<'_>) -> PyResult<()> {
        let modules = py.import("sys")?.getattr("modules")?;
        match modules.get_item(super::CORE_MODULE) {
            Ok(module) => super::add_submodules_to_sys_modules(module.cast()?),
            Err(_) => Ok(()),
        }
    }
}

/// Put the submodules of the extension module `module` in `sys.modules`, so that
/// `import <module>.<submodule>` finds them. The module does this on import; call it
/// for a module made otherwise, such as with `wrap_pymodule!`.
pub fn add_submodules_to_sys_modules(
    module: &::pyo3::Bound<'_, ::pyo3::types::PyModule>,
) -> ::pyo3::PyResult<()> {
    let modules = module.py().import("sys")?.getattr("modules")?;
    let name = module.name()?;
    for submodule in SUBMODULES {
        modules.set_item(format!("{name}.{submodule}"), module.getattr(*submodule)?)?;
    }
    Ok(())
}
