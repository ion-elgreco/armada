// @generated — do not edit by hand.
//! Errors of the Python bindings.

use pyo3::exceptions::PyException;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyString};

/// The client error type.
type ClientError = armada_client::error::Error;
/// The result of a binding call.
pub type PyArmadaResult<T> = ::core::result::Result<T, PyArmadaError>;
/// An error answer of the server, as the exception classes show it.
pub struct ApiErrorParts {
    /// The error message.
    pub message: String,
    /// The error code of the answer, if any.
    pub code: Option<String>,
    /// The HTTP status of the answer.
    pub status: u16,
    /// The details of the answer.
    pub details: ::std::vec::Vec<::serde_json::Value>,
}

/// Reads the server's error answer out of a client error, for the exception classes.
/// Any other error is raised with its message and causes.
pub trait ApiErrorAnswer: Sized {
    /// The error answer, or the error itself when it is not one.
    fn into_api_error(self) -> ::core::result::Result<ApiErrorParts, Self>;
}

impl ApiErrorAnswer for ClientError {
    fn into_api_error(self) -> ::core::result::Result<ApiErrorParts, Self> {
        match self {
            ClientError::Rpc(e) => {
                Ok(ApiErrorParts {
                    status: e.http_status().as_u16(),
                    code: Some(e.code.as_str().to_string()),
                    details: e
                        .details
                        .iter()
                        .filter_map(|detail| ::serde_json::to_value(detail).ok())
                        .collect(),
                    message: e.message.unwrap_or_default(),
                })
            }
            other => Err(other),
        }
    }
}

/// The error of a binding call: a client error (raised as a `ApiError`) or a Python error.
#[derive(Debug)]
pub enum PyArmadaError {
    /// A client error.
    Client(ClientError),
    /// A Python error.
    Python(PyErr),
}

impl ::core::convert::From<ClientError> for PyArmadaError {
    fn from(e: ClientError) -> Self {
        PyArmadaError::Client(e)
    }
}

impl ::core::convert::From<PyErr> for PyArmadaError {
    fn from(e: PyErr) -> Self {
        PyArmadaError::Python(e)
    }
}

impl ::core::convert::From<::url::ParseError> for PyArmadaError {
    fn from(e: ::url::ParseError) -> Self {
        PyArmadaError::Client(ClientError::from(e))
    }
}

impl ::core::convert::From<PyArmadaError> for PyErr {
    fn from(e: PyArmadaError) -> Self {
        match e {
            PyArmadaError::Python(e) => e,
            PyArmadaError::Client(e) => {
                Python::attach(|py| client_exception(py, e).unwrap_or_else(|err| err))
            }
        }
    }
}

/// An error answer of the server, or a request that got no answer.
#[::pyo3::pyclass(
    extends = PyException,
    subclass,
    frozen,
    name = "ApiError",
    module = "armada_client._core",
)]
pub struct ApiError {
    message: String,
    code: Option<String>,
    status: Option<u16>,
    details: Py<PyList>,
}

#[::pyo3::pymethods]
impl ApiError {
    #[new]
    #[pyo3(signature = (message, code = None, status = None, details = None))]
    fn new(
        py: Python<'_>,
        message: String,
        code: Option<String>,
        status: Option<u16>,
        details: Option<Bound<'_, PyList>>,
    ) -> Self {
        Self {
            message,
            code,
            status,
            details: details.map_or_else(|| PyList::empty(py).unbind(), Bound::unbind),
        }
    }

    /// Sets `args` to the message, as `BaseException.__init__` (which takes no keyword
    /// arguments) would.
    #[pyo3(signature = (message, code = None, status = None, details = None))]
    #[allow(unused_variables)]
    fn __init__(
        slf: &Bound<'_, Self>,
        message: String,
        code: Option<String>,
        status: Option<u16>,
        details: Option<Bound<'_, PyList>>,
    ) -> PyResult<()> {
        slf.setattr("args", (message,))
    }

    /// The error message.
    #[getter]
    fn message(&self) -> &str {
        &self.message
    }

    /// The error code of the answer, such as `NOT_FOUND`, if any.
    #[getter]
    fn code(&self) -> Option<&str> {
        self.code.as_deref()
    }

    /// The HTTP status of the answer. `None` when the request got no answer.
    #[getter]
    fn status(&self) -> Option<u16> {
        self.status
    }

    /// The details of the answer.
    #[getter]
    fn details<'py>(&self, py: Python<'py>) -> Bound<'py, PyList> {
        self.details.bind(py).clone()
    }

    fn __str__(&self) -> String {
        match (&self.code, self.status) {
            (Some(code), _) => format!("{code}: {}", self.message),
            (None, Some(status)) => format!("HTTP {status}: {}", self.message),
            (None, None) => self.message.clone(),
        }
    }

    fn __repr__(slf: &Bound<'_, Self>) -> PyResult<String> {
        let this = slf.get();
        let py = slf.py();
        let mut parts = vec![PyString::new(py, & this.message).repr() ? .to_string()];
        if let Some(code) = &this.code {
            parts.push(format!("code={}", PyString::new(py, code).repr() ?));
        }
        if let Some(status) = this.status {
            parts.push(format!("status={status}"));
        }
        Ok(format!("{}({})", slf.get_type().name() ?, parts.join(", ")))
    }

    /// For `pickle`.
    #[allow(clippy::type_complexity)]
    fn __reduce__<'py>(
        slf: &Bound<'py, Self>,
    ) -> (
        Bound<'py, ::pyo3::types::PyType>,
        (String, Option<String>, Option<u16>, Py<PyList>),
    ) {
        let this = slf.get();
        let args = (
            this.message.clone(),
            this.code.clone(),
            this.status,
            this.details.clone_ref(slf.py()),
        );
        (slf.get_type(), args)
    }
}

/// The call was canceled.
#[::pyo3::pyclass(
    extends = ApiError,
    frozen,
    name = "CanceledError",
    module = "armada_client._core",
)]
pub struct CanceledError;
#[::pyo3::pymethods]
impl CanceledError {
    #[new]
    #[pyo3(signature = (message, code = None, status = None, details = None))]
    fn new(
        py: Python<'_>,
        message: String,
        code: Option<String>,
        status: Option<u16>,
        details: Option<Bound<'_, PyList>>,
    ) -> PyClassInitializer<Self> {
        PyClassInitializer::from(ApiError::new(py, message, code, status, details))
            .add_subclass(Self)
    }
}

/// The server gave an error without a known code.
#[::pyo3::pyclass(
    extends = ApiError,
    frozen,
    name = "UnknownError",
    module = "armada_client._core",
)]
pub struct UnknownError;
#[::pyo3::pymethods]
impl UnknownError {
    #[new]
    #[pyo3(signature = (message, code = None, status = None, details = None))]
    fn new(
        py: Python<'_>,
        message: String,
        code: Option<String>,
        status: Option<u16>,
        details: Option<Bound<'_, PyList>>,
    ) -> PyClassInitializer<Self> {
        PyClassInitializer::from(ApiError::new(py, message, code, status, details))
            .add_subclass(Self)
    }
}

/// The request is not valid, whatever the state of the server.
#[::pyo3::pyclass(
    extends = ApiError,
    frozen,
    name = "InvalidArgumentError",
    module = "armada_client._core",
)]
pub struct InvalidArgumentError;
#[::pyo3::pymethods]
impl InvalidArgumentError {
    #[new]
    #[pyo3(signature = (message, code = None, status = None, details = None))]
    fn new(
        py: Python<'_>,
        message: String,
        code: Option<String>,
        status: Option<u16>,
        details: Option<Bound<'_, PyList>>,
    ) -> PyClassInitializer<Self> {
        PyClassInitializer::from(ApiError::new(py, message, code, status, details))
            .add_subclass(Self)
    }
}

/// The deadline passed before the call was done.
#[::pyo3::pyclass(
    extends = ApiError,
    frozen,
    name = "DeadlineExceededError",
    module = "armada_client._core",
)]
pub struct DeadlineExceededError;
#[::pyo3::pymethods]
impl DeadlineExceededError {
    #[new]
    #[pyo3(signature = (message, code = None, status = None, details = None))]
    fn new(
        py: Python<'_>,
        message: String,
        code: Option<String>,
        status: Option<u16>,
        details: Option<Bound<'_, PyList>>,
    ) -> PyClassInitializer<Self> {
        PyClassInitializer::from(ApiError::new(py, message, code, status, details))
            .add_subclass(Self)
    }
}

/// The resource does not exist.
#[::pyo3::pyclass(
    extends = ApiError,
    frozen,
    name = "NotFoundError",
    module = "armada_client._core",
)]
pub struct NotFoundError;
#[::pyo3::pymethods]
impl NotFoundError {
    #[new]
    #[pyo3(signature = (message, code = None, status = None, details = None))]
    fn new(
        py: Python<'_>,
        message: String,
        code: Option<String>,
        status: Option<u16>,
        details: Option<Bound<'_, PyList>>,
    ) -> PyClassInitializer<Self> {
        PyClassInitializer::from(ApiError::new(py, message, code, status, details))
            .add_subclass(Self)
    }
}

/// The resource to create exists already.
#[::pyo3::pyclass(
    extends = ApiError,
    frozen,
    name = "AlreadyExistsError",
    module = "armada_client._core",
)]
pub struct AlreadyExistsError;
#[::pyo3::pymethods]
impl AlreadyExistsError {
    #[new]
    #[pyo3(signature = (message, code = None, status = None, details = None))]
    fn new(
        py: Python<'_>,
        message: String,
        code: Option<String>,
        status: Option<u16>,
        details: Option<Bound<'_, PyList>>,
    ) -> PyClassInitializer<Self> {
        PyClassInitializer::from(ApiError::new(py, message, code, status, details))
            .add_subclass(Self)
    }
}

/// The caller may not do this.
#[::pyo3::pyclass(
    extends = ApiError,
    frozen,
    name = "PermissionDeniedError",
    module = "armada_client._core",
)]
pub struct PermissionDeniedError;
#[::pyo3::pymethods]
impl PermissionDeniedError {
    #[new]
    #[pyo3(signature = (message, code = None, status = None, details = None))]
    fn new(
        py: Python<'_>,
        message: String,
        code: Option<String>,
        status: Option<u16>,
        details: Option<Bound<'_, PyList>>,
    ) -> PyClassInitializer<Self> {
        PyClassInitializer::from(ApiError::new(py, message, code, status, details))
            .add_subclass(Self)
    }
}

/// A quota or a rate limit is used up.
#[::pyo3::pyclass(
    extends = ApiError,
    frozen,
    name = "ResourceExhaustedError",
    module = "armada_client._core",
)]
pub struct ResourceExhaustedError;
#[::pyo3::pymethods]
impl ResourceExhaustedError {
    #[new]
    #[pyo3(signature = (message, code = None, status = None, details = None))]
    fn new(
        py: Python<'_>,
        message: String,
        code: Option<String>,
        status: Option<u16>,
        details: Option<Bound<'_, PyList>>,
    ) -> PyClassInitializer<Self> {
        PyClassInitializer::from(ApiError::new(py, message, code, status, details))
            .add_subclass(Self)
    }
}

/// The server is not in the state that the call needs.
#[::pyo3::pyclass(
    extends = ApiError,
    frozen,
    name = "FailedPreconditionError",
    module = "armada_client._core",
)]
pub struct FailedPreconditionError;
#[::pyo3::pymethods]
impl FailedPreconditionError {
    #[new]
    #[pyo3(signature = (message, code = None, status = None, details = None))]
    fn new(
        py: Python<'_>,
        message: String,
        code: Option<String>,
        status: Option<u16>,
        details: Option<Bound<'_, PyList>>,
    ) -> PyClassInitializer<Self> {
        PyClassInitializer::from(ApiError::new(py, message, code, status, details))
            .add_subclass(Self)
    }
}

/// The call was aborted, such as by a concurrent change.
#[::pyo3::pyclass(
    extends = ApiError,
    frozen,
    name = "AbortedError",
    module = "armada_client._core",
)]
pub struct AbortedError;
#[::pyo3::pymethods]
impl AbortedError {
    #[new]
    #[pyo3(signature = (message, code = None, status = None, details = None))]
    fn new(
        py: Python<'_>,
        message: String,
        code: Option<String>,
        status: Option<u16>,
        details: Option<Bound<'_, PyList>>,
    ) -> PyClassInitializer<Self> {
        PyClassInitializer::from(ApiError::new(py, message, code, status, details))
            .add_subclass(Self)
    }
}

/// The call went past the valid range.
#[::pyo3::pyclass(
    extends = ApiError,
    frozen,
    name = "OutOfRangeError",
    module = "armada_client._core",
)]
pub struct OutOfRangeError;
#[::pyo3::pymethods]
impl OutOfRangeError {
    #[new]
    #[pyo3(signature = (message, code = None, status = None, details = None))]
    fn new(
        py: Python<'_>,
        message: String,
        code: Option<String>,
        status: Option<u16>,
        details: Option<Bound<'_, PyList>>,
    ) -> PyClassInitializer<Self> {
        PyClassInitializer::from(ApiError::new(py, message, code, status, details))
            .add_subclass(Self)
    }
}

/// The server does not have this call.
#[::pyo3::pyclass(
    extends = ApiError,
    frozen,
    name = "UnimplementedError",
    module = "armada_client._core",
)]
pub struct UnimplementedError;
#[::pyo3::pymethods]
impl UnimplementedError {
    #[new]
    #[pyo3(signature = (message, code = None, status = None, details = None))]
    fn new(
        py: Python<'_>,
        message: String,
        code: Option<String>,
        status: Option<u16>,
        details: Option<Bound<'_, PyList>>,
    ) -> PyClassInitializer<Self> {
        PyClassInitializer::from(ApiError::new(py, message, code, status, details))
            .add_subclass(Self)
    }
}

/// The server failed.
#[::pyo3::pyclass(
    extends = ApiError,
    frozen,
    name = "InternalError",
    module = "armada_client._core",
)]
pub struct InternalError;
#[::pyo3::pymethods]
impl InternalError {
    #[new]
    #[pyo3(signature = (message, code = None, status = None, details = None))]
    fn new(
        py: Python<'_>,
        message: String,
        code: Option<String>,
        status: Option<u16>,
        details: Option<Bound<'_, PyList>>,
    ) -> PyClassInitializer<Self> {
        PyClassInitializer::from(ApiError::new(py, message, code, status, details))
            .add_subclass(Self)
    }
}

/// The server is not available now; the call can be tried again.
#[::pyo3::pyclass(
    extends = ApiError,
    frozen,
    name = "UnavailableError",
    module = "armada_client._core",
)]
pub struct UnavailableError;
#[::pyo3::pymethods]
impl UnavailableError {
    #[new]
    #[pyo3(signature = (message, code = None, status = None, details = None))]
    fn new(
        py: Python<'_>,
        message: String,
        code: Option<String>,
        status: Option<u16>,
        details: Option<Bound<'_, PyList>>,
    ) -> PyClassInitializer<Self> {
        PyClassInitializer::from(ApiError::new(py, message, code, status, details))
            .add_subclass(Self)
    }
}

/// Data was lost or is corrupt.
#[::pyo3::pyclass(
    extends = ApiError,
    frozen,
    name = "DataLossError",
    module = "armada_client._core",
)]
pub struct DataLossError;
#[::pyo3::pymethods]
impl DataLossError {
    #[new]
    #[pyo3(signature = (message, code = None, status = None, details = None))]
    fn new(
        py: Python<'_>,
        message: String,
        code: Option<String>,
        status: Option<u16>,
        details: Option<Bound<'_, PyList>>,
    ) -> PyClassInitializer<Self> {
        PyClassInitializer::from(ApiError::new(py, message, code, status, details))
            .add_subclass(Self)
    }
}

/// The request has no valid credentials.
#[::pyo3::pyclass(
    extends = ApiError,
    frozen,
    name = "UnauthenticatedError",
    module = "armada_client._core",
)]
pub struct UnauthenticatedError;
#[::pyo3::pymethods]
impl UnauthenticatedError {
    #[new]
    #[pyo3(signature = (message, code = None, status = None, details = None))]
    fn new(
        py: Python<'_>,
        message: String,
        code: Option<String>,
        status: Option<u16>,
        details: Option<Bound<'_, PyList>>,
    ) -> PyClassInitializer<Self> {
        PyClassInitializer::from(ApiError::new(py, message, code, status, details))
            .add_subclass(Self)
    }
}

/// The exception of a client error: the subclass of its error code.
fn client_exception(py: Python<'_>, e: ClientError) -> PyResult<PyErr> {
    let (message, code, status, details) = match e.into_api_error() {
        Ok(api) => (api.message, api.code, Some(api.status), api.details),
        Err(other) => {
            let mut message = other.to_string();
            let mut cause = ::std::error::Error::source(&other)
                .and_then(::std::error::Error::source);
            while let Some(error) = cause {
                message.push_str(": ");
                message.push_str(&error.to_string());
                cause = error.source();
            }
            (message, None, None, ::std::vec::Vec::new())
        }
    };
    let details = details
        .iter()
        .map(|d| json_value(py, d))
        .collect::<PyResult<::std::vec::Vec<_>>>()?;
    let args = (message.clone(),);
    let kind = code.clone();
    let base = PyClassInitializer::from(ApiError {
        message,
        code,
        status,
        details: PyList::new(py, details)?.unbind(),
    });
    let exception = match kind.as_deref() {
        Some("canceled") => Bound::new(py, base.add_subclass(CanceledError))?.into_any(),
        Some("unknown") => Bound::new(py, base.add_subclass(UnknownError))?.into_any(),
        Some("invalid_argument") => {
            Bound::new(py, base.add_subclass(InvalidArgumentError))?.into_any()
        }
        Some("deadline_exceeded") => {
            Bound::new(py, base.add_subclass(DeadlineExceededError))?.into_any()
        }
        Some("not_found") => Bound::new(py, base.add_subclass(NotFoundError))?.into_any(),
        Some("already_exists") => {
            Bound::new(py, base.add_subclass(AlreadyExistsError))?.into_any()
        }
        Some("permission_denied") => {
            Bound::new(py, base.add_subclass(PermissionDeniedError))?.into_any()
        }
        Some("resource_exhausted") => {
            Bound::new(py, base.add_subclass(ResourceExhaustedError))?.into_any()
        }
        Some("failed_precondition") => {
            Bound::new(py, base.add_subclass(FailedPreconditionError))?.into_any()
        }
        Some("aborted") => Bound::new(py, base.add_subclass(AbortedError))?.into_any(),
        Some("out_of_range") => {
            Bound::new(py, base.add_subclass(OutOfRangeError))?.into_any()
        }
        Some("unimplemented") => {
            Bound::new(py, base.add_subclass(UnimplementedError))?.into_any()
        }
        Some("internal") => Bound::new(py, base.add_subclass(InternalError))?.into_any(),
        Some("unavailable") => {
            Bound::new(py, base.add_subclass(UnavailableError))?.into_any()
        }
        Some("data_loss") => Bound::new(py, base.add_subclass(DataLossError))?.into_any(),
        Some("unauthenticated") => {
            Bound::new(py, base.add_subclass(UnauthenticatedError))?.into_any()
        }
        _ => Bound::new(py, base)?.into_any(),
    };
    exception.setattr("args", args)?;
    Ok(PyErr::from_value(exception))
}

/// A JSON value as a Python object.
fn json_value<'py>(
    py: Python<'py>,
    value: &::serde_json::Value,
) -> PyResult<Bound<'py, PyAny>> {
    use ::serde_json::Value;
    Ok(
        match value {
            Value::Null => py.None().into_bound(py),
            Value::Bool(b) => b.into_pyobject(py)?.to_owned().into_any(),
            Value::Number(n) => {
                match (n.as_i64(), n.as_u64()) {
                    (Some(i), _) => i.into_pyobject(py)?.into_any(),
                    (None, Some(u)) => u.into_pyobject(py)?.into_any(),
                    (None, None) => {
                        n.as_f64().unwrap_or(f64::NAN).into_pyobject(py)?.into_any()
                    }
                }
            }
            Value::String(s) => PyString::new(py, s).into_any(),
            Value::Array(items) => {
                PyList::new(
                        py,
                        items
                            .iter()
                            .map(|item| json_value(py, item))
                            .collect::<PyResult<::std::vec::Vec<_>>>()?,
                    )?
                    .into_any()
            }
            Value::Object(map) => {
                let dict = PyDict::new(py);
                for (key, item) in map {
                    dict.set_item(key, json_value(py, item)?)?;
                }
                dict.into_any()
            }
        },
    )
}
