// @generated — do not edit by hand.
/// A member of `armada_client._enums.Cause`, or its name.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PyCause(pub super::api::Cause);
impl PyCause {
    /// The name of the value, or `None` for a value without a Python member.
    fn __name(&self) -> ::core::option::Option<&'static str> {
        match <super::api::Cause as ::buffa::Enumeration>::to_i32(&self.0) {
            0i32 => ::core::option::Option::Some("Error"),
            1i32 => ::core::option::Option::Some("Evicted"),
            2i32 => ::core::option::Option::Some("OOM"),
            3i32 => ::core::option::Option::Some("DeadlineExceeded"),
            4i32 => ::core::option::Option::Some("Rejected"),
            _ => ::core::option::Option::None,
        }
    }
}

impl ::core::convert::From<super::api::Cause> for PyCause {
    fn from(value: super::api::Cause) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyCause> for super::api::Cause {
    fn from(value: PyCause) -> Self {
        value.0
    }
}

impl<'a, 'py> ::pyo3::FromPyObject<'a, 'py> for PyCause {
    type Error = ::pyo3::PyErr;
    const INPUT_TYPE: ::pyo3::inspect::PyStaticExpr = {
        use ::pyo3::type_hint_union;
        type_hint_union!(
            ::pyo3::type_hint_identifier!("armada_client._enums", "Cause"),
            ::pyo3::type_hint_identifier!("builtins", "str")
        )
    };

    fn extract(obj: ::pyo3::Borrowed<'a, 'py, ::pyo3::PyAny>) -> ::pyo3::PyResult<Self> {
        let name: ::pyo3::pybacked::PyBackedStr = ::pyo3::types::PyAnyMethods::extract(
            &*obj,
        )?;
        let n: i32 = match &*name {
            "Error" => 0i32,
            "Evicted" => 1i32,
            "OOM" => 2i32,
            "DeadlineExceeded" => 3i32,
            "Rejected" => 4i32,
            other => {
                return ::core::result::Result::Err(
                    ::pyo3::exceptions::PyValueError::new_err(
                        ::std::format!(
                            "invalid Cause: {:?}; expected one of: Error, Evicted, OOM, DeadlineExceeded, Rejected",
                            other
                        ),
                    ),
                );
            }
        };
        ::core::result::Result::Ok(
            Self(
                <super::api::Cause as ::buffa::Enumeration>::from_i32(n)
                    .unwrap_or_default(),
            ),
        )
    }
}

impl<'py> ::pyo3::IntoPyObject<'py> for PyCause {
    type Target = ::pyo3::PyAny;
    type Output = ::pyo3::Bound<'py, ::pyo3::PyAny>;
    type Error = ::pyo3::PyErr;
    const OUTPUT_TYPE: ::pyo3::inspect::PyStaticExpr = ::pyo3::type_hint_identifier!(
        "armada_client._enums", "Cause"
    );
    fn into_pyobject(self, py: ::pyo3::Python<'py>) -> ::pyo3::PyResult<Self::Output> {
        static CLASS: ::pyo3::sync::PyOnceLock<::pyo3::Py<::pyo3::types::PyType>> = ::pyo3::sync::PyOnceLock::new();
        let class = CLASS.import(py, "armada_client._enums", "Cause")?;
        let name = self
            .__name()
            .ok_or_else(|| {
                ::pyo3::exceptions::PyValueError::new_err(
                    ::std::format!(
                        "Cause value {} has no Python member", < super::api::Cause as
                        ::buffa::Enumeration > ::to_i32(& self.0)
                    ),
                )
            })?;
        ::pyo3::types::PyAnyMethods::getattr(class.as_any(), name)
    }
}

/// A member of `armada_client._enums.HealthCheckResponseServingStatus`, or its name.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PyHealthCheckResponseServingStatus(
    pub super::api::health_check_response::ServingStatus,
);
impl PyHealthCheckResponseServingStatus {
    /// The name of the value, or `None` for a value without a Python member.
    fn __name(&self) -> ::core::option::Option<&'static str> {
        match <super::api::health_check_response::ServingStatus as ::buffa::Enumeration>::to_i32(
            &self.0,
        ) {
            0i32 => ::core::option::Option::Some("UNKNOWN"),
            1i32 => ::core::option::Option::Some("SERVING"),
            2i32 => ::core::option::Option::Some("NOT_SERVING"),
            _ => ::core::option::Option::None,
        }
    }
}

impl ::core::convert::From<super::api::health_check_response::ServingStatus>
for PyHealthCheckResponseServingStatus {
    fn from(value: super::api::health_check_response::ServingStatus) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyHealthCheckResponseServingStatus>
for super::api::health_check_response::ServingStatus {
    fn from(value: PyHealthCheckResponseServingStatus) -> Self {
        value.0
    }
}

impl<'a, 'py> ::pyo3::FromPyObject<'a, 'py> for PyHealthCheckResponseServingStatus {
    type Error = ::pyo3::PyErr;
    const INPUT_TYPE: ::pyo3::inspect::PyStaticExpr = {
        use ::pyo3::type_hint_union;
        type_hint_union!(
            ::pyo3::type_hint_identifier!("armada_client._enums",
            "HealthCheckResponseServingStatus"),
            ::pyo3::type_hint_identifier!("builtins", "str")
        )
    };

    fn extract(obj: ::pyo3::Borrowed<'a, 'py, ::pyo3::PyAny>) -> ::pyo3::PyResult<Self> {
        let name: ::pyo3::pybacked::PyBackedStr = ::pyo3::types::PyAnyMethods::extract(
            &*obj,
        )?;
        let n: i32 = match &*name {
            "UNKNOWN" => 0i32,
            "SERVING" => 1i32,
            "NOT_SERVING" => 2i32,
            other => {
                return ::core::result::Result::Err(
                    ::pyo3::exceptions::PyValueError::new_err(
                        ::std::format!(
                            "invalid HealthCheckResponseServingStatus: {:?}; expected one of: UNKNOWN, SERVING, NOT_SERVING",
                            other
                        ),
                    ),
                );
            }
        };
        ::core::result::Result::Ok(
            Self(
                <super::api::health_check_response::ServingStatus as ::buffa::Enumeration>::from_i32(
                        n,
                    )
                    .unwrap_or_default(),
            ),
        )
    }
}

impl<'py> ::pyo3::IntoPyObject<'py> for PyHealthCheckResponseServingStatus {
    type Target = ::pyo3::PyAny;
    type Output = ::pyo3::Bound<'py, ::pyo3::PyAny>;
    type Error = ::pyo3::PyErr;
    const OUTPUT_TYPE: ::pyo3::inspect::PyStaticExpr = ::pyo3::type_hint_identifier!(
        "armada_client._enums", "HealthCheckResponseServingStatus"
    );
    fn into_pyobject(self, py: ::pyo3::Python<'py>) -> ::pyo3::PyResult<Self::Output> {
        static CLASS: ::pyo3::sync::PyOnceLock<::pyo3::Py<::pyo3::types::PyType>> = ::pyo3::sync::PyOnceLock::new();
        let class = CLASS
            .import(py, "armada_client._enums", "HealthCheckResponseServingStatus")?;
        let name = self
            .__name()
            .ok_or_else(|| {
                ::pyo3::exceptions::PyValueError::new_err(
                    ::std::format!(
                        "HealthCheckResponseServingStatus value {} has no Python member",
                        < super::api::health_check_response::ServingStatus as
                        ::buffa::Enumeration > ::to_i32(& self.0)
                    ),
                )
            })?;
        ::pyo3::types::PyAnyMethods::getattr(class.as_any(), name)
    }
}

/// A member of `armada_client._enums.IngressType`, or its name.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PyIngressType(pub super::api::IngressType);
impl PyIngressType {
    /// The name of the value, or `None` for a value without a Python member.
    fn __name(&self) -> ::core::option::Option<&'static str> {
        match <super::api::IngressType as ::buffa::Enumeration>::to_i32(&self.0) {
            0i32 => ::core::option::Option::Some("Ingress"),
            _ => ::core::option::Option::None,
        }
    }
}

impl ::core::convert::From<super::api::IngressType> for PyIngressType {
    fn from(value: super::api::IngressType) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyIngressType> for super::api::IngressType {
    fn from(value: PyIngressType) -> Self {
        value.0
    }
}

impl<'a, 'py> ::pyo3::FromPyObject<'a, 'py> for PyIngressType {
    type Error = ::pyo3::PyErr;
    const INPUT_TYPE: ::pyo3::inspect::PyStaticExpr = {
        use ::pyo3::type_hint_union;
        type_hint_union!(
            ::pyo3::type_hint_identifier!("armada_client._enums", "IngressType"),
            ::pyo3::type_hint_identifier!("builtins", "str")
        )
    };

    fn extract(obj: ::pyo3::Borrowed<'a, 'py, ::pyo3::PyAny>) -> ::pyo3::PyResult<Self> {
        let name: ::pyo3::pybacked::PyBackedStr = ::pyo3::types::PyAnyMethods::extract(
            &*obj,
        )?;
        let n: i32 = match &*name {
            "Ingress" => 0i32,
            other => {
                return ::core::result::Result::Err(
                    ::pyo3::exceptions::PyValueError::new_err(
                        ::std::format!(
                            "invalid IngressType: {:?}; expected one of: Ingress", other
                        ),
                    ),
                );
            }
        };
        ::core::result::Result::Ok(
            Self(
                <super::api::IngressType as ::buffa::Enumeration>::from_i32(n)
                    .unwrap_or_default(),
            ),
        )
    }
}

impl<'py> ::pyo3::IntoPyObject<'py> for PyIngressType {
    type Target = ::pyo3::PyAny;
    type Output = ::pyo3::Bound<'py, ::pyo3::PyAny>;
    type Error = ::pyo3::PyErr;
    const OUTPUT_TYPE: ::pyo3::inspect::PyStaticExpr = ::pyo3::type_hint_identifier!(
        "armada_client._enums", "IngressType"
    );
    fn into_pyobject(self, py: ::pyo3::Python<'py>) -> ::pyo3::PyResult<Self::Output> {
        static CLASS: ::pyo3::sync::PyOnceLock<::pyo3::Py<::pyo3::types::PyType>> = ::pyo3::sync::PyOnceLock::new();
        let class = CLASS.import(py, "armada_client._enums", "IngressType")?;
        let name = self
            .__name()
            .ok_or_else(|| {
                ::pyo3::exceptions::PyValueError::new_err(
                    ::std::format!(
                        "IngressType value {} has no Python member", <
                        super::api::IngressType as ::buffa::Enumeration > ::to_i32(& self
                        .0)
                    ),
                )
            })?;
        ::pyo3::types::PyAnyMethods::getattr(class.as_any(), name)
    }
}

/// A member of `armada_client._enums.JobRunState`, or its name.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PyJobRunState(pub super::api::JobRunState);
impl PyJobRunState {
    /// The name of the value, or `None` for a value without a Python member.
    fn __name(&self) -> ::core::option::Option<&'static str> {
        match <super::api::JobRunState as ::buffa::Enumeration>::to_i32(&self.0) {
            0i32 => ::core::option::Option::Some("RUN_STATE_UNKNOWN"),
            1i32 => ::core::option::Option::Some("RUN_STATE_LEASED"),
            2i32 => ::core::option::Option::Some("RUN_STATE_PENDING"),
            3i32 => ::core::option::Option::Some("RUN_STATE_RUNNING"),
            4i32 => ::core::option::Option::Some("RUN_STATE_SUCCEEDED"),
            5i32 => ::core::option::Option::Some("RUN_STATE_FAILED"),
            6i32 => ::core::option::Option::Some("RUN_STATE_PREEMPTED"),
            7i32 => ::core::option::Option::Some("RUN_STATE_CANCELLED"),
            8i32 => ::core::option::Option::Some("RUN_STATE_LEASE_EXPIRED"),
            9i32 => ::core::option::Option::Some("RUNS_STATE_LEASE_RETURNED"),
            _ => ::core::option::Option::None,
        }
    }
}

impl ::core::convert::From<super::api::JobRunState> for PyJobRunState {
    fn from(value: super::api::JobRunState) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyJobRunState> for super::api::JobRunState {
    fn from(value: PyJobRunState) -> Self {
        value.0
    }
}

impl<'a, 'py> ::pyo3::FromPyObject<'a, 'py> for PyJobRunState {
    type Error = ::pyo3::PyErr;
    const INPUT_TYPE: ::pyo3::inspect::PyStaticExpr = {
        use ::pyo3::type_hint_union;
        type_hint_union!(
            ::pyo3::type_hint_identifier!("armada_client._enums", "JobRunState"),
            ::pyo3::type_hint_identifier!("builtins", "str")
        )
    };

    fn extract(obj: ::pyo3::Borrowed<'a, 'py, ::pyo3::PyAny>) -> ::pyo3::PyResult<Self> {
        let name: ::pyo3::pybacked::PyBackedStr = ::pyo3::types::PyAnyMethods::extract(
            &*obj,
        )?;
        let n: i32 = match &*name {
            "RUN_STATE_UNKNOWN" => 0i32,
            "RUN_STATE_LEASED" => 1i32,
            "RUN_STATE_PENDING" => 2i32,
            "RUN_STATE_RUNNING" => 3i32,
            "RUN_STATE_SUCCEEDED" => 4i32,
            "RUN_STATE_FAILED" => 5i32,
            "RUN_STATE_PREEMPTED" => 6i32,
            "RUN_STATE_CANCELLED" => 7i32,
            "RUN_STATE_LEASE_EXPIRED" => 8i32,
            "RUNS_STATE_LEASE_RETURNED" => 9i32,
            other => {
                return ::core::result::Result::Err(
                    ::pyo3::exceptions::PyValueError::new_err(
                        ::std::format!(
                            "invalid JobRunState: {:?}; expected one of: RUN_STATE_UNKNOWN, RUN_STATE_LEASED, RUN_STATE_PENDING, RUN_STATE_RUNNING, RUN_STATE_SUCCEEDED, RUN_STATE_FAILED, RUN_STATE_PREEMPTED, RUN_STATE_CANCELLED, RUN_STATE_LEASE_EXPIRED, RUNS_STATE_LEASE_RETURNED",
                            other
                        ),
                    ),
                );
            }
        };
        ::core::result::Result::Ok(
            Self(
                <super::api::JobRunState as ::buffa::Enumeration>::from_i32(n)
                    .unwrap_or_default(),
            ),
        )
    }
}

impl<'py> ::pyo3::IntoPyObject<'py> for PyJobRunState {
    type Target = ::pyo3::PyAny;
    type Output = ::pyo3::Bound<'py, ::pyo3::PyAny>;
    type Error = ::pyo3::PyErr;
    const OUTPUT_TYPE: ::pyo3::inspect::PyStaticExpr = ::pyo3::type_hint_identifier!(
        "armada_client._enums", "JobRunState"
    );
    fn into_pyobject(self, py: ::pyo3::Python<'py>) -> ::pyo3::PyResult<Self::Output> {
        static CLASS: ::pyo3::sync::PyOnceLock<::pyo3::Py<::pyo3::types::PyType>> = ::pyo3::sync::PyOnceLock::new();
        let class = CLASS.import(py, "armada_client._enums", "JobRunState")?;
        let name = self
            .__name()
            .ok_or_else(|| {
                ::pyo3::exceptions::PyValueError::new_err(
                    ::std::format!(
                        "JobRunState value {} has no Python member", <
                        super::api::JobRunState as ::buffa::Enumeration > ::to_i32(& self
                        .0)
                    ),
                )
            })?;
        ::pyo3::types::PyAnyMethods::getattr(class.as_any(), name)
    }
}

/// A member of `armada_client._enums.JobState`, or its name.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PyJobState(pub super::api::JobState);
impl PyJobState {
    /// The name of the value, or `None` for a value without a Python member.
    fn __name(&self) -> ::core::option::Option<&'static str> {
        match <super::api::JobState as ::buffa::Enumeration>::to_i32(&self.0) {
            0i32 => ::core::option::Option::Some("QUEUED"),
            1i32 => ::core::option::Option::Some("PENDING"),
            2i32 => ::core::option::Option::Some("RUNNING"),
            3i32 => ::core::option::Option::Some("SUCCEEDED"),
            4i32 => ::core::option::Option::Some("FAILED"),
            5i32 => ::core::option::Option::Some("UNKNOWN"),
            6i32 => ::core::option::Option::Some("SUBMITTED"),
            7i32 => ::core::option::Option::Some("LEASED"),
            8i32 => ::core::option::Option::Some("PREEMPTED"),
            9i32 => ::core::option::Option::Some("CANCELLED"),
            10i32 => ::core::option::Option::Some("REJECTED"),
            _ => ::core::option::Option::None,
        }
    }
}

impl ::core::convert::From<super::api::JobState> for PyJobState {
    fn from(value: super::api::JobState) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyJobState> for super::api::JobState {
    fn from(value: PyJobState) -> Self {
        value.0
    }
}

impl<'a, 'py> ::pyo3::FromPyObject<'a, 'py> for PyJobState {
    type Error = ::pyo3::PyErr;
    const INPUT_TYPE: ::pyo3::inspect::PyStaticExpr = {
        use ::pyo3::type_hint_union;
        type_hint_union!(
            ::pyo3::type_hint_identifier!("armada_client._enums", "JobState"),
            ::pyo3::type_hint_identifier!("builtins", "str")
        )
    };

    fn extract(obj: ::pyo3::Borrowed<'a, 'py, ::pyo3::PyAny>) -> ::pyo3::PyResult<Self> {
        let name: ::pyo3::pybacked::PyBackedStr = ::pyo3::types::PyAnyMethods::extract(
            &*obj,
        )?;
        let n: i32 = match &*name {
            "QUEUED" => 0i32,
            "PENDING" => 1i32,
            "RUNNING" => 2i32,
            "SUCCEEDED" => 3i32,
            "FAILED" => 4i32,
            "UNKNOWN" => 5i32,
            "SUBMITTED" => 6i32,
            "LEASED" => 7i32,
            "PREEMPTED" => 8i32,
            "CANCELLED" => 9i32,
            "REJECTED" => 10i32,
            other => {
                return ::core::result::Result::Err(
                    ::pyo3::exceptions::PyValueError::new_err(
                        ::std::format!(
                            "invalid JobState: {:?}; expected one of: QUEUED, PENDING, RUNNING, SUCCEEDED, FAILED, UNKNOWN, SUBMITTED, LEASED, PREEMPTED, CANCELLED, REJECTED",
                            other
                        ),
                    ),
                );
            }
        };
        ::core::result::Result::Ok(
            Self(
                <super::api::JobState as ::buffa::Enumeration>::from_i32(n)
                    .unwrap_or_default(),
            ),
        )
    }
}

impl<'py> ::pyo3::IntoPyObject<'py> for PyJobState {
    type Target = ::pyo3::PyAny;
    type Output = ::pyo3::Bound<'py, ::pyo3::PyAny>;
    type Error = ::pyo3::PyErr;
    const OUTPUT_TYPE: ::pyo3::inspect::PyStaticExpr = ::pyo3::type_hint_identifier!(
        "armada_client._enums", "JobState"
    );
    fn into_pyobject(self, py: ::pyo3::Python<'py>) -> ::pyo3::PyResult<Self::Output> {
        static CLASS: ::pyo3::sync::PyOnceLock<::pyo3::Py<::pyo3::types::PyType>> = ::pyo3::sync::PyOnceLock::new();
        let class = CLASS.import(py, "armada_client._enums", "JobState")?;
        let name = self
            .__name()
            .ok_or_else(|| {
                ::pyo3::exceptions::PyValueError::new_err(
                    ::std::format!(
                        "JobState value {} has no Python member", < super::api::JobState
                        as ::buffa::Enumeration > ::to_i32(& self.0)
                    ),
                )
            })?;
        ::pyo3::types::PyAnyMethods::getattr(class.as_any(), name)
    }
}

/// A member of `armada_client._enums.RetryAction`, or its name.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PyRetryAction(pub super::api::RetryAction);
impl PyRetryAction {
    /// The name of the value, or `None` for a value without a Python member.
    fn __name(&self) -> ::core::option::Option<&'static str> {
        match <super::api::RetryAction as ::buffa::Enumeration>::to_i32(&self.0) {
            1i32 => ::core::option::Option::Some("RETRY_ACTION_FAIL"),
            2i32 => ::core::option::Option::Some("RETRY_ACTION_RETRY"),
            _ => ::core::option::Option::None,
        }
    }
}

impl ::core::convert::From<super::api::RetryAction> for PyRetryAction {
    fn from(value: super::api::RetryAction) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyRetryAction> for super::api::RetryAction {
    fn from(value: PyRetryAction) -> Self {
        value.0
    }
}

impl<'a, 'py> ::pyo3::FromPyObject<'a, 'py> for PyRetryAction {
    type Error = ::pyo3::PyErr;
    const INPUT_TYPE: ::pyo3::inspect::PyStaticExpr = {
        use ::pyo3::type_hint_union;
        type_hint_union!(
            ::pyo3::type_hint_identifier!("armada_client._enums", "RetryAction"),
            ::pyo3::type_hint_identifier!("builtins", "str")
        )
    };

    fn extract(obj: ::pyo3::Borrowed<'a, 'py, ::pyo3::PyAny>) -> ::pyo3::PyResult<Self> {
        let name: ::pyo3::pybacked::PyBackedStr = ::pyo3::types::PyAnyMethods::extract(
            &*obj,
        )?;
        let n: i32 = match &*name {
            "RETRY_ACTION_FAIL" => 1i32,
            "RETRY_ACTION_RETRY" => 2i32,
            other => {
                return ::core::result::Result::Err(
                    ::pyo3::exceptions::PyValueError::new_err(
                        ::std::format!(
                            "invalid RetryAction: {:?}; expected one of: RETRY_ACTION_FAIL, RETRY_ACTION_RETRY",
                            other
                        ),
                    ),
                );
            }
        };
        ::core::result::Result::Ok(
            Self(
                <super::api::RetryAction as ::buffa::Enumeration>::from_i32(n)
                    .unwrap_or_default(),
            ),
        )
    }
}

impl<'py> ::pyo3::IntoPyObject<'py> for PyRetryAction {
    type Target = ::pyo3::PyAny;
    type Output = ::pyo3::Bound<'py, ::pyo3::PyAny>;
    type Error = ::pyo3::PyErr;
    const OUTPUT_TYPE: ::pyo3::inspect::PyStaticExpr = ::pyo3::type_hint_identifier!(
        "armada_client._enums", "RetryAction"
    );
    fn into_pyobject(self, py: ::pyo3::Python<'py>) -> ::pyo3::PyResult<Self::Output> {
        static CLASS: ::pyo3::sync::PyOnceLock<::pyo3::Py<::pyo3::types::PyType>> = ::pyo3::sync::PyOnceLock::new();
        let class = CLASS.import(py, "armada_client._enums", "RetryAction")?;
        let name = self
            .__name()
            .ok_or_else(|| {
                ::pyo3::exceptions::PyValueError::new_err(
                    ::std::format!(
                        "RetryAction value {} has no Python member", <
                        super::api::RetryAction as ::buffa::Enumeration > ::to_i32(& self
                        .0)
                    ),
                )
            })?;
        ::pyo3::types::PyAnyMethods::getattr(class.as_any(), name)
    }
}

/// A member of `armada_client._enums.ServiceType`, or its name.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PyServiceType(pub super::api::ServiceType);
impl PyServiceType {
    /// The name of the value, or `None` for a value without a Python member.
    fn __name(&self) -> ::core::option::Option<&'static str> {
        match <super::api::ServiceType as ::buffa::Enumeration>::to_i32(&self.0) {
            0i32 => ::core::option::Option::Some("NodePort"),
            1i32 => ::core::option::Option::Some("Headless"),
            _ => ::core::option::Option::None,
        }
    }
}

impl ::core::convert::From<super::api::ServiceType> for PyServiceType {
    fn from(value: super::api::ServiceType) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyServiceType> for super::api::ServiceType {
    fn from(value: PyServiceType) -> Self {
        value.0
    }
}

impl<'a, 'py> ::pyo3::FromPyObject<'a, 'py> for PyServiceType {
    type Error = ::pyo3::PyErr;
    const INPUT_TYPE: ::pyo3::inspect::PyStaticExpr = {
        use ::pyo3::type_hint_union;
        type_hint_union!(
            ::pyo3::type_hint_identifier!("armada_client._enums", "ServiceType"),
            ::pyo3::type_hint_identifier!("builtins", "str")
        )
    };

    fn extract(obj: ::pyo3::Borrowed<'a, 'py, ::pyo3::PyAny>) -> ::pyo3::PyResult<Self> {
        let name: ::pyo3::pybacked::PyBackedStr = ::pyo3::types::PyAnyMethods::extract(
            &*obj,
        )?;
        let n: i32 = match &*name {
            "NodePort" => 0i32,
            "Headless" => 1i32,
            other => {
                return ::core::result::Result::Err(
                    ::pyo3::exceptions::PyValueError::new_err(
                        ::std::format!(
                            "invalid ServiceType: {:?}; expected one of: NodePort, Headless",
                            other
                        ),
                    ),
                );
            }
        };
        ::core::result::Result::Ok(
            Self(
                <super::api::ServiceType as ::buffa::Enumeration>::from_i32(n)
                    .unwrap_or_default(),
            ),
        )
    }
}

impl<'py> ::pyo3::IntoPyObject<'py> for PyServiceType {
    type Target = ::pyo3::PyAny;
    type Output = ::pyo3::Bound<'py, ::pyo3::PyAny>;
    type Error = ::pyo3::PyErr;
    const OUTPUT_TYPE: ::pyo3::inspect::PyStaticExpr = ::pyo3::type_hint_identifier!(
        "armada_client._enums", "ServiceType"
    );
    fn into_pyobject(self, py: ::pyo3::Python<'py>) -> ::pyo3::PyResult<Self::Output> {
        static CLASS: ::pyo3::sync::PyOnceLock<::pyo3::Py<::pyo3::types::PyType>> = ::pyo3::sync::PyOnceLock::new();
        let class = CLASS.import(py, "armada_client._enums", "ServiceType")?;
        let name = self
            .__name()
            .ok_or_else(|| {
                ::pyo3::exceptions::PyValueError::new_err(
                    ::std::format!(
                        "ServiceType value {} has no Python member", <
                        super::api::ServiceType as ::buffa::Enumeration > ::to_i32(& self
                        .0)
                    ),
                )
            })?;
        ::pyo3::types::PyAnyMethods::getattr(class.as_any(), name)
    }
}

#[::pyo3::pyclass(
    name = "ActiveQueues",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyActiveQueues(pub super::api::ActiveQueues);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyActiveQueues {
    #[getter]
    fn queues(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.queues.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("queues", false)])
    }
}

impl ::core::convert::From<super::api::ActiveQueues> for PyActiveQueues {
    fn from(value: super::api::ActiveQueues) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyActiveQueues> for super::api::ActiveQueues {
    fn from(value: PyActiveQueues) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "BatchQueueCreateResponse",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyBatchQueueCreateResponse(pub super::api::BatchQueueCreateResponse);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyBatchQueueCreateResponse {
    #[getter]
    fn failed_queues(&self) -> ::std::vec::Vec<PyQueueCreateResponse> {
        self.0.failed_queues.iter().cloned().map(PyQueueCreateResponse::from).collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("failed_queues", false)])
    }
}

impl ::core::convert::From<super::api::BatchQueueCreateResponse>
for PyBatchQueueCreateResponse {
    fn from(value: super::api::BatchQueueCreateResponse) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyBatchQueueCreateResponse>
for super::api::BatchQueueCreateResponse {
    fn from(value: PyBatchQueueCreateResponse) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "BatchQueueUpdateResponse",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyBatchQueueUpdateResponse(pub super::api::BatchQueueUpdateResponse);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyBatchQueueUpdateResponse {
    #[getter]
    fn failed_queues(&self) -> ::std::vec::Vec<PyQueueUpdateResponse> {
        self.0.failed_queues.iter().cloned().map(PyQueueUpdateResponse::from).collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("failed_queues", false)])
    }
}

impl ::core::convert::From<super::api::BatchQueueUpdateResponse>
for PyBatchQueueUpdateResponse {
    fn from(value: super::api::BatchQueueUpdateResponse) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyBatchQueueUpdateResponse>
for super::api::BatchQueueUpdateResponse {
    fn from(value: PyBatchQueueUpdateResponse) -> Self {
        value.0
    }
}

/// swagger:model
#[::pyo3::pyclass(
    name = "CancellationResult",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyCancellationResult(pub super::api::CancellationResult);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyCancellationResult {
    #[getter]
    fn cancelled_ids(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.cancelled_ids.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("cancelled_ids", false)])
    }
}

impl ::core::convert::From<super::api::CancellationResult> for PyCancellationResult {
    fn from(value: super::api::CancellationResult) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyCancellationResult> for super::api::CancellationResult {
    fn from(value: PyCancellationResult) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "ContainerStatus",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyContainerStatus(pub super::api::ContainerStatus);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyContainerStatus {
    #[getter]
    fn name(&self) -> ::std::string::String {
        self.0.name.clone()
    }

    #[getter]
    fn exit_code(&self) -> i32 {
        self.0.exit_code
    }

    #[getter]
    fn message(&self) -> ::std::string::String {
        self.0.message.clone()
    }

    #[getter]
    fn reason(&self) -> ::std::string::String {
        self.0.reason.clone()
    }

    #[getter]
    fn cause(&self) -> PyCause {
        PyCause::from(self.0.cause.as_known().unwrap_or_default())
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("name", false),
                ("exit_code", false),
                ("message", false),
                ("reason", false),
                ("cause", false),
            ],
        )
    }
}

impl ::core::convert::From<super::api::ContainerStatus> for PyContainerStatus {
    fn from(value: super::api::ContainerStatus) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyContainerStatus> for super::api::ContainerStatus {
    fn from(value: PyContainerStatus) -> Self {
        value.0
    }
}

/// Indicates the end of streams
#[::pyo3::pyclass(
    name = "EndMarker",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyEndMarker(pub super::api::EndMarker);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyEndMarker {
    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[])
    }
}

impl ::core::convert::From<super::api::EndMarker> for PyEndMarker {
    fn from(value: super::api::EndMarker) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyEndMarker> for super::api::EndMarker {
    fn from(value: PyEndMarker) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "EventMessage",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyEventMessage(pub super::api::EventMessage);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyEventMessage {
    #[getter]
    fn submitted(&self) -> ::core::option::Option<PyJobSubmittedEvent> {
        match &self.0.events {
            ::core::option::Option::Some(
                super::api::event_message::Events::Submitted(value),
            ) => {
                ::core::option::Option::Some(
                    <PyJobSubmittedEvent>::from((**value).clone()),
                )
            }
            _ => ::core::option::Option::None,
        }
    }

    #[getter]
    fn queued(&self) -> ::core::option::Option<PyJobQueuedEvent> {
        match &self.0.events {
            ::core::option::Option::Some(
                super::api::event_message::Events::Queued(value),
            ) => {
                ::core::option::Option::Some(<PyJobQueuedEvent>::from((**value).clone()))
            }
            _ => ::core::option::Option::None,
        }
    }

    #[getter]
    fn leased(&self) -> ::core::option::Option<PyJobLeasedEvent> {
        match &self.0.events {
            ::core::option::Option::Some(
                super::api::event_message::Events::Leased(value),
            ) => {
                ::core::option::Option::Some(<PyJobLeasedEvent>::from((**value).clone()))
            }
            _ => ::core::option::Option::None,
        }
    }

    #[getter]
    fn lease_returned(&self) -> ::core::option::Option<PyJobLeaseReturnedEvent> {
        match &self.0.events {
            ::core::option::Option::Some(
                super::api::event_message::Events::LeaseReturned(value),
            ) => {
                ::core::option::Option::Some(
                    <PyJobLeaseReturnedEvent>::from((**value).clone()),
                )
            }
            _ => ::core::option::Option::None,
        }
    }

    #[getter]
    fn lease_expired(&self) -> ::core::option::Option<PyJobLeaseExpiredEvent> {
        match &self.0.events {
            ::core::option::Option::Some(
                super::api::event_message::Events::LeaseExpired(value),
            ) => {
                ::core::option::Option::Some(
                    <PyJobLeaseExpiredEvent>::from((**value).clone()),
                )
            }
            _ => ::core::option::Option::None,
        }
    }

    #[getter]
    fn pending(&self) -> ::core::option::Option<PyJobPendingEvent> {
        match &self.0.events {
            ::core::option::Option::Some(
                super::api::event_message::Events::Pending(value),
            ) => {
                ::core::option::Option::Some(
                    <PyJobPendingEvent>::from((**value).clone()),
                )
            }
            _ => ::core::option::Option::None,
        }
    }

    #[getter]
    fn running(&self) -> ::core::option::Option<PyJobRunningEvent> {
        match &self.0.events {
            ::core::option::Option::Some(
                super::api::event_message::Events::Running(value),
            ) => {
                ::core::option::Option::Some(
                    <PyJobRunningEvent>::from((**value).clone()),
                )
            }
            _ => ::core::option::Option::None,
        }
    }

    #[getter]
    fn failed(&self) -> ::core::option::Option<PyJobFailedEvent> {
        match &self.0.events {
            ::core::option::Option::Some(
                super::api::event_message::Events::Failed(value),
            ) => {
                ::core::option::Option::Some(<PyJobFailedEvent>::from((**value).clone()))
            }
            _ => ::core::option::Option::None,
        }
    }

    #[getter]
    fn succeeded(&self) -> ::core::option::Option<PyJobSucceededEvent> {
        match &self.0.events {
            ::core::option::Option::Some(
                super::api::event_message::Events::Succeeded(value),
            ) => {
                ::core::option::Option::Some(
                    <PyJobSucceededEvent>::from((**value).clone()),
                )
            }
            _ => ::core::option::Option::None,
        }
    }

    #[getter]
    fn reprioritized(&self) -> ::core::option::Option<PyJobReprioritizedEvent> {
        match &self.0.events {
            ::core::option::Option::Some(
                super::api::event_message::Events::Reprioritized(value),
            ) => {
                ::core::option::Option::Some(
                    <PyJobReprioritizedEvent>::from((**value).clone()),
                )
            }
            _ => ::core::option::Option::None,
        }
    }

    #[getter]
    fn cancelling(&self) -> ::core::option::Option<PyJobCancellingEvent> {
        match &self.0.events {
            ::core::option::Option::Some(
                super::api::event_message::Events::Cancelling(value),
            ) => {
                ::core::option::Option::Some(
                    <PyJobCancellingEvent>::from((**value).clone()),
                )
            }
            _ => ::core::option::Option::None,
        }
    }

    #[getter]
    fn cancelled(&self) -> ::core::option::Option<PyJobCancelledEvent> {
        match &self.0.events {
            ::core::option::Option::Some(
                super::api::event_message::Events::Cancelled(value),
            ) => {
                ::core::option::Option::Some(
                    <PyJobCancelledEvent>::from((**value).clone()),
                )
            }
            _ => ::core::option::Option::None,
        }
    }

    #[getter]
    fn utilisation(&self) -> ::core::option::Option<PyJobUtilisationEvent> {
        match &self.0.events {
            ::core::option::Option::Some(
                super::api::event_message::Events::Utilisation(value),
            ) => {
                ::core::option::Option::Some(
                    <PyJobUtilisationEvent>::from((**value).clone()),
                )
            }
            _ => ::core::option::Option::None,
        }
    }

    #[getter]
    fn ingress_info(&self) -> ::core::option::Option<PyJobIngressInfoEvent> {
        match &self.0.events {
            ::core::option::Option::Some(
                super::api::event_message::Events::IngressInfo(value),
            ) => {
                ::core::option::Option::Some(
                    <PyJobIngressInfoEvent>::from((**value).clone()),
                )
            }
            _ => ::core::option::Option::None,
        }
    }

    #[getter]
    fn reprioritizing(&self) -> ::core::option::Option<PyJobReprioritizingEvent> {
        match &self.0.events {
            ::core::option::Option::Some(
                super::api::event_message::Events::Reprioritizing(value),
            ) => {
                ::core::option::Option::Some(
                    <PyJobReprioritizingEvent>::from((**value).clone()),
                )
            }
            _ => ::core::option::Option::None,
        }
    }

    #[getter]
    fn preempted(&self) -> ::core::option::Option<PyJobPreemptedEvent> {
        match &self.0.events {
            ::core::option::Option::Some(
                super::api::event_message::Events::Preempted(value),
            ) => {
                ::core::option::Option::Some(
                    <PyJobPreemptedEvent>::from((**value).clone()),
                )
            }
            _ => ::core::option::Option::None,
        }
    }

    #[getter]
    fn preempting(&self) -> ::core::option::Option<PyJobPreemptingEvent> {
        match &self.0.events {
            ::core::option::Option::Some(
                super::api::event_message::Events::Preempting(value),
            ) => {
                ::core::option::Option::Some(
                    <PyJobPreemptingEvent>::from((**value).clone()),
                )
            }
            _ => ::core::option::Option::None,
        }
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("submitted", false),
                ("queued", false),
                ("leased", false),
                ("lease_returned", false),
                ("lease_expired", false),
                ("pending", false),
                ("running", false),
                ("failed", false),
                ("succeeded", false),
                ("reprioritized", false),
                ("cancelling", false),
                ("cancelled", false),
                ("utilisation", false),
                ("ingress_info", false),
                ("reprioritizing", false),
                ("preempted", false),
                ("preempting", false),
            ],
        )
    }
}

impl ::core::convert::From<super::api::EventMessage> for PyEventMessage {
    fn from(value: super::api::EventMessage) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyEventMessage> for super::api::EventMessage {
    fn from(value: PyEventMessage) -> Self {
        value.0
    }
}

/// swagger:model
#[::pyo3::pyclass(
    name = "EventStreamMessage",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyEventStreamMessage(pub super::api::EventStreamMessage);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyEventStreamMessage {
    #[getter]
    fn id(&self) -> ::std::string::String {
        self.0.id.clone()
    }

    #[getter]
    fn message(&self) -> ::core::option::Option<PyEventMessage> {
        self.0.message.clone().into_option().map(PyEventMessage::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("id", false), ("message", false)])
    }
}

impl ::core::convert::From<super::api::EventStreamMessage> for PyEventStreamMessage {
    fn from(value: super::api::EventStreamMessage) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyEventStreamMessage> for super::api::EventStreamMessage {
    fn from(value: PyEventStreamMessage) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "GetActiveQueuesResponse",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyGetActiveQueuesResponse(pub super::api::GetActiveQueuesResponse);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyGetActiveQueuesResponse {
    #[getter]
    fn active_queues_by_pool(
        &self,
    ) -> ::std::collections::HashMap<::std::string::String, PyActiveQueues> {
        self.0
            .active_queues_by_pool
            .iter()
            .map(|(k, v)| (k.clone(), PyActiveQueues::from(v.clone())))
            .collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("active_queues_by_pool", false)])
    }
}

impl ::core::convert::From<super::api::GetActiveQueuesResponse>
for PyGetActiveQueuesResponse {
    fn from(value: super::api::GetActiveQueuesResponse) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyGetActiveQueuesResponse>
for super::api::GetActiveQueuesResponse {
    fn from(value: PyGetActiveQueuesResponse) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "HealthCheckResponse",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyHealthCheckResponse(pub super::api::HealthCheckResponse);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyHealthCheckResponse {
    /// The class `HealthCheckResponseServingStatus`.
    #[classattr]
    #[pyo3(name = "ServingStatus")]
    fn __nested_serving_status(
        py: ::pyo3::Python<'_>,
    ) -> ::pyo3::PyResult<PyNestedClass<PyHealthCheckResponseServingStatus>> {
        ::core::result::Result::Ok(
            PyNestedClass(
                {
                    static CLASS: ::pyo3::sync::PyOnceLock<
                        ::pyo3::Py<::pyo3::types::PyType>,
                    > = ::pyo3::sync::PyOnceLock::new();
                    CLASS
                        .import(
                            py,
                            "armada_client._enums",
                            "HealthCheckResponseServingStatus",
                        )?
                        .clone()
                        .unbind()
                },
                ::core::marker::PhantomData,
            ),
        )
    }

    #[getter]
    fn status(&self) -> PyHealthCheckResponseServingStatus {
        PyHealthCheckResponseServingStatus::from(
            self.0.status.as_known().unwrap_or_default(),
        )
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("status", false)])
    }
}

impl ::core::convert::From<super::api::HealthCheckResponse> for PyHealthCheckResponse {
    fn from(value: super::api::HealthCheckResponse) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyHealthCheckResponse> for super::api::HealthCheckResponse {
    fn from(value: PyHealthCheckResponse) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "IngressConfig",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyIngressConfig(pub super::api::IngressConfig);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyIngressConfig {
    #[new]
    #[pyo3(
        signature = (
            *,
            r#type = None,
            ports = None,
            annotations = None,
            tls_enabled = None,
            cert_name = None,
            use_cluster_ip = None
        )
    )]
    fn new(
        r#type: ::core::option::Option<PyIngressType>,
        ports: ::core::option::Option<::std::vec::Vec<u32>>,
        annotations: ::core::option::Option<
            ::std::collections::HashMap<::std::string::String, ::std::string::String>,
        >,
        tls_enabled: ::core::option::Option<bool>,
        cert_name: ::core::option::Option<::std::string::String>,
        use_cluster_ip: ::core::option::Option<bool>,
    ) -> Self {
        let mut inner = <super::api::IngressConfig as ::core::default::Default>::default();
        if let ::core::option::Option::Some(value) = r#type {
            inner.r#type = ::buffa::EnumValue::Known(
                <super::api::IngressType as ::core::convert::From<_>>::from(value),
            );
        }
        if let ::core::option::Option::Some(value) = ports {
            inner.ports = value;
        }
        if let ::core::option::Option::Some(value) = annotations {
            inner.annotations = value.into_iter().collect();
        }
        if let ::core::option::Option::Some(value) = tls_enabled {
            inner.tls_enabled = value;
        }
        if let ::core::option::Option::Some(value) = cert_name {
            inner.cert_name = value;
        }
        if let ::core::option::Option::Some(value) = use_cluster_ip {
            inner.use_cluster_ip = value;
        }
        Self(inner)
    }

    #[getter]
    fn r#type(&self) -> PyIngressType {
        PyIngressType::from(self.0.r#type.as_known().unwrap_or_default())
    }

    #[getter]
    fn ports(&self) -> ::std::vec::Vec<u32> {
        self.0.ports.clone()
    }

    #[getter]
    fn annotations(
        &self,
    ) -> ::std::collections::HashMap<::std::string::String, ::std::string::String> {
        self.0
            .annotations
            .iter()
            .map(|(k, v)| (
                ::core::clone::Clone::clone(k),
                ::core::clone::Clone::clone(v),
            ))
            .collect()
    }

    #[getter]
    fn tls_enabled(&self) -> bool {
        self.0.tls_enabled
    }

    #[getter]
    fn cert_name(&self) -> ::std::string::String {
        self.0.cert_name.clone()
    }

    #[getter]
    fn use_cluster_ip(&self) -> bool {
        self.0.use_cluster_ip
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("type", false),
                ("ports", false),
                ("annotations", false),
                ("tls_enabled", false),
                ("cert_name", false),
                ("use_cluster_ip", false),
            ],
        )
    }
}

impl ::core::convert::From<super::api::IngressConfig> for PyIngressConfig {
    fn from(value: super::api::IngressConfig) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyIngressConfig> for super::api::IngressConfig {
    fn from(value: PyIngressConfig) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "Job",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyJob(pub super::api::Job);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyJob {
    #[getter]
    fn id(&self) -> ::std::string::String {
        self.0.id.clone()
    }

    #[getter]
    fn client_id(&self) -> ::std::string::String {
        self.0.client_id.clone()
    }

    #[getter]
    fn job_set_id(&self) -> ::std::string::String {
        self.0.job_set_id.clone()
    }

    #[getter]
    fn queue(&self) -> ::std::string::String {
        self.0.queue.clone()
    }

    #[getter]
    fn namespace(&self) -> ::std::string::String {
        self.0.namespace.clone()
    }

    #[getter]
    fn labels(
        &self,
    ) -> ::std::collections::HashMap<::std::string::String, ::std::string::String> {
        self.0
            .labels
            .iter()
            .map(|(k, v)| (
                ::core::clone::Clone::clone(k),
                ::core::clone::Clone::clone(v),
            ))
            .collect()
    }

    #[getter]
    fn annotations(
        &self,
    ) -> ::std::collections::HashMap<::std::string::String, ::std::string::String> {
        self.0
            .annotations
            .iter()
            .map(|(k, v)| (
                ::core::clone::Clone::clone(k),
                ::core::clone::Clone::clone(v),
            ))
            .collect()
    }

    #[getter]
    fn required_node_labels(
        &self,
    ) -> ::std::collections::HashMap<::std::string::String, ::std::string::String> {
        self.0
            .required_node_labels
            .iter()
            .map(|(k, v)| (
                ::core::clone::Clone::clone(k),
                ::core::clone::Clone::clone(v),
            ))
            .collect()
    }

    #[getter]
    fn owner(&self) -> ::std::string::String {
        self.0.owner.clone()
    }

    #[getter]
    fn queue_ownership_user_groups(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.queue_ownership_user_groups.clone()
    }

    #[getter]
    fn compressed_queue_ownership_user_groups(&self) -> ::std::borrow::Cow<'_, [u8]> {
        ::std::borrow::Cow::Borrowed(&self.0.compressed_queue_ownership_user_groups)
    }

    #[getter]
    fn priority(&self) -> f64 {
        self.0.priority
    }

    /// Use PodSpecs instead
    #[getter]
    fn pod_spec(&self) -> ::core::option::Option<PyPodSpec> {
        self.0.pod_spec.clone().into_option().map(PyPodSpec::from)
    }

    #[getter]
    fn pod_specs(&self) -> ::std::vec::Vec<PyPodSpec> {
        self.0.pod_specs.iter().cloned().map(PyPodSpec::from).collect()
    }

    /// Resource requests and limits necessary for scheduling the main pod of this job.
    /// The requests and limits herein are set to:
    ///
    /// max(
    ///
    /// sum across all containers,
    /// max over all init containers,
    ///
    /// )
    ///
    /// This is because containers run in parallel, whereas initContainers run serially.
    /// This field is populated automatically at submission.
    /// Submitting a job with this field already populated results in an error.
    #[getter]
    fn scheduling_resource_requirements(
        &self,
    ) -> ::core::option::Option<PyResourceRequirements> {
        self.0
            .scheduling_resource_requirements
            .clone()
            .into_option()
            .map(PyResourceRequirements::from)
    }

    #[getter]
    fn created(&self) -> ::core::option::Option<PyTimestamp> {
        self.0.created.clone().into_option().map(PyTimestamp::from)
    }

    /// Services can be provided either as Armada-specific config objects or as proper k8s objects.
    /// These options are exclusive, i.e., if either ingress or services is provided,
    /// then neither of k8s_ingress or k8s_service can be provided, and vice versa.
    #[getter]
    fn ingress(&self) -> ::std::vec::Vec<PyIngressConfig> {
        self.0.ingress.iter().cloned().map(PyIngressConfig::from).collect()
    }

    #[getter]
    fn services(&self) -> ::std::vec::Vec<PyServiceConfig> {
        self.0.services.iter().cloned().map(PyServiceConfig::from).collect()
    }

    #[getter]
    fn k8s_ingress(&self) -> ::std::vec::Vec<PyIngress> {
        self.0.k8s_ingress.iter().cloned().map(PyIngress::from).collect()
    }

    #[getter]
    fn k8s_service(&self) -> ::std::vec::Vec<PyService> {
        self.0.k8s_service.iter().cloned().map(PyService::from).collect()
    }

    /// Indicates which scheduler should manage this job.
    /// If empty, the default scheduler is used.
    #[getter]
    fn scheduler(&self) -> ::std::string::String {
        self.0.scheduler.clone()
    }

    /// URI identifying this job in an external system (e.g. Airflow).
    /// Populated from JobSubmitRequestItem.external_job_uri, or from the
    /// "armadaproject.io/externalJobUri" annotation if that was not set. Empty if the job has neither.
    #[getter]
    fn external_job_uri(&self) -> ::std::string::String {
        self.0.external_job_uri.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("id", false),
                ("client_id", false),
                ("job_set_id", false),
                ("queue", false),
                ("namespace", false),
                ("labels", false),
                ("annotations", false),
                ("required_node_labels", false),
                ("owner", false),
                ("queue_ownership_user_groups", false),
                ("compressed_queue_ownership_user_groups", false),
                ("priority", false),
                ("pod_spec", false),
                ("pod_specs", false),
                ("scheduling_resource_requirements", false),
                ("created", false),
                ("ingress", false),
                ("services", false),
                ("k8s_ingress", false),
                ("k8s_service", false),
                ("scheduler", false),
                ("external_job_uri", false),
            ],
        )
    }
}

impl ::core::convert::From<super::api::Job> for PyJob {
    fn from(value: super::api::Job) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyJob> for super::api::Job {
    fn from(value: PyJob) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "JobCancelledEvent",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyJobCancelledEvent(pub super::api::JobCancelledEvent);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyJobCancelledEvent {
    #[getter]
    fn job_id(&self) -> ::std::string::String {
        self.0.job_id.clone()
    }

    #[getter]
    fn job_set_id(&self) -> ::std::string::String {
        self.0.job_set_id.clone()
    }

    #[getter]
    fn queue(&self) -> ::std::string::String {
        self.0.queue.clone()
    }

    #[getter]
    fn created(&self) -> ::core::option::Option<PyTimestamp> {
        self.0.created.clone().into_option().map(PyTimestamp::from)
    }

    #[getter]
    fn requestor(&self) -> ::std::string::String {
        self.0.requestor.clone()
    }

    #[getter]
    fn reason(&self) -> ::std::string::String {
        self.0.reason.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("job_id", false),
                ("job_set_id", false),
                ("queue", false),
                ("created", false),
                ("requestor", false),
                ("reason", false),
            ],
        )
    }
}

impl ::core::convert::From<super::api::JobCancelledEvent> for PyJobCancelledEvent {
    fn from(value: super::api::JobCancelledEvent) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyJobCancelledEvent> for super::api::JobCancelledEvent {
    fn from(value: PyJobCancelledEvent) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "JobCancellingEvent",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyJobCancellingEvent(pub super::api::JobCancellingEvent);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyJobCancellingEvent {
    #[getter]
    fn job_id(&self) -> ::std::string::String {
        self.0.job_id.clone()
    }

    #[getter]
    fn job_set_id(&self) -> ::std::string::String {
        self.0.job_set_id.clone()
    }

    #[getter]
    fn queue(&self) -> ::std::string::String {
        self.0.queue.clone()
    }

    #[getter]
    fn created(&self) -> ::core::option::Option<PyTimestamp> {
        self.0.created.clone().into_option().map(PyTimestamp::from)
    }

    #[getter]
    fn requestor(&self) -> ::std::string::String {
        self.0.requestor.clone()
    }

    #[getter]
    fn reason(&self) -> ::std::string::String {
        self.0.reason.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("job_id", false),
                ("job_set_id", false),
                ("queue", false),
                ("created", false),
                ("requestor", false),
                ("reason", false),
            ],
        )
    }
}

impl ::core::convert::From<super::api::JobCancellingEvent> for PyJobCancellingEvent {
    fn from(value: super::api::JobCancellingEvent) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyJobCancellingEvent> for super::api::JobCancellingEvent {
    fn from(value: PyJobCancellingEvent) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "JobDetails",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyJobDetails(pub super::api::JobDetails);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyJobDetails {
    #[getter]
    fn job_id(&self) -> ::std::string::String {
        self.0.job_id.clone()
    }

    #[getter]
    fn queue(&self) -> ::std::string::String {
        self.0.queue.clone()
    }

    #[getter]
    fn jobset(&self) -> ::std::string::String {
        self.0.jobset.clone()
    }

    #[getter]
    fn namespace(&self) -> ::std::string::String {
        self.0.namespace.clone()
    }

    #[getter]
    fn state(&self) -> PyJobState {
        PyJobState::from(self.0.state.as_known().unwrap_or_default())
    }

    #[getter]
    fn submitted_ts(&self) -> ::core::option::Option<PyTimestamp> {
        self.0.submitted_ts.clone().into_option().map(PyTimestamp::from)
    }

    #[getter]
    fn cancel_ts(&self) -> ::core::option::Option<PyTimestamp> {
        self.0.cancel_ts.clone().into_option().map(PyTimestamp::from)
    }

    #[getter]
    fn cancel_reason(&self) -> ::std::string::String {
        self.0.cancel_reason.clone()
    }

    #[getter]
    fn last_transition_ts(&self) -> ::core::option::Option<PyTimestamp> {
        self.0.last_transition_ts.clone().into_option().map(PyTimestamp::from)
    }

    #[getter]
    fn latest_run_id(&self) -> ::std::string::String {
        self.0.latest_run_id.clone()
    }

    /// Only filled in if expand_job_spec is true
    #[getter]
    fn job_spec(&self) -> ::core::option::Option<PyJob> {
        self.0.job_spec.clone().into_option().map(PyJob::from)
    }

    /// Only filled in if expand_job_run is true;
    #[getter]
    fn job_runs(&self) -> ::std::vec::Vec<PyJobRunDetails> {
        self.0.job_runs.iter().cloned().map(PyJobRunDetails::from).collect()
    }

    #[getter]
    fn cancel_user(&self) -> ::std::string::String {
        self.0.cancel_user.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("job_id", false),
                ("queue", false),
                ("jobset", false),
                ("namespace", false),
                ("state", false),
                ("submitted_ts", false),
                ("cancel_ts", false),
                ("cancel_reason", false),
                ("last_transition_ts", false),
                ("latest_run_id", false),
                ("job_spec", false),
                ("job_runs", false),
                ("cancel_user", false),
            ],
        )
    }
}

impl ::core::convert::From<super::api::JobDetails> for PyJobDetails {
    fn from(value: super::api::JobDetails) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyJobDetails> for super::api::JobDetails {
    fn from(value: PyJobDetails) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "JobDetailsResponse",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyJobDetailsResponse(pub super::api::JobDetailsResponse);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyJobDetailsResponse {
    #[getter]
    fn job_details(
        &self,
    ) -> ::std::collections::HashMap<::std::string::String, PyJobDetails> {
        self.0
            .job_details
            .iter()
            .map(|(k, v)| (k.clone(), PyJobDetails::from(v.clone())))
            .collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("job_details", false)])
    }
}

impl ::core::convert::From<super::api::JobDetailsResponse> for PyJobDetailsResponse {
    fn from(value: super::api::JobDetailsResponse) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyJobDetailsResponse> for super::api::JobDetailsResponse {
    fn from(value: PyJobDetailsResponse) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "JobErrorsResponse",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyJobErrorsResponse(pub super::api::JobErrorsResponse);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyJobErrorsResponse {
    #[getter]
    fn job_errors(
        &self,
    ) -> ::std::collections::HashMap<::std::string::String, ::std::string::String> {
        self.0
            .job_errors
            .iter()
            .map(|(k, v)| (
                ::core::clone::Clone::clone(k),
                ::core::clone::Clone::clone(v),
            ))
            .collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("job_errors", false)])
    }
}

impl ::core::convert::From<super::api::JobErrorsResponse> for PyJobErrorsResponse {
    fn from(value: super::api::JobErrorsResponse) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyJobErrorsResponse> for super::api::JobErrorsResponse {
    fn from(value: PyJobErrorsResponse) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "JobFailedEvent",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyJobFailedEvent(pub super::api::JobFailedEvent);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyJobFailedEvent {
    #[getter]
    fn job_id(&self) -> ::std::string::String {
        self.0.job_id.clone()
    }

    #[getter]
    fn job_set_id(&self) -> ::std::string::String {
        self.0.job_set_id.clone()
    }

    #[getter]
    fn queue(&self) -> ::std::string::String {
        self.0.queue.clone()
    }

    #[getter]
    fn created(&self) -> ::core::option::Option<PyTimestamp> {
        self.0.created.clone().into_option().map(PyTimestamp::from)
    }

    #[getter]
    fn cluster_id(&self) -> ::std::string::String {
        self.0.cluster_id.clone()
    }

    #[getter]
    fn reason(&self) -> ::std::string::String {
        self.0.reason.clone()
    }

    #[getter]
    fn exit_codes(&self) -> ::std::collections::HashMap<::std::string::String, i32> {
        self.0
            .exit_codes
            .iter()
            .map(|(k, v)| (
                ::core::clone::Clone::clone(k),
                ::core::clone::Clone::clone(v),
            ))
            .collect()
    }

    #[getter]
    fn kubernetes_id(&self) -> ::std::string::String {
        self.0.kubernetes_id.clone()
    }

    #[getter]
    fn node_name(&self) -> ::std::string::String {
        self.0.node_name.clone()
    }

    /// pod_number is always 0, because the executor creates one pod for each run. Use pod_name.
    #[getter]
    fn pod_number(&self) -> i32 {
        self.0.pod_number
    }

    #[getter]
    fn pod_name(&self) -> ::std::string::String {
        self.0.pod_name.clone()
    }

    #[getter]
    fn pod_namespace(&self) -> ::std::string::String {
        self.0.pod_namespace.clone()
    }

    #[getter]
    fn container_statuses(&self) -> ::std::vec::Vec<PyContainerStatus> {
        self.0.container_statuses.iter().cloned().map(PyContainerStatus::from).collect()
    }

    #[getter]
    fn cause(&self) -> PyCause {
        PyCause::from(self.0.cause.as_known().unwrap_or_default())
    }

    #[getter]
    fn failure_category(&self) -> ::std::string::String {
        self.0.failure_category.clone()
    }

    #[getter]
    fn failure_subcategory(&self) -> ::std::string::String {
        self.0.failure_subcategory.clone()
    }

    /// retryable indicates the scheduler emitted this failure for an
    /// intermediate (non-terminal) run that will be retried. When true,
    /// a subsequent leased/succeeded/failed event for the same job is
    /// expected. Default false preserves the prior behavior where every
    /// emitted JobFailedEvent was terminal.
    #[getter]
    fn retryable(&self) -> bool {
        self.0.retryable
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("job_id", false),
                ("job_set_id", false),
                ("queue", false),
                ("created", false),
                ("cluster_id", false),
                ("reason", false),
                ("exit_codes", false),
                ("kubernetes_id", false),
                ("node_name", false),
                ("pod_number", false),
                ("pod_name", false),
                ("pod_namespace", false),
                ("container_statuses", false),
                ("cause", false),
                ("failure_category", false),
                ("failure_subcategory", false),
                ("retryable", false),
            ],
        )
    }
}

impl ::core::convert::From<super::api::JobFailedEvent> for PyJobFailedEvent {
    fn from(value: super::api::JobFailedEvent) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyJobFailedEvent> for super::api::JobFailedEvent {
    fn from(value: PyJobFailedEvent) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "JobIngressInfoEvent",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyJobIngressInfoEvent(pub super::api::JobIngressInfoEvent);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyJobIngressInfoEvent {
    #[getter]
    fn job_id(&self) -> ::std::string::String {
        self.0.job_id.clone()
    }

    #[getter]
    fn job_set_id(&self) -> ::std::string::String {
        self.0.job_set_id.clone()
    }

    #[getter]
    fn queue(&self) -> ::std::string::String {
        self.0.queue.clone()
    }

    #[getter]
    fn created(&self) -> ::core::option::Option<PyTimestamp> {
        self.0.created.clone().into_option().map(PyTimestamp::from)
    }

    #[getter]
    fn cluster_id(&self) -> ::std::string::String {
        self.0.cluster_id.clone()
    }

    #[getter]
    fn kubernetes_id(&self) -> ::std::string::String {
        self.0.kubernetes_id.clone()
    }

    #[getter]
    fn node_name(&self) -> ::std::string::String {
        self.0.node_name.clone()
    }

    /// pod_number is always 0, because the executor creates one pod for each run. Use pod_name.
    #[getter]
    fn pod_number(&self) -> i32 {
        self.0.pod_number
    }

    #[getter]
    fn pod_name(&self) -> ::std::string::String {
        self.0.pod_name.clone()
    }

    #[getter]
    fn pod_namespace(&self) -> ::std::string::String {
        self.0.pod_namespace.clone()
    }

    #[getter]
    fn ingress_addresses(
        &self,
    ) -> ::std::collections::HashMap<i32, ::std::string::String> {
        self.0
            .ingress_addresses
            .iter()
            .map(|(k, v)| (
                ::core::clone::Clone::clone(k),
                ::core::clone::Clone::clone(v),
            ))
            .collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("job_id", false),
                ("job_set_id", false),
                ("queue", false),
                ("created", false),
                ("cluster_id", false),
                ("kubernetes_id", false),
                ("node_name", false),
                ("pod_number", false),
                ("pod_name", false),
                ("pod_namespace", false),
                ("ingress_addresses", false),
            ],
        )
    }
}

impl ::core::convert::From<super::api::JobIngressInfoEvent> for PyJobIngressInfoEvent {
    fn from(value: super::api::JobIngressInfoEvent) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyJobIngressInfoEvent> for super::api::JobIngressInfoEvent {
    fn from(value: PyJobIngressInfoEvent) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "JobLeaseExpiredEvent",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyJobLeaseExpiredEvent(pub super::api::JobLeaseExpiredEvent);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyJobLeaseExpiredEvent {
    #[getter]
    fn job_id(&self) -> ::std::string::String {
        self.0.job_id.clone()
    }

    #[getter]
    fn job_set_id(&self) -> ::std::string::String {
        self.0.job_set_id.clone()
    }

    #[getter]
    fn queue(&self) -> ::std::string::String {
        self.0.queue.clone()
    }

    #[getter]
    fn created(&self) -> ::core::option::Option<PyTimestamp> {
        self.0.created.clone().into_option().map(PyTimestamp::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("job_id", false),
                ("job_set_id", false),
                ("queue", false),
                ("created", false),
            ],
        )
    }
}

impl ::core::convert::From<super::api::JobLeaseExpiredEvent> for PyJobLeaseExpiredEvent {
    fn from(value: super::api::JobLeaseExpiredEvent) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyJobLeaseExpiredEvent> for super::api::JobLeaseExpiredEvent {
    fn from(value: PyJobLeaseExpiredEvent) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "JobLeaseReturnedEvent",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyJobLeaseReturnedEvent(pub super::api::JobLeaseReturnedEvent);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyJobLeaseReturnedEvent {
    #[getter]
    fn job_id(&self) -> ::std::string::String {
        self.0.job_id.clone()
    }

    #[getter]
    fn job_set_id(&self) -> ::std::string::String {
        self.0.job_set_id.clone()
    }

    #[getter]
    fn queue(&self) -> ::std::string::String {
        self.0.queue.clone()
    }

    #[getter]
    fn created(&self) -> ::core::option::Option<PyTimestamp> {
        self.0.created.clone().into_option().map(PyTimestamp::from)
    }

    #[getter]
    fn cluster_id(&self) -> ::std::string::String {
        self.0.cluster_id.clone()
    }

    #[getter]
    fn reason(&self) -> ::std::string::String {
        self.0.reason.clone()
    }

    #[getter]
    fn kubernetes_id(&self) -> ::std::string::String {
        self.0.kubernetes_id.clone()
    }

    /// pod_number is always 0, because the executor creates one pod for each run.
    #[getter]
    fn pod_number(&self) -> i32 {
        self.0.pod_number
    }

    #[getter]
    fn run_attempted(&self) -> bool {
        self.0.run_attempted
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("job_id", false),
                ("job_set_id", false),
                ("queue", false),
                ("created", false),
                ("cluster_id", false),
                ("reason", false),
                ("kubernetes_id", false),
                ("pod_number", false),
                ("run_attempted", false),
            ],
        )
    }
}

impl ::core::convert::From<super::api::JobLeaseReturnedEvent>
for PyJobLeaseReturnedEvent {
    fn from(value: super::api::JobLeaseReturnedEvent) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyJobLeaseReturnedEvent>
for super::api::JobLeaseReturnedEvent {
    fn from(value: PyJobLeaseReturnedEvent) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "JobLeasedEvent",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyJobLeasedEvent(pub super::api::JobLeasedEvent);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyJobLeasedEvent {
    #[getter]
    fn job_id(&self) -> ::std::string::String {
        self.0.job_id.clone()
    }

    #[getter]
    fn job_set_id(&self) -> ::std::string::String {
        self.0.job_set_id.clone()
    }

    #[getter]
    fn queue(&self) -> ::std::string::String {
        self.0.queue.clone()
    }

    #[getter]
    fn created(&self) -> ::core::option::Option<PyTimestamp> {
        self.0.created.clone().into_option().map(PyTimestamp::from)
    }

    #[getter]
    fn cluster_id(&self) -> ::std::string::String {
        self.0.cluster_id.clone()
    }

    #[getter]
    fn pool(&self) -> ::std::string::String {
        self.0.pool.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("job_id", false),
                ("job_set_id", false),
                ("queue", false),
                ("created", false),
                ("cluster_id", false),
                ("pool", false),
            ],
        )
    }
}

impl ::core::convert::From<super::api::JobLeasedEvent> for PyJobLeasedEvent {
    fn from(value: super::api::JobLeasedEvent) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyJobLeasedEvent> for super::api::JobLeasedEvent {
    fn from(value: PyJobLeasedEvent) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "JobPendingEvent",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyJobPendingEvent(pub super::api::JobPendingEvent);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyJobPendingEvent {
    #[getter]
    fn job_id(&self) -> ::std::string::String {
        self.0.job_id.clone()
    }

    #[getter]
    fn job_set_id(&self) -> ::std::string::String {
        self.0.job_set_id.clone()
    }

    #[getter]
    fn queue(&self) -> ::std::string::String {
        self.0.queue.clone()
    }

    #[getter]
    fn created(&self) -> ::core::option::Option<PyTimestamp> {
        self.0.created.clone().into_option().map(PyTimestamp::from)
    }

    #[getter]
    fn cluster_id(&self) -> ::std::string::String {
        self.0.cluster_id.clone()
    }

    #[getter]
    fn kubernetes_id(&self) -> ::std::string::String {
        self.0.kubernetes_id.clone()
    }

    /// pod_number is always 0, because the executor creates one pod for each run. Use pod_name.
    #[getter]
    fn pod_number(&self) -> i32 {
        self.0.pod_number
    }

    #[getter]
    fn pod_name(&self) -> ::std::string::String {
        self.0.pod_name.clone()
    }

    #[getter]
    fn pod_namespace(&self) -> ::std::string::String {
        self.0.pod_namespace.clone()
    }

    #[getter]
    fn pool(&self) -> ::std::string::String {
        self.0.pool.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("job_id", false),
                ("job_set_id", false),
                ("queue", false),
                ("created", false),
                ("cluster_id", false),
                ("kubernetes_id", false),
                ("pod_number", false),
                ("pod_name", false),
                ("pod_namespace", false),
                ("pool", false),
            ],
        )
    }
}

impl ::core::convert::From<super::api::JobPendingEvent> for PyJobPendingEvent {
    fn from(value: super::api::JobPendingEvent) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyJobPendingEvent> for super::api::JobPendingEvent {
    fn from(value: PyJobPendingEvent) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "JobPreemptedEvent",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyJobPreemptedEvent(pub super::api::JobPreemptedEvent);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyJobPreemptedEvent {
    #[getter]
    fn job_id(&self) -> ::std::string::String {
        self.0.job_id.clone()
    }

    #[getter]
    fn job_set_id(&self) -> ::std::string::String {
        self.0.job_set_id.clone()
    }

    #[getter]
    fn queue(&self) -> ::std::string::String {
        self.0.queue.clone()
    }

    #[getter]
    fn created(&self) -> ::core::option::Option<PyTimestamp> {
        self.0.created.clone().into_option().map(PyTimestamp::from)
    }

    #[getter]
    fn cluster_id(&self) -> ::std::string::String {
        self.0.cluster_id.clone()
    }

    #[getter]
    fn run_id(&self) -> ::std::string::String {
        self.0.run_id.clone()
    }

    #[getter]
    fn preemptive_run_id(&self) -> ::std::string::String {
        self.0.preemptive_run_id.clone()
    }

    #[getter]
    fn reason(&self) -> ::std::string::String {
        self.0.reason.clone()
    }

    #[getter]
    fn preempting_job_id(&self) -> ::std::string::String {
        self.0.preempting_job_id.clone()
    }

    #[getter]
    fn requestor(&self) -> ::std::string::String {
        self.0.requestor.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("job_id", false),
                ("job_set_id", false),
                ("queue", false),
                ("created", false),
                ("cluster_id", false),
                ("run_id", false),
                ("preemptive_run_id", false),
                ("reason", false),
                ("preempting_job_id", false),
                ("requestor", false),
            ],
        )
    }
}

impl ::core::convert::From<super::api::JobPreemptedEvent> for PyJobPreemptedEvent {
    fn from(value: super::api::JobPreemptedEvent) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyJobPreemptedEvent> for super::api::JobPreemptedEvent {
    fn from(value: PyJobPreemptedEvent) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "JobPreemptingEvent",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyJobPreemptingEvent(pub super::api::JobPreemptingEvent);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyJobPreemptingEvent {
    #[getter]
    fn job_id(&self) -> ::std::string::String {
        self.0.job_id.clone()
    }

    #[getter]
    fn job_set_id(&self) -> ::std::string::String {
        self.0.job_set_id.clone()
    }

    #[getter]
    fn queue(&self) -> ::std::string::String {
        self.0.queue.clone()
    }

    #[getter]
    fn created(&self) -> ::core::option::Option<PyTimestamp> {
        self.0.created.clone().into_option().map(PyTimestamp::from)
    }

    #[getter]
    fn requestor(&self) -> ::std::string::String {
        self.0.requestor.clone()
    }

    #[getter]
    fn reason(&self) -> ::std::string::String {
        self.0.reason.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("job_id", false),
                ("job_set_id", false),
                ("queue", false),
                ("created", false),
                ("requestor", false),
                ("reason", false),
            ],
        )
    }
}

impl ::core::convert::From<super::api::JobPreemptingEvent> for PyJobPreemptingEvent {
    fn from(value: super::api::JobPreemptingEvent) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyJobPreemptingEvent> for super::api::JobPreemptingEvent {
    fn from(value: PyJobPreemptingEvent) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "JobQueuedEvent",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyJobQueuedEvent(pub super::api::JobQueuedEvent);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyJobQueuedEvent {
    #[getter]
    fn job_id(&self) -> ::std::string::String {
        self.0.job_id.clone()
    }

    #[getter]
    fn job_set_id(&self) -> ::std::string::String {
        self.0.job_set_id.clone()
    }

    #[getter]
    fn queue(&self) -> ::std::string::String {
        self.0.queue.clone()
    }

    #[getter]
    fn created(&self) -> ::core::option::Option<PyTimestamp> {
        self.0.created.clone().into_option().map(PyTimestamp::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("job_id", false),
                ("job_set_id", false),
                ("queue", false),
                ("created", false),
            ],
        )
    }
}

impl ::core::convert::From<super::api::JobQueuedEvent> for PyJobQueuedEvent {
    fn from(value: super::api::JobQueuedEvent) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyJobQueuedEvent> for super::api::JobQueuedEvent {
    fn from(value: PyJobQueuedEvent) -> Self {
        value.0
    }
}

/// swagger:model
#[::pyo3::pyclass(
    name = "JobReprioritizeResponse",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyJobReprioritizeResponse(pub super::api::JobReprioritizeResponse);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyJobReprioritizeResponse {
    #[getter]
    fn reprioritization_results(
        &self,
    ) -> ::std::collections::HashMap<::std::string::String, ::std::string::String> {
        self.0
            .reprioritization_results
            .iter()
            .map(|(k, v)| (
                ::core::clone::Clone::clone(k),
                ::core::clone::Clone::clone(v),
            ))
            .collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("reprioritization_results", false)])
    }
}

impl ::core::convert::From<super::api::JobReprioritizeResponse>
for PyJobReprioritizeResponse {
    fn from(value: super::api::JobReprioritizeResponse) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyJobReprioritizeResponse>
for super::api::JobReprioritizeResponse {
    fn from(value: PyJobReprioritizeResponse) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "JobReprioritizedEvent",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyJobReprioritizedEvent(pub super::api::JobReprioritizedEvent);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyJobReprioritizedEvent {
    #[getter]
    fn job_id(&self) -> ::std::string::String {
        self.0.job_id.clone()
    }

    #[getter]
    fn job_set_id(&self) -> ::std::string::String {
        self.0.job_set_id.clone()
    }

    #[getter]
    fn queue(&self) -> ::std::string::String {
        self.0.queue.clone()
    }

    #[getter]
    fn created(&self) -> ::core::option::Option<PyTimestamp> {
        self.0.created.clone().into_option().map(PyTimestamp::from)
    }

    #[getter]
    fn new_priority(&self) -> f64 {
        self.0.new_priority
    }

    #[getter]
    fn requestor(&self) -> ::std::string::String {
        self.0.requestor.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("job_id", false),
                ("job_set_id", false),
                ("queue", false),
                ("created", false),
                ("new_priority", false),
                ("requestor", false),
            ],
        )
    }
}

impl ::core::convert::From<super::api::JobReprioritizedEvent>
for PyJobReprioritizedEvent {
    fn from(value: super::api::JobReprioritizedEvent) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyJobReprioritizedEvent>
for super::api::JobReprioritizedEvent {
    fn from(value: PyJobReprioritizedEvent) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "JobReprioritizingEvent",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyJobReprioritizingEvent(pub super::api::JobReprioritizingEvent);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyJobReprioritizingEvent {
    #[getter]
    fn job_id(&self) -> ::std::string::String {
        self.0.job_id.clone()
    }

    #[getter]
    fn job_set_id(&self) -> ::std::string::String {
        self.0.job_set_id.clone()
    }

    #[getter]
    fn queue(&self) -> ::std::string::String {
        self.0.queue.clone()
    }

    #[getter]
    fn created(&self) -> ::core::option::Option<PyTimestamp> {
        self.0.created.clone().into_option().map(PyTimestamp::from)
    }

    #[getter]
    fn new_priority(&self) -> f64 {
        self.0.new_priority
    }

    #[getter]
    fn requestor(&self) -> ::std::string::String {
        self.0.requestor.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("job_id", false),
                ("job_set_id", false),
                ("queue", false),
                ("created", false),
                ("new_priority", false),
                ("requestor", false),
            ],
        )
    }
}

impl ::core::convert::From<super::api::JobReprioritizingEvent>
for PyJobReprioritizingEvent {
    fn from(value: super::api::JobReprioritizingEvent) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyJobReprioritizingEvent>
for super::api::JobReprioritizingEvent {
    fn from(value: PyJobReprioritizingEvent) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "JobRunDetails",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyJobRunDetails(pub super::api::JobRunDetails);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyJobRunDetails {
    #[getter]
    fn run_id(&self) -> ::std::string::String {
        self.0.run_id.clone()
    }

    #[getter]
    fn job_id(&self) -> ::std::string::String {
        self.0.job_id.clone()
    }

    #[getter]
    fn state(&self) -> PyJobRunState {
        PyJobRunState::from(self.0.state.as_known().unwrap_or_default())
    }

    #[getter]
    fn cluster(&self) -> ::std::string::String {
        self.0.cluster.clone()
    }

    #[getter]
    fn node(&self) -> ::std::string::String {
        self.0.node.clone()
    }

    #[getter]
    fn leased_ts(&self) -> ::core::option::Option<PyTimestamp> {
        self.0.leased_ts.clone().into_option().map(PyTimestamp::from)
    }

    #[getter]
    fn pending_ts(&self) -> ::core::option::Option<PyTimestamp> {
        self.0.pending_ts.clone().into_option().map(PyTimestamp::from)
    }

    #[getter]
    fn started_ts(&self) -> ::core::option::Option<PyTimestamp> {
        self.0.started_ts.clone().into_option().map(PyTimestamp::from)
    }

    #[getter]
    fn finished_ts(&self) -> ::core::option::Option<PyTimestamp> {
        self.0.finished_ts.clone().into_option().map(PyTimestamp::from)
    }

    #[getter]
    fn ingress_addresses(
        &self,
    ) -> ::std::collections::HashMap<i32, ::std::string::String> {
        self.0
            .ingress_addresses
            .iter()
            .map(|(k, v)| (
                ::core::clone::Clone::clone(k),
                ::core::clone::Clone::clone(v),
            ))
            .collect()
    }

    /// pod_name is the name of the pod of the run, as the executor reports it. It is empty while the run has no pod.
    #[getter]
    fn pod_name(&self) -> ::std::string::String {
        self.0.pod_name.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("run_id", false),
                ("job_id", false),
                ("state", false),
                ("cluster", false),
                ("node", false),
                ("leased_ts", false),
                ("pending_ts", false),
                ("started_ts", false),
                ("finished_ts", false),
                ("ingress_addresses", false),
                ("pod_name", false),
            ],
        )
    }
}

impl ::core::convert::From<super::api::JobRunDetails> for PyJobRunDetails {
    fn from(value: super::api::JobRunDetails) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyJobRunDetails> for super::api::JobRunDetails {
    fn from(value: PyJobRunDetails) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "JobRunDetailsResponse",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyJobRunDetailsResponse(pub super::api::JobRunDetailsResponse);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyJobRunDetailsResponse {
    #[getter]
    fn job_run_details(
        &self,
    ) -> ::std::collections::HashMap<::std::string::String, PyJobRunDetails> {
        self.0
            .job_run_details
            .iter()
            .map(|(k, v)| (k.clone(), PyJobRunDetails::from(v.clone())))
            .collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("job_run_details", false)])
    }
}

impl ::core::convert::From<super::api::JobRunDetailsResponse>
for PyJobRunDetailsResponse {
    fn from(value: super::api::JobRunDetailsResponse) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyJobRunDetailsResponse>
for super::api::JobRunDetailsResponse {
    fn from(value: PyJobRunDetailsResponse) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "JobRunningEvent",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyJobRunningEvent(pub super::api::JobRunningEvent);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyJobRunningEvent {
    #[getter]
    fn job_id(&self) -> ::std::string::String {
        self.0.job_id.clone()
    }

    #[getter]
    fn job_set_id(&self) -> ::std::string::String {
        self.0.job_set_id.clone()
    }

    #[getter]
    fn queue(&self) -> ::std::string::String {
        self.0.queue.clone()
    }

    #[getter]
    fn created(&self) -> ::core::option::Option<PyTimestamp> {
        self.0.created.clone().into_option().map(PyTimestamp::from)
    }

    #[getter]
    fn cluster_id(&self) -> ::std::string::String {
        self.0.cluster_id.clone()
    }

    #[getter]
    fn kubernetes_id(&self) -> ::std::string::String {
        self.0.kubernetes_id.clone()
    }

    #[getter]
    fn node_name(&self) -> ::std::string::String {
        self.0.node_name.clone()
    }

    /// pod_number is always 0, because the executor creates one pod for each run. Use pod_name.
    #[getter]
    fn pod_number(&self) -> i32 {
        self.0.pod_number
    }

    #[getter]
    fn pod_name(&self) -> ::std::string::String {
        self.0.pod_name.clone()
    }

    #[getter]
    fn pod_namespace(&self) -> ::std::string::String {
        self.0.pod_namespace.clone()
    }

    #[getter]
    fn pool(&self) -> ::std::string::String {
        self.0.pool.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("job_id", false),
                ("job_set_id", false),
                ("queue", false),
                ("created", false),
                ("cluster_id", false),
                ("kubernetes_id", false),
                ("node_name", false),
                ("pod_number", false),
                ("pod_name", false),
                ("pod_namespace", false),
                ("pool", false),
            ],
        )
    }
}

impl ::core::convert::From<super::api::JobRunningEvent> for PyJobRunningEvent {
    fn from(value: super::api::JobRunningEvent) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyJobRunningEvent> for super::api::JobRunningEvent {
    fn from(value: PyJobRunningEvent) -> Self {
        value.0
    }
}

/// swagger:model
#[::pyo3::pyclass(
    name = "JobSetFilter",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyJobSetFilter(pub super::api::JobSetFilter);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyJobSetFilter {
    #[new]
    #[pyo3(signature = (*, states = None))]
    fn new(states: ::core::option::Option<::std::vec::Vec<PyJobState>>) -> Self {
        let mut inner = <super::api::JobSetFilter as ::core::default::Default>::default();
        if let ::core::option::Option::Some(value) = states {
            inner.states = value
                .into_iter()
                .map(|e| ::buffa::EnumValue::Known(
                    <super::api::JobState as ::core::convert::From<_>>::from(e),
                ))
                .collect();
        }
        Self(inner)
    }

    #[getter]
    fn states(&self) -> ::std::vec::Vec<PyJobState> {
        self.0.states.iter().filter_map(|e| e.as_known()).map(PyJobState::from).collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("states", false)])
    }
}

impl ::core::convert::From<super::api::JobSetFilter> for PyJobSetFilter {
    fn from(value: super::api::JobSetFilter) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyJobSetFilter> for super::api::JobSetFilter {
    fn from(value: PyJobSetFilter) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "JobStatusResponse",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyJobStatusResponse(pub super::api::JobStatusResponse);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyJobStatusResponse {
    #[getter]
    fn job_states(
        &self,
    ) -> ::std::collections::HashMap<::std::string::String, PyJobState> {
        self.0
            .job_states
            .iter()
            .filter_map(|(k, v)| v.as_known().map(|v| (k.clone(), PyJobState::from(v))))
            .collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("job_states", false)])
    }
}

impl ::core::convert::From<super::api::JobStatusResponse> for PyJobStatusResponse {
    fn from(value: super::api::JobStatusResponse) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyJobStatusResponse> for super::api::JobStatusResponse {
    fn from(value: PyJobStatusResponse) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "JobSubmitRequestItem",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyJobSubmitRequestItem(pub super::api::JobSubmitRequestItem);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyJobSubmitRequestItem {
    #[new]
    #[pyo3(
        signature = (
            *,
            priority = None,
            namespace = None,
            client_id = None,
            labels = None,
            annotations = None,
            required_node_labels = None,
            pod_spec = None,
            pod_specs = None,
            ingress = None,
            services = None,
            scheduler = None,
            external_job_uri = None
        )
    )]
    fn new(
        priority: ::core::option::Option<f64>,
        namespace: ::core::option::Option<::std::string::String>,
        client_id: ::core::option::Option<::std::string::String>,
        labels: ::core::option::Option<
            ::std::collections::HashMap<::std::string::String, ::std::string::String>,
        >,
        annotations: ::core::option::Option<
            ::std::collections::HashMap<::std::string::String, ::std::string::String>,
        >,
        required_node_labels: ::core::option::Option<
            ::std::collections::HashMap<::std::string::String, ::std::string::String>,
        >,
        pod_spec: ::core::option::Option<PyPodSpec>,
        pod_specs: ::core::option::Option<::std::vec::Vec<PyPodSpec>>,
        ingress: ::core::option::Option<::std::vec::Vec<PyIngressConfig>>,
        services: ::core::option::Option<::std::vec::Vec<PyServiceConfig>>,
        scheduler: ::core::option::Option<::std::string::String>,
        external_job_uri: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::api::JobSubmitRequestItem as ::core::default::Default>::default();
        if let ::core::option::Option::Some(value) = priority {
            inner.priority = value;
        }
        if let ::core::option::Option::Some(value) = namespace {
            inner.namespace = value;
        }
        if let ::core::option::Option::Some(value) = client_id {
            inner.client_id = value;
        }
        if let ::core::option::Option::Some(value) = labels {
            inner.labels = value.into_iter().collect();
        }
        if let ::core::option::Option::Some(value) = annotations {
            inner.annotations = value.into_iter().collect();
        }
        if let ::core::option::Option::Some(value) = required_node_labels {
            inner.required_node_labels = value.into_iter().collect();
        }
        {
            let value = pod_spec;
            inner.pod_spec = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        if let ::core::option::Option::Some(value) = pod_specs {
            inner.pod_specs = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        if let ::core::option::Option::Some(value) = ingress {
            inner.ingress = value.into_iter().map(::core::convert::Into::into).collect();
        }
        if let ::core::option::Option::Some(value) = services {
            inner.services = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        if let ::core::option::Option::Some(value) = scheduler {
            inner.scheduler = value;
        }
        if let ::core::option::Option::Some(value) = external_job_uri {
            inner.external_job_uri = value;
        }
        Self(inner)
    }

    #[getter]
    fn priority(&self) -> f64 {
        self.0.priority
    }

    #[getter]
    fn namespace(&self) -> ::std::string::String {
        self.0.namespace.clone()
    }

    #[getter]
    fn client_id(&self) -> ::std::string::String {
        self.0.client_id.clone()
    }

    #[getter]
    fn labels(
        &self,
    ) -> ::std::collections::HashMap<::std::string::String, ::std::string::String> {
        self.0
            .labels
            .iter()
            .map(|(k, v)| (
                ::core::clone::Clone::clone(k),
                ::core::clone::Clone::clone(v),
            ))
            .collect()
    }

    #[getter]
    fn annotations(
        &self,
    ) -> ::std::collections::HashMap<::std::string::String, ::std::string::String> {
        self.0
            .annotations
            .iter()
            .map(|(k, v)| (
                ::core::clone::Clone::clone(k),
                ::core::clone::Clone::clone(v),
            ))
            .collect()
    }

    /// Use PodSpec.NodeSelector instead
    #[getter]
    fn required_node_labels(
        &self,
    ) -> ::std::collections::HashMap<::std::string::String, ::std::string::String> {
        self.0
            .required_node_labels
            .iter()
            .map(|(k, v)| (
                ::core::clone::Clone::clone(k),
                ::core::clone::Clone::clone(v),
            ))
            .collect()
    }

    /// Use PodSpecs instead
    #[getter]
    fn pod_spec(&self) -> ::core::option::Option<PyPodSpec> {
        self.0.pod_spec.clone().into_option().map(PyPodSpec::from)
    }

    #[getter]
    fn pod_specs(&self) -> ::std::vec::Vec<PyPodSpec> {
        self.0.pod_specs.iter().cloned().map(PyPodSpec::from).collect()
    }

    #[getter]
    fn ingress(&self) -> ::std::vec::Vec<PyIngressConfig> {
        self.0.ingress.iter().cloned().map(PyIngressConfig::from).collect()
    }

    #[getter]
    fn services(&self) -> ::std::vec::Vec<PyServiceConfig> {
        self.0.services.iter().cloned().map(PyServiceConfig::from).collect()
    }

    /// Indicates which scheduler should manage this job.
    /// If empty, the default scheduler is used.
    #[getter]
    fn scheduler(&self) -> ::std::string::String {
        self.0.scheduler.clone()
    }

    /// URI identifying this job in an external system (e.g. Airflow).
    /// If not set, the server falls back to the "armadaproject.io/externalJobUri" annotation.
    #[getter]
    fn external_job_uri(&self) -> ::std::string::String {
        self.0.external_job_uri.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("priority", false),
                ("namespace", false),
                ("client_id", false),
                ("labels", false),
                ("annotations", false),
                ("required_node_labels", false),
                ("pod_spec", false),
                ("pod_specs", false),
                ("ingress", false),
                ("services", false),
                ("scheduler", false),
                ("external_job_uri", false),
            ],
        )
    }
}

impl ::core::convert::From<super::api::JobSubmitRequestItem> for PyJobSubmitRequestItem {
    fn from(value: super::api::JobSubmitRequestItem) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyJobSubmitRequestItem> for super::api::JobSubmitRequestItem {
    fn from(value: PyJobSubmitRequestItem) -> Self {
        value.0
    }
}

/// swagger:model
#[::pyo3::pyclass(
    name = "JobSubmitResponse",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyJobSubmitResponse(pub super::api::JobSubmitResponse);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyJobSubmitResponse {
    #[getter]
    fn job_response_items(&self) -> ::std::vec::Vec<PyJobSubmitResponseItem> {
        self.0
            .job_response_items
            .iter()
            .cloned()
            .map(PyJobSubmitResponseItem::from)
            .collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("job_response_items", false)])
    }
}

impl ::core::convert::From<super::api::JobSubmitResponse> for PyJobSubmitResponse {
    fn from(value: super::api::JobSubmitResponse) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyJobSubmitResponse> for super::api::JobSubmitResponse {
    fn from(value: PyJobSubmitResponse) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "JobSubmitResponseItem",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyJobSubmitResponseItem(pub super::api::JobSubmitResponseItem);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyJobSubmitResponseItem {
    #[getter]
    fn job_id(&self) -> ::std::string::String {
        self.0.job_id.clone()
    }

    #[getter]
    fn error(&self) -> ::std::string::String {
        self.0.error.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("job_id", false), ("error", false)])
    }
}

impl ::core::convert::From<super::api::JobSubmitResponseItem>
for PyJobSubmitResponseItem {
    fn from(value: super::api::JobSubmitResponseItem) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyJobSubmitResponseItem>
for super::api::JobSubmitResponseItem {
    fn from(value: PyJobSubmitResponseItem) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "JobSubmittedEvent",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyJobSubmittedEvent(pub super::api::JobSubmittedEvent);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyJobSubmittedEvent {
    #[getter]
    fn job_id(&self) -> ::std::string::String {
        self.0.job_id.clone()
    }

    #[getter]
    fn job_set_id(&self) -> ::std::string::String {
        self.0.job_set_id.clone()
    }

    #[getter]
    fn queue(&self) -> ::std::string::String {
        self.0.queue.clone()
    }

    #[getter]
    fn created(&self) -> ::core::option::Option<PyTimestamp> {
        self.0.created.clone().into_option().map(PyTimestamp::from)
    }

    #[getter]
    fn job(&self) -> ::core::option::Option<PyJob> {
        self.0.job.clone().into_option().map(PyJob::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("job_id", false),
                ("job_set_id", false),
                ("queue", false),
                ("created", false),
                ("job", false),
            ],
        )
    }
}

impl ::core::convert::From<super::api::JobSubmittedEvent> for PyJobSubmittedEvent {
    fn from(value: super::api::JobSubmittedEvent) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyJobSubmittedEvent> for super::api::JobSubmittedEvent {
    fn from(value: PyJobSubmittedEvent) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "JobSucceededEvent",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyJobSucceededEvent(pub super::api::JobSucceededEvent);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyJobSucceededEvent {
    #[getter]
    fn job_id(&self) -> ::std::string::String {
        self.0.job_id.clone()
    }

    #[getter]
    fn job_set_id(&self) -> ::std::string::String {
        self.0.job_set_id.clone()
    }

    #[getter]
    fn queue(&self) -> ::std::string::String {
        self.0.queue.clone()
    }

    #[getter]
    fn created(&self) -> ::core::option::Option<PyTimestamp> {
        self.0.created.clone().into_option().map(PyTimestamp::from)
    }

    #[getter]
    fn cluster_id(&self) -> ::std::string::String {
        self.0.cluster_id.clone()
    }

    #[getter]
    fn kubernetes_id(&self) -> ::std::string::String {
        self.0.kubernetes_id.clone()
    }

    #[getter]
    fn node_name(&self) -> ::std::string::String {
        self.0.node_name.clone()
    }

    /// pod_number is always 0, because the executor creates one pod for each run. Use pod_name.
    #[getter]
    fn pod_number(&self) -> i32 {
        self.0.pod_number
    }

    #[getter]
    fn pod_name(&self) -> ::std::string::String {
        self.0.pod_name.clone()
    }

    #[getter]
    fn pod_namespace(&self) -> ::std::string::String {
        self.0.pod_namespace.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("job_id", false),
                ("job_set_id", false),
                ("queue", false),
                ("created", false),
                ("cluster_id", false),
                ("kubernetes_id", false),
                ("node_name", false),
                ("pod_number", false),
                ("pod_name", false),
                ("pod_namespace", false),
            ],
        )
    }
}

impl ::core::convert::From<super::api::JobSucceededEvent> for PyJobSucceededEvent {
    fn from(value: super::api::JobSucceededEvent) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyJobSucceededEvent> for super::api::JobSucceededEvent {
    fn from(value: PyJobSucceededEvent) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "JobUtilisationEvent",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyJobUtilisationEvent(pub super::api::JobUtilisationEvent);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyJobUtilisationEvent {
    #[getter]
    fn job_id(&self) -> ::std::string::String {
        self.0.job_id.clone()
    }

    #[getter]
    fn job_set_id(&self) -> ::std::string::String {
        self.0.job_set_id.clone()
    }

    #[getter]
    fn queue(&self) -> ::std::string::String {
        self.0.queue.clone()
    }

    #[getter]
    fn created(&self) -> ::core::option::Option<PyTimestamp> {
        self.0.created.clone().into_option().map(PyTimestamp::from)
    }

    #[getter]
    fn cluster_id(&self) -> ::std::string::String {
        self.0.cluster_id.clone()
    }

    #[getter]
    fn kubernetes_id(&self) -> ::std::string::String {
        self.0.kubernetes_id.clone()
    }

    #[getter]
    fn max_resources_for_period(
        &self,
    ) -> ::std::collections::HashMap<::std::string::String, PyQuantity> {
        self.0
            .max_resources_for_period
            .iter()
            .map(|(k, v)| (k.clone(), PyQuantity::from(v.clone())))
            .collect()
    }

    #[getter]
    fn node_name(&self) -> ::std::string::String {
        self.0.node_name.clone()
    }

    /// pod_number is always 0, because the executor creates one pod for each run. Use pod_name.
    #[getter]
    fn pod_number(&self) -> i32 {
        self.0.pod_number
    }

    #[getter]
    fn pod_name(&self) -> ::std::string::String {
        self.0.pod_name.clone()
    }

    #[getter]
    fn pod_namespace(&self) -> ::std::string::String {
        self.0.pod_namespace.clone()
    }

    #[getter]
    fn total_cumulative_usage(
        &self,
    ) -> ::std::collections::HashMap<::std::string::String, PyQuantity> {
        self.0
            .total_cumulative_usage
            .iter()
            .map(|(k, v)| (k.clone(), PyQuantity::from(v.clone())))
            .collect()
    }

    #[getter]
    fn avg_resources_for_period(
        &self,
    ) -> ::std::collections::HashMap<::std::string::String, PyQuantity> {
        self.0
            .avg_resources_for_period
            .iter()
            .map(|(k, v)| (k.clone(), PyQuantity::from(v.clone())))
            .collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("job_id", false),
                ("job_set_id", false),
                ("queue", false),
                ("created", false),
                ("cluster_id", false),
                ("kubernetes_id", false),
                ("max_resources_for_period", false),
                ("node_name", false),
                ("pod_number", false),
                ("pod_name", false),
                ("pod_namespace", false),
                ("total_cumulative_usage", false),
                ("avg_resources_for_period", false),
            ],
        )
    }
}

impl ::core::convert::From<super::api::JobUtilisationEvent> for PyJobUtilisationEvent {
    fn from(value: super::api::JobUtilisationEvent) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyJobUtilisationEvent> for super::api::JobUtilisationEvent {
    fn from(value: PyJobUtilisationEvent) -> Self {
        value.0
    }
}

/// swagger:model
#[::pyo3::pyclass(
    name = "PreemptionResult",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyPreemptionResult(pub super::api::PreemptionResult);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyPreemptionResult {
    #[getter]
    fn preemption_results(
        &self,
    ) -> ::std::collections::HashMap<::std::string::String, ::std::string::String> {
        self.0
            .preemption_results
            .iter()
            .map(|(k, v)| (
                ::core::clone::Clone::clone(k),
                ::core::clone::Clone::clone(v),
            ))
            .collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("preemption_results", false)])
    }
}

impl ::core::convert::From<super::api::PreemptionResult> for PyPreemptionResult {
    fn from(value: super::api::PreemptionResult) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyPreemptionResult> for super::api::PreemptionResult {
    fn from(value: PyPreemptionResult) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "PriorityClassPoolResourceLimits",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyPriorityClassPoolResourceLimits(
    pub super::api::PriorityClassPoolResourceLimits,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyPriorityClassPoolResourceLimits {
    #[new]
    #[pyo3(signature = (*, maximum_resource_fraction = None))]
    fn new(
        maximum_resource_fraction: ::core::option::Option<
            ::std::collections::HashMap<::std::string::String, f64>,
        >,
    ) -> Self {
        let mut inner = <super::api::PriorityClassPoolResourceLimits as ::core::default::Default>::default();
        if let ::core::option::Option::Some(value) = maximum_resource_fraction {
            inner.maximum_resource_fraction = value.into_iter().collect();
        }
        Self(inner)
    }

    #[getter]
    fn maximum_resource_fraction(
        &self,
    ) -> ::std::collections::HashMap<::std::string::String, f64> {
        self.0
            .maximum_resource_fraction
            .iter()
            .map(|(k, v)| (
                ::core::clone::Clone::clone(k),
                ::core::clone::Clone::clone(v),
            ))
            .collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("maximum_resource_fraction", false)])
    }
}

impl ::core::convert::From<super::api::PriorityClassPoolResourceLimits>
for PyPriorityClassPoolResourceLimits {
    fn from(value: super::api::PriorityClassPoolResourceLimits) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyPriorityClassPoolResourceLimits>
for super::api::PriorityClassPoolResourceLimits {
    fn from(value: PyPriorityClassPoolResourceLimits) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "PriorityClassResourceLimits",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyPriorityClassResourceLimits(pub super::api::PriorityClassResourceLimits);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyPriorityClassResourceLimits {
    #[new]
    #[pyo3(
        signature = (
            *,
            maximum_resource_fraction = None,
            maximum_resource_fraction_by_pool = None
        )
    )]
    fn new(
        maximum_resource_fraction: ::core::option::Option<
            ::std::collections::HashMap<::std::string::String, f64>,
        >,
        maximum_resource_fraction_by_pool: ::core::option::Option<
            ::std::collections::HashMap<
                ::std::string::String,
                PyPriorityClassPoolResourceLimits,
            >,
        >,
    ) -> Self {
        let mut inner = <super::api::PriorityClassResourceLimits as ::core::default::Default>::default();
        if let ::core::option::Option::Some(value) = maximum_resource_fraction {
            inner.maximum_resource_fraction = value.into_iter().collect();
        }
        if let ::core::option::Option::Some(value) = maximum_resource_fraction_by_pool {
            inner.maximum_resource_fraction_by_pool = value
                .into_iter()
                .map(|(k, v)| (k, ::core::convert::Into::into(v)))
                .collect();
        }
        Self(inner)
    }

    /// Limits resources assigned to jobs of this priority class.
    /// Specifically, jobs of this priority class are only scheduled if doing so does not exceed this limit.
    #[getter]
    fn maximum_resource_fraction(
        &self,
    ) -> ::std::collections::HashMap<::std::string::String, f64> {
        self.0
            .maximum_resource_fraction
            .iter()
            .map(|(k, v)| (
                ::core::clone::Clone::clone(k),
                ::core::clone::Clone::clone(v),
            ))
            .collect()
    }

    /// Per-pool override of maximum_resource_fraction.
    /// If missing for a particular pool, maximum_resource_fraction is used instead for that pool.
    #[getter]
    fn maximum_resource_fraction_by_pool(
        &self,
    ) -> ::std::collections::HashMap<
        ::std::string::String,
        PyPriorityClassPoolResourceLimits,
    > {
        self.0
            .maximum_resource_fraction_by_pool
            .iter()
            .map(|(k, v)| (
                k.clone(),
                PyPriorityClassPoolResourceLimits::from(v.clone()),
            ))
            .collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("maximum_resource_fraction", false),
                ("maximum_resource_fraction_by_pool", false),
            ],
        )
    }
}

impl ::core::convert::From<super::api::PriorityClassResourceLimits>
for PyPriorityClassResourceLimits {
    fn from(value: super::api::PriorityClassResourceLimits) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyPriorityClassResourceLimits>
for super::api::PriorityClassResourceLimits {
    fn from(value: PyPriorityClassResourceLimits) -> Self {
        value.0
    }
}

/// swagger:model
#[::pyo3::pyclass(
    name = "Queue",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyQueue(pub super::api::Queue);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyQueue {
    #[new]
    #[pyo3(
        signature = (
            name,
            priority_factor,
            *,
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
    fn new(
        name: ::std::string::String,
        priority_factor: f64,
        user_owners: ::core::option::Option<::std::vec::Vec<::std::string::String>>,
        group_owners: ::core::option::Option<::std::vec::Vec<::std::string::String>>,
        resource_limits: ::core::option::Option<
            ::std::collections::HashMap<::std::string::String, f64>,
        >,
        resource_limits_by_priority_class_name: ::core::option::Option<
            ::std::collections::HashMap<
                ::std::string::String,
                PyPriorityClassResourceLimits,
            >,
        >,
        permissions: ::core::option::Option<::std::vec::Vec<PyQueuePermissions>>,
        cordoned: ::core::option::Option<bool>,
        labels_deprecated: ::core::option::Option<
            ::std::vec::Vec<::std::string::String>,
        >,
        labels: ::core::option::Option<
            ::std::collections::HashMap<::std::string::String, ::std::string::String>,
        >,
        retry_policies: ::core::option::Option<::std::vec::Vec<::std::string::String>>,
    ) -> Self {
        let mut inner = <super::api::Queue as ::core::default::Default>::default();
        {
            let value = name;
            inner.name = value;
        }
        {
            let value = priority_factor;
            inner.priority_factor = value;
        }
        if let ::core::option::Option::Some(value) = user_owners {
            inner.user_owners = value;
        }
        if let ::core::option::Option::Some(value) = group_owners {
            inner.group_owners = value;
        }
        if let ::core::option::Option::Some(value) = resource_limits {
            inner.resource_limits = value.into_iter().collect();
        }
        if let ::core::option::Option::Some(value) = resource_limits_by_priority_class_name {
            inner.resource_limits_by_priority_class_name = value
                .into_iter()
                .map(|(k, v)| (k, ::core::convert::Into::into(v)))
                .collect();
        }
        if let ::core::option::Option::Some(value) = permissions {
            inner.permissions = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        if let ::core::option::Option::Some(value) = cordoned {
            inner.cordoned = value;
        }
        if let ::core::option::Option::Some(value) = labels_deprecated {
            inner.labels_deprecated = value;
        }
        if let ::core::option::Option::Some(value) = labels {
            inner.labels = value.into_iter().collect();
        }
        if let ::core::option::Option::Some(value) = retry_policies {
            inner.retry_policies = value;
        }
        Self(inner)
    }

    /// The class `QueuePermissions`.
    #[classattr]
    #[pyo3(name = "Permissions")]
    fn __nested_permissions(
        py: ::pyo3::Python<'_>,
    ) -> ::pyo3::PyResult<PyNestedClass<PyQueuePermissions>> {
        ::core::result::Result::Ok(
            PyNestedClass(
                py.get_type::<PyQueuePermissions>().unbind(),
                ::core::marker::PhantomData,
            ),
        )
    }

    #[getter]
    fn name(&self) -> ::std::string::String {
        self.0.name.clone()
    }

    #[getter]
    fn priority_factor(&self) -> f64 {
        self.0.priority_factor
    }

    #[getter]
    fn user_owners(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.user_owners.clone()
    }

    #[getter]
    fn group_owners(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.group_owners.clone()
    }

    /// These are ignored and should be removed
    #[getter]
    fn resource_limits(
        &self,
    ) -> ::std::collections::HashMap<::std::string::String, f64> {
        self.0
            .resource_limits
            .iter()
            .map(|(k, v)| (
                ::core::clone::Clone::clone(k),
                ::core::clone::Clone::clone(v),
            ))
            .collect()
    }

    /// Map from priority class name to resource limit overrides for this queue and priority class.
    /// If provided for a priority class, global limits for that priority class do not apply to this queue.
    #[getter]
    fn resource_limits_by_priority_class_name(
        &self,
    ) -> ::std::collections::HashMap<
        ::std::string::String,
        PyPriorityClassResourceLimits,
    > {
        self.0
            .resource_limits_by_priority_class_name
            .iter()
            .map(|(k, v)| (k.clone(), PyPriorityClassResourceLimits::from(v.clone())))
            .collect()
    }

    #[getter]
    fn permissions(&self) -> ::std::vec::Vec<PyQueuePermissions> {
        self.0.permissions.iter().cloned().map(PyQueuePermissions::from).collect()
    }

    /// Determines whether scheduling is enabled for this queue.
    #[getter]
    fn cordoned(&self) -> bool {
        self.0.cordoned
    }

    /// A list of Kubernetes-like key-value labels, e.g. armadaproject.io/priority=critical
    #[getter]
    fn labels_deprecated(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.labels_deprecated.clone()
    }

    #[getter]
    fn labels(
        &self,
    ) -> ::std::collections::HashMap<::std::string::String, ::std::string::String> {
        self.0
            .labels
            .iter()
            .map(|(k, v)| (
                ::core::clone::Clone::clone(k),
                ::core::clone::Clone::clone(v),
            ))
            .collect()
    }

    /// retry_policies are the names of the retry policies attached to this queue,
    /// in precedence order. The scheduler evaluates the first policy in the list.
    #[getter]
    fn retry_policies(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.retry_policies.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("name", false),
                ("priority_factor", false),
                ("user_owners", false),
                ("group_owners", false),
                ("resource_limits", false),
                ("resource_limits_by_priority_class_name", false),
                ("permissions", false),
                ("cordoned", false),
                ("labels_deprecated", false),
                ("labels", false),
                ("retry_policies", false),
            ],
        )
    }
}

impl ::core::convert::From<super::api::Queue> for PyQueue {
    fn from(value: super::api::Queue) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyQueue> for super::api::Queue {
    fn from(value: PyQueue) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "QueuePermissions",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyQueuePermissions(pub super::api::queue::Permissions);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyQueuePermissions {
    #[new]
    #[pyo3(signature = (*, subjects = None, verbs = None))]
    fn new(
        subjects: ::core::option::Option<::std::vec::Vec<PyQueuePermissionsSubject>>,
        verbs: ::core::option::Option<::std::vec::Vec<::std::string::String>>,
    ) -> Self {
        let mut inner = <super::api::queue::Permissions as ::core::default::Default>::default();
        if let ::core::option::Option::Some(value) = subjects {
            inner.subjects = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        if let ::core::option::Option::Some(value) = verbs {
            inner.verbs = value;
        }
        Self(inner)
    }

    /// The class `QueuePermissionsSubject`.
    #[classattr]
    #[pyo3(name = "Subject")]
    fn __nested_subject(
        py: ::pyo3::Python<'_>,
    ) -> ::pyo3::PyResult<PyNestedClass<PyQueuePermissionsSubject>> {
        ::core::result::Result::Ok(
            PyNestedClass(
                py.get_type::<PyQueuePermissionsSubject>().unbind(),
                ::core::marker::PhantomData,
            ),
        )
    }

    #[getter]
    fn subjects(&self) -> ::std::vec::Vec<PyQueuePermissionsSubject> {
        self.0.subjects.iter().cloned().map(PyQueuePermissionsSubject::from).collect()
    }

    #[getter]
    fn verbs(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.verbs.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("subjects", false), ("verbs", false)])
    }
}

impl ::core::convert::From<super::api::queue::Permissions> for PyQueuePermissions {
    fn from(value: super::api::queue::Permissions) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyQueuePermissions> for super::api::queue::Permissions {
    fn from(value: PyQueuePermissions) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "QueuePermissionsSubject",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyQueuePermissionsSubject(pub super::api::queue::permissions::Subject);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyQueuePermissionsSubject {
    #[new]
    #[pyo3(signature = (*, kind = None, name = None))]
    fn new(
        kind: ::core::option::Option<::std::string::String>,
        name: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::api::queue::permissions::Subject as ::core::default::Default>::default();
        if let ::core::option::Option::Some(value) = kind {
            inner.kind = value;
        }
        if let ::core::option::Option::Some(value) = name {
            inner.name = value;
        }
        Self(inner)
    }

    #[getter]
    fn kind(&self) -> ::std::string::String {
        self.0.kind.clone()
    }

    #[getter]
    fn name(&self) -> ::std::string::String {
        self.0.name.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("kind", false), ("name", false)])
    }
}

impl ::core::convert::From<super::api::queue::permissions::Subject>
for PyQueuePermissionsSubject {
    fn from(value: super::api::queue::permissions::Subject) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyQueuePermissionsSubject>
for super::api::queue::permissions::Subject {
    fn from(value: PyQueuePermissionsSubject) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "QueueCreateResponse",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyQueueCreateResponse(pub super::api::QueueCreateResponse);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyQueueCreateResponse {
    #[getter]
    fn queue(&self) -> ::core::option::Option<PyQueue> {
        self.0.queue.clone().into_option().map(PyQueue::from)
    }

    #[getter]
    fn error(&self) -> ::std::string::String {
        self.0.error.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("queue", false), ("error", false)])
    }
}

impl ::core::convert::From<super::api::QueueCreateResponse> for PyQueueCreateResponse {
    fn from(value: super::api::QueueCreateResponse) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyQueueCreateResponse> for super::api::QueueCreateResponse {
    fn from(value: PyQueueCreateResponse) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "QueueUpdateResponse",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyQueueUpdateResponse(pub super::api::QueueUpdateResponse);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyQueueUpdateResponse {
    #[getter]
    fn queue(&self) -> ::core::option::Option<PyQueue> {
        self.0.queue.clone().into_option().map(PyQueue::from)
    }

    #[getter]
    fn error(&self) -> ::std::string::String {
        self.0.error.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("queue", false), ("error", false)])
    }
}

impl ::core::convert::From<super::api::QueueUpdateResponse> for PyQueueUpdateResponse {
    fn from(value: super::api::QueueUpdateResponse) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyQueueUpdateResponse> for super::api::QueueUpdateResponse {
    fn from(value: PyQueueUpdateResponse) -> Self {
        value.0
    }
}

/// RetryAffinityMutation groups placement changes applied to a retried job.
#[::pyo3::pyclass(
    name = "RetryAffinityMutation",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyRetryAffinityMutation(pub super::api::RetryAffinityMutation);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyRetryAffinityMutation {
    #[new]
    #[pyo3(signature = (*, avoid_same_node = None))]
    fn new(avoid_same_node: ::core::option::Option<bool>) -> Self {
        let mut inner = <super::api::RetryAffinityMutation as ::core::default::Default>::default();
        if let ::core::option::Option::Some(value) = avoid_same_node {
            inner.avoid_same_node = value;
        }
        Self(inner)
    }

    /// avoid_same_node, when true, steers the retry away from every node a
    /// previous run attempted. This matches the lease-return retry behaviour:
    /// the job fails if the anti-affinity makes it unschedulable. Default
    /// false: the retry requeues without the per-job scheduling probe.
    #[getter]
    fn avoid_same_node(&self) -> bool {
        self.0.avoid_same_node
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("avoid_same_node", false)])
    }
}

impl ::core::convert::From<super::api::RetryAffinityMutation>
for PyRetryAffinityMutation {
    fn from(value: super::api::RetryAffinityMutation) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyRetryAffinityMutation>
for super::api::RetryAffinityMutation {
    fn from(value: PyRetryAffinityMutation) -> Self {
        value.0
    }
}

/// RetryMutation groups the changes applied to a job on a policy-driven retry.
/// Fields are additive: new mutation kinds get new fields over time.
#[::pyo3::pyclass(
    name = "RetryMutation",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyRetryMutation(pub super::api::RetryMutation);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyRetryMutation {
    #[new]
    #[pyo3(signature = (*, affinity = None, resources = None))]
    fn new(
        affinity: ::core::option::Option<PyRetryAffinityMutation>,
        resources: ::core::option::Option<PyRetryResourceMutation>,
    ) -> Self {
        let mut inner = <super::api::RetryMutation as ::core::default::Default>::default();
        {
            let value = affinity;
            inner.affinity = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = resources;
            inner.resources = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        Self(inner)
    }

    /// affinity changes where the retry is allowed to run.
    #[getter]
    fn affinity(&self) -> ::core::option::Option<PyRetryAffinityMutation> {
        self.0.affinity.clone().into_option().map(PyRetryAffinityMutation::from)
    }

    /// resources bumps the retried job's resource requirements. If the bumped
    /// job no longer fits any node, the job fails terminally.
    #[getter]
    fn resources(&self) -> ::core::option::Option<PyRetryResourceMutation> {
        self.0.resources.clone().into_option().map(PyRetryResourceMutation::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("affinity", false), ("resources", false)])
    }
}

impl ::core::convert::From<super::api::RetryMutation> for PyRetryMutation {
    fn from(value: super::api::RetryMutation) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyRetryMutation> for super::api::RetryMutation {
    fn from(value: PyRetryMutation) -> Self {
        value.0
    }
}

/// RetryPolicy defines rules that determine whether failed jobs should be retried.
/// Operators create policies and assign them to queues by name.
#[::pyo3::pyclass(
    name = "RetryPolicy",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyRetryPolicy(pub super::api::RetryPolicy);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyRetryPolicy {
    #[getter]
    fn name(&self) -> ::std::string::String {
        self.0.name.clone()
    }

    /// retry_limit is the maximum number of retries after the initial failure.
    /// A retry_limit of 0 means the policy never retries.
    #[getter]
    fn retry_limit(&self) -> u32 {
        self.0.retry_limit
    }

    #[getter]
    fn default_action(&self) -> ::core::option::Option<PyRetryAction> {
        self.0
            .default_action
            .as_known()
            .filter(|e| {
                <super::api::RetryAction as ::buffa::Enumeration>::to_i32(e) != 0
            })
            .map(PyRetryAction::from)
    }

    #[getter]
    fn rules(&self) -> ::std::vec::Vec<PyRetryRule> {
        self.0.rules.iter().cloned().map(PyRetryRule::from).collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("name", false),
                ("retry_limit", false),
                ("default_action", false),
                ("rules", false),
            ],
        )
    }
}

impl ::core::convert::From<super::api::RetryPolicy> for PyRetryPolicy {
    fn from(value: super::api::RetryPolicy) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyRetryPolicy> for super::api::RetryPolicy {
    fn from(value: PyRetryPolicy) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "RetryPolicyList",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyRetryPolicyList(pub super::api::RetryPolicyList);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyRetryPolicyList {
    #[getter]
    fn retry_policies(&self) -> ::std::vec::Vec<PyRetryPolicy> {
        self.0.retry_policies.iter().cloned().map(PyRetryPolicy::from).collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("retry_policies", false)])
    }
}

impl ::core::convert::From<super::api::RetryPolicyList> for PyRetryPolicyList {
    fn from(value: super::api::RetryPolicyList) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyRetryPolicyList> for super::api::RetryPolicyList {
    fn from(value: PyRetryPolicyList) -> Self {
        value.0
    }
}

/// RetryResourceBump grows one resource on retry. Set exactly one field.
/// The bump changes requests and limits together, and it compounds across
/// retries: each retry grows the amount the previous retry produced.
#[::pyo3::pyclass(
    name = "RetryResourceBump",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyRetryResourceBump(pub super::api::RetryResourceBump);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyRetryResourceBump {
    #[new]
    #[pyo3(signature = (*, r#static = None, factor = None))]
    fn new(
        r#static: ::core::option::Option<::std::string::String>,
        factor: ::core::option::Option<f64>,
    ) -> Self {
        let mut inner = <super::api::RetryResourceBump as ::core::default::Default>::default();
        if let ::core::option::Option::Some(value) = r#static {
            inner.r#static = value;
        }
        if let ::core::option::Option::Some(value) = factor {
            inner.factor = value;
        }
        Self(inner)
    }

    /// static adds a fixed amount, as a Kubernetes quantity, e.g. "512Mi".
    #[getter]
    fn r#static(&self) -> ::std::string::String {
        self.0.r#static.clone()
    }

    /// factor multiplies the current amount. 1.1 means a 10% increase.
    /// Must be greater than 1.0 when set.
    #[getter]
    fn factor(&self) -> f64 {
        self.0.factor
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("static", false), ("factor", false)])
    }
}

impl ::core::convert::From<super::api::RetryResourceBump> for PyRetryResourceBump {
    fn from(value: super::api::RetryResourceBump) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyRetryResourceBump> for super::api::RetryResourceBump {
    fn from(value: PyRetryResourceBump) -> Self {
        value.0
    }
}

/// RetryResourceMutation groups per-resource bumps applied to a retried job.
/// New resources get new fields over time.
#[::pyo3::pyclass(
    name = "RetryResourceMutation",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyRetryResourceMutation(pub super::api::RetryResourceMutation);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyRetryResourceMutation {
    #[new]
    #[pyo3(signature = (*, memory = None))]
    fn new(memory: ::core::option::Option<PyRetryResourceBump>) -> Self {
        let mut inner = <super::api::RetryResourceMutation as ::core::default::Default>::default();
        {
            let value = memory;
            inner.memory = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        Self(inner)
    }

    #[getter]
    fn memory(&self) -> ::core::option::Option<PyRetryResourceBump> {
        self.0.memory.clone().into_option().map(PyRetryResourceBump::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("memory", false)])
    }
}

impl ::core::convert::From<super::api::RetryResourceMutation>
for PyRetryResourceMutation {
    fn from(value: super::api::RetryResourceMutation) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyRetryResourceMutation>
for super::api::RetryResourceMutation {
    fn from(value: PyRetryResourceMutation) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "RetryRule",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyRetryRule(pub super::api::RetryRule);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyRetryRule {
    #[new]
    #[pyo3(
        signature = (
            *,
            action = None,
            on_category = None,
            on_subcategory = None,
            mutate = None
        )
    )]
    fn new(
        action: ::core::option::Option<PyRetryAction>,
        on_category: ::core::option::Option<::std::string::String>,
        on_subcategory: ::core::option::Option<::std::string::String>,
        mutate: ::core::option::Option<PyRetryMutation>,
    ) -> Self {
        let mut inner = <super::api::RetryRule as ::core::default::Default>::default();
        {
            let value = action;
            inner.action = value
                .map(|e| ::buffa::EnumValue::Known(
                    <super::api::RetryAction as ::core::convert::From<_>>::from(e),
                ))
                .unwrap_or_default();
        }
        if let ::core::option::Option::Some(value) = on_category {
            inner.on_category = value;
        }
        if let ::core::option::Option::Some(value) = on_subcategory {
            inner.on_subcategory = value;
        }
        {
            let value = mutate;
            inner.mutate = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        Self(inner)
    }

    #[getter]
    fn action(&self) -> ::core::option::Option<PyRetryAction> {
        self.0
            .action
            .as_known()
            .filter(|e| {
                <super::api::RetryAction as ::buffa::Enumeration>::to_i32(e) != 0
            })
            .map(PyRetryAction::from)
    }

    /// on_category matches against Error.failure_category. When set with on_subcategory,
    /// both must match.
    #[getter]
    fn on_category(&self) -> ::std::string::String {
        self.0.on_category.clone()
    }

    #[getter]
    fn on_subcategory(&self) -> ::std::string::String {
        self.0.on_subcategory.clone()
    }

    /// mutate describes changes applied to the job when this rule retries it.
    /// Only meaningful when action is Retry.
    #[getter]
    fn mutate(&self) -> ::core::option::Option<PyRetryMutation> {
        self.0.mutate.clone().into_option().map(PyRetryMutation::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("action", false),
                ("on_category", false),
                ("on_subcategory", false),
                ("mutate", false),
            ],
        )
    }
}

impl ::core::convert::From<super::api::RetryRule> for PyRetryRule {
    fn from(value: super::api::RetryRule) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyRetryRule> for super::api::RetryRule {
    fn from(value: PyRetryRule) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "ServiceConfig",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyServiceConfig(pub super::api::ServiceConfig);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyServiceConfig {
    #[new]
    #[pyo3(signature = (*, r#type = None, ports = None, name = None))]
    fn new(
        r#type: ::core::option::Option<PyServiceType>,
        ports: ::core::option::Option<::std::vec::Vec<u32>>,
        name: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::api::ServiceConfig as ::core::default::Default>::default();
        if let ::core::option::Option::Some(value) = r#type {
            inner.r#type = ::buffa::EnumValue::Known(
                <super::api::ServiceType as ::core::convert::From<_>>::from(value),
            );
        }
        if let ::core::option::Option::Some(value) = ports {
            inner.ports = value;
        }
        if let ::core::option::Option::Some(value) = name {
            inner.name = value;
        }
        Self(inner)
    }

    #[getter]
    fn r#type(&self) -> PyServiceType {
        PyServiceType::from(self.0.r#type.as_known().unwrap_or_default())
    }

    #[getter]
    fn ports(&self) -> ::std::vec::Vec<u32> {
        self.0.ports.clone()
    }

    /// The name of the service resource that is created. If empty a name will be generated based on the job ID.
    #[getter]
    fn name(&self) -> ::std::string::String {
        self.0.name.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("type", false), ("ports", false), ("name", false)],
        )
    }
}

impl ::core::convert::From<super::api::ServiceConfig> for PyServiceConfig {
    fn from(value: super::api::ServiceConfig) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyServiceConfig> for super::api::ServiceConfig {
    fn from(value: PyServiceConfig) -> Self {
        value.0
    }
}

#[::pyo3::pyclass(
    name = "StreamingQueueMessage",
    eq,
    frozen,
    module = "armada_client._core.models",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyStreamingQueueMessage(pub super::api::StreamingQueueMessage);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyStreamingQueueMessage {
    #[getter]
    fn queue(&self) -> ::core::option::Option<PyQueue> {
        match &self.0.event {
            ::core::option::Option::Some(
                super::api::streaming_queue_message::Event::Queue(value),
            ) => ::core::option::Option::Some(<PyQueue>::from((**value).clone())),
            _ => ::core::option::Option::None,
        }
    }

    #[getter]
    fn end(&self) -> ::core::option::Option<PyEndMarker> {
        match &self.0.event {
            ::core::option::Option::Some(
                super::api::streaming_queue_message::Event::End(value),
            ) => ::core::option::Option::Some(<PyEndMarker>::from((**value).clone())),
            _ => ::core::option::Option::None,
        }
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("queue", false), ("end", false)])
    }
}

impl ::core::convert::From<super::api::StreamingQueueMessage>
for PyStreamingQueueMessage {
    fn from(value: super::api::StreamingQueueMessage) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyStreamingQueueMessage>
for super::api::StreamingQueueMessage {
    fn from(value: PyStreamingQueueMessage) -> Self {
        value.0
    }
}

/// Represents a Persistent Disk resource in AWS.
///
/// An AWS EBS disk must exist before mounting to a container. The disk
/// must also be in the same AWS zone as the kubelet. An AWS EBS disk
/// can only be mounted as read/write once. AWS EBS volumes support
/// ownership management and SELinux relabeling.
#[::pyo3::pyclass(
    name = "AWSElasticBlockStoreVolumeSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyAWSElasticBlockStoreVolumeSource(
    pub super::k8s::io::api::core::v1::AWSElasticBlockStoreVolumeSource,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyAWSElasticBlockStoreVolumeSource {
    #[new]
    #[pyo3(
        signature = (
            *,
            volume_id = None,
            fs_type = None,
            partition = None,
            read_only = None
        )
    )]
    fn new(
        volume_id: ::core::option::Option<::std::string::String>,
        fs_type: ::core::option::Option<::std::string::String>,
        partition: ::core::option::Option<i32>,
        read_only: ::core::option::Option<bool>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::AWSElasticBlockStoreVolumeSource as ::core::default::Default>::default();
        {
            let value = volume_id;
            inner.volume_id = value;
        }
        {
            let value = fs_type;
            inner.fs_type = value;
        }
        {
            let value = partition;
            inner.partition = value;
        }
        {
            let value = read_only;
            inner.read_only = value;
        }
        Self(inner)
    }

    /// volumeID is unique ID of the persistent disk resource in AWS (Amazon EBS volume).
    /// More info: https://kubernetes.io/docs/concepts/storage/volumes#awselasticblockstore
    #[getter]
    fn volume_id(&self) -> ::core::option::Option<::std::string::String> {
        self.0.volume_id.clone()
    }

    /// fsType is the filesystem type of the volume that you want to mount.
    /// Tip: Ensure that the filesystem type is supported by the host operating system.
    /// Examples: "ext4", "xfs", "ntfs". Implicitly inferred to be "ext4" if unspecified.
    /// More info: https://kubernetes.io/docs/concepts/storage/volumes#awselasticblockstore
    /// TODO: how do we prevent errors in the filesystem from compromising the machine
    /// +optional
    #[getter]
    fn fs_type(&self) -> ::core::option::Option<::std::string::String> {
        self.0.fs_type.clone()
    }

    /// partition is the partition in the volume that you want to mount.
    /// If omitted, the default is to mount by volume name.
    /// Examples: For volume /dev/sda1, you specify the partition as "1".
    /// Similarly, the volume partition for /dev/sda is "0" (or you can leave the property empty).
    /// +optional
    #[getter]
    fn partition(&self) -> ::core::option::Option<i32> {
        self.0.partition
    }

    /// readOnly value true will force the readOnly setting in VolumeMounts.
    /// More info: https://kubernetes.io/docs/concepts/storage/volumes#awselasticblockstore
    /// +optional
    #[getter]
    fn read_only(&self) -> ::core::option::Option<bool> {
        self.0.read_only
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("volume_id", false),
                ("fs_type", false),
                ("partition", false),
                ("read_only", false),
            ],
        )
    }
}

impl ::core::convert::From<
    super::k8s::io::api::core::v1::AWSElasticBlockStoreVolumeSource,
> for PyAWSElasticBlockStoreVolumeSource {
    fn from(
        value: super::k8s::io::api::core::v1::AWSElasticBlockStoreVolumeSource,
    ) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyAWSElasticBlockStoreVolumeSource>
for super::k8s::io::api::core::v1::AWSElasticBlockStoreVolumeSource {
    fn from(value: PyAWSElasticBlockStoreVolumeSource) -> Self {
        value.0
    }
}

/// Affinity is a group of affinity scheduling rules.
#[::pyo3::pyclass(
    name = "Affinity",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyAffinity(pub super::k8s::io::api::core::v1::Affinity);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyAffinity {
    #[new]
    #[pyo3(
        signature = (
            *,
            node_affinity = None,
            pod_affinity = None,
            pod_anti_affinity = None
        )
    )]
    fn new(
        node_affinity: ::core::option::Option<PyNodeAffinity>,
        pod_affinity: ::core::option::Option<PyPodAffinity>,
        pod_anti_affinity: ::core::option::Option<PyPodAntiAffinity>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::Affinity as ::core::default::Default>::default();
        {
            let value = node_affinity;
            inner.node_affinity = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = pod_affinity;
            inner.pod_affinity = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = pod_anti_affinity;
            inner.pod_anti_affinity = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        Self(inner)
    }

    /// Describes node affinity scheduling rules for the pod.
    /// +optional
    #[getter]
    fn node_affinity(&self) -> ::core::option::Option<PyNodeAffinity> {
        self.0.node_affinity.clone().into_option().map(PyNodeAffinity::from)
    }

    /// Describes pod affinity scheduling rules (e.g. co-locate this pod in the same node, zone, etc. as some other pod(s)).
    /// +optional
    #[getter]
    fn pod_affinity(&self) -> ::core::option::Option<PyPodAffinity> {
        self.0.pod_affinity.clone().into_option().map(PyPodAffinity::from)
    }

    /// Describes pod anti-affinity scheduling rules (e.g. avoid putting this pod in the same node, zone, etc. as some other pod(s)).
    /// +optional
    #[getter]
    fn pod_anti_affinity(&self) -> ::core::option::Option<PyPodAntiAffinity> {
        self.0.pod_anti_affinity.clone().into_option().map(PyPodAntiAffinity::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("node_affinity", false),
                ("pod_affinity", false),
                ("pod_anti_affinity", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::Affinity> for PyAffinity {
    fn from(value: super::k8s::io::api::core::v1::Affinity) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyAffinity> for super::k8s::io::api::core::v1::Affinity {
    fn from(value: PyAffinity) -> Self {
        value.0
    }
}

/// AppArmorProfile defines a pod or container's AppArmor settings.
/// +union
#[::pyo3::pyclass(
    name = "AppArmorProfile",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyAppArmorProfile(pub super::k8s::io::api::core::v1::AppArmorProfile);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyAppArmorProfile {
    #[new]
    #[pyo3(signature = (*, r#type = None, localhost_profile = None))]
    fn new(
        r#type: ::core::option::Option<::std::string::String>,
        localhost_profile: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::AppArmorProfile as ::core::default::Default>::default();
        {
            let value = r#type;
            inner.r#type = value;
        }
        {
            let value = localhost_profile;
            inner.localhost_profile = value;
        }
        Self(inner)
    }

    /// type indicates which kind of AppArmor profile will be applied.
    /// Valid options are:
    /// Localhost - a profile pre-loaded on the node.
    /// RuntimeDefault - the container runtime's default profile.
    /// Unconfined - no AppArmor enforcement.
    /// +unionDiscriminator
    #[getter]
    fn r#type(&self) -> ::core::option::Option<::std::string::String> {
        self.0.r#type.clone()
    }

    /// localhostProfile indicates a profile loaded on the node that should be used.
    /// The profile must be preconfigured on the node to work.
    /// Must match the loaded name of the profile.
    /// Must be set if and only if type is "Localhost".
    /// +optional
    #[getter]
    fn localhost_profile(&self) -> ::core::option::Option<::std::string::String> {
        self.0.localhost_profile.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("type", false), ("localhost_profile", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::AppArmorProfile>
for PyAppArmorProfile {
    fn from(value: super::k8s::io::api::core::v1::AppArmorProfile) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyAppArmorProfile>
for super::k8s::io::api::core::v1::AppArmorProfile {
    fn from(value: PyAppArmorProfile) -> Self {
        value.0
    }
}

/// AzureDisk represents an Azure Data Disk mount on the host and bind mount to the pod.
#[::pyo3::pyclass(
    name = "AzureDiskVolumeSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyAzureDiskVolumeSource(
    pub super::k8s::io::api::core::v1::AzureDiskVolumeSource,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyAzureDiskVolumeSource {
    #[new]
    #[pyo3(
        signature = (
            *,
            disk_name = None,
            disk_uri = None,
            caching_mode = None,
            fs_type = None,
            read_only = None,
            kind = None
        )
    )]
    fn new(
        disk_name: ::core::option::Option<::std::string::String>,
        disk_uri: ::core::option::Option<::std::string::String>,
        caching_mode: ::core::option::Option<::std::string::String>,
        fs_type: ::core::option::Option<::std::string::String>,
        read_only: ::core::option::Option<bool>,
        kind: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::AzureDiskVolumeSource as ::core::default::Default>::default();
        {
            let value = disk_name;
            inner.disk_name = value;
        }
        {
            let value = disk_uri;
            inner.disk_uri = value;
        }
        {
            let value = caching_mode;
            inner.caching_mode = value;
        }
        {
            let value = fs_type;
            inner.fs_type = value;
        }
        {
            let value = read_only;
            inner.read_only = value;
        }
        {
            let value = kind;
            inner.kind = value;
        }
        Self(inner)
    }

    /// diskName is the Name of the data disk in the blob storage
    #[getter]
    fn disk_name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.disk_name.clone()
    }

    /// diskURI is the URI of data disk in the blob storage
    #[getter]
    fn disk_uri(&self) -> ::core::option::Option<::std::string::String> {
        self.0.disk_uri.clone()
    }

    /// cachingMode is the Host Caching mode: None, Read Only, Read Write.
    /// +optional
    /// +default=ref(AzureDataDiskCachingReadWrite)
    #[getter]
    fn caching_mode(&self) -> ::core::option::Option<::std::string::String> {
        self.0.caching_mode.clone()
    }

    /// fsType is Filesystem type to mount.
    /// Must be a filesystem type supported by the host operating system.
    /// Ex. "ext4", "xfs", "ntfs". Implicitly inferred to be "ext4" if unspecified.
    /// +optional
    /// +default="ext4"
    #[getter]
    fn fs_type(&self) -> ::core::option::Option<::std::string::String> {
        self.0.fs_type.clone()
    }

    /// readOnly Defaults to false (read/write). ReadOnly here will force
    /// the ReadOnly setting in VolumeMounts.
    /// +optional
    /// +default=false
    #[getter]
    fn read_only(&self) -> ::core::option::Option<bool> {
        self.0.read_only
    }

    /// kind expected values are Shared: multiple blob disks per storage account  Dedicated: single blob disk per storage account  Managed: azure managed data disk (only in managed availability set). defaults to shared
    /// +default=ref(AzureSharedBlobDisk)
    #[getter]
    fn kind(&self) -> ::core::option::Option<::std::string::String> {
        self.0.kind.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("disk_name", false),
                ("disk_uri", false),
                ("caching_mode", false),
                ("fs_type", false),
                ("read_only", false),
                ("kind", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::AzureDiskVolumeSource>
for PyAzureDiskVolumeSource {
    fn from(value: super::k8s::io::api::core::v1::AzureDiskVolumeSource) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyAzureDiskVolumeSource>
for super::k8s::io::api::core::v1::AzureDiskVolumeSource {
    fn from(value: PyAzureDiskVolumeSource) -> Self {
        value.0
    }
}

/// AzureFile represents an Azure File Service mount on the host and bind mount to the pod.
#[::pyo3::pyclass(
    name = "AzureFileVolumeSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyAzureFileVolumeSource(
    pub super::k8s::io::api::core::v1::AzureFileVolumeSource,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyAzureFileVolumeSource {
    #[new]
    #[pyo3(signature = (*, secret_name = None, share_name = None, read_only = None))]
    fn new(
        secret_name: ::core::option::Option<::std::string::String>,
        share_name: ::core::option::Option<::std::string::String>,
        read_only: ::core::option::Option<bool>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::AzureFileVolumeSource as ::core::default::Default>::default();
        {
            let value = secret_name;
            inner.secret_name = value;
        }
        {
            let value = share_name;
            inner.share_name = value;
        }
        {
            let value = read_only;
            inner.read_only = value;
        }
        Self(inner)
    }

    /// secretName is the  name of secret that contains Azure Storage Account Name and Key
    #[getter]
    fn secret_name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.secret_name.clone()
    }

    /// shareName is the azure share Name
    #[getter]
    fn share_name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.share_name.clone()
    }

    /// readOnly defaults to false (read/write). ReadOnly here will force
    /// the ReadOnly setting in VolumeMounts.
    /// +optional
    #[getter]
    fn read_only(&self) -> ::core::option::Option<bool> {
        self.0.read_only
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("secret_name", false), ("share_name", false), ("read_only", false)],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::AzureFileVolumeSource>
for PyAzureFileVolumeSource {
    fn from(value: super::k8s::io::api::core::v1::AzureFileVolumeSource) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyAzureFileVolumeSource>
for super::k8s::io::api::core::v1::AzureFileVolumeSource {
    fn from(value: PyAzureFileVolumeSource) -> Self {
        value.0
    }
}

/// Represents a source location of a volume to mount, managed by an external CSI driver
#[::pyo3::pyclass(
    name = "CSIVolumeSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyCSIVolumeSource(pub super::k8s::io::api::core::v1::CSIVolumeSource);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyCSIVolumeSource {
    #[new]
    #[pyo3(
        signature = (
            *,
            driver = None,
            read_only = None,
            fs_type = None,
            volume_attributes = None,
            node_publish_secret_ref = None
        )
    )]
    fn new(
        driver: ::core::option::Option<::std::string::String>,
        read_only: ::core::option::Option<bool>,
        fs_type: ::core::option::Option<::std::string::String>,
        volume_attributes: ::core::option::Option<
            ::std::collections::HashMap<::std::string::String, ::std::string::String>,
        >,
        node_publish_secret_ref: ::core::option::Option<PyLocalObjectReference>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::CSIVolumeSource as ::core::default::Default>::default();
        {
            let value = driver;
            inner.driver = value;
        }
        {
            let value = read_only;
            inner.read_only = value;
        }
        {
            let value = fs_type;
            inner.fs_type = value;
        }
        if let ::core::option::Option::Some(value) = volume_attributes {
            inner.volume_attributes = value.into_iter().collect();
        }
        {
            let value = node_publish_secret_ref;
            inner.node_publish_secret_ref = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        Self(inner)
    }

    /// driver is the name of the CSI driver that handles this volume.
    /// Consult with your admin for the correct name as registered in the cluster.
    #[getter]
    fn driver(&self) -> ::core::option::Option<::std::string::String> {
        self.0.driver.clone()
    }

    /// readOnly specifies a read-only configuration for the volume.
    /// Defaults to false (read/write).
    /// +optional
    #[getter]
    fn read_only(&self) -> ::core::option::Option<bool> {
        self.0.read_only
    }

    /// fsType to mount. Ex. "ext4", "xfs", "ntfs".
    /// If not provided, the empty value is passed to the associated CSI driver
    /// which will determine the default filesystem to apply.
    /// +optional
    #[getter]
    fn fs_type(&self) -> ::core::option::Option<::std::string::String> {
        self.0.fs_type.clone()
    }

    /// volumeAttributes stores driver-specific properties that are passed to the CSI
    /// driver. Consult your driver's documentation for supported values.
    /// +optional
    #[getter]
    fn volume_attributes(
        &self,
    ) -> ::std::collections::HashMap<::std::string::String, ::std::string::String> {
        self.0
            .volume_attributes
            .iter()
            .map(|(k, v)| (
                ::core::clone::Clone::clone(k),
                ::core::clone::Clone::clone(v),
            ))
            .collect()
    }

    /// nodePublishSecretRef is a reference to the secret object containing
    /// sensitive information to pass to the CSI driver to complete the CSI
    /// NodePublishVolume and NodeUnpublishVolume calls.
    /// This field is optional, and  may be empty if no secret is required. If the
    /// secret object contains more than one secret, all secret references are passed.
    /// +optional
    #[getter]
    fn node_publish_secret_ref(&self) -> ::core::option::Option<PyLocalObjectReference> {
        self.0
            .node_publish_secret_ref
            .clone()
            .into_option()
            .map(PyLocalObjectReference::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("driver", false),
                ("read_only", false),
                ("fs_type", false),
                ("volume_attributes", false),
                ("node_publish_secret_ref", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::CSIVolumeSource>
for PyCSIVolumeSource {
    fn from(value: super::k8s::io::api::core::v1::CSIVolumeSource) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyCSIVolumeSource>
for super::k8s::io::api::core::v1::CSIVolumeSource {
    fn from(value: PyCSIVolumeSource) -> Self {
        value.0
    }
}

/// Adds and removes POSIX capabilities from running containers.
#[::pyo3::pyclass(
    name = "Capabilities",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyCapabilities(pub super::k8s::io::api::core::v1::Capabilities);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyCapabilities {
    #[new]
    #[pyo3(signature = (*, add = None, drop = None))]
    fn new(
        add: ::core::option::Option<::std::vec::Vec<::std::string::String>>,
        drop: ::core::option::Option<::std::vec::Vec<::std::string::String>>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::Capabilities as ::core::default::Default>::default();
        if let ::core::option::Option::Some(value) = add {
            inner.add = value;
        }
        if let ::core::option::Option::Some(value) = drop {
            inner.drop = value;
        }
        Self(inner)
    }

    /// Added capabilities
    /// +optional
    /// +listType=atomic
    #[getter]
    fn add(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.add.clone()
    }

    /// Removed capabilities
    /// +optional
    /// +listType=atomic
    #[getter]
    fn drop(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.drop.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("add", false), ("drop", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::Capabilities>
for PyCapabilities {
    fn from(value: super::k8s::io::api::core::v1::Capabilities) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyCapabilities>
for super::k8s::io::api::core::v1::Capabilities {
    fn from(value: PyCapabilities) -> Self {
        value.0
    }
}

/// Represents a Ceph Filesystem mount that lasts the lifetime of a pod
/// Cephfs volumes do not support ownership management or SELinux relabeling.
#[::pyo3::pyclass(
    name = "CephFSVolumeSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyCephFSVolumeSource(pub super::k8s::io::api::core::v1::CephFSVolumeSource);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyCephFSVolumeSource {
    #[new]
    #[pyo3(
        signature = (
            *,
            monitors = None,
            path = None,
            user = None,
            secret_file = None,
            secret_ref = None,
            read_only = None
        )
    )]
    fn new(
        monitors: ::core::option::Option<::std::vec::Vec<::std::string::String>>,
        path: ::core::option::Option<::std::string::String>,
        user: ::core::option::Option<::std::string::String>,
        secret_file: ::core::option::Option<::std::string::String>,
        secret_ref: ::core::option::Option<PyLocalObjectReference>,
        read_only: ::core::option::Option<bool>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::CephFSVolumeSource as ::core::default::Default>::default();
        if let ::core::option::Option::Some(value) = monitors {
            inner.monitors = value;
        }
        {
            let value = path;
            inner.path = value;
        }
        {
            let value = user;
            inner.user = value;
        }
        {
            let value = secret_file;
            inner.secret_file = value;
        }
        {
            let value = secret_ref;
            inner.secret_ref = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = read_only;
            inner.read_only = value;
        }
        Self(inner)
    }

    /// monitors is Required: Monitors is a collection of Ceph monitors
    /// More info: https://examples.k8s.io/volumes/cephfs/README.md#how-to-use-it
    /// +listType=atomic
    #[getter]
    fn monitors(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.monitors.clone()
    }

    /// path is Optional: Used as the mounted root, rather than the full Ceph tree, default is /
    /// +optional
    #[getter]
    fn path(&self) -> ::core::option::Option<::std::string::String> {
        self.0.path.clone()
    }

    /// user is optional: User is the rados user name, default is admin
    /// More info: https://examples.k8s.io/volumes/cephfs/README.md#how-to-use-it
    /// +optional
    #[getter]
    fn user(&self) -> ::core::option::Option<::std::string::String> {
        self.0.user.clone()
    }

    /// secretFile is Optional: SecretFile is the path to key ring for User, default is /etc/ceph/user.secret
    /// More info: https://examples.k8s.io/volumes/cephfs/README.md#how-to-use-it
    /// +optional
    #[getter]
    fn secret_file(&self) -> ::core::option::Option<::std::string::String> {
        self.0.secret_file.clone()
    }

    /// secretRef is Optional: SecretRef is reference to the authentication secret for User, default is empty.
    /// More info: https://examples.k8s.io/volumes/cephfs/README.md#how-to-use-it
    /// +optional
    #[getter]
    fn secret_ref(&self) -> ::core::option::Option<PyLocalObjectReference> {
        self.0.secret_ref.clone().into_option().map(PyLocalObjectReference::from)
    }

    /// readOnly is Optional: Defaults to false (read/write). ReadOnly here will force
    /// the ReadOnly setting in VolumeMounts.
    /// More info: https://examples.k8s.io/volumes/cephfs/README.md#how-to-use-it
    /// +optional
    #[getter]
    fn read_only(&self) -> ::core::option::Option<bool> {
        self.0.read_only
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("monitors", false),
                ("path", false),
                ("user", false),
                ("secret_file", false),
                ("secret_ref", false),
                ("read_only", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::CephFSVolumeSource>
for PyCephFSVolumeSource {
    fn from(value: super::k8s::io::api::core::v1::CephFSVolumeSource) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyCephFSVolumeSource>
for super::k8s::io::api::core::v1::CephFSVolumeSource {
    fn from(value: PyCephFSVolumeSource) -> Self {
        value.0
    }
}

/// Represents a cinder volume resource in Openstack.
/// A Cinder volume must exist before mounting to a container.
/// The volume must also be in the same region as the kubelet.
/// Cinder volumes support ownership management and SELinux relabeling.
#[::pyo3::pyclass(
    name = "CinderVolumeSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyCinderVolumeSource(pub super::k8s::io::api::core::v1::CinderVolumeSource);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyCinderVolumeSource {
    #[new]
    #[pyo3(
        signature = (
            *,
            volume_id = None,
            fs_type = None,
            read_only = None,
            secret_ref = None
        )
    )]
    fn new(
        volume_id: ::core::option::Option<::std::string::String>,
        fs_type: ::core::option::Option<::std::string::String>,
        read_only: ::core::option::Option<bool>,
        secret_ref: ::core::option::Option<PyLocalObjectReference>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::CinderVolumeSource as ::core::default::Default>::default();
        {
            let value = volume_id;
            inner.volume_id = value;
        }
        {
            let value = fs_type;
            inner.fs_type = value;
        }
        {
            let value = read_only;
            inner.read_only = value;
        }
        {
            let value = secret_ref;
            inner.secret_ref = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        Self(inner)
    }

    /// volumeID used to identify the volume in cinder.
    /// More info: https://examples.k8s.io/mysql-cinder-pd/README.md
    #[getter]
    fn volume_id(&self) -> ::core::option::Option<::std::string::String> {
        self.0.volume_id.clone()
    }

    /// fsType is the filesystem type to mount.
    /// Must be a filesystem type supported by the host operating system.
    /// Examples: "ext4", "xfs", "ntfs". Implicitly inferred to be "ext4" if unspecified.
    /// More info: https://examples.k8s.io/mysql-cinder-pd/README.md
    /// +optional
    #[getter]
    fn fs_type(&self) -> ::core::option::Option<::std::string::String> {
        self.0.fs_type.clone()
    }

    /// readOnly defaults to false (read/write). ReadOnly here will force
    /// the ReadOnly setting in VolumeMounts.
    /// More info: https://examples.k8s.io/mysql-cinder-pd/README.md
    /// +optional
    #[getter]
    fn read_only(&self) -> ::core::option::Option<bool> {
        self.0.read_only
    }

    /// secretRef is optional: points to a secret object containing parameters used to connect
    /// to OpenStack.
    /// +optional
    #[getter]
    fn secret_ref(&self) -> ::core::option::Option<PyLocalObjectReference> {
        self.0.secret_ref.clone().into_option().map(PyLocalObjectReference::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("volume_id", false),
                ("fs_type", false),
                ("read_only", false),
                ("secret_ref", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::CinderVolumeSource>
for PyCinderVolumeSource {
    fn from(value: super::k8s::io::api::core::v1::CinderVolumeSource) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyCinderVolumeSource>
for super::k8s::io::api::core::v1::CinderVolumeSource {
    fn from(value: PyCinderVolumeSource) -> Self {
        value.0
    }
}

/// ClientIPConfig represents the configurations of Client IP based session affinity.
#[::pyo3::pyclass(
    name = "ClientIPConfig",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyClientIPConfig(pub super::k8s::io::api::core::v1::ClientIPConfig);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyClientIPConfig {
    /// timeoutSeconds specifies the seconds of ClientIP type session sticky time.
    /// The value must be >0 && <=86400(for 1 day) if ServiceAffinity == "ClientIP".
    /// Default value is 10800(for 3 hours).
    /// +optional
    #[getter]
    fn timeout_seconds(&self) -> ::core::option::Option<i32> {
        self.0.timeout_seconds
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("timeout_seconds", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::ClientIPConfig>
for PyClientIPConfig {
    fn from(value: super::k8s::io::api::core::v1::ClientIPConfig) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyClientIPConfig>
for super::k8s::io::api::core::v1::ClientIPConfig {
    fn from(value: PyClientIPConfig) -> Self {
        value.0
    }
}

/// ClusterTrustBundleProjection describes how to select a set of
/// ClusterTrustBundle objects and project their contents into the pod
/// filesystem.
#[::pyo3::pyclass(
    name = "ClusterTrustBundleProjection",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyClusterTrustBundleProjection(
    pub super::k8s::io::api::core::v1::ClusterTrustBundleProjection,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyClusterTrustBundleProjection {
    #[new]
    #[pyo3(
        signature = (
            *,
            name = None,
            signer_name = None,
            label_selector = None,
            optional = None,
            path = None
        )
    )]
    fn new(
        name: ::core::option::Option<::std::string::String>,
        signer_name: ::core::option::Option<::std::string::String>,
        label_selector: ::core::option::Option<PyLabelSelector>,
        optional: ::core::option::Option<bool>,
        path: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::ClusterTrustBundleProjection as ::core::default::Default>::default();
        {
            let value = name;
            inner.name = value;
        }
        {
            let value = signer_name;
            inner.signer_name = value;
        }
        {
            let value = label_selector;
            inner.label_selector = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = optional;
            inner.optional = value;
        }
        {
            let value = path;
            inner.path = value;
        }
        Self(inner)
    }

    /// Select a single ClusterTrustBundle by object name.  Mutually-exclusive
    /// with signerName and labelSelector.
    /// +optional
    #[getter]
    fn name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.name.clone()
    }

    /// Select all ClusterTrustBundles that match this signer name.
    /// Mutually-exclusive with name.  The contents of all selected
    /// ClusterTrustBundles will be unified and deduplicated.
    /// +optional
    #[getter]
    fn signer_name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.signer_name.clone()
    }

    /// Select all ClusterTrustBundles that match this label selector.  Only has
    /// effect if signerName is set.  Mutually-exclusive with name.  If unset,
    /// interpreted as "match nothing".  If set but empty, interpreted as "match
    /// everything".
    /// +optional
    #[getter]
    fn label_selector(&self) -> ::core::option::Option<PyLabelSelector> {
        self.0.label_selector.clone().into_option().map(PyLabelSelector::from)
    }

    /// If true, don't block pod startup if the referenced ClusterTrustBundle(s)
    /// aren't available.  If using name, then the named ClusterTrustBundle is
    /// allowed not to exist.  If using signerName, then the combination of
    /// signerName and labelSelector is allowed to match zero
    /// ClusterTrustBundles.
    /// +optional
    #[getter]
    fn optional(&self) -> ::core::option::Option<bool> {
        self.0.optional
    }

    /// Relative path from the volume root to write the bundle.
    #[getter]
    fn path(&self) -> ::core::option::Option<::std::string::String> {
        self.0.path.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("name", false),
                ("signer_name", false),
                ("label_selector", false),
                ("optional", false),
                ("path", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::ClusterTrustBundleProjection>
for PyClusterTrustBundleProjection {
    fn from(value: super::k8s::io::api::core::v1::ClusterTrustBundleProjection) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyClusterTrustBundleProjection>
for super::k8s::io::api::core::v1::ClusterTrustBundleProjection {
    fn from(value: PyClusterTrustBundleProjection) -> Self {
        value.0
    }
}

/// ConfigMapEnvSource selects a ConfigMap to populate the environment
/// variables with.
///
/// The contents of the target ConfigMap's Data field will represent the
/// key-value pairs as environment variables.
#[::pyo3::pyclass(
    name = "ConfigMapEnvSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyConfigMapEnvSource(pub super::k8s::io::api::core::v1::ConfigMapEnvSource);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyConfigMapEnvSource {
    #[new]
    #[pyo3(signature = (*, local_object_reference = None, optional = None))]
    fn new(
        local_object_reference: ::core::option::Option<PyLocalObjectReference>,
        optional: ::core::option::Option<bool>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::ConfigMapEnvSource as ::core::default::Default>::default();
        {
            let value = local_object_reference;
            inner.local_object_reference = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = optional;
            inner.optional = value;
        }
        Self(inner)
    }

    /// The ConfigMap to select from.
    #[getter]
    fn local_object_reference(&self) -> ::core::option::Option<PyLocalObjectReference> {
        self.0
            .local_object_reference
            .clone()
            .into_option()
            .map(PyLocalObjectReference::from)
    }

    /// Specify whether the ConfigMap must be defined
    /// +optional
    #[getter]
    fn optional(&self) -> ::core::option::Option<bool> {
        self.0.optional
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("local_object_reference", false), ("optional", false)],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::ConfigMapEnvSource>
for PyConfigMapEnvSource {
    fn from(value: super::k8s::io::api::core::v1::ConfigMapEnvSource) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyConfigMapEnvSource>
for super::k8s::io::api::core::v1::ConfigMapEnvSource {
    fn from(value: PyConfigMapEnvSource) -> Self {
        value.0
    }
}

/// Selects a key from a ConfigMap.
/// +structType=atomic
#[::pyo3::pyclass(
    name = "ConfigMapKeySelector",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyConfigMapKeySelector(
    pub super::k8s::io::api::core::v1::ConfigMapKeySelector,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyConfigMapKeySelector {
    #[new]
    #[pyo3(signature = (*, local_object_reference = None, key = None, optional = None))]
    fn new(
        local_object_reference: ::core::option::Option<PyLocalObjectReference>,
        key: ::core::option::Option<::std::string::String>,
        optional: ::core::option::Option<bool>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::ConfigMapKeySelector as ::core::default::Default>::default();
        {
            let value = local_object_reference;
            inner.local_object_reference = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = key;
            inner.key = value;
        }
        {
            let value = optional;
            inner.optional = value;
        }
        Self(inner)
    }

    /// The ConfigMap to select from.
    #[getter]
    fn local_object_reference(&self) -> ::core::option::Option<PyLocalObjectReference> {
        self.0
            .local_object_reference
            .clone()
            .into_option()
            .map(PyLocalObjectReference::from)
    }

    /// The key to select.
    #[getter]
    fn key(&self) -> ::core::option::Option<::std::string::String> {
        self.0.key.clone()
    }

    /// Specify whether the ConfigMap or its key must be defined
    /// +optional
    #[getter]
    fn optional(&self) -> ::core::option::Option<bool> {
        self.0.optional
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("local_object_reference", false), ("key", false), ("optional", false)],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::ConfigMapKeySelector>
for PyConfigMapKeySelector {
    fn from(value: super::k8s::io::api::core::v1::ConfigMapKeySelector) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyConfigMapKeySelector>
for super::k8s::io::api::core::v1::ConfigMapKeySelector {
    fn from(value: PyConfigMapKeySelector) -> Self {
        value.0
    }
}

/// Adapts a ConfigMap into a projected volume.
///
/// The contents of the target ConfigMap's Data field will be presented in a
/// projected volume as files using the keys in the Data field as the file names,
/// unless the items element is populated with specific mappings of keys to paths.
/// Note that this is identical to a configmap volume source without the default
/// mode.
#[::pyo3::pyclass(
    name = "ConfigMapProjection",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyConfigMapProjection(pub super::k8s::io::api::core::v1::ConfigMapProjection);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyConfigMapProjection {
    #[new]
    #[pyo3(
        signature = (*, local_object_reference = None, items = None, optional = None)
    )]
    fn new(
        local_object_reference: ::core::option::Option<PyLocalObjectReference>,
        items: ::core::option::Option<::std::vec::Vec<PyKeyToPath>>,
        optional: ::core::option::Option<bool>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::ConfigMapProjection as ::core::default::Default>::default();
        {
            let value = local_object_reference;
            inner.local_object_reference = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        if let ::core::option::Option::Some(value) = items {
            inner.items = value.into_iter().map(::core::convert::Into::into).collect();
        }
        {
            let value = optional;
            inner.optional = value;
        }
        Self(inner)
    }

    #[getter]
    fn local_object_reference(&self) -> ::core::option::Option<PyLocalObjectReference> {
        self.0
            .local_object_reference
            .clone()
            .into_option()
            .map(PyLocalObjectReference::from)
    }

    /// items if unspecified, each key-value pair in the Data field of the referenced
    /// ConfigMap will be projected into the volume as a file whose name is the
    /// key and content is the value. If specified, the listed keys will be
    /// projected into the specified paths, and unlisted keys will not be
    /// present. If a key is specified which is not present in the ConfigMap,
    /// the volume setup will error unless it is marked optional. Paths must be
    /// relative and may not contain the '..' path or start with '..'.
    /// +optional
    /// +listType=atomic
    #[getter]
    fn items(&self) -> ::std::vec::Vec<PyKeyToPath> {
        self.0.items.iter().cloned().map(PyKeyToPath::from).collect()
    }

    /// optional specify whether the ConfigMap or its keys must be defined
    /// +optional
    #[getter]
    fn optional(&self) -> ::core::option::Option<bool> {
        self.0.optional
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("local_object_reference", false), ("items", false), ("optional", false)],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::ConfigMapProjection>
for PyConfigMapProjection {
    fn from(value: super::k8s::io::api::core::v1::ConfigMapProjection) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyConfigMapProjection>
for super::k8s::io::api::core::v1::ConfigMapProjection {
    fn from(value: PyConfigMapProjection) -> Self {
        value.0
    }
}

/// Adapts a ConfigMap into a volume.
///
/// The contents of the target ConfigMap's Data field will be presented in a
/// volume as files using the keys in the Data field as the file names, unless
/// the items element is populated with specific mappings of keys to paths.
/// ConfigMap volumes support ownership management and SELinux relabeling.
#[::pyo3::pyclass(
    name = "ConfigMapVolumeSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyConfigMapVolumeSource(
    pub super::k8s::io::api::core::v1::ConfigMapVolumeSource,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyConfigMapVolumeSource {
    #[new]
    #[pyo3(
        signature = (
            *,
            local_object_reference = None,
            items = None,
            default_mode = None,
            optional = None
        )
    )]
    fn new(
        local_object_reference: ::core::option::Option<PyLocalObjectReference>,
        items: ::core::option::Option<::std::vec::Vec<PyKeyToPath>>,
        default_mode: ::core::option::Option<i32>,
        optional: ::core::option::Option<bool>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::ConfigMapVolumeSource as ::core::default::Default>::default();
        {
            let value = local_object_reference;
            inner.local_object_reference = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        if let ::core::option::Option::Some(value) = items {
            inner.items = value.into_iter().map(::core::convert::Into::into).collect();
        }
        {
            let value = default_mode;
            inner.default_mode = value;
        }
        {
            let value = optional;
            inner.optional = value;
        }
        Self(inner)
    }

    #[getter]
    fn local_object_reference(&self) -> ::core::option::Option<PyLocalObjectReference> {
        self.0
            .local_object_reference
            .clone()
            .into_option()
            .map(PyLocalObjectReference::from)
    }

    /// items if unspecified, each key-value pair in the Data field of the referenced
    /// ConfigMap will be projected into the volume as a file whose name is the
    /// key and content is the value. If specified, the listed keys will be
    /// projected into the specified paths, and unlisted keys will not be
    /// present. If a key is specified which is not present in the ConfigMap,
    /// the volume setup will error unless it is marked optional. Paths must be
    /// relative and may not contain the '..' path or start with '..'.
    /// +optional
    /// +listType=atomic
    #[getter]
    fn items(&self) -> ::std::vec::Vec<PyKeyToPath> {
        self.0.items.iter().cloned().map(PyKeyToPath::from).collect()
    }

    /// defaultMode is optional: mode bits used to set permissions on created files by default.
    /// Must be an octal value between 0000 and 0777 or a decimal value between 0 and 511.
    /// YAML accepts both octal and decimal values, JSON requires decimal values for mode bits.
    /// Defaults to 0644.
    /// Directories within the path are not affected by this setting.
    /// This might be in conflict with other options that affect the file
    /// mode, like fsGroup, and the result can be other mode bits set.
    /// +optional
    #[getter]
    fn default_mode(&self) -> ::core::option::Option<i32> {
        self.0.default_mode
    }

    /// optional specify whether the ConfigMap or its keys must be defined
    /// +optional
    #[getter]
    fn optional(&self) -> ::core::option::Option<bool> {
        self.0.optional
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("local_object_reference", false),
                ("items", false),
                ("default_mode", false),
                ("optional", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::ConfigMapVolumeSource>
for PyConfigMapVolumeSource {
    fn from(value: super::k8s::io::api::core::v1::ConfigMapVolumeSource) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyConfigMapVolumeSource>
for super::k8s::io::api::core::v1::ConfigMapVolumeSource {
    fn from(value: PyConfigMapVolumeSource) -> Self {
        value.0
    }
}

/// A single application container that you want to run within a pod.
#[::pyo3::pyclass(
    name = "Container",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyContainer(pub super::k8s::io::api::core::v1::Container);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyContainer {
    #[new]
    #[pyo3(
        signature = (
            *,
            name = None,
            image = None,
            command = None,
            args = None,
            working_dir = None,
            ports = None,
            env_from = None,
            env = None,
            resources = None,
            resize_policy = None,
            restart_policy = None,
            restart_policy_rules = None,
            volume_mounts = None,
            volume_devices = None,
            liveness_probe = None,
            readiness_probe = None,
            startup_probe = None,
            lifecycle = None,
            termination_message_path = None,
            termination_message_policy = None,
            image_pull_policy = None,
            security_context = None,
            stdin = None,
            stdin_once = None,
            tty = None
        )
    )]
    fn new(
        name: ::core::option::Option<::std::string::String>,
        image: ::core::option::Option<::std::string::String>,
        command: ::core::option::Option<::std::vec::Vec<::std::string::String>>,
        args: ::core::option::Option<::std::vec::Vec<::std::string::String>>,
        working_dir: ::core::option::Option<::std::string::String>,
        ports: ::core::option::Option<::std::vec::Vec<PyContainerPort>>,
        env_from: ::core::option::Option<::std::vec::Vec<PyEnvFromSource>>,
        env: ::core::option::Option<::std::vec::Vec<PyEnvVar>>,
        resources: ::core::option::Option<PyResourceRequirements>,
        resize_policy: ::core::option::Option<::std::vec::Vec<PyContainerResizePolicy>>,
        restart_policy: ::core::option::Option<::std::string::String>,
        restart_policy_rules: ::core::option::Option<
            ::std::vec::Vec<PyContainerRestartRule>,
        >,
        volume_mounts: ::core::option::Option<::std::vec::Vec<PyVolumeMount>>,
        volume_devices: ::core::option::Option<::std::vec::Vec<PyVolumeDevice>>,
        liveness_probe: ::core::option::Option<PyProbe>,
        readiness_probe: ::core::option::Option<PyProbe>,
        startup_probe: ::core::option::Option<PyProbe>,
        lifecycle: ::core::option::Option<PyLifecycle>,
        termination_message_path: ::core::option::Option<::std::string::String>,
        termination_message_policy: ::core::option::Option<::std::string::String>,
        image_pull_policy: ::core::option::Option<::std::string::String>,
        security_context: ::core::option::Option<PySecurityContext>,
        stdin: ::core::option::Option<bool>,
        stdin_once: ::core::option::Option<bool>,
        tty: ::core::option::Option<bool>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::Container as ::core::default::Default>::default();
        {
            let value = name;
            inner.name = value;
        }
        {
            let value = image;
            inner.image = value;
        }
        if let ::core::option::Option::Some(value) = command {
            inner.command = value;
        }
        if let ::core::option::Option::Some(value) = args {
            inner.args = value;
        }
        {
            let value = working_dir;
            inner.working_dir = value;
        }
        if let ::core::option::Option::Some(value) = ports {
            inner.ports = value.into_iter().map(::core::convert::Into::into).collect();
        }
        if let ::core::option::Option::Some(value) = env_from {
            inner.env_from = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        if let ::core::option::Option::Some(value) = env {
            inner.env = value.into_iter().map(::core::convert::Into::into).collect();
        }
        {
            let value = resources;
            inner.resources = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        if let ::core::option::Option::Some(value) = resize_policy {
            inner.resize_policy = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        {
            let value = restart_policy;
            inner.restart_policy = value;
        }
        if let ::core::option::Option::Some(value) = restart_policy_rules {
            inner.restart_policy_rules = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        if let ::core::option::Option::Some(value) = volume_mounts {
            inner.volume_mounts = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        if let ::core::option::Option::Some(value) = volume_devices {
            inner.volume_devices = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        {
            let value = liveness_probe;
            inner.liveness_probe = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = readiness_probe;
            inner.readiness_probe = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = startup_probe;
            inner.startup_probe = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = lifecycle;
            inner.lifecycle = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = termination_message_path;
            inner.termination_message_path = value;
        }
        {
            let value = termination_message_policy;
            inner.termination_message_policy = value;
        }
        {
            let value = image_pull_policy;
            inner.image_pull_policy = value;
        }
        {
            let value = security_context;
            inner.security_context = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = stdin;
            inner.stdin = value;
        }
        {
            let value = stdin_once;
            inner.stdin_once = value;
        }
        {
            let value = tty;
            inner.tty = value;
        }
        Self(inner)
    }

    /// Name of the container specified as a DNS_LABEL.
    /// Each container in a pod must have a unique name (DNS_LABEL).
    /// Cannot be updated.
    #[getter]
    fn name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.name.clone()
    }

    /// Container image name.
    /// More info: https://kubernetes.io/docs/concepts/containers/images
    /// This field is optional to allow higher level config management to default or override
    /// container images in workload controllers like Deployments and StatefulSets.
    /// +optional
    #[getter]
    fn image(&self) -> ::core::option::Option<::std::string::String> {
        self.0.image.clone()
    }

    /// Entrypoint array. Not executed within a shell.
    /// The container image's ENTRYPOINT is used if this is not provided.
    /// Variable references $(VAR_NAME) are expanded using the container's environment. If a variable
    /// cannot be resolved, the reference in the input string will be unchanged. Double $$ are reduced
    /// to a single $, which allows for escaping the $(VAR_NAME) syntax: i.e. "$$(VAR_NAME)" will
    /// produce the string literal "$(VAR_NAME)". Escaped references will never be expanded, regardless
    /// of whether the variable exists or not. Cannot be updated.
    /// More info: https://kubernetes.io/docs/tasks/inject-data-application/define-command-argument-container/#running-a-command-in-a-shell
    /// +optional
    /// +listType=atomic
    #[getter]
    fn command(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.command.clone()
    }

    /// Arguments to the entrypoint.
    /// The container image's CMD is used if this is not provided.
    /// Variable references $(VAR_NAME) are expanded using the container's environment. If a variable
    /// cannot be resolved, the reference in the input string will be unchanged. Double $$ are reduced
    /// to a single $, which allows for escaping the $(VAR_NAME) syntax: i.e. "$$(VAR_NAME)" will
    /// produce the string literal "$(VAR_NAME)". Escaped references will never be expanded, regardless
    /// of whether the variable exists or not. Cannot be updated.
    /// More info: https://kubernetes.io/docs/tasks/inject-data-application/define-command-argument-container/#running-a-command-in-a-shell
    /// +optional
    /// +listType=atomic
    #[getter]
    fn args(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.args.clone()
    }

    /// Container's working directory.
    /// If not specified, the container runtime's default will be used, which
    /// might be configured in the container image.
    /// Cannot be updated.
    /// +optional
    #[getter]
    fn working_dir(&self) -> ::core::option::Option<::std::string::String> {
        self.0.working_dir.clone()
    }

    /// List of ports to expose from the container. Not specifying a port here
    /// DOES NOT prevent that port from being exposed. Any port which is
    /// listening on the default "0.0.0.0" address inside a container will be
    /// accessible from the network.
    /// Modifying this array with strategic merge patch may corrupt the data.
    /// For more information See https://github.com/kubernetes/kubernetes/issues/108255.
    /// Cannot be updated.
    /// +optional
    /// +patchMergeKey=containerPort
    /// +patchStrategy=merge
    /// +listType=map
    /// +listMapKey=containerPort
    /// +listMapKey=protocol
    #[getter]
    fn ports(&self) -> ::std::vec::Vec<PyContainerPort> {
        self.0.ports.iter().cloned().map(PyContainerPort::from).collect()
    }

    /// List of sources to populate environment variables in the container.
    /// The keys defined within a source may consist of any printable ASCII characters except '='.
    /// When a key exists in multiple
    /// sources, the value associated with the last source will take precedence.
    /// Values defined by an Env with a duplicate key will take precedence.
    /// Cannot be updated.
    /// +optional
    /// +listType=atomic
    #[getter]
    fn env_from(&self) -> ::std::vec::Vec<PyEnvFromSource> {
        self.0.env_from.iter().cloned().map(PyEnvFromSource::from).collect()
    }

    /// List of environment variables to set in the container.
    /// Cannot be updated.
    /// +optional
    /// +patchMergeKey=name
    /// +patchStrategy=merge
    /// +listType=map
    /// +listMapKey=name
    #[getter]
    fn env(&self) -> ::std::vec::Vec<PyEnvVar> {
        self.0.env.iter().cloned().map(PyEnvVar::from).collect()
    }

    /// Compute Resources required by this container.
    /// Cannot be updated.
    /// More info: https://kubernetes.io/docs/concepts/configuration/manage-resources-containers/
    /// +optional
    #[getter]
    fn resources(&self) -> ::core::option::Option<PyResourceRequirements> {
        self.0.resources.clone().into_option().map(PyResourceRequirements::from)
    }

    /// Resources resize policy for the container.
    /// This field cannot be set on ephemeral containers.
    /// +featureGate=InPlacePodVerticalScaling
    /// +optional
    /// +listType=atomic
    #[getter]
    fn resize_policy(&self) -> ::std::vec::Vec<PyContainerResizePolicy> {
        self.0.resize_policy.iter().cloned().map(PyContainerResizePolicy::from).collect()
    }

    /// RestartPolicy defines the restart behavior of individual containers in a pod.
    /// This overrides the pod-level restart policy. When this field is not specified,
    /// the restart behavior is defined by the Pod's restart policy and the container type.
    /// Additionally, setting the RestartPolicy as "Always" for the init container will
    /// have the following effect:
    /// this init container will be continually restarted on
    /// exit until all regular containers have terminated. Once all regular
    /// containers have completed, all init containers with restartPolicy "Always"
    /// will be shut down. This lifecycle differs from normal init containers and
    /// is often referred to as a "sidecar" container. Although this init
    /// container still starts in the init container sequence, it does not wait
    /// for the container to complete before proceeding to the next init
    /// container. Instead, the next init container starts immediately after this
    /// init container is started, or after any startupProbe has successfully
    /// completed.
    /// +optional
    #[getter]
    fn restart_policy(&self) -> ::core::option::Option<::std::string::String> {
        self.0.restart_policy.clone()
    }

    /// Represents a list of rules to be checked to determine if the
    /// container should be restarted on exit. The rules are evaluated in
    /// order. Once a rule matches a container exit condition, the remaining
    /// rules are ignored. If no rule matches the container exit condition,
    /// the Container-level restart policy determines the whether the container
    /// is restarted or not. Constraints on the rules:
    /// - At most 20 rules are allowed.
    /// - Rules can have the same action.
    /// - Identical rules are not forbidden in validations.
    /// When rules are specified, container MUST set RestartPolicy explicitly
    /// even it if matches the Pod's RestartPolicy.
    /// +featureGate=ContainerRestartRules
    /// +optional
    /// +listType=atomic
    #[getter]
    fn restart_policy_rules(&self) -> ::std::vec::Vec<PyContainerRestartRule> {
        self.0
            .restart_policy_rules
            .iter()
            .cloned()
            .map(PyContainerRestartRule::from)
            .collect()
    }

    /// Pod volumes to mount into the container's filesystem.
    /// Cannot be updated.
    /// +optional
    /// +patchMergeKey=mountPath
    /// +patchStrategy=merge
    /// +listType=map
    /// +listMapKey=mountPath
    #[getter]
    fn volume_mounts(&self) -> ::std::vec::Vec<PyVolumeMount> {
        self.0.volume_mounts.iter().cloned().map(PyVolumeMount::from).collect()
    }

    /// volumeDevices is the list of block devices to be used by the container.
    /// +patchMergeKey=devicePath
    /// +patchStrategy=merge
    /// +listType=map
    /// +listMapKey=devicePath
    /// +optional
    #[getter]
    fn volume_devices(&self) -> ::std::vec::Vec<PyVolumeDevice> {
        self.0.volume_devices.iter().cloned().map(PyVolumeDevice::from).collect()
    }

    /// Periodic probe of container liveness.
    /// Container will be restarted if the probe fails.
    /// Cannot be updated.
    /// More info: https://kubernetes.io/docs/concepts/workloads/pods/pod-lifecycle#container-probes
    /// +optional
    #[getter]
    fn liveness_probe(&self) -> ::core::option::Option<PyProbe> {
        self.0.liveness_probe.clone().into_option().map(PyProbe::from)
    }

    /// Periodic probe of container service readiness.
    /// Container will be removed from service endpoints if the probe fails.
    /// Cannot be updated.
    /// More info: https://kubernetes.io/docs/concepts/workloads/pods/pod-lifecycle#container-probes
    /// +optional
    #[getter]
    fn readiness_probe(&self) -> ::core::option::Option<PyProbe> {
        self.0.readiness_probe.clone().into_option().map(PyProbe::from)
    }

    /// StartupProbe indicates that the Pod has successfully initialized.
    /// If specified, no other probes are executed until this completes successfully.
    /// If this probe fails, the Pod will be restarted, just as if the livenessProbe failed.
    /// This can be used to provide different probe parameters at the beginning of a Pod's lifecycle,
    /// when it might take a long time to load data or warm a cache, than during steady-state operation.
    /// This cannot be updated.
    /// More info: https://kubernetes.io/docs/concepts/workloads/pods/pod-lifecycle#container-probes
    /// +optional
    #[getter]
    fn startup_probe(&self) -> ::core::option::Option<PyProbe> {
        self.0.startup_probe.clone().into_option().map(PyProbe::from)
    }

    /// Actions that the management system should take in response to container lifecycle events.
    /// Cannot be updated.
    /// +optional
    #[getter]
    fn lifecycle(&self) -> ::core::option::Option<PyLifecycle> {
        self.0.lifecycle.clone().into_option().map(PyLifecycle::from)
    }

    /// Optional: Path at which the file to which the container's termination message
    /// will be written is mounted into the container's filesystem.
    /// Message written is intended to be brief final status, such as an assertion failure message.
    /// Will be truncated by the node if greater than 4096 bytes. The total message length across
    /// all containers will be limited to 12kb.
    /// Defaults to /dev/termination-log.
    /// Cannot be updated.
    /// +optional
    #[getter]
    fn termination_message_path(&self) -> ::core::option::Option<::std::string::String> {
        self.0.termination_message_path.clone()
    }

    /// Indicate how the termination message should be populated. File will use the contents of
    /// terminationMessagePath to populate the container status message on both success and failure.
    /// FallbackToLogsOnError will use the last chunk of container log output if the termination
    /// message file is empty and the container exited with an error.
    /// The log output is limited to 2048 bytes or 80 lines, whichever is smaller.
    /// Defaults to File.
    /// Cannot be updated.
    /// +optional
    #[getter]
    fn termination_message_policy(
        &self,
    ) -> ::core::option::Option<::std::string::String> {
        self.0.termination_message_policy.clone()
    }

    /// Image pull policy.
    /// One of Always, Never, IfNotPresent.
    /// Defaults to Always if :latest tag is specified, or IfNotPresent otherwise.
    /// Cannot be updated.
    /// More info: https://kubernetes.io/docs/concepts/containers/images#updating-images
    /// +optional
    #[getter]
    fn image_pull_policy(&self) -> ::core::option::Option<::std::string::String> {
        self.0.image_pull_policy.clone()
    }

    /// SecurityContext defines the security options the container should be run with.
    /// If set, the fields of SecurityContext override the equivalent fields of PodSecurityContext.
    /// More info: https://kubernetes.io/docs/tasks/configure-pod-container/security-context/
    /// +optional
    #[getter]
    fn security_context(&self) -> ::core::option::Option<PySecurityContext> {
        self.0.security_context.clone().into_option().map(PySecurityContext::from)
    }

    /// Whether this container should allocate a buffer for stdin in the container runtime. If this
    /// is not set, reads from stdin in the container will always result in EOF.
    /// Default is false.
    /// +optional
    #[getter]
    fn stdin(&self) -> ::core::option::Option<bool> {
        self.0.stdin
    }

    /// Whether the container runtime should close the stdin channel after it has been opened by
    /// a single attach. When stdin is true the stdin stream will remain open across multiple attach
    /// sessions. If stdinOnce is set to true, stdin is opened on container start, is empty until the
    /// first client attaches to stdin, and then remains open and accepts data until the client disconnects,
    /// at which time stdin is closed and remains closed until the container is restarted. If this
    /// flag is false, a container processes that reads from stdin will never receive an EOF.
    /// Default is false
    /// +optional
    #[getter]
    fn stdin_once(&self) -> ::core::option::Option<bool> {
        self.0.stdin_once
    }

    /// Whether this container should allocate a TTY for itself, also requires 'stdin' to be true.
    /// Default is false.
    /// +optional
    #[getter]
    fn tty(&self) -> ::core::option::Option<bool> {
        self.0.tty
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("name", false),
                ("image", false),
                ("command", false),
                ("args", false),
                ("working_dir", false),
                ("ports", false),
                ("env_from", false),
                ("env", false),
                ("resources", false),
                ("resize_policy", false),
                ("restart_policy", false),
                ("restart_policy_rules", false),
                ("volume_mounts", false),
                ("volume_devices", false),
                ("liveness_probe", false),
                ("readiness_probe", false),
                ("startup_probe", false),
                ("lifecycle", false),
                ("termination_message_path", false),
                ("termination_message_policy", false),
                ("image_pull_policy", false),
                ("security_context", false),
                ("stdin", false),
                ("stdin_once", false),
                ("tty", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::Container> for PyContainer {
    fn from(value: super::k8s::io::api::core::v1::Container) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyContainer> for super::k8s::io::api::core::v1::Container {
    fn from(value: PyContainer) -> Self {
        value.0
    }
}

/// ContainerPort represents a network port in a single container.
#[::pyo3::pyclass(
    name = "ContainerPort",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyContainerPort(pub super::k8s::io::api::core::v1::ContainerPort);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyContainerPort {
    #[new]
    #[pyo3(
        signature = (
            *,
            name = None,
            host_port = None,
            container_port = None,
            protocol = None,
            host_ip = None
        )
    )]
    fn new(
        name: ::core::option::Option<::std::string::String>,
        host_port: ::core::option::Option<i32>,
        container_port: ::core::option::Option<i32>,
        protocol: ::core::option::Option<::std::string::String>,
        host_ip: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::ContainerPort as ::core::default::Default>::default();
        {
            let value = name;
            inner.name = value;
        }
        {
            let value = host_port;
            inner.host_port = value;
        }
        {
            let value = container_port;
            inner.container_port = value;
        }
        {
            let value = protocol;
            inner.protocol = value;
        }
        {
            let value = host_ip;
            inner.host_ip = value;
        }
        Self(inner)
    }

    /// If specified, this must be an IANA_SVC_NAME and unique within the pod. Each
    /// named port in a pod must have a unique name. Name for the port that can be
    /// referred to by services.
    /// +optional
    #[getter]
    fn name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.name.clone()
    }

    /// Number of port to expose on the host.
    /// If specified, this must be a valid port number, 0 < x < 65536.
    /// If HostNetwork is specified, this must match ContainerPort.
    /// Most containers do not need this.
    /// +optional
    #[getter]
    fn host_port(&self) -> ::core::option::Option<i32> {
        self.0.host_port
    }

    /// Number of port to expose on the pod's IP address.
    /// This must be a valid port number, 0 < x < 65536.
    #[getter]
    fn container_port(&self) -> ::core::option::Option<i32> {
        self.0.container_port
    }

    /// Protocol for port. Must be UDP, TCP, or SCTP.
    /// Defaults to "TCP".
    /// +optional
    /// +default="TCP"
    #[getter]
    fn protocol(&self) -> ::core::option::Option<::std::string::String> {
        self.0.protocol.clone()
    }

    /// What host IP to bind the external port to.
    /// +optional
    #[getter]
    fn host_ip(&self) -> ::core::option::Option<::std::string::String> {
        self.0.host_ip.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("name", false),
                ("host_port", false),
                ("container_port", false),
                ("protocol", false),
                ("host_ip", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::ContainerPort>
for PyContainerPort {
    fn from(value: super::k8s::io::api::core::v1::ContainerPort) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyContainerPort>
for super::k8s::io::api::core::v1::ContainerPort {
    fn from(value: PyContainerPort) -> Self {
        value.0
    }
}

/// ContainerResizePolicy represents resource resize policy for the container.
#[::pyo3::pyclass(
    name = "ContainerResizePolicy",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyContainerResizePolicy(
    pub super::k8s::io::api::core::v1::ContainerResizePolicy,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyContainerResizePolicy {
    #[new]
    #[pyo3(signature = (*, resource_name = None, restart_policy = None))]
    fn new(
        resource_name: ::core::option::Option<::std::string::String>,
        restart_policy: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::ContainerResizePolicy as ::core::default::Default>::default();
        {
            let value = resource_name;
            inner.resource_name = value;
        }
        {
            let value = restart_policy;
            inner.restart_policy = value;
        }
        Self(inner)
    }

    /// Name of the resource to which this resource resize policy applies.
    /// Supported values: cpu, memory.
    #[getter]
    fn resource_name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.resource_name.clone()
    }

    /// Restart policy to apply when specified resource is resized.
    /// If not specified, it defaults to NotRequired.
    #[getter]
    fn restart_policy(&self) -> ::core::option::Option<::std::string::String> {
        self.0.restart_policy.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("resource_name", false), ("restart_policy", false)],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::ContainerResizePolicy>
for PyContainerResizePolicy {
    fn from(value: super::k8s::io::api::core::v1::ContainerResizePolicy) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyContainerResizePolicy>
for super::k8s::io::api::core::v1::ContainerResizePolicy {
    fn from(value: PyContainerResizePolicy) -> Self {
        value.0
    }
}

/// ContainerRestartRule describes how a container exit is handled.
#[::pyo3::pyclass(
    name = "ContainerRestartRule",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyContainerRestartRule(
    pub super::k8s::io::api::core::v1::ContainerRestartRule,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyContainerRestartRule {
    #[new]
    #[pyo3(signature = (*, action = None, exit_codes = None))]
    fn new(
        action: ::core::option::Option<::std::string::String>,
        exit_codes: ::core::option::Option<PyContainerRestartRuleOnExitCodes>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::ContainerRestartRule as ::core::default::Default>::default();
        {
            let value = action;
            inner.action = value;
        }
        {
            let value = exit_codes;
            inner.exit_codes = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        Self(inner)
    }

    /// Specifies the action taken on a container exit if the requirements
    /// are satisfied. The only possible value is "Restart" to restart the
    /// container.
    /// +required
    #[getter]
    fn action(&self) -> ::core::option::Option<::std::string::String> {
        self.0.action.clone()
    }

    /// Represents the exit codes to check on container exits.
    /// +optional
    /// +oneOf=when
    #[getter]
    fn exit_codes(&self) -> ::core::option::Option<PyContainerRestartRuleOnExitCodes> {
        self.0
            .exit_codes
            .clone()
            .into_option()
            .map(PyContainerRestartRuleOnExitCodes::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("action", false), ("exit_codes", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::ContainerRestartRule>
for PyContainerRestartRule {
    fn from(value: super::k8s::io::api::core::v1::ContainerRestartRule) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyContainerRestartRule>
for super::k8s::io::api::core::v1::ContainerRestartRule {
    fn from(value: PyContainerRestartRule) -> Self {
        value.0
    }
}

/// ContainerRestartRuleOnExitCodes describes the condition
/// for handling an exited container based on its exit codes.
#[::pyo3::pyclass(
    name = "ContainerRestartRuleOnExitCodes",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyContainerRestartRuleOnExitCodes(
    pub super::k8s::io::api::core::v1::ContainerRestartRuleOnExitCodes,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyContainerRestartRuleOnExitCodes {
    #[new]
    #[pyo3(signature = (*, operator = None, values = None))]
    fn new(
        operator: ::core::option::Option<::std::string::String>,
        values: ::core::option::Option<::std::vec::Vec<i32>>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::ContainerRestartRuleOnExitCodes as ::core::default::Default>::default();
        {
            let value = operator;
            inner.operator = value;
        }
        if let ::core::option::Option::Some(value) = values {
            inner.values = value;
        }
        Self(inner)
    }

    /// Represents the relationship between the container exit code(s) and the
    /// specified values. Possible values are:
    /// - In: the requirement is satisfied if the container exit code is in the
    /// set of specified values.
    /// - NotIn: the requirement is satisfied if the container exit code is
    /// not in the set of specified values.
    /// +required
    #[getter]
    fn operator(&self) -> ::core::option::Option<::std::string::String> {
        self.0.operator.clone()
    }

    /// Specifies the set of values to check for container exit codes.
    /// At most 255 elements are allowed.
    /// +optional
    /// +listType=set
    #[getter]
    fn values(&self) -> ::std::vec::Vec<i32> {
        self.0.values.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("operator", false), ("values", false)])
    }
}

impl ::core::convert::From<
    super::k8s::io::api::core::v1::ContainerRestartRuleOnExitCodes,
> for PyContainerRestartRuleOnExitCodes {
    fn from(
        value: super::k8s::io::api::core::v1::ContainerRestartRuleOnExitCodes,
    ) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyContainerRestartRuleOnExitCodes>
for super::k8s::io::api::core::v1::ContainerRestartRuleOnExitCodes {
    fn from(value: PyContainerRestartRuleOnExitCodes) -> Self {
        value.0
    }
}

/// Represents downward API info for projecting into a projected volume.
/// Note that this is identical to a downwardAPI volume source without the default
/// mode.
#[::pyo3::pyclass(
    name = "DownwardAPIProjection",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyDownwardAPIProjection(
    pub super::k8s::io::api::core::v1::DownwardAPIProjection,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyDownwardAPIProjection {
    #[new]
    #[pyo3(signature = (*, items = None))]
    fn new(
        items: ::core::option::Option<::std::vec::Vec<PyDownwardAPIVolumeFile>>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::DownwardAPIProjection as ::core::default::Default>::default();
        if let ::core::option::Option::Some(value) = items {
            inner.items = value.into_iter().map(::core::convert::Into::into).collect();
        }
        Self(inner)
    }

    /// Items is a list of DownwardAPIVolume file
    /// +optional
    /// +listType=atomic
    #[getter]
    fn items(&self) -> ::std::vec::Vec<PyDownwardAPIVolumeFile> {
        self.0.items.iter().cloned().map(PyDownwardAPIVolumeFile::from).collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("items", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::DownwardAPIProjection>
for PyDownwardAPIProjection {
    fn from(value: super::k8s::io::api::core::v1::DownwardAPIProjection) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyDownwardAPIProjection>
for super::k8s::io::api::core::v1::DownwardAPIProjection {
    fn from(value: PyDownwardAPIProjection) -> Self {
        value.0
    }
}

/// DownwardAPIVolumeFile represents information to create the file containing the pod field
#[::pyo3::pyclass(
    name = "DownwardAPIVolumeFile",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyDownwardAPIVolumeFile(
    pub super::k8s::io::api::core::v1::DownwardAPIVolumeFile,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyDownwardAPIVolumeFile {
    #[new]
    #[pyo3(
        signature = (
            *,
            path = None,
            field_ref = None,
            resource_field_ref = None,
            mode = None
        )
    )]
    fn new(
        path: ::core::option::Option<::std::string::String>,
        field_ref: ::core::option::Option<PyObjectFieldSelector>,
        resource_field_ref: ::core::option::Option<PyResourceFieldSelector>,
        mode: ::core::option::Option<i32>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::DownwardAPIVolumeFile as ::core::default::Default>::default();
        {
            let value = path;
            inner.path = value;
        }
        {
            let value = field_ref;
            inner.field_ref = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = resource_field_ref;
            inner.resource_field_ref = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = mode;
            inner.mode = value;
        }
        Self(inner)
    }

    /// Required: Path is  the relative path name of the file to be created. Must not be absolute or contain the '..' path. Must be utf-8 encoded. The first item of the relative path must not start with '..'
    #[getter]
    fn path(&self) -> ::core::option::Option<::std::string::String> {
        self.0.path.clone()
    }

    /// Required: Selects a field of the pod: only annotations, labels, name, namespace and uid are supported.
    /// +optional
    #[getter]
    fn field_ref(&self) -> ::core::option::Option<PyObjectFieldSelector> {
        self.0.field_ref.clone().into_option().map(PyObjectFieldSelector::from)
    }

    /// Selects a resource of the container: only resources limits and requests
    /// (limits.cpu, limits.memory, requests.cpu and requests.memory) are currently supported.
    /// +optional
    #[getter]
    fn resource_field_ref(&self) -> ::core::option::Option<PyResourceFieldSelector> {
        self.0
            .resource_field_ref
            .clone()
            .into_option()
            .map(PyResourceFieldSelector::from)
    }

    /// Optional: mode bits used to set permissions on this file, must be an octal value
    /// between 0000 and 0777 or a decimal value between 0 and 511.
    /// YAML accepts both octal and decimal values, JSON requires decimal values for mode bits.
    /// If not specified, the volume defaultMode will be used.
    /// This might be in conflict with other options that affect the file
    /// mode, like fsGroup, and the result can be other mode bits set.
    /// +optional
    #[getter]
    fn mode(&self) -> ::core::option::Option<i32> {
        self.0.mode
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("path", false),
                ("field_ref", false),
                ("resource_field_ref", false),
                ("mode", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::DownwardAPIVolumeFile>
for PyDownwardAPIVolumeFile {
    fn from(value: super::k8s::io::api::core::v1::DownwardAPIVolumeFile) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyDownwardAPIVolumeFile>
for super::k8s::io::api::core::v1::DownwardAPIVolumeFile {
    fn from(value: PyDownwardAPIVolumeFile) -> Self {
        value.0
    }
}

/// DownwardAPIVolumeSource represents a volume containing downward API info.
/// Downward API volumes support ownership management and SELinux relabeling.
#[::pyo3::pyclass(
    name = "DownwardAPIVolumeSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyDownwardAPIVolumeSource(
    pub super::k8s::io::api::core::v1::DownwardAPIVolumeSource,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyDownwardAPIVolumeSource {
    #[new]
    #[pyo3(signature = (*, items = None, default_mode = None))]
    fn new(
        items: ::core::option::Option<::std::vec::Vec<PyDownwardAPIVolumeFile>>,
        default_mode: ::core::option::Option<i32>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::DownwardAPIVolumeSource as ::core::default::Default>::default();
        if let ::core::option::Option::Some(value) = items {
            inner.items = value.into_iter().map(::core::convert::Into::into).collect();
        }
        {
            let value = default_mode;
            inner.default_mode = value;
        }
        Self(inner)
    }

    /// Items is a list of downward API volume file
    /// +optional
    /// +listType=atomic
    #[getter]
    fn items(&self) -> ::std::vec::Vec<PyDownwardAPIVolumeFile> {
        self.0.items.iter().cloned().map(PyDownwardAPIVolumeFile::from).collect()
    }

    /// Optional: mode bits to use on created files by default. Must be a
    /// Optional: mode bits used to set permissions on created files by default.
    /// Must be an octal value between 0000 and 0777 or a decimal value between 0 and 511.
    /// YAML accepts both octal and decimal values, JSON requires decimal values for mode bits.
    /// Defaults to 0644.
    /// Directories within the path are not affected by this setting.
    /// This might be in conflict with other options that affect the file
    /// mode, like fsGroup, and the result can be other mode bits set.
    /// +optional
    #[getter]
    fn default_mode(&self) -> ::core::option::Option<i32> {
        self.0.default_mode
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("items", false), ("default_mode", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::DownwardAPIVolumeSource>
for PyDownwardAPIVolumeSource {
    fn from(value: super::k8s::io::api::core::v1::DownwardAPIVolumeSource) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyDownwardAPIVolumeSource>
for super::k8s::io::api::core::v1::DownwardAPIVolumeSource {
    fn from(value: PyDownwardAPIVolumeSource) -> Self {
        value.0
    }
}

/// Represents an empty directory for a pod.
/// Empty directory volumes support ownership management and SELinux relabeling.
#[::pyo3::pyclass(
    name = "EmptyDirVolumeSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyEmptyDirVolumeSource(
    pub super::k8s::io::api::core::v1::EmptyDirVolumeSource,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyEmptyDirVolumeSource {
    #[new]
    #[pyo3(signature = (*, medium = None, size_limit = None))]
    fn new(
        medium: ::core::option::Option<::std::string::String>,
        size_limit: ::core::option::Option<PyQuantity>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::EmptyDirVolumeSource as ::core::default::Default>::default();
        {
            let value = medium;
            inner.medium = value;
        }
        {
            let value = size_limit;
            inner.size_limit = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        Self(inner)
    }

    /// medium represents what type of storage medium should back this directory.
    /// The default is "" which means to use the node's default medium.
    /// Must be an empty string (default) or Memory.
    /// More info: https://kubernetes.io/docs/concepts/storage/volumes#emptydir
    /// +optional
    #[getter]
    fn medium(&self) -> ::core::option::Option<::std::string::String> {
        self.0.medium.clone()
    }

    /// sizeLimit is the total amount of local storage required for this EmptyDir volume.
    /// The size limit is also applicable for memory medium.
    /// The maximum usage on memory medium EmptyDir would be the minimum value between
    /// the SizeLimit specified here and the sum of memory limits of all containers in a pod.
    /// The default is nil which means that the limit is undefined.
    /// More info: https://kubernetes.io/docs/concepts/storage/volumes#emptydir
    /// +optional
    #[getter]
    fn size_limit(&self) -> ::core::option::Option<PyQuantity> {
        self.0.size_limit.clone().into_option().map(PyQuantity::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("medium", false), ("size_limit", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::EmptyDirVolumeSource>
for PyEmptyDirVolumeSource {
    fn from(value: super::k8s::io::api::core::v1::EmptyDirVolumeSource) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyEmptyDirVolumeSource>
for super::k8s::io::api::core::v1::EmptyDirVolumeSource {
    fn from(value: PyEmptyDirVolumeSource) -> Self {
        value.0
    }
}

/// EnvFromSource represents the source of a set of ConfigMaps or Secrets
#[::pyo3::pyclass(
    name = "EnvFromSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyEnvFromSource(pub super::k8s::io::api::core::v1::EnvFromSource);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyEnvFromSource {
    #[new]
    #[pyo3(signature = (*, prefix = None, config_map_ref = None, secret_ref = None))]
    fn new(
        prefix: ::core::option::Option<::std::string::String>,
        config_map_ref: ::core::option::Option<PyConfigMapEnvSource>,
        secret_ref: ::core::option::Option<PySecretEnvSource>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::EnvFromSource as ::core::default::Default>::default();
        {
            let value = prefix;
            inner.prefix = value;
        }
        {
            let value = config_map_ref;
            inner.config_map_ref = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = secret_ref;
            inner.secret_ref = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        Self(inner)
    }

    /// Optional text to prepend to the name of each environment variable.
    /// May consist of any printable ASCII characters except '='.
    /// +optional
    #[getter]
    fn prefix(&self) -> ::core::option::Option<::std::string::String> {
        self.0.prefix.clone()
    }

    /// The ConfigMap to select from
    /// +optional
    #[getter]
    fn config_map_ref(&self) -> ::core::option::Option<PyConfigMapEnvSource> {
        self.0.config_map_ref.clone().into_option().map(PyConfigMapEnvSource::from)
    }

    /// The Secret to select from
    /// +optional
    #[getter]
    fn secret_ref(&self) -> ::core::option::Option<PySecretEnvSource> {
        self.0.secret_ref.clone().into_option().map(PySecretEnvSource::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("prefix", false), ("config_map_ref", false), ("secret_ref", false)],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::EnvFromSource>
for PyEnvFromSource {
    fn from(value: super::k8s::io::api::core::v1::EnvFromSource) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyEnvFromSource>
for super::k8s::io::api::core::v1::EnvFromSource {
    fn from(value: PyEnvFromSource) -> Self {
        value.0
    }
}

/// EnvVar represents an environment variable present in a Container.
#[::pyo3::pyclass(
    name = "EnvVar",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyEnvVar(pub super::k8s::io::api::core::v1::EnvVar);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyEnvVar {
    #[new]
    #[pyo3(signature = (*, name = None, value = None, value_from = None))]
    fn new(
        name: ::core::option::Option<::std::string::String>,
        value: ::core::option::Option<::std::string::String>,
        value_from: ::core::option::Option<PyEnvVarSource>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::EnvVar as ::core::default::Default>::default();
        {
            let value = name;
            inner.name = value;
        }
        {
            inner.value = value;
        }
        {
            let value = value_from;
            inner.value_from = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        Self(inner)
    }

    /// Name of the environment variable.
    /// May consist of any printable ASCII characters except '='.
    #[getter]
    fn name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.name.clone()
    }

    /// Variable references $(VAR_NAME) are expanded
    /// using the previously defined environment variables in the container and
    /// any service environment variables. If a variable cannot be resolved,
    /// the reference in the input string will be unchanged. Double $$ are reduced
    /// to a single $, which allows for escaping the $(VAR_NAME) syntax: i.e.
    /// "$$(VAR_NAME)" will produce the string literal "$(VAR_NAME)".
    /// Escaped references will never be expanded, regardless of whether the variable
    /// exists or not.
    /// Defaults to "".
    /// +optional
    #[getter]
    fn value(&self) -> ::core::option::Option<::std::string::String> {
        self.0.value.clone()
    }

    /// Source for the environment variable's value. Cannot be used if value is not empty.
    /// +optional
    #[getter]
    fn value_from(&self) -> ::core::option::Option<PyEnvVarSource> {
        self.0.value_from.clone().into_option().map(PyEnvVarSource::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("name", false), ("value", false), ("value_from", false)],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::EnvVar> for PyEnvVar {
    fn from(value: super::k8s::io::api::core::v1::EnvVar) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyEnvVar> for super::k8s::io::api::core::v1::EnvVar {
    fn from(value: PyEnvVar) -> Self {
        value.0
    }
}

/// EnvVarSource represents a source for the value of an EnvVar.
#[::pyo3::pyclass(
    name = "EnvVarSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyEnvVarSource(pub super::k8s::io::api::core::v1::EnvVarSource);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyEnvVarSource {
    #[new]
    #[pyo3(
        signature = (
            *,
            field_ref = None,
            resource_field_ref = None,
            config_map_key_ref = None,
            secret_key_ref = None,
            file_key_ref = None
        )
    )]
    fn new(
        field_ref: ::core::option::Option<PyObjectFieldSelector>,
        resource_field_ref: ::core::option::Option<PyResourceFieldSelector>,
        config_map_key_ref: ::core::option::Option<PyConfigMapKeySelector>,
        secret_key_ref: ::core::option::Option<PySecretKeySelector>,
        file_key_ref: ::core::option::Option<PyFileKeySelector>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::EnvVarSource as ::core::default::Default>::default();
        {
            let value = field_ref;
            inner.field_ref = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = resource_field_ref;
            inner.resource_field_ref = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = config_map_key_ref;
            inner.config_map_key_ref = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = secret_key_ref;
            inner.secret_key_ref = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = file_key_ref;
            inner.file_key_ref = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        Self(inner)
    }

    /// Selects a field of the pod: supports metadata.name, metadata.namespace, `metadata.labels['<KEY>']`, `metadata.annotations['<KEY>']`,
    /// spec.nodeName, spec.serviceAccountName, status.hostIP, status.podIP, status.podIPs.
    /// +optional
    #[getter]
    fn field_ref(&self) -> ::core::option::Option<PyObjectFieldSelector> {
        self.0.field_ref.clone().into_option().map(PyObjectFieldSelector::from)
    }

    /// Selects a resource of the container: only resources limits and requests
    /// (limits.cpu, limits.memory, limits.ephemeral-storage, requests.cpu, requests.memory and requests.ephemeral-storage) are currently supported.
    /// +optional
    #[getter]
    fn resource_field_ref(&self) -> ::core::option::Option<PyResourceFieldSelector> {
        self.0
            .resource_field_ref
            .clone()
            .into_option()
            .map(PyResourceFieldSelector::from)
    }

    /// Selects a key of a ConfigMap.
    /// +optional
    #[getter]
    fn config_map_key_ref(&self) -> ::core::option::Option<PyConfigMapKeySelector> {
        self.0.config_map_key_ref.clone().into_option().map(PyConfigMapKeySelector::from)
    }

    /// Selects a key of a secret in the pod's namespace
    /// +optional
    #[getter]
    fn secret_key_ref(&self) -> ::core::option::Option<PySecretKeySelector> {
        self.0.secret_key_ref.clone().into_option().map(PySecretKeySelector::from)
    }

    /// FileKeyRef selects a key of the env file.
    /// Requires the EnvFiles feature gate to be enabled.
    ///
    /// +featureGate=EnvFiles
    /// +optional
    #[getter]
    fn file_key_ref(&self) -> ::core::option::Option<PyFileKeySelector> {
        self.0.file_key_ref.clone().into_option().map(PyFileKeySelector::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("field_ref", false),
                ("resource_field_ref", false),
                ("config_map_key_ref", false),
                ("secret_key_ref", false),
                ("file_key_ref", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::EnvVarSource>
for PyEnvVarSource {
    fn from(value: super::k8s::io::api::core::v1::EnvVarSource) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyEnvVarSource>
for super::k8s::io::api::core::v1::EnvVarSource {
    fn from(value: PyEnvVarSource) -> Self {
        value.0
    }
}

/// An EphemeralContainer is a temporary container that you may add to an existing Pod for
/// user-initiated activities such as debugging. Ephemeral containers have no resource or
/// scheduling guarantees, and they will not be restarted when they exit or when a Pod is
/// removed or restarted. The kubelet may evict a Pod if an ephemeral container causes the
/// Pod to exceed its resource allocation.
///
/// To add an ephemeral container, use the ephemeralcontainers subresource of an existing
/// Pod. Ephemeral containers may not be removed or restarted.
#[::pyo3::pyclass(
    name = "EphemeralContainer",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyEphemeralContainer(pub super::k8s::io::api::core::v1::EphemeralContainer);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyEphemeralContainer {
    #[new]
    #[pyo3(
        signature = (*, ephemeral_container_common = None, target_container_name = None)
    )]
    fn new(
        ephemeral_container_common: ::core::option::Option<PyEphemeralContainerCommon>,
        target_container_name: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::EphemeralContainer as ::core::default::Default>::default();
        {
            let value = ephemeral_container_common;
            inner.ephemeral_container_common = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = target_container_name;
            inner.target_container_name = value;
        }
        Self(inner)
    }

    /// Ephemeral containers have all of the fields of Container, plus additional fields
    /// specific to ephemeral containers. Fields in common with Container are in the
    /// following inlined struct so than an EphemeralContainer may easily be converted
    /// to a Container.
    #[getter]
    fn ephemeral_container_common(
        &self,
    ) -> ::core::option::Option<PyEphemeralContainerCommon> {
        self.0
            .ephemeral_container_common
            .clone()
            .into_option()
            .map(PyEphemeralContainerCommon::from)
    }

    /// If set, the name of the container from PodSpec that this ephemeral container targets.
    /// The ephemeral container will be run in the namespaces (IPC, PID, etc) of this container.
    /// If not set then the ephemeral container uses the namespaces configured in the Pod spec.
    ///
    /// The container runtime must implement support for this feature. If the runtime does not
    /// support namespace targeting then the result of setting this field is undefined.
    /// +optional
    #[getter]
    fn target_container_name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.target_container_name.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("ephemeral_container_common", false), ("target_container_name", false)],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::EphemeralContainer>
for PyEphemeralContainer {
    fn from(value: super::k8s::io::api::core::v1::EphemeralContainer) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyEphemeralContainer>
for super::k8s::io::api::core::v1::EphemeralContainer {
    fn from(value: PyEphemeralContainer) -> Self {
        value.0
    }
}

/// EphemeralContainerCommon is a copy of all fields in Container to be inlined in
/// EphemeralContainer. This separate type allows easy conversion from EphemeralContainer
/// to Container and allows separate documentation for the fields of EphemeralContainer.
/// When a new field is added to Container it must be added here as well.
#[::pyo3::pyclass(
    name = "EphemeralContainerCommon",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyEphemeralContainerCommon(
    pub super::k8s::io::api::core::v1::EphemeralContainerCommon,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyEphemeralContainerCommon {
    #[new]
    #[pyo3(
        signature = (
            *,
            name = None,
            image = None,
            command = None,
            args = None,
            working_dir = None,
            ports = None,
            env_from = None,
            env = None,
            resources = None,
            resize_policy = None,
            restart_policy = None,
            restart_policy_rules = None,
            volume_mounts = None,
            volume_devices = None,
            liveness_probe = None,
            readiness_probe = None,
            startup_probe = None,
            lifecycle = None,
            termination_message_path = None,
            termination_message_policy = None,
            image_pull_policy = None,
            security_context = None,
            stdin = None,
            stdin_once = None,
            tty = None
        )
    )]
    fn new(
        name: ::core::option::Option<::std::string::String>,
        image: ::core::option::Option<::std::string::String>,
        command: ::core::option::Option<::std::vec::Vec<::std::string::String>>,
        args: ::core::option::Option<::std::vec::Vec<::std::string::String>>,
        working_dir: ::core::option::Option<::std::string::String>,
        ports: ::core::option::Option<::std::vec::Vec<PyContainerPort>>,
        env_from: ::core::option::Option<::std::vec::Vec<PyEnvFromSource>>,
        env: ::core::option::Option<::std::vec::Vec<PyEnvVar>>,
        resources: ::core::option::Option<PyResourceRequirements>,
        resize_policy: ::core::option::Option<::std::vec::Vec<PyContainerResizePolicy>>,
        restart_policy: ::core::option::Option<::std::string::String>,
        restart_policy_rules: ::core::option::Option<
            ::std::vec::Vec<PyContainerRestartRule>,
        >,
        volume_mounts: ::core::option::Option<::std::vec::Vec<PyVolumeMount>>,
        volume_devices: ::core::option::Option<::std::vec::Vec<PyVolumeDevice>>,
        liveness_probe: ::core::option::Option<PyProbe>,
        readiness_probe: ::core::option::Option<PyProbe>,
        startup_probe: ::core::option::Option<PyProbe>,
        lifecycle: ::core::option::Option<PyLifecycle>,
        termination_message_path: ::core::option::Option<::std::string::String>,
        termination_message_policy: ::core::option::Option<::std::string::String>,
        image_pull_policy: ::core::option::Option<::std::string::String>,
        security_context: ::core::option::Option<PySecurityContext>,
        stdin: ::core::option::Option<bool>,
        stdin_once: ::core::option::Option<bool>,
        tty: ::core::option::Option<bool>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::EphemeralContainerCommon as ::core::default::Default>::default();
        {
            let value = name;
            inner.name = value;
        }
        {
            let value = image;
            inner.image = value;
        }
        if let ::core::option::Option::Some(value) = command {
            inner.command = value;
        }
        if let ::core::option::Option::Some(value) = args {
            inner.args = value;
        }
        {
            let value = working_dir;
            inner.working_dir = value;
        }
        if let ::core::option::Option::Some(value) = ports {
            inner.ports = value.into_iter().map(::core::convert::Into::into).collect();
        }
        if let ::core::option::Option::Some(value) = env_from {
            inner.env_from = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        if let ::core::option::Option::Some(value) = env {
            inner.env = value.into_iter().map(::core::convert::Into::into).collect();
        }
        {
            let value = resources;
            inner.resources = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        if let ::core::option::Option::Some(value) = resize_policy {
            inner.resize_policy = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        {
            let value = restart_policy;
            inner.restart_policy = value;
        }
        if let ::core::option::Option::Some(value) = restart_policy_rules {
            inner.restart_policy_rules = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        if let ::core::option::Option::Some(value) = volume_mounts {
            inner.volume_mounts = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        if let ::core::option::Option::Some(value) = volume_devices {
            inner.volume_devices = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        {
            let value = liveness_probe;
            inner.liveness_probe = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = readiness_probe;
            inner.readiness_probe = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = startup_probe;
            inner.startup_probe = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = lifecycle;
            inner.lifecycle = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = termination_message_path;
            inner.termination_message_path = value;
        }
        {
            let value = termination_message_policy;
            inner.termination_message_policy = value;
        }
        {
            let value = image_pull_policy;
            inner.image_pull_policy = value;
        }
        {
            let value = security_context;
            inner.security_context = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = stdin;
            inner.stdin = value;
        }
        {
            let value = stdin_once;
            inner.stdin_once = value;
        }
        {
            let value = tty;
            inner.tty = value;
        }
        Self(inner)
    }

    /// Name of the ephemeral container specified as a DNS_LABEL.
    /// This name must be unique among all containers, init containers and ephemeral containers.
    #[getter]
    fn name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.name.clone()
    }

    /// Container image name.
    /// More info: https://kubernetes.io/docs/concepts/containers/images
    #[getter]
    fn image(&self) -> ::core::option::Option<::std::string::String> {
        self.0.image.clone()
    }

    /// Entrypoint array. Not executed within a shell.
    /// The image's ENTRYPOINT is used if this is not provided.
    /// Variable references $(VAR_NAME) are expanded using the container's environment. If a variable
    /// cannot be resolved, the reference in the input string will be unchanged. Double $$ are reduced
    /// to a single $, which allows for escaping the $(VAR_NAME) syntax: i.e. "$$(VAR_NAME)" will
    /// produce the string literal "$(VAR_NAME)". Escaped references will never be expanded, regardless
    /// of whether the variable exists or not. Cannot be updated.
    /// More info: https://kubernetes.io/docs/tasks/inject-data-application/define-command-argument-container/#running-a-command-in-a-shell
    /// +optional
    /// +listType=atomic
    #[getter]
    fn command(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.command.clone()
    }

    /// Arguments to the entrypoint.
    /// The image's CMD is used if this is not provided.
    /// Variable references $(VAR_NAME) are expanded using the container's environment. If a variable
    /// cannot be resolved, the reference in the input string will be unchanged. Double $$ are reduced
    /// to a single $, which allows for escaping the $(VAR_NAME) syntax: i.e. "$$(VAR_NAME)" will
    /// produce the string literal "$(VAR_NAME)". Escaped references will never be expanded, regardless
    /// of whether the variable exists or not. Cannot be updated.
    /// More info: https://kubernetes.io/docs/tasks/inject-data-application/define-command-argument-container/#running-a-command-in-a-shell
    /// +optional
    /// +listType=atomic
    #[getter]
    fn args(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.args.clone()
    }

    /// Container's working directory.
    /// If not specified, the container runtime's default will be used, which
    /// might be configured in the container image.
    /// Cannot be updated.
    /// +optional
    #[getter]
    fn working_dir(&self) -> ::core::option::Option<::std::string::String> {
        self.0.working_dir.clone()
    }

    /// Ports are not allowed for ephemeral containers.
    /// +optional
    /// +patchMergeKey=containerPort
    /// +patchStrategy=merge
    /// +listType=map
    /// +listMapKey=containerPort
    /// +listMapKey=protocol
    #[getter]
    fn ports(&self) -> ::std::vec::Vec<PyContainerPort> {
        self.0.ports.iter().cloned().map(PyContainerPort::from).collect()
    }

    /// List of sources to populate environment variables in the container.
    /// The keys defined within a source may consist of any printable ASCII characters except '='.
    /// When a key exists in multiple
    /// sources, the value associated with the last source will take precedence.
    /// Values defined by an Env with a duplicate key will take precedence.
    /// Cannot be updated.
    /// +optional
    /// +listType=atomic
    #[getter]
    fn env_from(&self) -> ::std::vec::Vec<PyEnvFromSource> {
        self.0.env_from.iter().cloned().map(PyEnvFromSource::from).collect()
    }

    /// List of environment variables to set in the container.
    /// Cannot be updated.
    /// +optional
    /// +patchMergeKey=name
    /// +patchStrategy=merge
    /// +listType=map
    /// +listMapKey=name
    #[getter]
    fn env(&self) -> ::std::vec::Vec<PyEnvVar> {
        self.0.env.iter().cloned().map(PyEnvVar::from).collect()
    }

    /// Resources are not allowed for ephemeral containers. Ephemeral containers use spare resources
    /// already allocated to the pod.
    /// +optional
    #[getter]
    fn resources(&self) -> ::core::option::Option<PyResourceRequirements> {
        self.0.resources.clone().into_option().map(PyResourceRequirements::from)
    }

    /// Resources resize policy for the container.
    /// +featureGate=InPlacePodVerticalScaling
    /// +optional
    /// +listType=atomic
    #[getter]
    fn resize_policy(&self) -> ::std::vec::Vec<PyContainerResizePolicy> {
        self.0.resize_policy.iter().cloned().map(PyContainerResizePolicy::from).collect()
    }

    /// Restart policy for the container to manage the restart behavior of each
    /// container within a pod.
    /// You cannot set this field on ephemeral containers.
    /// +optional
    #[getter]
    fn restart_policy(&self) -> ::core::option::Option<::std::string::String> {
        self.0.restart_policy.clone()
    }

    /// Represents a list of rules to be checked to determine if the
    /// container should be restarted on exit. You cannot set this field on
    /// ephemeral containers.
    /// +featureGate=ContainerRestartRules
    /// +optional
    /// +listType=atomic
    #[getter]
    fn restart_policy_rules(&self) -> ::std::vec::Vec<PyContainerRestartRule> {
        self.0
            .restart_policy_rules
            .iter()
            .cloned()
            .map(PyContainerRestartRule::from)
            .collect()
    }

    /// Pod volumes to mount into the container's filesystem. Subpath mounts are not allowed for ephemeral containers.
    /// Cannot be updated.
    /// +optional
    /// +patchMergeKey=mountPath
    /// +patchStrategy=merge
    /// +listType=map
    /// +listMapKey=mountPath
    #[getter]
    fn volume_mounts(&self) -> ::std::vec::Vec<PyVolumeMount> {
        self.0.volume_mounts.iter().cloned().map(PyVolumeMount::from).collect()
    }

    /// volumeDevices is the list of block devices to be used by the container.
    /// +patchMergeKey=devicePath
    /// +patchStrategy=merge
    /// +listType=map
    /// +listMapKey=devicePath
    /// +optional
    #[getter]
    fn volume_devices(&self) -> ::std::vec::Vec<PyVolumeDevice> {
        self.0.volume_devices.iter().cloned().map(PyVolumeDevice::from).collect()
    }

    /// Probes are not allowed for ephemeral containers.
    /// +optional
    #[getter]
    fn liveness_probe(&self) -> ::core::option::Option<PyProbe> {
        self.0.liveness_probe.clone().into_option().map(PyProbe::from)
    }

    /// Probes are not allowed for ephemeral containers.
    /// +optional
    #[getter]
    fn readiness_probe(&self) -> ::core::option::Option<PyProbe> {
        self.0.readiness_probe.clone().into_option().map(PyProbe::from)
    }

    /// Probes are not allowed for ephemeral containers.
    /// +optional
    #[getter]
    fn startup_probe(&self) -> ::core::option::Option<PyProbe> {
        self.0.startup_probe.clone().into_option().map(PyProbe::from)
    }

    /// Lifecycle is not allowed for ephemeral containers.
    /// +optional
    #[getter]
    fn lifecycle(&self) -> ::core::option::Option<PyLifecycle> {
        self.0.lifecycle.clone().into_option().map(PyLifecycle::from)
    }

    /// Optional: Path at which the file to which the container's termination message
    /// will be written is mounted into the container's filesystem.
    /// Message written is intended to be brief final status, such as an assertion failure message.
    /// Will be truncated by the node if greater than 4096 bytes. The total message length across
    /// all containers will be limited to 12kb.
    /// Defaults to /dev/termination-log.
    /// Cannot be updated.
    /// +optional
    #[getter]
    fn termination_message_path(&self) -> ::core::option::Option<::std::string::String> {
        self.0.termination_message_path.clone()
    }

    /// Indicate how the termination message should be populated. File will use the contents of
    /// terminationMessagePath to populate the container status message on both success and failure.
    /// FallbackToLogsOnError will use the last chunk of container log output if the termination
    /// message file is empty and the container exited with an error.
    /// The log output is limited to 2048 bytes or 80 lines, whichever is smaller.
    /// Defaults to File.
    /// Cannot be updated.
    /// +optional
    #[getter]
    fn termination_message_policy(
        &self,
    ) -> ::core::option::Option<::std::string::String> {
        self.0.termination_message_policy.clone()
    }

    /// Image pull policy.
    /// One of Always, Never, IfNotPresent.
    /// Defaults to Always if :latest tag is specified, or IfNotPresent otherwise.
    /// Cannot be updated.
    /// More info: https://kubernetes.io/docs/concepts/containers/images#updating-images
    /// +optional
    #[getter]
    fn image_pull_policy(&self) -> ::core::option::Option<::std::string::String> {
        self.0.image_pull_policy.clone()
    }

    /// Optional: SecurityContext defines the security options the ephemeral container should be run with.
    /// If set, the fields of SecurityContext override the equivalent fields of PodSecurityContext.
    /// +optional
    #[getter]
    fn security_context(&self) -> ::core::option::Option<PySecurityContext> {
        self.0.security_context.clone().into_option().map(PySecurityContext::from)
    }

    /// Whether this container should allocate a buffer for stdin in the container runtime. If this
    /// is not set, reads from stdin in the container will always result in EOF.
    /// Default is false.
    /// +optional
    #[getter]
    fn stdin(&self) -> ::core::option::Option<bool> {
        self.0.stdin
    }

    /// Whether the container runtime should close the stdin channel after it has been opened by
    /// a single attach. When stdin is true the stdin stream will remain open across multiple attach
    /// sessions. If stdinOnce is set to true, stdin is opened on container start, is empty until the
    /// first client attaches to stdin, and then remains open and accepts data until the client disconnects,
    /// at which time stdin is closed and remains closed until the container is restarted. If this
    /// flag is false, a container processes that reads from stdin will never receive an EOF.
    /// Default is false
    /// +optional
    #[getter]
    fn stdin_once(&self) -> ::core::option::Option<bool> {
        self.0.stdin_once
    }

    /// Whether this container should allocate a TTY for itself, also requires 'stdin' to be true.
    /// Default is false.
    /// +optional
    #[getter]
    fn tty(&self) -> ::core::option::Option<bool> {
        self.0.tty
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("name", false),
                ("image", false),
                ("command", false),
                ("args", false),
                ("working_dir", false),
                ("ports", false),
                ("env_from", false),
                ("env", false),
                ("resources", false),
                ("resize_policy", false),
                ("restart_policy", false),
                ("restart_policy_rules", false),
                ("volume_mounts", false),
                ("volume_devices", false),
                ("liveness_probe", false),
                ("readiness_probe", false),
                ("startup_probe", false),
                ("lifecycle", false),
                ("termination_message_path", false),
                ("termination_message_policy", false),
                ("image_pull_policy", false),
                ("security_context", false),
                ("stdin", false),
                ("stdin_once", false),
                ("tty", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::EphemeralContainerCommon>
for PyEphemeralContainerCommon {
    fn from(value: super::k8s::io::api::core::v1::EphemeralContainerCommon) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyEphemeralContainerCommon>
for super::k8s::io::api::core::v1::EphemeralContainerCommon {
    fn from(value: PyEphemeralContainerCommon) -> Self {
        value.0
    }
}

/// Represents an ephemeral volume that is handled by a normal storage driver.
#[::pyo3::pyclass(
    name = "EphemeralVolumeSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyEphemeralVolumeSource(
    pub super::k8s::io::api::core::v1::EphemeralVolumeSource,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyEphemeralVolumeSource {
    #[new]
    #[pyo3(signature = (*, volume_claim_template = None))]
    fn new(
        volume_claim_template: ::core::option::Option<PyPersistentVolumeClaimTemplate>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::EphemeralVolumeSource as ::core::default::Default>::default();
        {
            let value = volume_claim_template;
            inner.volume_claim_template = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        Self(inner)
    }

    /// Will be used to create a stand-alone PVC to provision the volume.
    /// The pod in which this EphemeralVolumeSource is embedded will be the
    /// owner of the PVC, i.e. the PVC will be deleted together with the
    /// pod.  The name of the PVC will be `<pod name>-<volume name>` where
    /// `<volume name>` is the name from the `PodSpec.Volumes` array
    /// entry. Pod validation will reject the pod if the concatenated name
    /// is not valid for a PVC (for example, too long).
    ///
    /// An existing PVC with that name that is not owned by the pod
    /// will *not* be used for the pod to avoid using an unrelated
    /// volume by mistake. Starting the pod is then blocked until
    /// the unrelated PVC is removed. If such a pre-created PVC is
    /// meant to be used by the pod, the PVC has to updated with an
    /// owner reference to the pod once the pod exists. Normally
    /// this should not be necessary, but it may be useful when
    /// manually reconstructing a broken cluster.
    ///
    /// This field is read-only and no changes will be made by Kubernetes
    /// to the PVC after it has been created.
    ///
    /// Required, must not be nil.
    #[getter]
    fn volume_claim_template(
        &self,
    ) -> ::core::option::Option<PyPersistentVolumeClaimTemplate> {
        self.0
            .volume_claim_template
            .clone()
            .into_option()
            .map(PyPersistentVolumeClaimTemplate::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("volume_claim_template", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::EphemeralVolumeSource>
for PyEphemeralVolumeSource {
    fn from(value: super::k8s::io::api::core::v1::EphemeralVolumeSource) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyEphemeralVolumeSource>
for super::k8s::io::api::core::v1::EphemeralVolumeSource {
    fn from(value: PyEphemeralVolumeSource) -> Self {
        value.0
    }
}

/// ExecAction describes a "run in container" action.
#[::pyo3::pyclass(
    name = "ExecAction",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyExecAction(pub super::k8s::io::api::core::v1::ExecAction);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyExecAction {
    #[new]
    #[pyo3(signature = (*, command = None))]
    fn new(
        command: ::core::option::Option<::std::vec::Vec<::std::string::String>>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::ExecAction as ::core::default::Default>::default();
        if let ::core::option::Option::Some(value) = command {
            inner.command = value;
        }
        Self(inner)
    }

    /// Command is the command line to execute inside the container, the working directory for the
    /// command  is root ('/') in the container's filesystem. The command is simply exec'd, it is
    /// not run inside a shell, so traditional shell instructions ('|', etc) won't work. To use
    /// a shell, you need to explicitly call out to that shell.
    /// Exit status of 0 is treated as live/healthy and non-zero is unhealthy.
    /// +optional
    /// +listType=atomic
    #[getter]
    fn command(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.command.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("command", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::ExecAction> for PyExecAction {
    fn from(value: super::k8s::io::api::core::v1::ExecAction) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyExecAction> for super::k8s::io::api::core::v1::ExecAction {
    fn from(value: PyExecAction) -> Self {
        value.0
    }
}

/// Represents a Fibre Channel volume.
/// Fibre Channel volumes can only be mounted as read/write once.
/// Fibre Channel volumes support ownership management and SELinux relabeling.
#[::pyo3::pyclass(
    name = "FCVolumeSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyFCVolumeSource(pub super::k8s::io::api::core::v1::FCVolumeSource);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyFCVolumeSource {
    #[new]
    #[pyo3(
        signature = (
            *,
            target_wwns = None,
            lun = None,
            fs_type = None,
            read_only = None,
            wwids = None
        )
    )]
    fn new(
        target_wwns: ::core::option::Option<::std::vec::Vec<::std::string::String>>,
        lun: ::core::option::Option<i32>,
        fs_type: ::core::option::Option<::std::string::String>,
        read_only: ::core::option::Option<bool>,
        wwids: ::core::option::Option<::std::vec::Vec<::std::string::String>>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::FCVolumeSource as ::core::default::Default>::default();
        if let ::core::option::Option::Some(value) = target_wwns {
            inner.target_ww_ns = value;
        }
        {
            let value = lun;
            inner.lun = value;
        }
        {
            let value = fs_type;
            inner.fs_type = value;
        }
        {
            let value = read_only;
            inner.read_only = value;
        }
        if let ::core::option::Option::Some(value) = wwids {
            inner.wwids = value;
        }
        Self(inner)
    }

    /// targetWWNs is Optional: FC target worldwide names (WWNs)
    /// +optional
    /// +listType=atomic
    #[getter]
    fn target_wwns(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.target_ww_ns.clone()
    }

    /// lun is Optional: FC target lun number
    /// +optional
    #[getter]
    fn lun(&self) -> ::core::option::Option<i32> {
        self.0.lun
    }

    /// fsType is the filesystem type to mount.
    /// Must be a filesystem type supported by the host operating system.
    /// Ex. "ext4", "xfs", "ntfs". Implicitly inferred to be "ext4" if unspecified.
    /// TODO: how do we prevent errors in the filesystem from compromising the machine
    /// +optional
    #[getter]
    fn fs_type(&self) -> ::core::option::Option<::std::string::String> {
        self.0.fs_type.clone()
    }

    /// readOnly is Optional: Defaults to false (read/write). ReadOnly here will force
    /// the ReadOnly setting in VolumeMounts.
    /// +optional
    #[getter]
    fn read_only(&self) -> ::core::option::Option<bool> {
        self.0.read_only
    }

    /// wwids Optional: FC volume world wide identifiers (wwids)
    /// Either wwids or combination of targetWWNs and lun must be set, but not both simultaneously.
    /// +optional
    /// +listType=atomic
    #[getter]
    fn wwids(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.wwids.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("target_wwns", false),
                ("lun", false),
                ("fs_type", false),
                ("read_only", false),
                ("wwids", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::FCVolumeSource>
for PyFCVolumeSource {
    fn from(value: super::k8s::io::api::core::v1::FCVolumeSource) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyFCVolumeSource>
for super::k8s::io::api::core::v1::FCVolumeSource {
    fn from(value: PyFCVolumeSource) -> Self {
        value.0
    }
}

/// FileKeySelector selects a key of the env file.
/// +structType=atomic
#[::pyo3::pyclass(
    name = "FileKeySelector",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyFileKeySelector(pub super::k8s::io::api::core::v1::FileKeySelector);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyFileKeySelector {
    #[new]
    #[pyo3(
        signature = (*, volume_name = None, path = None, key = None, optional = None)
    )]
    fn new(
        volume_name: ::core::option::Option<::std::string::String>,
        path: ::core::option::Option<::std::string::String>,
        key: ::core::option::Option<::std::string::String>,
        optional: ::core::option::Option<bool>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::FileKeySelector as ::core::default::Default>::default();
        {
            let value = volume_name;
            inner.volume_name = value;
        }
        {
            let value = path;
            inner.path = value;
        }
        {
            let value = key;
            inner.key = value;
        }
        {
            let value = optional;
            inner.optional = value;
        }
        Self(inner)
    }

    /// The name of the volume mount containing the env file.
    /// +required
    #[getter]
    fn volume_name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.volume_name.clone()
    }

    /// The path within the volume from which to select the file.
    /// Must be relative and may not contain the '..' path or start with '..'.
    /// +required
    #[getter]
    fn path(&self) -> ::core::option::Option<::std::string::String> {
        self.0.path.clone()
    }

    /// The key within the env file. An invalid key will prevent the pod from starting.
    /// The keys defined within a source may consist of any printable ASCII characters except '='.
    /// During Alpha stage of the EnvFiles feature gate, the key size is limited to 128 characters.
    /// +required
    #[getter]
    fn key(&self) -> ::core::option::Option<::std::string::String> {
        self.0.key.clone()
    }

    /// Specify whether the file or its key must be defined. If the file or key
    /// does not exist, then the env var is not published.
    /// If optional is set to true and the specified key does not exist,
    /// the environment variable will not be set in the Pod's containers.
    ///
    /// If optional is set to false and the specified key does not exist,
    /// an error will be returned during Pod creation.
    /// +optional
    /// +default=false
    #[getter]
    fn optional(&self) -> ::core::option::Option<bool> {
        self.0.optional
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("volume_name", false),
                ("path", false),
                ("key", false),
                ("optional", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::FileKeySelector>
for PyFileKeySelector {
    fn from(value: super::k8s::io::api::core::v1::FileKeySelector) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyFileKeySelector>
for super::k8s::io::api::core::v1::FileKeySelector {
    fn from(value: PyFileKeySelector) -> Self {
        value.0
    }
}

/// FlexVolume represents a generic volume resource that is
/// provisioned/attached using an exec based plugin.
#[::pyo3::pyclass(
    name = "FlexVolumeSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyFlexVolumeSource(pub super::k8s::io::api::core::v1::FlexVolumeSource);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyFlexVolumeSource {
    #[new]
    #[pyo3(
        signature = (
            *,
            driver = None,
            fs_type = None,
            secret_ref = None,
            read_only = None,
            options = None
        )
    )]
    fn new(
        driver: ::core::option::Option<::std::string::String>,
        fs_type: ::core::option::Option<::std::string::String>,
        secret_ref: ::core::option::Option<PyLocalObjectReference>,
        read_only: ::core::option::Option<bool>,
        options: ::core::option::Option<
            ::std::collections::HashMap<::std::string::String, ::std::string::String>,
        >,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::FlexVolumeSource as ::core::default::Default>::default();
        {
            let value = driver;
            inner.driver = value;
        }
        {
            let value = fs_type;
            inner.fs_type = value;
        }
        {
            let value = secret_ref;
            inner.secret_ref = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = read_only;
            inner.read_only = value;
        }
        if let ::core::option::Option::Some(value) = options {
            inner.options = value.into_iter().collect();
        }
        Self(inner)
    }

    /// driver is the name of the driver to use for this volume.
    #[getter]
    fn driver(&self) -> ::core::option::Option<::std::string::String> {
        self.0.driver.clone()
    }

    /// fsType is the filesystem type to mount.
    /// Must be a filesystem type supported by the host operating system.
    /// Ex. "ext4", "xfs", "ntfs". The default filesystem depends on FlexVolume script.
    /// +optional
    #[getter]
    fn fs_type(&self) -> ::core::option::Option<::std::string::String> {
        self.0.fs_type.clone()
    }

    /// secretRef is Optional: secretRef is reference to the secret object containing
    /// sensitive information to pass to the plugin scripts. This may be
    /// empty if no secret object is specified. If the secret object
    /// contains more than one secret, all secrets are passed to the plugin
    /// scripts.
    /// +optional
    #[getter]
    fn secret_ref(&self) -> ::core::option::Option<PyLocalObjectReference> {
        self.0.secret_ref.clone().into_option().map(PyLocalObjectReference::from)
    }

    /// readOnly is Optional: defaults to false (read/write). ReadOnly here will force
    /// the ReadOnly setting in VolumeMounts.
    /// +optional
    #[getter]
    fn read_only(&self) -> ::core::option::Option<bool> {
        self.0.read_only
    }

    /// options is Optional: this field holds extra command options if any.
    /// +optional
    #[getter]
    fn options(
        &self,
    ) -> ::std::collections::HashMap<::std::string::String, ::std::string::String> {
        self.0
            .options
            .iter()
            .map(|(k, v)| (
                ::core::clone::Clone::clone(k),
                ::core::clone::Clone::clone(v),
            ))
            .collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("driver", false),
                ("fs_type", false),
                ("secret_ref", false),
                ("read_only", false),
                ("options", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::FlexVolumeSource>
for PyFlexVolumeSource {
    fn from(value: super::k8s::io::api::core::v1::FlexVolumeSource) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyFlexVolumeSource>
for super::k8s::io::api::core::v1::FlexVolumeSource {
    fn from(value: PyFlexVolumeSource) -> Self {
        value.0
    }
}

/// Represents a Flocker volume mounted by the Flocker agent.
/// One and only one of datasetName and datasetUUID should be set.
/// Flocker volumes do not support ownership management or SELinux relabeling.
#[::pyo3::pyclass(
    name = "FlockerVolumeSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyFlockerVolumeSource(pub super::k8s::io::api::core::v1::FlockerVolumeSource);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyFlockerVolumeSource {
    #[new]
    #[pyo3(signature = (*, dataset_name = None, dataset_uuid = None))]
    fn new(
        dataset_name: ::core::option::Option<::std::string::String>,
        dataset_uuid: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::FlockerVolumeSource as ::core::default::Default>::default();
        {
            let value = dataset_name;
            inner.dataset_name = value;
        }
        {
            let value = dataset_uuid;
            inner.dataset_uuid = value;
        }
        Self(inner)
    }

    /// datasetName is Name of the dataset stored as metadata -> name on the dataset for Flocker
    /// should be considered as deprecated
    /// +optional
    #[getter]
    fn dataset_name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.dataset_name.clone()
    }

    /// datasetUUID is the UUID of the dataset. This is unique identifier of a Flocker dataset
    /// +optional
    #[getter]
    fn dataset_uuid(&self) -> ::core::option::Option<::std::string::String> {
        self.0.dataset_uuid.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("dataset_name", false), ("dataset_uuid", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::FlockerVolumeSource>
for PyFlockerVolumeSource {
    fn from(value: super::k8s::io::api::core::v1::FlockerVolumeSource) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyFlockerVolumeSource>
for super::k8s::io::api::core::v1::FlockerVolumeSource {
    fn from(value: PyFlockerVolumeSource) -> Self {
        value.0
    }
}

/// Represents a Persistent Disk resource in Google Compute Engine.
///
/// A GCE PD must exist before mounting to a container. The disk must
/// also be in the same GCE project and zone as the kubelet. A GCE PD
/// can only be mounted as read/write once or read-only many times. GCE
/// PDs support ownership management and SELinux relabeling.
#[::pyo3::pyclass(
    name = "GCEPersistentDiskVolumeSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyGCEPersistentDiskVolumeSource(
    pub super::k8s::io::api::core::v1::GCEPersistentDiskVolumeSource,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyGCEPersistentDiskVolumeSource {
    #[new]
    #[pyo3(
        signature = (
            *,
            pd_name = None,
            fs_type = None,
            partition = None,
            read_only = None
        )
    )]
    fn new(
        pd_name: ::core::option::Option<::std::string::String>,
        fs_type: ::core::option::Option<::std::string::String>,
        partition: ::core::option::Option<i32>,
        read_only: ::core::option::Option<bool>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::GCEPersistentDiskVolumeSource as ::core::default::Default>::default();
        {
            let value = pd_name;
            inner.pd_name = value;
        }
        {
            let value = fs_type;
            inner.fs_type = value;
        }
        {
            let value = partition;
            inner.partition = value;
        }
        {
            let value = read_only;
            inner.read_only = value;
        }
        Self(inner)
    }

    /// pdName is unique name of the PD resource in GCE. Used to identify the disk in GCE.
    /// More info: https://kubernetes.io/docs/concepts/storage/volumes#gcepersistentdisk
    #[getter]
    fn pd_name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.pd_name.clone()
    }

    /// fsType is filesystem type of the volume that you want to mount.
    /// Tip: Ensure that the filesystem type is supported by the host operating system.
    /// Examples: "ext4", "xfs", "ntfs". Implicitly inferred to be "ext4" if unspecified.
    /// More info: https://kubernetes.io/docs/concepts/storage/volumes#gcepersistentdisk
    /// TODO: how do we prevent errors in the filesystem from compromising the machine
    /// +optional
    #[getter]
    fn fs_type(&self) -> ::core::option::Option<::std::string::String> {
        self.0.fs_type.clone()
    }

    /// partition is the partition in the volume that you want to mount.
    /// If omitted, the default is to mount by volume name.
    /// Examples: For volume /dev/sda1, you specify the partition as "1".
    /// Similarly, the volume partition for /dev/sda is "0" (or you can leave the property empty).
    /// More info: https://kubernetes.io/docs/concepts/storage/volumes#gcepersistentdisk
    /// +optional
    #[getter]
    fn partition(&self) -> ::core::option::Option<i32> {
        self.0.partition
    }

    /// readOnly here will force the ReadOnly setting in VolumeMounts.
    /// Defaults to false.
    /// More info: https://kubernetes.io/docs/concepts/storage/volumes#gcepersistentdisk
    /// +optional
    #[getter]
    fn read_only(&self) -> ::core::option::Option<bool> {
        self.0.read_only
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("pd_name", false),
                ("fs_type", false),
                ("partition", false),
                ("read_only", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::GCEPersistentDiskVolumeSource>
for PyGCEPersistentDiskVolumeSource {
    fn from(
        value: super::k8s::io::api::core::v1::GCEPersistentDiskVolumeSource,
    ) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyGCEPersistentDiskVolumeSource>
for super::k8s::io::api::core::v1::GCEPersistentDiskVolumeSource {
    fn from(value: PyGCEPersistentDiskVolumeSource) -> Self {
        value.0
    }
}

/// GRPCAction specifies an action involving a GRPC service.
#[::pyo3::pyclass(
    name = "GRPCAction",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyGRPCAction(pub super::k8s::io::api::core::v1::GRPCAction);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyGRPCAction {
    #[new]
    #[pyo3(signature = (*, port = None, service = None))]
    fn new(
        port: ::core::option::Option<i32>,
        service: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::GRPCAction as ::core::default::Default>::default();
        {
            let value = port;
            inner.port = value;
        }
        {
            let value = service;
            inner.service = value;
        }
        Self(inner)
    }

    /// Port number of the gRPC service. Number must be in the range 1 to 65535.
    #[getter]
    fn port(&self) -> ::core::option::Option<i32> {
        self.0.port
    }

    /// Service is the name of the service to place in the gRPC HealthCheckRequest
    /// (see https://github.com/grpc/grpc/blob/master/doc/health-checking.md).
    ///
    /// If this is not specified, the default behavior is defined by gRPC.
    /// +optional
    /// +default=""
    #[getter]
    fn service(&self) -> ::core::option::Option<::std::string::String> {
        self.0.service.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("port", false), ("service", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::GRPCAction> for PyGRPCAction {
    fn from(value: super::k8s::io::api::core::v1::GRPCAction) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyGRPCAction> for super::k8s::io::api::core::v1::GRPCAction {
    fn from(value: PyGRPCAction) -> Self {
        value.0
    }
}

/// Represents a volume that is populated with the contents of a git repository.
/// Git repo volumes do not support ownership management.
/// Git repo volumes support SELinux relabeling.
///
/// DEPRECATED: GitRepo is deprecated. To provision a container with a git repo, mount an
/// EmptyDir into an InitContainer that clones the repo using git, then mount the EmptyDir
/// into the Pod's container.
#[::pyo3::pyclass(
    name = "GitRepoVolumeSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyGitRepoVolumeSource(pub super::k8s::io::api::core::v1::GitRepoVolumeSource);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyGitRepoVolumeSource {
    #[new]
    #[pyo3(signature = (*, repository = None, revision = None, directory = None))]
    fn new(
        repository: ::core::option::Option<::std::string::String>,
        revision: ::core::option::Option<::std::string::String>,
        directory: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::GitRepoVolumeSource as ::core::default::Default>::default();
        {
            let value = repository;
            inner.repository = value;
        }
        {
            let value = revision;
            inner.revision = value;
        }
        {
            let value = directory;
            inner.directory = value;
        }
        Self(inner)
    }

    /// repository is the URL
    #[getter]
    fn repository(&self) -> ::core::option::Option<::std::string::String> {
        self.0.repository.clone()
    }

    /// revision is the commit hash for the specified revision.
    /// +optional
    #[getter]
    fn revision(&self) -> ::core::option::Option<::std::string::String> {
        self.0.revision.clone()
    }

    /// directory is the target directory name.
    /// Must not contain or start with '..'.  If '.' is supplied, the volume directory will be the
    /// git repository.  Otherwise, if specified, the volume will contain the git repository in
    /// the subdirectory with the given name.
    /// +optional
    #[getter]
    fn directory(&self) -> ::core::option::Option<::std::string::String> {
        self.0.directory.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("repository", false), ("revision", false), ("directory", false)],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::GitRepoVolumeSource>
for PyGitRepoVolumeSource {
    fn from(value: super::k8s::io::api::core::v1::GitRepoVolumeSource) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyGitRepoVolumeSource>
for super::k8s::io::api::core::v1::GitRepoVolumeSource {
    fn from(value: PyGitRepoVolumeSource) -> Self {
        value.0
    }
}

/// Represents a Glusterfs mount that lasts the lifetime of a pod.
/// Glusterfs volumes do not support ownership management or SELinux relabeling.
#[::pyo3::pyclass(
    name = "GlusterfsVolumeSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyGlusterfsVolumeSource(
    pub super::k8s::io::api::core::v1::GlusterfsVolumeSource,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyGlusterfsVolumeSource {
    #[new]
    #[pyo3(signature = (*, endpoints = None, path = None, read_only = None))]
    fn new(
        endpoints: ::core::option::Option<::std::string::String>,
        path: ::core::option::Option<::std::string::String>,
        read_only: ::core::option::Option<bool>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::GlusterfsVolumeSource as ::core::default::Default>::default();
        {
            let value = endpoints;
            inner.endpoints = value;
        }
        {
            let value = path;
            inner.path = value;
        }
        {
            let value = read_only;
            inner.read_only = value;
        }
        Self(inner)
    }

    /// endpoints is the endpoint name that details Glusterfs topology.
    #[getter]
    fn endpoints(&self) -> ::core::option::Option<::std::string::String> {
        self.0.endpoints.clone()
    }

    /// path is the Glusterfs volume path.
    /// More info: https://examples.k8s.io/volumes/glusterfs/README.md#create-a-pod
    #[getter]
    fn path(&self) -> ::core::option::Option<::std::string::String> {
        self.0.path.clone()
    }

    /// readOnly here will force the Glusterfs volume to be mounted with read-only permissions.
    /// Defaults to false.
    /// More info: https://examples.k8s.io/volumes/glusterfs/README.md#create-a-pod
    /// +optional
    #[getter]
    fn read_only(&self) -> ::core::option::Option<bool> {
        self.0.read_only
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("endpoints", false), ("path", false), ("read_only", false)],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::GlusterfsVolumeSource>
for PyGlusterfsVolumeSource {
    fn from(value: super::k8s::io::api::core::v1::GlusterfsVolumeSource) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyGlusterfsVolumeSource>
for super::k8s::io::api::core::v1::GlusterfsVolumeSource {
    fn from(value: PyGlusterfsVolumeSource) -> Self {
        value.0
    }
}

/// HTTPGetAction describes an action based on HTTP Get requests.
#[::pyo3::pyclass(
    name = "HTTPGetAction",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyHTTPGetAction(pub super::k8s::io::api::core::v1::HTTPGetAction);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyHTTPGetAction {
    #[new]
    #[pyo3(
        signature = (
            *,
            path = None,
            port = None,
            host = None,
            scheme = None,
            http_headers = None
        )
    )]
    fn new(
        path: ::core::option::Option<::std::string::String>,
        port: ::core::option::Option<PyIntOrString>,
        host: ::core::option::Option<::std::string::String>,
        scheme: ::core::option::Option<::std::string::String>,
        http_headers: ::core::option::Option<::std::vec::Vec<PyHTTPHeader>>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::HTTPGetAction as ::core::default::Default>::default();
        {
            let value = path;
            inner.path = value;
        }
        {
            let value = port;
            inner.port = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = host;
            inner.host = value;
        }
        {
            let value = scheme;
            inner.scheme = value;
        }
        if let ::core::option::Option::Some(value) = http_headers {
            inner.http_headers = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        Self(inner)
    }

    /// Path to access on the HTTP server.
    /// +optional
    #[getter]
    fn path(&self) -> ::core::option::Option<::std::string::String> {
        self.0.path.clone()
    }

    /// Name or number of the port to access on the container.
    /// Number must be in the range 1 to 65535.
    /// Name must be an IANA_SVC_NAME.
    #[getter]
    fn port(&self) -> ::core::option::Option<PyIntOrString> {
        self.0.port.clone().into_option().map(PyIntOrString::from)
    }

    /// Host name to connect to, defaults to the pod IP. You probably want to set
    /// "Host" in httpHeaders instead.
    /// +optional
    #[getter]
    fn host(&self) -> ::core::option::Option<::std::string::String> {
        self.0.host.clone()
    }

    /// Scheme to use for connecting to the host.
    /// Defaults to HTTP.
    /// +optional
    #[getter]
    fn scheme(&self) -> ::core::option::Option<::std::string::String> {
        self.0.scheme.clone()
    }

    /// Custom headers to set in the request. HTTP allows repeated headers.
    /// +optional
    /// +listType=atomic
    #[getter]
    fn http_headers(&self) -> ::std::vec::Vec<PyHTTPHeader> {
        self.0.http_headers.iter().cloned().map(PyHTTPHeader::from).collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("path", false),
                ("port", false),
                ("host", false),
                ("scheme", false),
                ("http_headers", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::HTTPGetAction>
for PyHTTPGetAction {
    fn from(value: super::k8s::io::api::core::v1::HTTPGetAction) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyHTTPGetAction>
for super::k8s::io::api::core::v1::HTTPGetAction {
    fn from(value: PyHTTPGetAction) -> Self {
        value.0
    }
}

/// HTTPHeader describes a custom header to be used in HTTP probes
#[::pyo3::pyclass(
    name = "HTTPHeader",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyHTTPHeader(pub super::k8s::io::api::core::v1::HTTPHeader);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyHTTPHeader {
    #[new]
    #[pyo3(signature = (*, name = None, value = None))]
    fn new(
        name: ::core::option::Option<::std::string::String>,
        value: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::HTTPHeader as ::core::default::Default>::default();
        {
            let value = name;
            inner.name = value;
        }
        {
            inner.value = value;
        }
        Self(inner)
    }

    /// The header field name.
    /// This will be canonicalized upon output, so case-variant names will be understood as the same header.
    #[getter]
    fn name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.name.clone()
    }

    /// The header field value
    #[getter]
    fn value(&self) -> ::core::option::Option<::std::string::String> {
        self.0.value.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("name", false), ("value", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::HTTPHeader> for PyHTTPHeader {
    fn from(value: super::k8s::io::api::core::v1::HTTPHeader) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyHTTPHeader> for super::k8s::io::api::core::v1::HTTPHeader {
    fn from(value: PyHTTPHeader) -> Self {
        value.0
    }
}

/// HostAlias holds the mapping between IP and hostnames that will be injected as an entry in the
/// pod's hosts file.
#[::pyo3::pyclass(
    name = "HostAlias",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyHostAlias(pub super::k8s::io::api::core::v1::HostAlias);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyHostAlias {
    #[new]
    #[pyo3(signature = (*, ip = None, hostnames = None))]
    fn new(
        ip: ::core::option::Option<::std::string::String>,
        hostnames: ::core::option::Option<::std::vec::Vec<::std::string::String>>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::HostAlias as ::core::default::Default>::default();
        {
            let value = ip;
            inner.ip = value;
        }
        if let ::core::option::Option::Some(value) = hostnames {
            inner.hostnames = value;
        }
        Self(inner)
    }

    /// IP address of the host file entry.
    /// +required
    #[getter]
    fn ip(&self) -> ::core::option::Option<::std::string::String> {
        self.0.ip.clone()
    }

    /// Hostnames for the above IP address.
    /// +listType=atomic
    #[getter]
    fn hostnames(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.hostnames.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("ip", false), ("hostnames", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::HostAlias> for PyHostAlias {
    fn from(value: super::k8s::io::api::core::v1::HostAlias) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyHostAlias> for super::k8s::io::api::core::v1::HostAlias {
    fn from(value: PyHostAlias) -> Self {
        value.0
    }
}

/// Represents a host path mapped into a pod.
/// Host path volumes do not support ownership management or SELinux relabeling.
#[::pyo3::pyclass(
    name = "HostPathVolumeSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyHostPathVolumeSource(
    pub super::k8s::io::api::core::v1::HostPathVolumeSource,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyHostPathVolumeSource {
    #[new]
    #[pyo3(signature = (*, path = None, r#type = None))]
    fn new(
        path: ::core::option::Option<::std::string::String>,
        r#type: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::HostPathVolumeSource as ::core::default::Default>::default();
        {
            let value = path;
            inner.path = value;
        }
        {
            let value = r#type;
            inner.r#type = value;
        }
        Self(inner)
    }

    /// path of the directory on the host.
    /// If the path is a symlink, it will follow the link to the real path.
    /// More info: https://kubernetes.io/docs/concepts/storage/volumes#hostpath
    #[getter]
    fn path(&self) -> ::core::option::Option<::std::string::String> {
        self.0.path.clone()
    }

    /// type for HostPath Volume
    /// Defaults to ""
    /// More info: https://kubernetes.io/docs/concepts/storage/volumes#hostpath
    /// +optional
    #[getter]
    fn r#type(&self) -> ::core::option::Option<::std::string::String> {
        self.0.r#type.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("path", false), ("type", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::HostPathVolumeSource>
for PyHostPathVolumeSource {
    fn from(value: super::k8s::io::api::core::v1::HostPathVolumeSource) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyHostPathVolumeSource>
for super::k8s::io::api::core::v1::HostPathVolumeSource {
    fn from(value: PyHostPathVolumeSource) -> Self {
        value.0
    }
}

/// Represents an ISCSI disk.
/// ISCSI volumes can only be mounted as read/write once.
/// ISCSI volumes support ownership management and SELinux relabeling.
#[::pyo3::pyclass(
    name = "ISCSIVolumeSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyISCSIVolumeSource(pub super::k8s::io::api::core::v1::ISCSIVolumeSource);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyISCSIVolumeSource {
    #[new]
    #[pyo3(
        signature = (
            *,
            target_portal = None,
            iqn = None,
            lun = None,
            iscsi_interface = None,
            fs_type = None,
            read_only = None,
            portals = None,
            chap_auth_discovery = None,
            chap_auth_session = None,
            secret_ref = None,
            initiator_name = None
        )
    )]
    fn new(
        target_portal: ::core::option::Option<::std::string::String>,
        iqn: ::core::option::Option<::std::string::String>,
        lun: ::core::option::Option<i32>,
        iscsi_interface: ::core::option::Option<::std::string::String>,
        fs_type: ::core::option::Option<::std::string::String>,
        read_only: ::core::option::Option<bool>,
        portals: ::core::option::Option<::std::vec::Vec<::std::string::String>>,
        chap_auth_discovery: ::core::option::Option<bool>,
        chap_auth_session: ::core::option::Option<bool>,
        secret_ref: ::core::option::Option<PyLocalObjectReference>,
        initiator_name: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::ISCSIVolumeSource as ::core::default::Default>::default();
        {
            let value = target_portal;
            inner.target_portal = value;
        }
        {
            let value = iqn;
            inner.iqn = value;
        }
        {
            let value = lun;
            inner.lun = value;
        }
        {
            let value = iscsi_interface;
            inner.iscsi_interface = value;
        }
        {
            let value = fs_type;
            inner.fs_type = value;
        }
        {
            let value = read_only;
            inner.read_only = value;
        }
        if let ::core::option::Option::Some(value) = portals {
            inner.portals = value;
        }
        {
            let value = chap_auth_discovery;
            inner.chap_auth_discovery = value;
        }
        {
            let value = chap_auth_session;
            inner.chap_auth_session = value;
        }
        {
            let value = secret_ref;
            inner.secret_ref = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = initiator_name;
            inner.initiator_name = value;
        }
        Self(inner)
    }

    /// targetPortal is iSCSI Target Portal. The Portal is either an IP or ip_addr:port if the port
    /// is other than default (typically TCP ports 860 and 3260).
    #[getter]
    fn target_portal(&self) -> ::core::option::Option<::std::string::String> {
        self.0.target_portal.clone()
    }

    /// iqn is the target iSCSI Qualified Name.
    #[getter]
    fn iqn(&self) -> ::core::option::Option<::std::string::String> {
        self.0.iqn.clone()
    }

    /// lun represents iSCSI Target Lun number.
    #[getter]
    fn lun(&self) -> ::core::option::Option<i32> {
        self.0.lun
    }

    /// iscsiInterface is the interface Name that uses an iSCSI transport.
    /// Defaults to 'default' (tcp).
    /// +optional
    /// +default="default"
    #[getter]
    fn iscsi_interface(&self) -> ::core::option::Option<::std::string::String> {
        self.0.iscsi_interface.clone()
    }

    /// fsType is the filesystem type of the volume that you want to mount.
    /// Tip: Ensure that the filesystem type is supported by the host operating system.
    /// Examples: "ext4", "xfs", "ntfs". Implicitly inferred to be "ext4" if unspecified.
    /// More info: https://kubernetes.io/docs/concepts/storage/volumes#iscsi
    /// TODO: how do we prevent errors in the filesystem from compromising the machine
    /// +optional
    #[getter]
    fn fs_type(&self) -> ::core::option::Option<::std::string::String> {
        self.0.fs_type.clone()
    }

    /// readOnly here will force the ReadOnly setting in VolumeMounts.
    /// Defaults to false.
    /// +optional
    #[getter]
    fn read_only(&self) -> ::core::option::Option<bool> {
        self.0.read_only
    }

    /// portals is the iSCSI Target Portal List. The portal is either an IP or ip_addr:port if the port
    /// is other than default (typically TCP ports 860 and 3260).
    /// +optional
    /// +listType=atomic
    #[getter]
    fn portals(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.portals.clone()
    }

    /// chapAuthDiscovery defines whether support iSCSI Discovery CHAP authentication
    /// +optional
    #[getter]
    fn chap_auth_discovery(&self) -> ::core::option::Option<bool> {
        self.0.chap_auth_discovery
    }

    /// chapAuthSession defines whether support iSCSI Session CHAP authentication
    /// +optional
    #[getter]
    fn chap_auth_session(&self) -> ::core::option::Option<bool> {
        self.0.chap_auth_session
    }

    /// secretRef is the CHAP Secret for iSCSI target and initiator authentication
    /// +optional
    #[getter]
    fn secret_ref(&self) -> ::core::option::Option<PyLocalObjectReference> {
        self.0.secret_ref.clone().into_option().map(PyLocalObjectReference::from)
    }

    /// initiatorName is the custom iSCSI Initiator Name.
    /// If initiatorName is specified with iscsiInterface simultaneously, new iSCSI interface
    /// <target portal>:<volume name> will be created for the connection.
    /// +optional
    #[getter]
    fn initiator_name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.initiator_name.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("target_portal", false),
                ("iqn", false),
                ("lun", false),
                ("iscsi_interface", false),
                ("fs_type", false),
                ("read_only", false),
                ("portals", false),
                ("chap_auth_discovery", false),
                ("chap_auth_session", false),
                ("secret_ref", false),
                ("initiator_name", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::ISCSIVolumeSource>
for PyISCSIVolumeSource {
    fn from(value: super::k8s::io::api::core::v1::ISCSIVolumeSource) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyISCSIVolumeSource>
for super::k8s::io::api::core::v1::ISCSIVolumeSource {
    fn from(value: PyISCSIVolumeSource) -> Self {
        value.0
    }
}

/// ImageVolumeSource represents a image volume resource.
#[::pyo3::pyclass(
    name = "ImageVolumeSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyImageVolumeSource(pub super::k8s::io::api::core::v1::ImageVolumeSource);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyImageVolumeSource {
    #[new]
    #[pyo3(signature = (*, reference = None, pull_policy = None))]
    fn new(
        reference: ::core::option::Option<::std::string::String>,
        pull_policy: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::ImageVolumeSource as ::core::default::Default>::default();
        {
            let value = reference;
            inner.reference = value;
        }
        {
            let value = pull_policy;
            inner.pull_policy = value;
        }
        Self(inner)
    }

    /// Required: Image or artifact reference to be used.
    /// Behaves in the same way as pod.spec.containers[*].image.
    /// Pull secrets will be assembled in the same way as for the container image by looking up node credentials, SA image pull secrets, and pod spec image pull secrets.
    /// More info: https://kubernetes.io/docs/concepts/containers/images
    /// This field is optional to allow higher level config management to default or override
    /// container images in workload controllers like Deployments and StatefulSets.
    /// +optional
    #[getter]
    fn reference(&self) -> ::core::option::Option<::std::string::String> {
        self.0.reference.clone()
    }

    /// Policy for pulling OCI objects. Possible values are:
    /// Always: the kubelet always attempts to pull the reference. Container creation will fail If the pull fails.
    /// Never: the kubelet never pulls the reference and only uses a local image or artifact. Container creation will fail if the reference isn't present.
    /// IfNotPresent: the kubelet pulls if the reference isn't already present on disk. Container creation will fail if the reference isn't present and the pull fails.
    /// Defaults to Always if :latest tag is specified, or IfNotPresent otherwise.
    /// +optional
    #[getter]
    fn pull_policy(&self) -> ::core::option::Option<::std::string::String> {
        self.0.pull_policy.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("reference", false), ("pull_policy", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::ImageVolumeSource>
for PyImageVolumeSource {
    fn from(value: super::k8s::io::api::core::v1::ImageVolumeSource) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyImageVolumeSource>
for super::k8s::io::api::core::v1::ImageVolumeSource {
    fn from(value: PyImageVolumeSource) -> Self {
        value.0
    }
}

/// Maps a string key to a path within a volume.
#[::pyo3::pyclass(
    name = "KeyToPath",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyKeyToPath(pub super::k8s::io::api::core::v1::KeyToPath);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyKeyToPath {
    #[new]
    #[pyo3(signature = (*, key = None, path = None, mode = None))]
    fn new(
        key: ::core::option::Option<::std::string::String>,
        path: ::core::option::Option<::std::string::String>,
        mode: ::core::option::Option<i32>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::KeyToPath as ::core::default::Default>::default();
        {
            let value = key;
            inner.key = value;
        }
        {
            let value = path;
            inner.path = value;
        }
        {
            let value = mode;
            inner.mode = value;
        }
        Self(inner)
    }

    /// key is the key to project.
    #[getter]
    fn key(&self) -> ::core::option::Option<::std::string::String> {
        self.0.key.clone()
    }

    /// path is the relative path of the file to map the key to.
    /// May not be an absolute path.
    /// May not contain the path element '..'.
    /// May not start with the string '..'.
    #[getter]
    fn path(&self) -> ::core::option::Option<::std::string::String> {
        self.0.path.clone()
    }

    /// mode is Optional: mode bits used to set permissions on this file.
    /// Must be an octal value between 0000 and 0777 or a decimal value between 0 and 511.
    /// YAML accepts both octal and decimal values, JSON requires decimal values for mode bits.
    /// If not specified, the volume defaultMode will be used.
    /// This might be in conflict with other options that affect the file
    /// mode, like fsGroup, and the result can be other mode bits set.
    /// +optional
    #[getter]
    fn mode(&self) -> ::core::option::Option<i32> {
        self.0.mode
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("key", false), ("path", false), ("mode", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::KeyToPath> for PyKeyToPath {
    fn from(value: super::k8s::io::api::core::v1::KeyToPath) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyKeyToPath> for super::k8s::io::api::core::v1::KeyToPath {
    fn from(value: PyKeyToPath) -> Self {
        value.0
    }
}

/// Lifecycle describes actions that the management system should take in response to container lifecycle
/// events. For the PostStart and PreStop lifecycle handlers, management of the container blocks
/// until the action is complete, unless the container process fails, in which case the handler is aborted.
#[::pyo3::pyclass(
    name = "Lifecycle",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyLifecycle(pub super::k8s::io::api::core::v1::Lifecycle);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyLifecycle {
    #[new]
    #[pyo3(signature = (*, post_start = None, pre_stop = None, stop_signal = None))]
    fn new(
        post_start: ::core::option::Option<PyLifecycleHandler>,
        pre_stop: ::core::option::Option<PyLifecycleHandler>,
        stop_signal: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::Lifecycle as ::core::default::Default>::default();
        {
            let value = post_start;
            inner.post_start = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = pre_stop;
            inner.pre_stop = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = stop_signal;
            inner.stop_signal = value;
        }
        Self(inner)
    }

    /// PostStart is called immediately after a container is created. If the handler fails,
    /// the container is terminated and restarted according to its restart policy.
    /// Other management of the container blocks until the hook completes.
    /// More info: https://kubernetes.io/docs/concepts/containers/container-lifecycle-hooks/#container-hooks
    /// +optional
    #[getter]
    fn post_start(&self) -> ::core::option::Option<PyLifecycleHandler> {
        self.0.post_start.clone().into_option().map(PyLifecycleHandler::from)
    }

    /// PreStop is called immediately before a container is terminated due to an
    /// API request or management event such as liveness/startup probe failure,
    /// preemption, resource contention, etc. The handler is not called if the
    /// container crashes or exits. The Pod's termination grace period countdown begins before the
    /// PreStop hook is executed. Regardless of the outcome of the handler, the
    /// container will eventually terminate within the Pod's termination grace
    /// period (unless delayed by finalizers). Other management of the container blocks until the hook completes
    /// or until the termination grace period is reached.
    /// More info: https://kubernetes.io/docs/concepts/containers/container-lifecycle-hooks/#container-hooks
    /// +optional
    #[getter]
    fn pre_stop(&self) -> ::core::option::Option<PyLifecycleHandler> {
        self.0.pre_stop.clone().into_option().map(PyLifecycleHandler::from)
    }

    /// StopSignal defines which signal will be sent to a container when it is being stopped.
    /// If not specified, the default is defined by the container runtime in use.
    /// StopSignal can only be set for Pods with a non-empty .spec.os.name
    /// +optional
    #[getter]
    fn stop_signal(&self) -> ::core::option::Option<::std::string::String> {
        self.0.stop_signal.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("post_start", false), ("pre_stop", false), ("stop_signal", false)],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::Lifecycle> for PyLifecycle {
    fn from(value: super::k8s::io::api::core::v1::Lifecycle) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyLifecycle> for super::k8s::io::api::core::v1::Lifecycle {
    fn from(value: PyLifecycle) -> Self {
        value.0
    }
}

/// LifecycleHandler defines a specific action that should be taken in a lifecycle
/// hook. One and only one of the fields, except TCPSocket must be specified.
#[::pyo3::pyclass(
    name = "LifecycleHandler",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyLifecycleHandler(pub super::k8s::io::api::core::v1::LifecycleHandler);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyLifecycleHandler {
    #[new]
    #[pyo3(
        signature = (*, exec = None, http_get = None, tcp_socket = None, sleep = None)
    )]
    fn new(
        exec: ::core::option::Option<PyExecAction>,
        http_get: ::core::option::Option<PyHTTPGetAction>,
        tcp_socket: ::core::option::Option<PyTCPSocketAction>,
        sleep: ::core::option::Option<PySleepAction>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::LifecycleHandler as ::core::default::Default>::default();
        {
            let value = exec;
            inner.exec = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = http_get;
            inner.http_get = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = tcp_socket;
            inner.tcp_socket = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = sleep;
            inner.sleep = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        Self(inner)
    }

    /// Exec specifies a command to execute in the container.
    /// +optional
    #[getter]
    fn exec(&self) -> ::core::option::Option<PyExecAction> {
        self.0.exec.clone().into_option().map(PyExecAction::from)
    }

    /// HTTPGet specifies an HTTP GET request to perform.
    /// +optional
    #[getter]
    fn http_get(&self) -> ::core::option::Option<PyHTTPGetAction> {
        self.0.http_get.clone().into_option().map(PyHTTPGetAction::from)
    }

    /// Deprecated. TCPSocket is NOT supported as a LifecycleHandler and kept
    /// for backward compatibility. There is no validation of this field and
    /// lifecycle hooks will fail at runtime when it is specified.
    /// +optional
    #[getter]
    fn tcp_socket(&self) -> ::core::option::Option<PyTCPSocketAction> {
        self.0.tcp_socket.clone().into_option().map(PyTCPSocketAction::from)
    }

    /// Sleep represents a duration that the container should sleep.
    /// +optional
    #[getter]
    fn sleep(&self) -> ::core::option::Option<PySleepAction> {
        self.0.sleep.clone().into_option().map(PySleepAction::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("exec", false),
                ("http_get", false),
                ("tcp_socket", false),
                ("sleep", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::LifecycleHandler>
for PyLifecycleHandler {
    fn from(value: super::k8s::io::api::core::v1::LifecycleHandler) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyLifecycleHandler>
for super::k8s::io::api::core::v1::LifecycleHandler {
    fn from(value: PyLifecycleHandler) -> Self {
        value.0
    }
}

/// LoadBalancerIngress represents the status of a load-balancer ingress point:
/// traffic intended for the service should be sent to an ingress point.
#[::pyo3::pyclass(
    name = "LoadBalancerIngress",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyLoadBalancerIngress(pub super::k8s::io::api::core::v1::LoadBalancerIngress);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyLoadBalancerIngress {
    /// IP is set for load-balancer ingress points that are IP based
    /// (typically GCE or OpenStack load-balancers)
    /// +optional
    #[getter]
    fn ip(&self) -> ::core::option::Option<::std::string::String> {
        self.0.ip.clone()
    }

    /// Hostname is set for load-balancer ingress points that are DNS based
    /// (typically AWS load-balancers)
    /// +optional
    #[getter]
    fn hostname(&self) -> ::core::option::Option<::std::string::String> {
        self.0.hostname.clone()
    }

    /// IPMode specifies how the load-balancer IP behaves, and may only be specified when the ip field is specified.
    /// Setting this to "VIP" indicates that traffic is delivered to the node with
    /// the destination set to the load-balancer's IP and port.
    /// Setting this to "Proxy" indicates that traffic is delivered to the node or pod with
    /// the destination set to the node's IP and node port or the pod's IP and port.
    /// Service implementations may use this information to adjust traffic routing.
    /// +optional
    #[getter]
    fn ip_mode(&self) -> ::core::option::Option<::std::string::String> {
        self.0.ip_mode.clone()
    }

    /// Ports is a list of records of service ports
    /// If used, every port defined in the service should have an entry in it
    /// +listType=atomic
    /// +optional
    #[getter]
    fn ports(&self) -> ::std::vec::Vec<PyPortStatus> {
        self.0.ports.iter().cloned().map(PyPortStatus::from).collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("ip", false), ("hostname", false), ("ip_mode", false), ("ports", false)],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::LoadBalancerIngress>
for PyLoadBalancerIngress {
    fn from(value: super::k8s::io::api::core::v1::LoadBalancerIngress) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyLoadBalancerIngress>
for super::k8s::io::api::core::v1::LoadBalancerIngress {
    fn from(value: PyLoadBalancerIngress) -> Self {
        value.0
    }
}

/// LoadBalancerStatus represents the status of a load-balancer.
#[::pyo3::pyclass(
    name = "LoadBalancerStatus",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyLoadBalancerStatus(pub super::k8s::io::api::core::v1::LoadBalancerStatus);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyLoadBalancerStatus {
    /// Ingress is a list containing ingress points for the load-balancer.
    /// Traffic intended for the service should be sent to these ingress points.
    /// +optional
    /// +listType=atomic
    #[getter]
    fn ingress(&self) -> ::std::vec::Vec<PyLoadBalancerIngress> {
        self.0.ingress.iter().cloned().map(PyLoadBalancerIngress::from).collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("ingress", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::LoadBalancerStatus>
for PyLoadBalancerStatus {
    fn from(value: super::k8s::io::api::core::v1::LoadBalancerStatus) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyLoadBalancerStatus>
for super::k8s::io::api::core::v1::LoadBalancerStatus {
    fn from(value: PyLoadBalancerStatus) -> Self {
        value.0
    }
}

/// LocalObjectReference contains enough information to let you locate the
/// referenced object inside the same namespace.
/// ---
/// New uses of this type are discouraged because of difficulty describing its usage when embedded in APIs.
/// 1. Invalid usage help.  It is impossible to add specific help for individual usage.  In most embedded usages, there are particular
/// restrictions like, "must refer only to types A and B" or "UID not honored" or "name must be restricted".
/// Those cannot be well described when embedded.
/// 2. Inconsistent validation.  Because the usages are different, the validation rules are different by usage, which makes it hard for users to predict what will happen.
/// 3. We cannot easily change it.  Because this type is embedded in many locations, updates to this type
/// will affect numerous schemas.  Don't make new APIs embed an underspecified API type they do not control.
///
/// Instead of using this type, create a locally provided and used type that is well-focused on your reference.
/// For example, ServiceReferences for admission registration: https://github.com/kubernetes/api/blob/release-1.17/admissionregistration/v1/types.go#L533 .
/// +structType=atomic
#[::pyo3::pyclass(
    name = "LocalObjectReference",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyLocalObjectReference(
    pub super::k8s::io::api::core::v1::LocalObjectReference,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyLocalObjectReference {
    #[new]
    #[pyo3(signature = (*, name = None))]
    fn new(name: ::core::option::Option<::std::string::String>) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::LocalObjectReference as ::core::default::Default>::default();
        {
            let value = name;
            inner.name = value;
        }
        Self(inner)
    }

    /// Name of the referent.
    /// This field is effectively required, but due to backwards compatibility is
    /// allowed to be empty. Instances of this type with an empty value here are
    /// almost certainly wrong.
    /// More info: https://kubernetes.io/docs/concepts/overview/working-with-objects/names/#names
    /// +optional
    /// +default=""
    /// +kubebuilder:default=""
    /// TODO: Drop `kubebuilder:default` when controller-gen doesn't need it https://github.com/kubernetes-sigs/kubebuilder/issues/3896.
    #[getter]
    fn name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.name.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("name", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::LocalObjectReference>
for PyLocalObjectReference {
    fn from(value: super::k8s::io::api::core::v1::LocalObjectReference) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyLocalObjectReference>
for super::k8s::io::api::core::v1::LocalObjectReference {
    fn from(value: PyLocalObjectReference) -> Self {
        value.0
    }
}

/// Represents an NFS mount that lasts the lifetime of a pod.
/// NFS volumes do not support ownership management or SELinux relabeling.
#[::pyo3::pyclass(
    name = "NFSVolumeSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyNFSVolumeSource(pub super::k8s::io::api::core::v1::NFSVolumeSource);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyNFSVolumeSource {
    #[new]
    #[pyo3(signature = (*, server = None, path = None, read_only = None))]
    fn new(
        server: ::core::option::Option<::std::string::String>,
        path: ::core::option::Option<::std::string::String>,
        read_only: ::core::option::Option<bool>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::NFSVolumeSource as ::core::default::Default>::default();
        {
            let value = server;
            inner.server = value;
        }
        {
            let value = path;
            inner.path = value;
        }
        {
            let value = read_only;
            inner.read_only = value;
        }
        Self(inner)
    }

    /// server is the hostname or IP address of the NFS server.
    /// More info: https://kubernetes.io/docs/concepts/storage/volumes#nfs
    #[getter]
    fn server(&self) -> ::core::option::Option<::std::string::String> {
        self.0.server.clone()
    }

    /// path that is exported by the NFS server.
    /// More info: https://kubernetes.io/docs/concepts/storage/volumes#nfs
    #[getter]
    fn path(&self) -> ::core::option::Option<::std::string::String> {
        self.0.path.clone()
    }

    /// readOnly here will force the NFS export to be mounted with read-only permissions.
    /// Defaults to false.
    /// More info: https://kubernetes.io/docs/concepts/storage/volumes#nfs
    /// +optional
    #[getter]
    fn read_only(&self) -> ::core::option::Option<bool> {
        self.0.read_only
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("server", false), ("path", false), ("read_only", false)],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::NFSVolumeSource>
for PyNFSVolumeSource {
    fn from(value: super::k8s::io::api::core::v1::NFSVolumeSource) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyNFSVolumeSource>
for super::k8s::io::api::core::v1::NFSVolumeSource {
    fn from(value: PyNFSVolumeSource) -> Self {
        value.0
    }
}

/// Node affinity is a group of node affinity scheduling rules.
#[::pyo3::pyclass(
    name = "NodeAffinity",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyNodeAffinity(pub super::k8s::io::api::core::v1::NodeAffinity);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyNodeAffinity {
    #[new]
    #[pyo3(
        signature = (
            *,
            required_during_scheduling_ignored_during_execution = None,
            preferred_during_scheduling_ignored_during_execution = None
        )
    )]
    fn new(
        required_during_scheduling_ignored_during_execution: ::core::option::Option<
            PyNodeSelector,
        >,
        preferred_during_scheduling_ignored_during_execution: ::core::option::Option<
            ::std::vec::Vec<PyPreferredSchedulingTerm>,
        >,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::NodeAffinity as ::core::default::Default>::default();
        {
            let value = required_during_scheduling_ignored_during_execution;
            inner.required_during_scheduling_ignored_during_execution = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        if let ::core::option::Option::Some(value) = preferred_during_scheduling_ignored_during_execution {
            inner.preferred_during_scheduling_ignored_during_execution = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        Self(inner)
    }

    /// If the affinity requirements specified by this field are not met at
    /// scheduling time, the pod will not be scheduled onto the node.
    /// If the affinity requirements specified by this field cease to be met
    /// at some point during pod execution (e.g. due to an update), the system
    /// may or may not try to eventually evict the pod from its node.
    /// +optional
    #[getter]
    fn required_during_scheduling_ignored_during_execution(
        &self,
    ) -> ::core::option::Option<PyNodeSelector> {
        self.0
            .required_during_scheduling_ignored_during_execution
            .clone()
            .into_option()
            .map(PyNodeSelector::from)
    }

    /// The scheduler will prefer to schedule pods to nodes that satisfy
    /// the affinity expressions specified by this field, but it may choose
    /// a node that violates one or more of the expressions. The node that is
    /// most preferred is the one with the greatest sum of weights, i.e.
    /// for each node that meets all of the scheduling requirements (resource
    /// request, requiredDuringScheduling affinity expressions, etc.),
    /// compute a sum by iterating through the elements of this field and adding
    /// "weight" to the sum if the node matches the corresponding matchExpressions; the
    /// node(s) with the highest sum are the most preferred.
    /// +optional
    /// +listType=atomic
    #[getter]
    fn preferred_during_scheduling_ignored_during_execution(
        &self,
    ) -> ::std::vec::Vec<PyPreferredSchedulingTerm> {
        self.0
            .preferred_during_scheduling_ignored_during_execution
            .iter()
            .cloned()
            .map(PyPreferredSchedulingTerm::from)
            .collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("required_during_scheduling_ignored_during_execution", false),
                ("preferred_during_scheduling_ignored_during_execution", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::NodeAffinity>
for PyNodeAffinity {
    fn from(value: super::k8s::io::api::core::v1::NodeAffinity) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyNodeAffinity>
for super::k8s::io::api::core::v1::NodeAffinity {
    fn from(value: PyNodeAffinity) -> Self {
        value.0
    }
}

/// A node selector represents the union of the results of one or more label queries
/// over a set of nodes; that is, it represents the OR of the selectors represented
/// by the node selector terms.
/// +structType=atomic
#[::pyo3::pyclass(
    name = "NodeSelector",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyNodeSelector(pub super::k8s::io::api::core::v1::NodeSelector);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyNodeSelector {
    #[new]
    #[pyo3(signature = (*, node_selector_terms = None))]
    fn new(
        node_selector_terms: ::core::option::Option<::std::vec::Vec<PyNodeSelectorTerm>>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::NodeSelector as ::core::default::Default>::default();
        if let ::core::option::Option::Some(value) = node_selector_terms {
            inner.node_selector_terms = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        Self(inner)
    }

    /// Required. A list of node selector terms. The terms are ORed.
    /// +listType=atomic
    #[getter]
    fn node_selector_terms(&self) -> ::std::vec::Vec<PyNodeSelectorTerm> {
        self.0
            .node_selector_terms
            .iter()
            .cloned()
            .map(PyNodeSelectorTerm::from)
            .collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("node_selector_terms", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::NodeSelector>
for PyNodeSelector {
    fn from(value: super::k8s::io::api::core::v1::NodeSelector) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyNodeSelector>
for super::k8s::io::api::core::v1::NodeSelector {
    fn from(value: PyNodeSelector) -> Self {
        value.0
    }
}

/// A node selector requirement is a selector that contains values, a key, and an operator
/// that relates the key and values.
#[::pyo3::pyclass(
    name = "NodeSelectorRequirement",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyNodeSelectorRequirement(
    pub super::k8s::io::api::core::v1::NodeSelectorRequirement,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyNodeSelectorRequirement {
    #[new]
    #[pyo3(signature = (*, key = None, operator = None, values = None))]
    fn new(
        key: ::core::option::Option<::std::string::String>,
        operator: ::core::option::Option<::std::string::String>,
        values: ::core::option::Option<::std::vec::Vec<::std::string::String>>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::NodeSelectorRequirement as ::core::default::Default>::default();
        {
            let value = key;
            inner.key = value;
        }
        {
            let value = operator;
            inner.operator = value;
        }
        if let ::core::option::Option::Some(value) = values {
            inner.values = value;
        }
        Self(inner)
    }

    /// The label key that the selector applies to.
    #[getter]
    fn key(&self) -> ::core::option::Option<::std::string::String> {
        self.0.key.clone()
    }

    /// Represents a key's relationship to a set of values.
    /// Valid operators are In, NotIn, Exists, DoesNotExist. Gt, and Lt.
    #[getter]
    fn operator(&self) -> ::core::option::Option<::std::string::String> {
        self.0.operator.clone()
    }

    /// An array of string values. If the operator is In or NotIn,
    /// the values array must be non-empty. If the operator is Exists or DoesNotExist,
    /// the values array must be empty. If the operator is Gt or Lt, the values
    /// array must have a single element, which will be interpreted as an integer.
    /// This array is replaced during a strategic merge patch.
    /// +optional
    /// +listType=atomic
    #[getter]
    fn values(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.values.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("key", false), ("operator", false), ("values", false)],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::NodeSelectorRequirement>
for PyNodeSelectorRequirement {
    fn from(value: super::k8s::io::api::core::v1::NodeSelectorRequirement) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyNodeSelectorRequirement>
for super::k8s::io::api::core::v1::NodeSelectorRequirement {
    fn from(value: PyNodeSelectorRequirement) -> Self {
        value.0
    }
}

/// A null or empty node selector term matches no objects. The requirements of
/// them are ANDed.
/// The TopologySelectorTerm type implements a subset of the NodeSelectorTerm.
/// +structType=atomic
#[::pyo3::pyclass(
    name = "NodeSelectorTerm",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyNodeSelectorTerm(pub super::k8s::io::api::core::v1::NodeSelectorTerm);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyNodeSelectorTerm {
    #[new]
    #[pyo3(signature = (*, match_expressions = None, match_fields = None))]
    fn new(
        match_expressions: ::core::option::Option<
            ::std::vec::Vec<PyNodeSelectorRequirement>,
        >,
        match_fields: ::core::option::Option<::std::vec::Vec<PyNodeSelectorRequirement>>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::NodeSelectorTerm as ::core::default::Default>::default();
        if let ::core::option::Option::Some(value) = match_expressions {
            inner.match_expressions = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        if let ::core::option::Option::Some(value) = match_fields {
            inner.match_fields = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        Self(inner)
    }

    /// A list of node selector requirements by node's labels.
    /// +optional
    /// +listType=atomic
    #[getter]
    fn match_expressions(&self) -> ::std::vec::Vec<PyNodeSelectorRequirement> {
        self.0
            .match_expressions
            .iter()
            .cloned()
            .map(PyNodeSelectorRequirement::from)
            .collect()
    }

    /// A list of node selector requirements by node's fields.
    /// +optional
    /// +listType=atomic
    #[getter]
    fn match_fields(&self) -> ::std::vec::Vec<PyNodeSelectorRequirement> {
        self.0
            .match_fields
            .iter()
            .cloned()
            .map(PyNodeSelectorRequirement::from)
            .collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("match_expressions", false), ("match_fields", false)],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::NodeSelectorTerm>
for PyNodeSelectorTerm {
    fn from(value: super::k8s::io::api::core::v1::NodeSelectorTerm) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyNodeSelectorTerm>
for super::k8s::io::api::core::v1::NodeSelectorTerm {
    fn from(value: PyNodeSelectorTerm) -> Self {
        value.0
    }
}

/// ObjectFieldSelector selects an APIVersioned field of an object.
/// +structType=atomic
#[::pyo3::pyclass(
    name = "ObjectFieldSelector",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyObjectFieldSelector(pub super::k8s::io::api::core::v1::ObjectFieldSelector);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyObjectFieldSelector {
    #[new]
    #[pyo3(signature = (*, api_version = None, field_path = None))]
    fn new(
        api_version: ::core::option::Option<::std::string::String>,
        field_path: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::ObjectFieldSelector as ::core::default::Default>::default();
        {
            let value = api_version;
            inner.api_version = value;
        }
        {
            let value = field_path;
            inner.field_path = value;
        }
        Self(inner)
    }

    /// Version of the schema the FieldPath is written in terms of, defaults to "v1".
    /// +optional
    #[getter]
    fn api_version(&self) -> ::core::option::Option<::std::string::String> {
        self.0.api_version.clone()
    }

    /// Path of the field to select in the specified API version.
    #[getter]
    fn field_path(&self) -> ::core::option::Option<::std::string::String> {
        self.0.field_path.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("api_version", false), ("field_path", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::ObjectFieldSelector>
for PyObjectFieldSelector {
    fn from(value: super::k8s::io::api::core::v1::ObjectFieldSelector) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyObjectFieldSelector>
for super::k8s::io::api::core::v1::ObjectFieldSelector {
    fn from(value: PyObjectFieldSelector) -> Self {
        value.0
    }
}

/// PersistentVolumeClaimSpec describes the common attributes of storage devices
/// and allows a Source for provider-specific attributes
#[::pyo3::pyclass(
    name = "PersistentVolumeClaimSpec",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyPersistentVolumeClaimSpec(
    pub super::k8s::io::api::core::v1::PersistentVolumeClaimSpec,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyPersistentVolumeClaimSpec {
    #[new]
    #[pyo3(
        signature = (
            *,
            access_modes = None,
            selector = None,
            resources = None,
            volume_name = None,
            storage_class_name = None,
            volume_mode = None,
            data_source = None,
            data_source_ref = None,
            volume_attributes_class_name = None
        )
    )]
    fn new(
        access_modes: ::core::option::Option<::std::vec::Vec<::std::string::String>>,
        selector: ::core::option::Option<PyLabelSelector>,
        resources: ::core::option::Option<PyVolumeResourceRequirements>,
        volume_name: ::core::option::Option<::std::string::String>,
        storage_class_name: ::core::option::Option<::std::string::String>,
        volume_mode: ::core::option::Option<::std::string::String>,
        data_source: ::core::option::Option<PyTypedLocalObjectReference>,
        data_source_ref: ::core::option::Option<PyTypedObjectReference>,
        volume_attributes_class_name: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::PersistentVolumeClaimSpec as ::core::default::Default>::default();
        if let ::core::option::Option::Some(value) = access_modes {
            inner.access_modes = value;
        }
        {
            let value = selector;
            inner.selector = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = resources;
            inner.resources = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = volume_name;
            inner.volume_name = value;
        }
        {
            let value = storage_class_name;
            inner.storage_class_name = value;
        }
        {
            let value = volume_mode;
            inner.volume_mode = value;
        }
        {
            let value = data_source;
            inner.data_source = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = data_source_ref;
            inner.data_source_ref = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = volume_attributes_class_name;
            inner.volume_attributes_class_name = value;
        }
        Self(inner)
    }

    /// accessModes contains the desired access modes the volume should have.
    /// More info: https://kubernetes.io/docs/concepts/storage/persistent-volumes#access-modes-1
    /// +optional
    /// +listType=atomic
    #[getter]
    fn access_modes(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.access_modes.clone()
    }

    /// selector is a label query over volumes to consider for binding.
    /// +optional
    #[getter]
    fn selector(&self) -> ::core::option::Option<PyLabelSelector> {
        self.0.selector.clone().into_option().map(PyLabelSelector::from)
    }

    /// resources represents the minimum resources the volume should have.
    /// Users are allowed to specify resource requirements
    /// that are lower than previous value but must still be higher than capacity recorded in the
    /// status field of the claim.
    /// More info: https://kubernetes.io/docs/concepts/storage/persistent-volumes#resources
    /// +optional
    #[getter]
    fn resources(&self) -> ::core::option::Option<PyVolumeResourceRequirements> {
        self.0.resources.clone().into_option().map(PyVolumeResourceRequirements::from)
    }

    /// volumeName is the binding reference to the PersistentVolume backing this claim.
    /// +optional
    #[getter]
    fn volume_name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.volume_name.clone()
    }

    /// storageClassName is the name of the StorageClass required by the claim.
    /// More info: https://kubernetes.io/docs/concepts/storage/persistent-volumes#class-1
    /// +optional
    #[getter]
    fn storage_class_name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.storage_class_name.clone()
    }

    /// volumeMode defines what type of volume is required by the claim.
    /// Value of Filesystem is implied when not included in claim spec.
    /// +optional
    #[getter]
    fn volume_mode(&self) -> ::core::option::Option<::std::string::String> {
        self.0.volume_mode.clone()
    }

    /// dataSource field can be used to specify either:
    /// * An existing VolumeSnapshot object (snapshot.storage.k8s.io/VolumeSnapshot)
    /// * An existing PVC (PersistentVolumeClaim)
    /// If the provisioner or an external controller can support the specified data source,
    /// it will create a new volume based on the contents of the specified data source.
    /// When the AnyVolumeDataSource feature gate is enabled, dataSource contents will be copied to dataSourceRef,
    /// and dataSourceRef contents will be copied to dataSource when dataSourceRef.namespace is not specified.
    /// If the namespace is specified, then dataSourceRef will not be copied to dataSource.
    /// +optional
    #[getter]
    fn data_source(&self) -> ::core::option::Option<PyTypedLocalObjectReference> {
        self.0.data_source.clone().into_option().map(PyTypedLocalObjectReference::from)
    }

    /// dataSourceRef specifies the object from which to populate the volume with data, if a non-empty
    /// volume is desired. This may be any object from a non-empty API group (non
    /// core object) or a PersistentVolumeClaim object.
    /// When this field is specified, volume binding will only succeed if the type of
    /// the specified object matches some installed volume populator or dynamic
    /// provisioner.
    /// This field will replace the functionality of the dataSource field and as such
    /// if both fields are non-empty, they must have the same value. For backwards
    /// compatibility, when namespace isn't specified in dataSourceRef,
    /// both fields (dataSource and dataSourceRef) will be set to the same
    /// value automatically if one of them is empty and the other is non-empty.
    /// When namespace is specified in dataSourceRef,
    /// dataSource isn't set to the same value and must be empty.
    /// There are three important differences between dataSource and dataSourceRef:
    /// * While dataSource only allows two specific types of objects, dataSourceRef
    /// allows any non-core object, as well as PersistentVolumeClaim objects.
    /// * While dataSource ignores disallowed values (dropping them), dataSourceRef
    /// preserves all values, and generates an error if a disallowed value is
    /// specified.
    /// * While dataSource only allows local objects, dataSourceRef allows objects
    /// in any namespaces.
    /// (Beta) Using this field requires the AnyVolumeDataSource feature gate to be enabled.
    /// (Alpha) Using the namespace field of dataSourceRef requires the CrossNamespaceVolumeDataSource feature gate to be enabled.
    /// +optional
    #[getter]
    fn data_source_ref(&self) -> ::core::option::Option<PyTypedObjectReference> {
        self.0.data_source_ref.clone().into_option().map(PyTypedObjectReference::from)
    }

    /// volumeAttributesClassName may be used to set the VolumeAttributesClass used by this claim.
    /// If specified, the CSI driver will create or update the volume with the attributes defined
    /// in the corresponding VolumeAttributesClass. This has a different purpose than storageClassName,
    /// it can be changed after the claim is created. An empty string or nil value indicates that no
    /// VolumeAttributesClass will be applied to the claim. If the claim enters an Infeasible error state,
    /// this field can be reset to its previous value (including nil) to cancel the modification.
    /// If the resource referred to by volumeAttributesClass does not exist, this PersistentVolumeClaim will be
    /// set to a Pending state, as reflected by the modifyVolumeStatus field, until such as a resource
    /// exists.
    /// More info: https://kubernetes.io/docs/concepts/storage/volume-attributes-classes/
    /// +featureGate=VolumeAttributesClass
    /// +optional
    #[getter]
    fn volume_attributes_class_name(
        &self,
    ) -> ::core::option::Option<::std::string::String> {
        self.0.volume_attributes_class_name.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("access_modes", false),
                ("selector", false),
                ("resources", false),
                ("volume_name", false),
                ("storage_class_name", false),
                ("volume_mode", false),
                ("data_source", false),
                ("data_source_ref", false),
                ("volume_attributes_class_name", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::PersistentVolumeClaimSpec>
for PyPersistentVolumeClaimSpec {
    fn from(value: super::k8s::io::api::core::v1::PersistentVolumeClaimSpec) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyPersistentVolumeClaimSpec>
for super::k8s::io::api::core::v1::PersistentVolumeClaimSpec {
    fn from(value: PyPersistentVolumeClaimSpec) -> Self {
        value.0
    }
}

/// PersistentVolumeClaimTemplate is used to produce
/// PersistentVolumeClaim objects as part of an EphemeralVolumeSource.
#[::pyo3::pyclass(
    name = "PersistentVolumeClaimTemplate",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyPersistentVolumeClaimTemplate(
    pub super::k8s::io::api::core::v1::PersistentVolumeClaimTemplate,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyPersistentVolumeClaimTemplate {
    #[new]
    #[pyo3(signature = (*, metadata = None, spec = None))]
    fn new(
        metadata: ::core::option::Option<PyObjectMeta>,
        spec: ::core::option::Option<PyPersistentVolumeClaimSpec>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::PersistentVolumeClaimTemplate as ::core::default::Default>::default();
        {
            let value = metadata;
            inner.metadata = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = spec;
            inner.spec = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        Self(inner)
    }

    /// May contain labels and annotations that will be copied into the PVC
    /// when creating it. No other fields are allowed and will be rejected during
    /// validation.
    ///
    /// +optional
    #[getter]
    fn metadata(&self) -> ::core::option::Option<PyObjectMeta> {
        self.0.metadata.clone().into_option().map(PyObjectMeta::from)
    }

    /// The specification for the PersistentVolumeClaim. The entire content is
    /// copied unchanged into the PVC that gets created from this
    /// template. The same fields as in a PersistentVolumeClaim
    /// are also valid here.
    #[getter]
    fn spec(&self) -> ::core::option::Option<PyPersistentVolumeClaimSpec> {
        self.0.spec.clone().into_option().map(PyPersistentVolumeClaimSpec::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("metadata", false), ("spec", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::PersistentVolumeClaimTemplate>
for PyPersistentVolumeClaimTemplate {
    fn from(
        value: super::k8s::io::api::core::v1::PersistentVolumeClaimTemplate,
    ) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyPersistentVolumeClaimTemplate>
for super::k8s::io::api::core::v1::PersistentVolumeClaimTemplate {
    fn from(value: PyPersistentVolumeClaimTemplate) -> Self {
        value.0
    }
}

/// PersistentVolumeClaimVolumeSource references the user's PVC in the same namespace.
/// This volume finds the bound PV and mounts that volume for the pod. A
/// PersistentVolumeClaimVolumeSource is, essentially, a wrapper around another
/// type of volume that is owned by someone else (the system).
#[::pyo3::pyclass(
    name = "PersistentVolumeClaimVolumeSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyPersistentVolumeClaimVolumeSource(
    pub super::k8s::io::api::core::v1::PersistentVolumeClaimVolumeSource,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyPersistentVolumeClaimVolumeSource {
    #[new]
    #[pyo3(signature = (*, claim_name = None, read_only = None))]
    fn new(
        claim_name: ::core::option::Option<::std::string::String>,
        read_only: ::core::option::Option<bool>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::PersistentVolumeClaimVolumeSource as ::core::default::Default>::default();
        {
            let value = claim_name;
            inner.claim_name = value;
        }
        {
            let value = read_only;
            inner.read_only = value;
        }
        Self(inner)
    }

    /// claimName is the name of a PersistentVolumeClaim in the same namespace as the pod using this volume.
    /// More info: https://kubernetes.io/docs/concepts/storage/persistent-volumes#persistentvolumeclaims
    #[getter]
    fn claim_name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.claim_name.clone()
    }

    /// readOnly Will force the ReadOnly setting in VolumeMounts.
    /// Default false.
    /// +optional
    #[getter]
    fn read_only(&self) -> ::core::option::Option<bool> {
        self.0.read_only
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("claim_name", false), ("read_only", false)])
    }
}

impl ::core::convert::From<
    super::k8s::io::api::core::v1::PersistentVolumeClaimVolumeSource,
> for PyPersistentVolumeClaimVolumeSource {
    fn from(
        value: super::k8s::io::api::core::v1::PersistentVolumeClaimVolumeSource,
    ) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyPersistentVolumeClaimVolumeSource>
for super::k8s::io::api::core::v1::PersistentVolumeClaimVolumeSource {
    fn from(value: PyPersistentVolumeClaimVolumeSource) -> Self {
        value.0
    }
}

/// Represents a Photon Controller persistent disk resource.
#[::pyo3::pyclass(
    name = "PhotonPersistentDiskVolumeSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyPhotonPersistentDiskVolumeSource(
    pub super::k8s::io::api::core::v1::PhotonPersistentDiskVolumeSource,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyPhotonPersistentDiskVolumeSource {
    #[new]
    #[pyo3(signature = (*, pd_id = None, fs_type = None))]
    fn new(
        pd_id: ::core::option::Option<::std::string::String>,
        fs_type: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::PhotonPersistentDiskVolumeSource as ::core::default::Default>::default();
        {
            let value = pd_id;
            inner.pd_id = value;
        }
        {
            let value = fs_type;
            inner.fs_type = value;
        }
        Self(inner)
    }

    /// pdID is the ID that identifies Photon Controller persistent disk
    #[getter]
    fn pd_id(&self) -> ::core::option::Option<::std::string::String> {
        self.0.pd_id.clone()
    }

    /// fsType is the filesystem type to mount.
    /// Must be a filesystem type supported by the host operating system.
    /// Ex. "ext4", "xfs", "ntfs". Implicitly inferred to be "ext4" if unspecified.
    #[getter]
    fn fs_type(&self) -> ::core::option::Option<::std::string::String> {
        self.0.fs_type.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("pd_id", false), ("fs_type", false)])
    }
}

impl ::core::convert::From<
    super::k8s::io::api::core::v1::PhotonPersistentDiskVolumeSource,
> for PyPhotonPersistentDiskVolumeSource {
    fn from(
        value: super::k8s::io::api::core::v1::PhotonPersistentDiskVolumeSource,
    ) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyPhotonPersistentDiskVolumeSource>
for super::k8s::io::api::core::v1::PhotonPersistentDiskVolumeSource {
    fn from(value: PyPhotonPersistentDiskVolumeSource) -> Self {
        value.0
    }
}

/// Pod affinity is a group of inter pod affinity scheduling rules.
#[::pyo3::pyclass(
    name = "PodAffinity",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyPodAffinity(pub super::k8s::io::api::core::v1::PodAffinity);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyPodAffinity {
    #[new]
    #[pyo3(
        signature = (
            *,
            required_during_scheduling_ignored_during_execution = None,
            preferred_during_scheduling_ignored_during_execution = None
        )
    )]
    fn new(
        required_during_scheduling_ignored_during_execution: ::core::option::Option<
            ::std::vec::Vec<PyPodAffinityTerm>,
        >,
        preferred_during_scheduling_ignored_during_execution: ::core::option::Option<
            ::std::vec::Vec<PyWeightedPodAffinityTerm>,
        >,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::PodAffinity as ::core::default::Default>::default();
        if let ::core::option::Option::Some(value) = required_during_scheduling_ignored_during_execution {
            inner.required_during_scheduling_ignored_during_execution = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        if let ::core::option::Option::Some(value) = preferred_during_scheduling_ignored_during_execution {
            inner.preferred_during_scheduling_ignored_during_execution = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        Self(inner)
    }

    /// If the affinity requirements specified by this field are not met at
    /// scheduling time, the pod will not be scheduled onto the node.
    /// If the affinity requirements specified by this field cease to be met
    /// at some point during pod execution (e.g. due to a pod label update), the
    /// system may or may not try to eventually evict the pod from its node.
    /// When there are multiple elements, the lists of nodes corresponding to each
    /// podAffinityTerm are intersected, i.e. all terms must be satisfied.
    /// +optional
    /// +listType=atomic
    #[getter]
    fn required_during_scheduling_ignored_during_execution(
        &self,
    ) -> ::std::vec::Vec<PyPodAffinityTerm> {
        self.0
            .required_during_scheduling_ignored_during_execution
            .iter()
            .cloned()
            .map(PyPodAffinityTerm::from)
            .collect()
    }

    /// The scheduler will prefer to schedule pods to nodes that satisfy
    /// the affinity expressions specified by this field, but it may choose
    /// a node that violates one or more of the expressions. The node that is
    /// most preferred is the one with the greatest sum of weights, i.e.
    /// for each node that meets all of the scheduling requirements (resource
    /// request, requiredDuringScheduling affinity expressions, etc.),
    /// compute a sum by iterating through the elements of this field and adding
    /// "weight" to the sum if the node has pods which matches the corresponding podAffinityTerm; the
    /// node(s) with the highest sum are the most preferred.
    /// +optional
    /// +listType=atomic
    #[getter]
    fn preferred_during_scheduling_ignored_during_execution(
        &self,
    ) -> ::std::vec::Vec<PyWeightedPodAffinityTerm> {
        self.0
            .preferred_during_scheduling_ignored_during_execution
            .iter()
            .cloned()
            .map(PyWeightedPodAffinityTerm::from)
            .collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("required_during_scheduling_ignored_during_execution", false),
                ("preferred_during_scheduling_ignored_during_execution", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::PodAffinity>
for PyPodAffinity {
    fn from(value: super::k8s::io::api::core::v1::PodAffinity) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyPodAffinity>
for super::k8s::io::api::core::v1::PodAffinity {
    fn from(value: PyPodAffinity) -> Self {
        value.0
    }
}

/// Defines a set of pods (namely those matching the labelSelector
/// relative to the given namespace(s)) that this pod should be
/// co-located (affinity) or not co-located (anti-affinity) with,
/// where co-located is defined as running on a node whose value of
/// the label with key <topologyKey> matches that of any node on which
/// a pod of the set of pods is running
#[::pyo3::pyclass(
    name = "PodAffinityTerm",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyPodAffinityTerm(pub super::k8s::io::api::core::v1::PodAffinityTerm);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyPodAffinityTerm {
    #[new]
    #[pyo3(
        signature = (
            *,
            label_selector = None,
            namespaces = None,
            topology_key = None,
            namespace_selector = None,
            match_label_keys = None,
            mismatch_label_keys = None
        )
    )]
    fn new(
        label_selector: ::core::option::Option<PyLabelSelector>,
        namespaces: ::core::option::Option<::std::vec::Vec<::std::string::String>>,
        topology_key: ::core::option::Option<::std::string::String>,
        namespace_selector: ::core::option::Option<PyLabelSelector>,
        match_label_keys: ::core::option::Option<::std::vec::Vec<::std::string::String>>,
        mismatch_label_keys: ::core::option::Option<
            ::std::vec::Vec<::std::string::String>,
        >,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::PodAffinityTerm as ::core::default::Default>::default();
        {
            let value = label_selector;
            inner.label_selector = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        if let ::core::option::Option::Some(value) = namespaces {
            inner.namespaces = value;
        }
        {
            let value = topology_key;
            inner.topology_key = value;
        }
        {
            let value = namespace_selector;
            inner.namespace_selector = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        if let ::core::option::Option::Some(value) = match_label_keys {
            inner.match_label_keys = value;
        }
        if let ::core::option::Option::Some(value) = mismatch_label_keys {
            inner.mismatch_label_keys = value;
        }
        Self(inner)
    }

    /// A label query over a set of resources, in this case pods.
    /// If it's null, this PodAffinityTerm matches with no Pods.
    /// +optional
    #[getter]
    fn label_selector(&self) -> ::core::option::Option<PyLabelSelector> {
        self.0.label_selector.clone().into_option().map(PyLabelSelector::from)
    }

    /// namespaces specifies a static list of namespace names that the term applies to.
    /// The term is applied to the union of the namespaces listed in this field
    /// and the ones selected by namespaceSelector.
    /// null or empty namespaces list and null namespaceSelector means "this pod's namespace".
    /// +optional
    /// +listType=atomic
    #[getter]
    fn namespaces(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.namespaces.clone()
    }

    /// This pod should be co-located (affinity) or not co-located (anti-affinity) with the pods matching
    /// the labelSelector in the specified namespaces, where co-located is defined as running on a node
    /// whose value of the label with key topologyKey matches that of any node on which any of the
    /// selected pods is running.
    /// Empty topologyKey is not allowed.
    #[getter]
    fn topology_key(&self) -> ::core::option::Option<::std::string::String> {
        self.0.topology_key.clone()
    }

    /// A label query over the set of namespaces that the term applies to.
    /// The term is applied to the union of the namespaces selected by this field
    /// and the ones listed in the namespaces field.
    /// null selector and null or empty namespaces list means "this pod's namespace".
    /// An empty selector ({}) matches all namespaces.
    /// +optional
    #[getter]
    fn namespace_selector(&self) -> ::core::option::Option<PyLabelSelector> {
        self.0.namespace_selector.clone().into_option().map(PyLabelSelector::from)
    }

    /// MatchLabelKeys is a set of pod label keys to select which pods will
    /// be taken into consideration. The keys are used to lookup values from the
    /// incoming pod labels, those key-value labels are merged with `labelSelector` as `key in (value)`
    /// to select the group of existing pods which pods will be taken into consideration
    /// for the incoming pod's pod (anti) affinity. Keys that don't exist in the incoming
    /// pod labels will be ignored. The default value is empty.
    /// The same key is forbidden to exist in both matchLabelKeys and labelSelector.
    /// Also, matchLabelKeys cannot be set when labelSelector isn't set.
    ///
    /// +listType=atomic
    /// +optional
    #[getter]
    fn match_label_keys(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.match_label_keys.clone()
    }

    /// MismatchLabelKeys is a set of pod label keys to select which pods will
    /// be taken into consideration. The keys are used to lookup values from the
    /// incoming pod labels, those key-value labels are merged with `labelSelector` as `key notin (value)`
    /// to select the group of existing pods which pods will be taken into consideration
    /// for the incoming pod's pod (anti) affinity. Keys that don't exist in the incoming
    /// pod labels will be ignored. The default value is empty.
    /// The same key is forbidden to exist in both mismatchLabelKeys and labelSelector.
    /// Also, mismatchLabelKeys cannot be set when labelSelector isn't set.
    ///
    /// +listType=atomic
    /// +optional
    #[getter]
    fn mismatch_label_keys(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.mismatch_label_keys.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("label_selector", false),
                ("namespaces", false),
                ("topology_key", false),
                ("namespace_selector", false),
                ("match_label_keys", false),
                ("mismatch_label_keys", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::PodAffinityTerm>
for PyPodAffinityTerm {
    fn from(value: super::k8s::io::api::core::v1::PodAffinityTerm) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyPodAffinityTerm>
for super::k8s::io::api::core::v1::PodAffinityTerm {
    fn from(value: PyPodAffinityTerm) -> Self {
        value.0
    }
}

/// Pod anti affinity is a group of inter pod anti affinity scheduling rules.
#[::pyo3::pyclass(
    name = "PodAntiAffinity",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyPodAntiAffinity(pub super::k8s::io::api::core::v1::PodAntiAffinity);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyPodAntiAffinity {
    #[new]
    #[pyo3(
        signature = (
            *,
            required_during_scheduling_ignored_during_execution = None,
            preferred_during_scheduling_ignored_during_execution = None
        )
    )]
    fn new(
        required_during_scheduling_ignored_during_execution: ::core::option::Option<
            ::std::vec::Vec<PyPodAffinityTerm>,
        >,
        preferred_during_scheduling_ignored_during_execution: ::core::option::Option<
            ::std::vec::Vec<PyWeightedPodAffinityTerm>,
        >,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::PodAntiAffinity as ::core::default::Default>::default();
        if let ::core::option::Option::Some(value) = required_during_scheduling_ignored_during_execution {
            inner.required_during_scheduling_ignored_during_execution = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        if let ::core::option::Option::Some(value) = preferred_during_scheduling_ignored_during_execution {
            inner.preferred_during_scheduling_ignored_during_execution = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        Self(inner)
    }

    /// If the anti-affinity requirements specified by this field are not met at
    /// scheduling time, the pod will not be scheduled onto the node.
    /// If the anti-affinity requirements specified by this field cease to be met
    /// at some point during pod execution (e.g. due to a pod label update), the
    /// system may or may not try to eventually evict the pod from its node.
    /// When there are multiple elements, the lists of nodes corresponding to each
    /// podAffinityTerm are intersected, i.e. all terms must be satisfied.
    /// +optional
    /// +listType=atomic
    #[getter]
    fn required_during_scheduling_ignored_during_execution(
        &self,
    ) -> ::std::vec::Vec<PyPodAffinityTerm> {
        self.0
            .required_during_scheduling_ignored_during_execution
            .iter()
            .cloned()
            .map(PyPodAffinityTerm::from)
            .collect()
    }

    /// The scheduler will prefer to schedule pods to nodes that satisfy
    /// the anti-affinity expressions specified by this field, but it may choose
    /// a node that violates one or more of the expressions. The node that is
    /// most preferred is the one with the greatest sum of weights, i.e.
    /// for each node that meets all of the scheduling requirements (resource
    /// request, requiredDuringScheduling anti-affinity expressions, etc.),
    /// compute a sum by iterating through the elements of this field and subtracting
    /// "weight" from the sum if the node has pods which matches the corresponding podAffinityTerm; the
    /// node(s) with the highest sum are the most preferred.
    /// +optional
    /// +listType=atomic
    #[getter]
    fn preferred_during_scheduling_ignored_during_execution(
        &self,
    ) -> ::std::vec::Vec<PyWeightedPodAffinityTerm> {
        self.0
            .preferred_during_scheduling_ignored_during_execution
            .iter()
            .cloned()
            .map(PyWeightedPodAffinityTerm::from)
            .collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("required_during_scheduling_ignored_during_execution", false),
                ("preferred_during_scheduling_ignored_during_execution", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::PodAntiAffinity>
for PyPodAntiAffinity {
    fn from(value: super::k8s::io::api::core::v1::PodAntiAffinity) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyPodAntiAffinity>
for super::k8s::io::api::core::v1::PodAntiAffinity {
    fn from(value: PyPodAntiAffinity) -> Self {
        value.0
    }
}

/// PodCertificateProjection provides a private key and X.509 certificate in the
/// pod filesystem.
#[::pyo3::pyclass(
    name = "PodCertificateProjection",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyPodCertificateProjection(
    pub super::k8s::io::api::core::v1::PodCertificateProjection,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyPodCertificateProjection {
    #[new]
    #[pyo3(
        signature = (
            *,
            signer_name = None,
            key_type = None,
            max_expiration_seconds = None,
            credential_bundle_path = None,
            key_path = None,
            certificate_chain_path = None,
            user_annotations = None
        )
    )]
    fn new(
        signer_name: ::core::option::Option<::std::string::String>,
        key_type: ::core::option::Option<::std::string::String>,
        max_expiration_seconds: ::core::option::Option<i32>,
        credential_bundle_path: ::core::option::Option<::std::string::String>,
        key_path: ::core::option::Option<::std::string::String>,
        certificate_chain_path: ::core::option::Option<::std::string::String>,
        user_annotations: ::core::option::Option<
            ::std::collections::HashMap<::std::string::String, ::std::string::String>,
        >,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::PodCertificateProjection as ::core::default::Default>::default();
        {
            let value = signer_name;
            inner.signer_name = value;
        }
        {
            let value = key_type;
            inner.key_type = value;
        }
        {
            let value = max_expiration_seconds;
            inner.max_expiration_seconds = value;
        }
        {
            let value = credential_bundle_path;
            inner.credential_bundle_path = value;
        }
        {
            let value = key_path;
            inner.key_path = value;
        }
        {
            let value = certificate_chain_path;
            inner.certificate_chain_path = value;
        }
        if let ::core::option::Option::Some(value) = user_annotations {
            inner.user_annotations = value.into_iter().collect();
        }
        Self(inner)
    }

    /// Kubelet's generated CSRs will be addressed to this signer.
    ///
    /// +required
    #[getter]
    fn signer_name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.signer_name.clone()
    }

    /// The type of keypair Kubelet will generate for the pod.
    ///
    /// Valid values are "RSA3072", "RSA4096", "ECDSAP256", "ECDSAP384",
    /// "ECDSAP521", and "ED25519".
    ///
    /// +required
    #[getter]
    fn key_type(&self) -> ::core::option::Option<::std::string::String> {
        self.0.key_type.clone()
    }

    /// maxExpirationSeconds is the maximum lifetime permitted for the
    /// certificate.
    ///
    /// Kubelet copies this value verbatim into the PodCertificateRequests it
    /// generates for this projection.
    ///
    /// If omitted, kube-apiserver will set it to 86400(24 hours). kube-apiserver
    /// will reject values shorter than 3600 (1 hour).  The maximum allowable
    /// value is 7862400 (91 days).
    ///
    /// The signer implementation is then free to issue a certificate with any
    /// lifetime *shorter* than MaxExpirationSeconds, but no shorter than 3600
    /// seconds (1 hour).  This constraint is enforced by kube-apiserver.
    /// `kubernetes.io` signers will never issue certificates with a lifetime
    /// longer than 24 hours.
    ///
    /// +optional
    #[getter]
    fn max_expiration_seconds(&self) -> ::core::option::Option<i32> {
        self.0.max_expiration_seconds
    }

    /// Write the credential bundle at this path in the projected volume.
    ///
    /// The credential bundle is a single file that contains multiple PEM blocks.
    /// The first PEM block is a PRIVATE KEY block, containing a PKCS#8 private
    /// key.
    ///
    /// The remaining blocks are CERTIFICATE blocks, containing the issued
    /// certificate chain from the signer (leaf and any intermediates).
    ///
    /// Using credentialBundlePath lets your Pod's application code make a single
    /// atomic read that retrieves a consistent key and certificate chain.  If you
    /// project them to separate files, your application code will need to
    /// additionally check that the leaf certificate was issued to the key.
    ///
    /// +optional
    #[getter]
    fn credential_bundle_path(&self) -> ::core::option::Option<::std::string::String> {
        self.0.credential_bundle_path.clone()
    }

    /// Write the key at this path in the projected volume.
    ///
    /// Most applications should use credentialBundlePath.  When using keyPath
    /// and certificateChainPath, your application needs to check that the key
    /// and leaf certificate are consistent, because it is possible to read the
    /// files mid-rotation.
    ///
    /// +optional
    #[getter]
    fn key_path(&self) -> ::core::option::Option<::std::string::String> {
        self.0.key_path.clone()
    }

    /// Write the certificate chain at this path in the projected volume.
    ///
    /// Most applications should use credentialBundlePath.  When using keyPath
    /// and certificateChainPath, your application needs to check that the key
    /// and leaf certificate are consistent, because it is possible to read the
    /// files mid-rotation.
    ///
    /// +optional
    #[getter]
    fn certificate_chain_path(&self) -> ::core::option::Option<::std::string::String> {
        self.0.certificate_chain_path.clone()
    }

    /// userAnnotations allow pod authors to pass additional information to
    /// the signer implementation.  Kubernetes does not restrict or validate this
    /// metadata in any way.
    ///
    /// These values are copied verbatim into the `spec.unverifiedUserAnnotations` field of
    /// the PodCertificateRequest objects that Kubelet creates.
    ///
    /// Entries are subject to the same validation as object metadata annotations,
    /// with the addition that all keys must be domain-prefixed. No restrictions
    /// are placed on values, except an overall size limitation on the entire field.
    ///
    /// Signers should document the keys and values they support. Signers should
    /// deny requests that contain keys they do not recognize.
    #[getter]
    fn user_annotations(
        &self,
    ) -> ::std::collections::HashMap<::std::string::String, ::std::string::String> {
        self.0
            .user_annotations
            .iter()
            .map(|(k, v)| (
                ::core::clone::Clone::clone(k),
                ::core::clone::Clone::clone(v),
            ))
            .collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("signer_name", false),
                ("key_type", false),
                ("max_expiration_seconds", false),
                ("credential_bundle_path", false),
                ("key_path", false),
                ("certificate_chain_path", false),
                ("user_annotations", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::PodCertificateProjection>
for PyPodCertificateProjection {
    fn from(value: super::k8s::io::api::core::v1::PodCertificateProjection) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyPodCertificateProjection>
for super::k8s::io::api::core::v1::PodCertificateProjection {
    fn from(value: PyPodCertificateProjection) -> Self {
        value.0
    }
}

/// PodDNSConfig defines the DNS parameters of a pod in addition to
/// those generated from DNSPolicy.
#[::pyo3::pyclass(
    name = "PodDNSConfig",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyPodDNSConfig(pub super::k8s::io::api::core::v1::PodDNSConfig);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyPodDNSConfig {
    #[new]
    #[pyo3(signature = (*, nameservers = None, searches = None, options = None))]
    fn new(
        nameservers: ::core::option::Option<::std::vec::Vec<::std::string::String>>,
        searches: ::core::option::Option<::std::vec::Vec<::std::string::String>>,
        options: ::core::option::Option<::std::vec::Vec<PyPodDNSConfigOption>>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::PodDNSConfig as ::core::default::Default>::default();
        if let ::core::option::Option::Some(value) = nameservers {
            inner.nameservers = value;
        }
        if let ::core::option::Option::Some(value) = searches {
            inner.searches = value;
        }
        if let ::core::option::Option::Some(value) = options {
            inner.options = value.into_iter().map(::core::convert::Into::into).collect();
        }
        Self(inner)
    }

    /// A list of DNS name server IP addresses.
    /// This will be appended to the base nameservers generated from DNSPolicy.
    /// Duplicated nameservers will be removed.
    /// +optional
    /// +listType=atomic
    #[getter]
    fn nameservers(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.nameservers.clone()
    }

    /// A list of DNS search domains for host-name lookup.
    /// This will be appended to the base search paths generated from DNSPolicy.
    /// Duplicated search paths will be removed.
    /// +optional
    /// +listType=atomic
    #[getter]
    fn searches(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.searches.clone()
    }

    /// A list of DNS resolver options.
    /// This will be merged with the base options generated from DNSPolicy.
    /// Duplicated entries will be removed. Resolution options given in Options
    /// will override those that appear in the base DNSPolicy.
    /// +optional
    /// +listType=atomic
    #[getter]
    fn options(&self) -> ::std::vec::Vec<PyPodDNSConfigOption> {
        self.0.options.iter().cloned().map(PyPodDNSConfigOption::from).collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("nameservers", false), ("searches", false), ("options", false)],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::PodDNSConfig>
for PyPodDNSConfig {
    fn from(value: super::k8s::io::api::core::v1::PodDNSConfig) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyPodDNSConfig>
for super::k8s::io::api::core::v1::PodDNSConfig {
    fn from(value: PyPodDNSConfig) -> Self {
        value.0
    }
}

/// PodDNSConfigOption defines DNS resolver options of a pod.
#[::pyo3::pyclass(
    name = "PodDNSConfigOption",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyPodDNSConfigOption(pub super::k8s::io::api::core::v1::PodDNSConfigOption);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyPodDNSConfigOption {
    #[new]
    #[pyo3(signature = (*, name = None, value = None))]
    fn new(
        name: ::core::option::Option<::std::string::String>,
        value: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::PodDNSConfigOption as ::core::default::Default>::default();
        {
            let value = name;
            inner.name = value;
        }
        {
            inner.value = value;
        }
        Self(inner)
    }

    /// Name is this DNS resolver option's name.
    /// Required.
    #[getter]
    fn name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.name.clone()
    }

    /// Value is this DNS resolver option's value.
    /// +optional
    #[getter]
    fn value(&self) -> ::core::option::Option<::std::string::String> {
        self.0.value.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("name", false), ("value", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::PodDNSConfigOption>
for PyPodDNSConfigOption {
    fn from(value: super::k8s::io::api::core::v1::PodDNSConfigOption) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyPodDNSConfigOption>
for super::k8s::io::api::core::v1::PodDNSConfigOption {
    fn from(value: PyPodDNSConfigOption) -> Self {
        value.0
    }
}

/// PodOS defines the OS parameters of a pod.
#[::pyo3::pyclass(
    name = "PodOS",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyPodOS(pub super::k8s::io::api::core::v1::PodOS);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyPodOS {
    #[new]
    #[pyo3(signature = (*, name = None))]
    fn new(name: ::core::option::Option<::std::string::String>) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::PodOS as ::core::default::Default>::default();
        {
            let value = name;
            inner.name = value;
        }
        Self(inner)
    }

    /// Name is the name of the operating system. The currently supported values are linux and windows.
    /// Additional value may be defined in future and can be one of:
    /// https://github.com/opencontainers/runtime-spec/blob/master/config.md#platform-specific-configuration
    /// Clients should expect to handle additional values and treat unrecognized values in this field as os: null
    #[getter]
    fn name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.name.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("name", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::PodOS> for PyPodOS {
    fn from(value: super::k8s::io::api::core::v1::PodOS) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyPodOS> for super::k8s::io::api::core::v1::PodOS {
    fn from(value: PyPodOS) -> Self {
        value.0
    }
}

/// PodReadinessGate contains the reference to a pod condition
#[::pyo3::pyclass(
    name = "PodReadinessGate",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyPodReadinessGate(pub super::k8s::io::api::core::v1::PodReadinessGate);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyPodReadinessGate {
    #[new]
    #[pyo3(signature = (*, condition_type = None))]
    fn new(condition_type: ::core::option::Option<::std::string::String>) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::PodReadinessGate as ::core::default::Default>::default();
        {
            let value = condition_type;
            inner.condition_type = value;
        }
        Self(inner)
    }

    /// ConditionType refers to a condition in the pod's condition list with matching type.
    #[getter]
    fn condition_type(&self) -> ::core::option::Option<::std::string::String> {
        self.0.condition_type.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("condition_type", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::PodReadinessGate>
for PyPodReadinessGate {
    fn from(value: super::k8s::io::api::core::v1::PodReadinessGate) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyPodReadinessGate>
for super::k8s::io::api::core::v1::PodReadinessGate {
    fn from(value: PyPodReadinessGate) -> Self {
        value.0
    }
}

/// PodResourceClaim references exactly one ResourceClaim, either directly
/// or by naming a ResourceClaimTemplate which is then turned into a ResourceClaim
/// for the pod.
///
/// It adds a name to it that uniquely identifies the ResourceClaim inside the Pod.
/// Containers that need access to the ResourceClaim reference it with this name.
///
/// When the DRAWorkloadResourceClaims feature gate is enabled and this Pod
/// belongs to a PodGroup, a PodResourceClaim is matched to a
/// PodGroupResourceClaim if all of their fields are equal (Name,
/// ResourceClaimName, and ResourceClaimTemplateName). A matched claim references
/// a single ResourceClaim shared across all Pods in the PodGroup, reserved for
/// the PodGroup in ResourceClaimStatus.ReservedFor rather than for individual
/// Pods.
#[::pyo3::pyclass(
    name = "PodResourceClaim",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyPodResourceClaim(pub super::k8s::io::api::core::v1::PodResourceClaim);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyPodResourceClaim {
    #[new]
    #[pyo3(
        signature = (
            *,
            name = None,
            resource_claim_name = None,
            resource_claim_template_name = None
        )
    )]
    fn new(
        name: ::core::option::Option<::std::string::String>,
        resource_claim_name: ::core::option::Option<::std::string::String>,
        resource_claim_template_name: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::PodResourceClaim as ::core::default::Default>::default();
        {
            let value = name;
            inner.name = value;
        }
        {
            let value = resource_claim_name;
            inner.resource_claim_name = value;
        }
        {
            let value = resource_claim_template_name;
            inner.resource_claim_template_name = value;
        }
        Self(inner)
    }

    /// Name uniquely identifies this resource claim inside the pod.
    /// This must be a DNS_LABEL.
    #[getter]
    fn name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.name.clone()
    }

    /// ResourceClaimName is the name of a ResourceClaim object in the same
    /// namespace as this pod.
    ///
    /// Exactly one of ResourceClaimName and ResourceClaimTemplateName must
    /// be set.
    #[getter]
    fn resource_claim_name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.resource_claim_name.clone()
    }

    /// ResourceClaimTemplateName is the name of a ResourceClaimTemplate
    /// object in the same namespace as this pod.
    ///
    /// The template will be used to create a new ResourceClaim, which will
    /// be bound to this pod. When this pod is deleted, the ResourceClaim
    /// will also be deleted. The pod name and resource name, along with a
    /// generated component, will be used to form a unique name for the
    /// ResourceClaim, which will be recorded in pod.status.resourceClaimStatuses.
    ///
    /// When the DRAWorkloadResourceClaims feature gate is enabled and the pod
    /// belongs to a PodGroup that defines a PodGroupResourceClaim with the same
    /// Name and ResourceClaimTemplateName, this PodResourceClaim resolves to the
    /// ResourceClaim generated for the PodGroup. All pods in the group that
    /// define an equivalent PodResourceClaim matching the
    /// PodGroupResourceClaim's Name and ResourceClaimTemplateName share the same
    /// generated ResourceClaim. ResourceClaims generated for a PodGroup are
    /// owned by the PodGroup and their lifecycles are tied to the PodGroup
    /// instead of any individual pod.
    ///
    /// This field is immutable and no changes will be made to the
    /// corresponding ResourceClaim by the control plane after creating the
    /// ResourceClaim.
    ///
    /// Exactly one of ResourceClaimName and ResourceClaimTemplateName must
    /// be set.
    #[getter]
    fn resource_claim_template_name(
        &self,
    ) -> ::core::option::Option<::std::string::String> {
        self.0.resource_claim_template_name.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("name", false),
                ("resource_claim_name", false),
                ("resource_claim_template_name", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::PodResourceClaim>
for PyPodResourceClaim {
    fn from(value: super::k8s::io::api::core::v1::PodResourceClaim) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyPodResourceClaim>
for super::k8s::io::api::core::v1::PodResourceClaim {
    fn from(value: PyPodResourceClaim) -> Self {
        value.0
    }
}

/// PodSchedulingGate is associated to a Pod to guard its scheduling.
#[::pyo3::pyclass(
    name = "PodSchedulingGate",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyPodSchedulingGate(pub super::k8s::io::api::core::v1::PodSchedulingGate);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyPodSchedulingGate {
    #[new]
    #[pyo3(signature = (*, name = None))]
    fn new(name: ::core::option::Option<::std::string::String>) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::PodSchedulingGate as ::core::default::Default>::default();
        {
            let value = name;
            inner.name = value;
        }
        Self(inner)
    }

    /// Name of the scheduling gate.
    /// Each scheduling gate must have a unique name field.
    #[getter]
    fn name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.name.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("name", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::PodSchedulingGate>
for PyPodSchedulingGate {
    fn from(value: super::k8s::io::api::core::v1::PodSchedulingGate) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyPodSchedulingGate>
for super::k8s::io::api::core::v1::PodSchedulingGate {
    fn from(value: PyPodSchedulingGate) -> Self {
        value.0
    }
}

/// PodSchedulingGroup identifies the runtime scheduling group instance that a Pod belongs to.
/// The scheduler uses this information to apply workload-aware scheduling semantics.
/// Exactly one field must be specified.
/// +union
#[::pyo3::pyclass(
    name = "PodSchedulingGroup",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyPodSchedulingGroup(pub super::k8s::io::api::core::v1::PodSchedulingGroup);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyPodSchedulingGroup {
    #[new]
    #[pyo3(signature = (*, pod_group_name = None))]
    fn new(pod_group_name: ::core::option::Option<::std::string::String>) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::PodSchedulingGroup as ::core::default::Default>::default();
        {
            let value = pod_group_name;
            inner.pod_group_name = value;
        }
        Self(inner)
    }

    /// PodGroupName specifies the name of the standalone PodGroup object
    /// that represents the runtime instance of this group.
    /// Must be a DNS subdomain.
    ///
    /// +optional
    /// +oneOf=GroupSelection
    #[getter]
    fn pod_group_name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.pod_group_name.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("pod_group_name", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::PodSchedulingGroup>
for PyPodSchedulingGroup {
    fn from(value: super::k8s::io::api::core::v1::PodSchedulingGroup) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyPodSchedulingGroup>
for super::k8s::io::api::core::v1::PodSchedulingGroup {
    fn from(value: PyPodSchedulingGroup) -> Self {
        value.0
    }
}

/// PodSecurityContext holds pod-level security attributes and common container settings.
/// Some fields are also present in container.securityContext.  Field values of
/// container.securityContext take precedence over field values of PodSecurityContext.
#[::pyo3::pyclass(
    name = "PodSecurityContext",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyPodSecurityContext(pub super::k8s::io::api::core::v1::PodSecurityContext);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyPodSecurityContext {
    #[new]
    #[pyo3(
        signature = (
            *,
            se_linux_options = None,
            windows_options = None,
            run_as_user = None,
            run_as_group = None,
            run_as_non_root = None,
            supplemental_groups = None,
            supplemental_groups_policy = None,
            fs_group = None,
            sysctls = None,
            fs_group_change_policy = None,
            seccomp_profile = None,
            app_armor_profile = None,
            se_linux_change_policy = None
        )
    )]
    fn new(
        se_linux_options: ::core::option::Option<PySELinuxOptions>,
        windows_options: ::core::option::Option<PyWindowsSecurityContextOptions>,
        run_as_user: ::core::option::Option<i64>,
        run_as_group: ::core::option::Option<i64>,
        run_as_non_root: ::core::option::Option<bool>,
        supplemental_groups: ::core::option::Option<::std::vec::Vec<i64>>,
        supplemental_groups_policy: ::core::option::Option<::std::string::String>,
        fs_group: ::core::option::Option<i64>,
        sysctls: ::core::option::Option<::std::vec::Vec<PySysctl>>,
        fs_group_change_policy: ::core::option::Option<::std::string::String>,
        seccomp_profile: ::core::option::Option<PySeccompProfile>,
        app_armor_profile: ::core::option::Option<PyAppArmorProfile>,
        se_linux_change_policy: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::PodSecurityContext as ::core::default::Default>::default();
        {
            let value = se_linux_options;
            inner.se_linux_options = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = windows_options;
            inner.windows_options = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = run_as_user;
            inner.run_as_user = value;
        }
        {
            let value = run_as_group;
            inner.run_as_group = value;
        }
        {
            let value = run_as_non_root;
            inner.run_as_non_root = value;
        }
        if let ::core::option::Option::Some(value) = supplemental_groups {
            inner.supplemental_groups = value;
        }
        {
            let value = supplemental_groups_policy;
            inner.supplemental_groups_policy = value;
        }
        {
            let value = fs_group;
            inner.fs_group = value;
        }
        if let ::core::option::Option::Some(value) = sysctls {
            inner.sysctls = value.into_iter().map(::core::convert::Into::into).collect();
        }
        {
            let value = fs_group_change_policy;
            inner.fs_group_change_policy = value;
        }
        {
            let value = seccomp_profile;
            inner.seccomp_profile = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = app_armor_profile;
            inner.app_armor_profile = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = se_linux_change_policy;
            inner.se_linux_change_policy = value;
        }
        Self(inner)
    }

    /// The SELinux context to be applied to all containers.
    /// If unspecified, the container runtime will allocate a random SELinux context for each
    /// container.  May also be set in SecurityContext.  If set in
    /// both SecurityContext and PodSecurityContext, the value specified in SecurityContext
    /// takes precedence for that container.
    /// Note that this field cannot be set when spec.os.name is windows.
    /// +optional
    #[getter]
    fn se_linux_options(&self) -> ::core::option::Option<PySELinuxOptions> {
        self.0.se_linux_options.clone().into_option().map(PySELinuxOptions::from)
    }

    /// The Windows specific settings applied to all containers.
    /// If unspecified, the options within a container's SecurityContext will be used.
    /// If set in both SecurityContext and PodSecurityContext, the value specified in SecurityContext takes precedence.
    /// Note that this field cannot be set when spec.os.name is linux.
    /// +optional
    #[getter]
    fn windows_options(
        &self,
    ) -> ::core::option::Option<PyWindowsSecurityContextOptions> {
        self.0
            .windows_options
            .clone()
            .into_option()
            .map(PyWindowsSecurityContextOptions::from)
    }

    /// The UID to run the entrypoint of the container process.
    /// Defaults to user specified in image metadata if unspecified.
    /// May also be set in SecurityContext.  If set in both SecurityContext and
    /// PodSecurityContext, the value specified in SecurityContext takes precedence
    /// for that container.
    /// Note that this field cannot be set when spec.os.name is windows.
    /// +optional
    #[getter]
    fn run_as_user(&self) -> ::core::option::Option<i64> {
        self.0.run_as_user
    }

    /// The GID to run the entrypoint of the container process.
    /// Uses runtime default if unset.
    /// May also be set in SecurityContext.  If set in both SecurityContext and
    /// PodSecurityContext, the value specified in SecurityContext takes precedence
    /// for that container.
    /// Note that this field cannot be set when spec.os.name is windows.
    /// +optional
    #[getter]
    fn run_as_group(&self) -> ::core::option::Option<i64> {
        self.0.run_as_group
    }

    /// Indicates that the container must run as a non-root user.
    /// If true, the Kubelet will validate the image at runtime to ensure that it
    /// does not run as UID 0 (root) and fail to start the container if it does.
    /// If unset or false, no such validation will be performed.
    /// May also be set in SecurityContext.  If set in both SecurityContext and
    /// PodSecurityContext, the value specified in SecurityContext takes precedence.
    /// +optional
    #[getter]
    fn run_as_non_root(&self) -> ::core::option::Option<bool> {
        self.0.run_as_non_root
    }

    /// A list of groups applied to the first process run in each container, in
    /// addition to the container's primary GID and fsGroup (if specified).  If
    /// the SupplementalGroupsPolicy feature is enabled, the
    /// supplementalGroupsPolicy field determines whether these are in addition
    /// to or instead of any group memberships defined in the container image.
    /// If unspecified, no additional groups are added, though group memberships
    /// defined in the container image may still be used, depending on the
    /// supplementalGroupsPolicy field.
    /// Note that this field cannot be set when spec.os.name is windows.
    /// +optional
    /// +listType=atomic
    #[getter]
    fn supplemental_groups(&self) -> ::std::vec::Vec<i64> {
        self.0.supplemental_groups.clone()
    }

    /// Defines how supplemental groups of the first container processes are calculated.
    /// Valid values are "Merge" and "Strict". If not specified, "Merge" is used.
    /// (Alpha) Using the field requires the SupplementalGroupsPolicy feature gate to be enabled
    /// and the container runtime must implement support for this feature.
    /// Note that this field cannot be set when spec.os.name is windows.
    /// TODO: update the default value to "Merge" when spec.os.name is not windows in v1.34
    /// +featureGate=SupplementalGroupsPolicy
    /// +optional
    #[getter]
    fn supplemental_groups_policy(
        &self,
    ) -> ::core::option::Option<::std::string::String> {
        self.0.supplemental_groups_policy.clone()
    }

    /// A special supplemental group that applies to all containers in a pod.
    /// Some volume types allow the Kubelet to change the ownership of that volume
    /// to be owned by the pod:
    ///
    /// 1. The owning GID will be the FSGroup
    /// 2. The setgid bit is set (new files created in the volume will be owned by FSGroup)
    /// 3. The permission bits are OR'd with rw-rw----
    ///
    /// If unset, the Kubelet will not modify the ownership and permissions of any volume.
    /// Note that this field cannot be set when spec.os.name is windows.
    /// +optional
    #[getter]
    fn fs_group(&self) -> ::core::option::Option<i64> {
        self.0.fs_group
    }

    /// Sysctls hold a list of namespaced sysctls used for the pod. Pods with unsupported
    /// sysctls (by the container runtime) might fail to launch.
    /// Note that this field cannot be set when spec.os.name is windows.
    /// +optional
    /// +listType=atomic
    #[getter]
    fn sysctls(&self) -> ::std::vec::Vec<PySysctl> {
        self.0.sysctls.iter().cloned().map(PySysctl::from).collect()
    }

    /// fsGroupChangePolicy defines behavior of changing ownership and permission of the volume
    /// before being exposed inside Pod. This field will only apply to
    /// volume types which support fsGroup based ownership(and permissions).
    /// It will have no effect on ephemeral volume types such as: secret, configmaps
    /// and emptydir.
    /// Valid values are "OnRootMismatch" and "Always". If not specified, "Always" is used.
    /// Note that this field cannot be set when spec.os.name is windows.
    /// +optional
    #[getter]
    fn fs_group_change_policy(&self) -> ::core::option::Option<::std::string::String> {
        self.0.fs_group_change_policy.clone()
    }

    /// The seccomp options to use by the containers in this pod.
    /// Note that this field cannot be set when spec.os.name is windows.
    /// +optional
    #[getter]
    fn seccomp_profile(&self) -> ::core::option::Option<PySeccompProfile> {
        self.0.seccomp_profile.clone().into_option().map(PySeccompProfile::from)
    }

    /// appArmorProfile is the AppArmor options to use by the containers in this pod.
    /// Note that this field cannot be set when spec.os.name is windows.
    /// +optional
    #[getter]
    fn app_armor_profile(&self) -> ::core::option::Option<PyAppArmorProfile> {
        self.0.app_armor_profile.clone().into_option().map(PyAppArmorProfile::from)
    }

    /// seLinuxChangePolicy defines how the container's SELinux label is applied to all volumes used by the Pod.
    /// It has no effect on nodes that do not support SELinux or to volumes does not support SELinux.
    /// Valid values are "MountOption" and "Recursive".
    ///
    /// "Recursive" means relabeling of all files on all Pod volumes by the container runtime.
    /// This may be slow for large volumes, but allows mixing privileged and unprivileged Pods sharing the same volume on the same node.
    ///
    /// "MountOption" mounts all eligible Pod volumes with `-o context` mount option.
    /// This requires all Pods that share the same volume to use the same SELinux label.
    /// It is not possible to share the same volume among privileged and unprivileged Pods.
    /// Eligible volumes are in-tree FibreChannel and iSCSI volumes, and all CSI volumes
    /// whose CSI driver announces SELinux support by setting spec.seLinuxMount: true in their
    /// CSIDriver instance. Other volumes are always re-labelled recursively.
    /// "MountOption" value is allowed only when SELinuxMount feature gate is enabled.
    ///
    /// If not specified and SELinuxMount feature gate is enabled, "MountOption" is used.
    /// If not specified and SELinuxMount feature gate is disabled, "MountOption" is used for ReadWriteOncePod volumes
    /// and "Recursive" for all other volumes.
    ///
    /// This field affects only Pods that have SELinux label set, either in PodSecurityContext or in SecurityContext of all containers.
    ///
    /// All Pods that use the same volume should use the same seLinuxChangePolicy, otherwise some pods can get stuck in ContainerCreating state.
    /// Note that this field cannot be set when spec.os.name is windows.
    /// +featureGate=SELinuxChangePolicy
    /// +optional
    #[getter]
    fn se_linux_change_policy(&self) -> ::core::option::Option<::std::string::String> {
        self.0.se_linux_change_policy.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("se_linux_options", false),
                ("windows_options", false),
                ("run_as_user", false),
                ("run_as_group", false),
                ("run_as_non_root", false),
                ("supplemental_groups", false),
                ("supplemental_groups_policy", false),
                ("fs_group", false),
                ("sysctls", false),
                ("fs_group_change_policy", false),
                ("seccomp_profile", false),
                ("app_armor_profile", false),
                ("se_linux_change_policy", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::PodSecurityContext>
for PyPodSecurityContext {
    fn from(value: super::k8s::io::api::core::v1::PodSecurityContext) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyPodSecurityContext>
for super::k8s::io::api::core::v1::PodSecurityContext {
    fn from(value: PyPodSecurityContext) -> Self {
        value.0
    }
}

/// PodSpec is a description of a pod.
#[::pyo3::pyclass(
    name = "PodSpec",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyPodSpec(pub super::k8s::io::api::core::v1::PodSpec);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyPodSpec {
    #[new]
    #[pyo3(
        signature = (
            *,
            volumes = None,
            init_containers = None,
            containers = None,
            ephemeral_containers = None,
            restart_policy = None,
            termination_grace_period_seconds = None,
            active_deadline_seconds = None,
            dns_policy = None,
            node_selector = None,
            service_account_name = None,
            service_account = None,
            automount_service_account_token = None,
            node_name = None,
            host_network = None,
            host_pid = None,
            host_ipc = None,
            share_process_namespace = None,
            security_context = None,
            image_pull_secrets = None,
            hostname = None,
            subdomain = None,
            affinity = None,
            scheduler_name = None,
            tolerations = None,
            host_aliases = None,
            priority_class_name = None,
            priority = None,
            dns_config = None,
            readiness_gates = None,
            runtime_class_name = None,
            enable_service_links = None,
            preemption_policy = None,
            overhead = None,
            topology_spread_constraints = None,
            set_hostname_as_fqdn = None,
            os = None,
            host_users = None,
            scheduling_gates = None,
            resource_claims = None,
            resources = None,
            hostname_override = None,
            scheduling_group = None
        )
    )]
    fn new(
        volumes: ::core::option::Option<::std::vec::Vec<PyVolume>>,
        init_containers: ::core::option::Option<::std::vec::Vec<PyContainer>>,
        containers: ::core::option::Option<::std::vec::Vec<PyContainer>>,
        ephemeral_containers: ::core::option::Option<
            ::std::vec::Vec<PyEphemeralContainer>,
        >,
        restart_policy: ::core::option::Option<::std::string::String>,
        termination_grace_period_seconds: ::core::option::Option<i64>,
        active_deadline_seconds: ::core::option::Option<i64>,
        dns_policy: ::core::option::Option<::std::string::String>,
        node_selector: ::core::option::Option<
            ::std::collections::HashMap<::std::string::String, ::std::string::String>,
        >,
        service_account_name: ::core::option::Option<::std::string::String>,
        service_account: ::core::option::Option<::std::string::String>,
        automount_service_account_token: ::core::option::Option<bool>,
        node_name: ::core::option::Option<::std::string::String>,
        host_network: ::core::option::Option<bool>,
        host_pid: ::core::option::Option<bool>,
        host_ipc: ::core::option::Option<bool>,
        share_process_namespace: ::core::option::Option<bool>,
        security_context: ::core::option::Option<PyPodSecurityContext>,
        image_pull_secrets: ::core::option::Option<
            ::std::vec::Vec<PyLocalObjectReference>,
        >,
        hostname: ::core::option::Option<::std::string::String>,
        subdomain: ::core::option::Option<::std::string::String>,
        affinity: ::core::option::Option<PyAffinity>,
        scheduler_name: ::core::option::Option<::std::string::String>,
        tolerations: ::core::option::Option<::std::vec::Vec<PyToleration>>,
        host_aliases: ::core::option::Option<::std::vec::Vec<PyHostAlias>>,
        priority_class_name: ::core::option::Option<::std::string::String>,
        priority: ::core::option::Option<i32>,
        dns_config: ::core::option::Option<PyPodDNSConfig>,
        readiness_gates: ::core::option::Option<::std::vec::Vec<PyPodReadinessGate>>,
        runtime_class_name: ::core::option::Option<::std::string::String>,
        enable_service_links: ::core::option::Option<bool>,
        preemption_policy: ::core::option::Option<::std::string::String>,
        overhead: ::core::option::Option<
            ::std::collections::HashMap<::std::string::String, PyQuantity>,
        >,
        topology_spread_constraints: ::core::option::Option<
            ::std::vec::Vec<PyTopologySpreadConstraint>,
        >,
        set_hostname_as_fqdn: ::core::option::Option<bool>,
        os: ::core::option::Option<PyPodOS>,
        host_users: ::core::option::Option<bool>,
        scheduling_gates: ::core::option::Option<::std::vec::Vec<PyPodSchedulingGate>>,
        resource_claims: ::core::option::Option<::std::vec::Vec<PyPodResourceClaim>>,
        resources: ::core::option::Option<PyResourceRequirements>,
        hostname_override: ::core::option::Option<::std::string::String>,
        scheduling_group: ::core::option::Option<PyPodSchedulingGroup>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::PodSpec as ::core::default::Default>::default();
        if let ::core::option::Option::Some(value) = volumes {
            inner.volumes = value.into_iter().map(::core::convert::Into::into).collect();
        }
        if let ::core::option::Option::Some(value) = init_containers {
            inner.init_containers = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        if let ::core::option::Option::Some(value) = containers {
            inner.containers = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        if let ::core::option::Option::Some(value) = ephemeral_containers {
            inner.ephemeral_containers = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        {
            let value = restart_policy;
            inner.restart_policy = value;
        }
        {
            let value = termination_grace_period_seconds;
            inner.termination_grace_period_seconds = value;
        }
        {
            let value = active_deadline_seconds;
            inner.active_deadline_seconds = value;
        }
        {
            let value = dns_policy;
            inner.dns_policy = value;
        }
        if let ::core::option::Option::Some(value) = node_selector {
            inner.node_selector = value.into_iter().collect();
        }
        {
            let value = service_account_name;
            inner.service_account_name = value;
        }
        {
            let value = service_account;
            inner.service_account = value;
        }
        {
            let value = automount_service_account_token;
            inner.automount_service_account_token = value;
        }
        {
            let value = node_name;
            inner.node_name = value;
        }
        {
            let value = host_network;
            inner.host_network = value;
        }
        {
            let value = host_pid;
            inner.host_pid = value;
        }
        {
            let value = host_ipc;
            inner.host_ipc = value;
        }
        {
            let value = share_process_namespace;
            inner.share_process_namespace = value;
        }
        {
            let value = security_context;
            inner.security_context = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        if let ::core::option::Option::Some(value) = image_pull_secrets {
            inner.image_pull_secrets = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        {
            let value = hostname;
            inner.hostname = value;
        }
        {
            let value = subdomain;
            inner.subdomain = value;
        }
        {
            let value = affinity;
            inner.affinity = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = scheduler_name;
            inner.scheduler_name = value;
        }
        if let ::core::option::Option::Some(value) = tolerations {
            inner.tolerations = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        if let ::core::option::Option::Some(value) = host_aliases {
            inner.host_aliases = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        {
            let value = priority_class_name;
            inner.priority_class_name = value;
        }
        {
            let value = priority;
            inner.priority = value;
        }
        {
            let value = dns_config;
            inner.dns_config = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        if let ::core::option::Option::Some(value) = readiness_gates {
            inner.readiness_gates = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        {
            let value = runtime_class_name;
            inner.runtime_class_name = value;
        }
        {
            let value = enable_service_links;
            inner.enable_service_links = value;
        }
        {
            let value = preemption_policy;
            inner.preemption_policy = value;
        }
        if let ::core::option::Option::Some(value) = overhead {
            inner.overhead = value
                .into_iter()
                .map(|(k, v)| (k, ::core::convert::Into::into(v)))
                .collect();
        }
        if let ::core::option::Option::Some(value) = topology_spread_constraints {
            inner.topology_spread_constraints = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        {
            let value = set_hostname_as_fqdn;
            inner.set_hostname_as_fqdn = value;
        }
        {
            let value = os;
            inner.os = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = host_users;
            inner.host_users = value;
        }
        if let ::core::option::Option::Some(value) = scheduling_gates {
            inner.scheduling_gates = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        if let ::core::option::Option::Some(value) = resource_claims {
            inner.resource_claims = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        {
            let value = resources;
            inner.resources = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = hostname_override;
            inner.hostname_override = value;
        }
        {
            let value = scheduling_group;
            inner.scheduling_group = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        Self(inner)
    }

    /// List of volumes that can be mounted by containers belonging to the pod.
    /// More info: https://kubernetes.io/docs/concepts/storage/volumes
    /// +optional
    /// +patchMergeKey=name
    /// +patchStrategy=merge,retainKeys
    /// +listType=map
    /// +listMapKey=name
    #[getter]
    fn volumes(&self) -> ::std::vec::Vec<PyVolume> {
        self.0.volumes.iter().cloned().map(PyVolume::from).collect()
    }

    /// List of initialization containers belonging to the pod.
    /// Init containers are executed in order prior to containers being started. If any
    /// init container fails, the pod is considered to have failed and is handled according
    /// to its restartPolicy. The name for an init container or normal container must be
    /// unique among all containers.
    /// Init containers may not have Lifecycle actions, Readiness probes, Liveness probes, or Startup probes.
    /// The resourceRequirements of an init container are taken into account during scheduling
    /// by finding the highest request/limit for each resource type, and then using the max of
    /// that value or the sum of the normal containers. Limits are applied to init containers
    /// in a similar fashion.
    /// Init containers cannot currently be added or removed.
    /// Cannot be updated.
    /// More info: https://kubernetes.io/docs/concepts/workloads/pods/init-containers/
    /// +patchMergeKey=name
    /// +patchStrategy=merge
    /// +listType=map
    /// +listMapKey=name
    #[getter]
    fn init_containers(&self) -> ::std::vec::Vec<PyContainer> {
        self.0.init_containers.iter().cloned().map(PyContainer::from).collect()
    }

    /// List of containers belonging to the pod.
    /// Containers cannot currently be added or removed.
    /// There must be at least one container in a Pod.
    /// Cannot be updated.
    /// +patchMergeKey=name
    /// +patchStrategy=merge
    /// +listType=map
    /// +listMapKey=name
    #[getter]
    fn containers(&self) -> ::std::vec::Vec<PyContainer> {
        self.0.containers.iter().cloned().map(PyContainer::from).collect()
    }

    /// List of ephemeral containers run in this pod. Ephemeral containers may be run in an existing
    /// pod to perform user-initiated actions such as debugging. This list cannot be specified when
    /// creating a pod, and it cannot be modified by updating the pod spec. In order to add an
    /// ephemeral container to an existing pod, use the pod's ephemeralcontainers subresource.
    /// +optional
    /// +patchMergeKey=name
    /// +patchStrategy=merge
    /// +listType=map
    /// +listMapKey=name
    #[getter]
    fn ephemeral_containers(&self) -> ::std::vec::Vec<PyEphemeralContainer> {
        self.0
            .ephemeral_containers
            .iter()
            .cloned()
            .map(PyEphemeralContainer::from)
            .collect()
    }

    /// Restart policy for all containers within the pod.
    /// One of Always, OnFailure, Never. In some contexts, only a subset of those values may be permitted.
    /// Default to Always.
    /// More info: https://kubernetes.io/docs/concepts/workloads/pods/pod-lifecycle/#restart-policy
    /// +optional
    #[getter]
    fn restart_policy(&self) -> ::core::option::Option<::std::string::String> {
        self.0.restart_policy.clone()
    }

    /// Optional duration in seconds the pod needs to terminate gracefully. May be decreased in delete request.
    /// Value must be non-negative integer. The value zero indicates stop immediately via
    /// the kill signal (no opportunity to shut down).
    /// If this value is nil, the default grace period will be used instead.
    /// The grace period is the duration in seconds after the processes running in the pod are sent
    /// a termination signal and the time when the processes are forcibly halted with a kill signal.
    /// Set this value longer than the expected cleanup time for your process.
    /// Defaults to 30 seconds.
    /// +optional
    #[getter]
    fn termination_grace_period_seconds(&self) -> ::core::option::Option<i64> {
        self.0.termination_grace_period_seconds
    }

    /// Optional duration in seconds the pod may be active on the node relative to
    /// StartTime before the system will actively try to mark it failed and kill associated containers.
    /// Value must be a positive integer.
    /// +optional
    #[getter]
    fn active_deadline_seconds(&self) -> ::core::option::Option<i64> {
        self.0.active_deadline_seconds
    }

    /// Set DNS policy for the pod.
    /// Defaults to "ClusterFirst".
    /// Valid values are 'ClusterFirstWithHostNet', 'ClusterFirst', 'Default' or 'None'.
    /// DNS parameters given in DNSConfig will be merged with the policy selected with DNSPolicy.
    /// To have DNS options set along with hostNetwork, you have to specify DNS policy
    /// explicitly to 'ClusterFirstWithHostNet'.
    /// +optional
    #[getter]
    fn dns_policy(&self) -> ::core::option::Option<::std::string::String> {
        self.0.dns_policy.clone()
    }

    /// NodeSelector is a selector which must be true for the pod to fit on a node.
    /// Selector which must match a node's labels for the pod to be scheduled on that node.
    /// More info: https://kubernetes.io/docs/concepts/configuration/assign-pod-node/
    /// +optional
    /// +mapType=atomic
    #[getter]
    fn node_selector(
        &self,
    ) -> ::std::collections::HashMap<::std::string::String, ::std::string::String> {
        self.0
            .node_selector
            .iter()
            .map(|(k, v)| (
                ::core::clone::Clone::clone(k),
                ::core::clone::Clone::clone(v),
            ))
            .collect()
    }

    /// ServiceAccountName is the name of the ServiceAccount to use to run this pod.
    /// More info: https://kubernetes.io/docs/tasks/configure-pod-container/configure-service-account/
    /// +optional
    #[getter]
    fn service_account_name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.service_account_name.clone()
    }

    /// DeprecatedServiceAccount is a deprecated alias for ServiceAccountName.
    /// Deprecated: Use serviceAccountName instead.
    /// +k8s:conversion-gen=false
    /// +optional
    #[getter]
    fn service_account(&self) -> ::core::option::Option<::std::string::String> {
        self.0.service_account.clone()
    }

    /// AutomountServiceAccountToken indicates whether a service account token should be automatically mounted.
    /// +optional
    #[getter]
    fn automount_service_account_token(&self) -> ::core::option::Option<bool> {
        self.0.automount_service_account_token
    }

    /// NodeName indicates in which node this pod is scheduled.
    /// If empty, this pod is a candidate for scheduling by the scheduler defined in schedulerName.
    /// Once this field is set, the kubelet for this node becomes responsible for the lifecycle of this pod.
    /// This field should not be used to express a desire for the pod to be scheduled on a specific node.
    /// https://kubernetes.io/docs/concepts/scheduling-eviction/assign-pod-node/#nodename
    /// +optional
    #[getter]
    fn node_name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.node_name.clone()
    }

    /// Host networking requested for this pod. Use the host's network namespace.
    /// When using HostNetwork you should specify ports so the scheduler is aware.
    /// When `hostNetwork` is true, specified `hostPort` fields in port definitions must match `containerPort`,
    /// and unspecified `hostPort` fields in port definitions are defaulted to match `containerPort`.
    /// Default to false.
    /// +k8s:conversion-gen=false
    /// +optional
    #[getter]
    fn host_network(&self) -> ::core::option::Option<bool> {
        self.0.host_network
    }

    /// Use the host's pid namespace.
    /// Optional: Default to false.
    /// +k8s:conversion-gen=false
    /// +optional
    #[getter]
    fn host_pid(&self) -> ::core::option::Option<bool> {
        self.0.host_pid
    }

    /// Use the host's ipc namespace.
    /// Optional: Default to false.
    /// +k8s:conversion-gen=false
    /// +optional
    #[getter]
    fn host_ipc(&self) -> ::core::option::Option<bool> {
        self.0.host_ipc
    }

    /// Share a single process namespace between all of the containers in a pod.
    /// When this is set containers will be able to view and signal processes from other containers
    /// in the same pod, and the first process in each container will not be assigned PID 1.
    /// HostPID and ShareProcessNamespace cannot both be set.
    /// Optional: Default to false.
    /// +k8s:conversion-gen=false
    /// +optional
    #[getter]
    fn share_process_namespace(&self) -> ::core::option::Option<bool> {
        self.0.share_process_namespace
    }

    /// SecurityContext holds pod-level security attributes and common container settings.
    /// Optional: Defaults to empty.  See type description for default values of each field.
    /// +optional
    #[getter]
    fn security_context(&self) -> ::core::option::Option<PyPodSecurityContext> {
        self.0.security_context.clone().into_option().map(PyPodSecurityContext::from)
    }

    /// ImagePullSecrets is an optional list of references to secrets in the same namespace to use for pulling any of the images used by this PodSpec.
    /// If specified, these secrets will be passed to individual puller implementations for them to use.
    /// More info: https://kubernetes.io/docs/concepts/containers/images#specifying-imagepullsecrets-on-a-pod
    /// +optional
    /// +patchMergeKey=name
    /// +patchStrategy=merge
    /// +listType=map
    /// +listMapKey=name
    #[getter]
    fn image_pull_secrets(&self) -> ::std::vec::Vec<PyLocalObjectReference> {
        self.0
            .image_pull_secrets
            .iter()
            .cloned()
            .map(PyLocalObjectReference::from)
            .collect()
    }

    /// Specifies the hostname of the Pod
    /// If not specified, the pod's hostname will be set to a system-defined value.
    /// +optional
    #[getter]
    fn hostname(&self) -> ::core::option::Option<::std::string::String> {
        self.0.hostname.clone()
    }

    /// If specified, the fully qualified Pod hostname will be "<hostname>.<subdomain>.<pod namespace>.svc.<cluster domain>".
    /// If not specified, the pod will not have a domainname at all.
    /// +optional
    #[getter]
    fn subdomain(&self) -> ::core::option::Option<::std::string::String> {
        self.0.subdomain.clone()
    }

    /// If specified, the pod's scheduling constraints
    /// +optional
    #[getter]
    fn affinity(&self) -> ::core::option::Option<PyAffinity> {
        self.0.affinity.clone().into_option().map(PyAffinity::from)
    }

    /// If specified, the pod will be dispatched by specified scheduler.
    /// If not specified, the pod will be dispatched by default scheduler.
    /// +optional
    #[getter]
    fn scheduler_name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.scheduler_name.clone()
    }

    /// If specified, the pod's tolerations.
    /// +optional
    /// +listType=atomic
    #[getter]
    fn tolerations(&self) -> ::std::vec::Vec<PyToleration> {
        self.0.tolerations.iter().cloned().map(PyToleration::from).collect()
    }

    /// HostAliases is an optional list of hosts and IPs that will be injected into the pod's hosts
    /// file if specified.
    /// +optional
    /// +patchMergeKey=ip
    /// +patchStrategy=merge
    /// +listType=map
    /// +listMapKey=ip
    #[getter]
    fn host_aliases(&self) -> ::std::vec::Vec<PyHostAlias> {
        self.0.host_aliases.iter().cloned().map(PyHostAlias::from).collect()
    }

    /// If specified, indicates the pod's priority. "system-node-critical" and
    /// "system-cluster-critical" are two special keywords which indicate the
    /// highest priorities with the former being the highest priority. Any other
    /// name must be defined by creating a PriorityClass object with that name.
    /// If not specified, the pod priority will be default or zero if there is no
    /// default.
    /// +optional
    #[getter]
    fn priority_class_name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.priority_class_name.clone()
    }

    /// The priority value. Various system components use this field to find the
    /// priority of the pod. When Priority Admission Controller is enabled, it
    /// prevents users from setting this field. The admission controller populates
    /// this field from PriorityClassName.
    /// The higher the value, the higher the priority.
    /// +optional
    #[getter]
    fn priority(&self) -> ::core::option::Option<i32> {
        self.0.priority
    }

    /// Specifies the DNS parameters of a pod.
    /// Parameters specified here will be merged to the generated DNS
    /// configuration based on DNSPolicy.
    /// +optional
    #[getter]
    fn dns_config(&self) -> ::core::option::Option<PyPodDNSConfig> {
        self.0.dns_config.clone().into_option().map(PyPodDNSConfig::from)
    }

    /// If specified, all readiness gates will be evaluated for pod readiness.
    /// A pod is ready when all its containers are ready AND
    /// all conditions specified in the readiness gates have status equal to "True"
    /// More info: https://git.k8s.io/enhancements/keps/sig-network/580-pod-readiness-gates
    /// +optional
    /// +listType=atomic
    #[getter]
    fn readiness_gates(&self) -> ::std::vec::Vec<PyPodReadinessGate> {
        self.0.readiness_gates.iter().cloned().map(PyPodReadinessGate::from).collect()
    }

    /// RuntimeClassName refers to a RuntimeClass object in the node.k8s.io group, which should be used
    /// to run this pod.  If no RuntimeClass resource matches the named class, the pod will not be run.
    /// If unset or empty, the "legacy" RuntimeClass will be used, which is an implicit class with an
    /// empty definition that uses the default runtime handler.
    /// More info: https://git.k8s.io/enhancements/keps/sig-node/585-runtime-class
    /// +optional
    #[getter]
    fn runtime_class_name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.runtime_class_name.clone()
    }

    /// EnableServiceLinks indicates whether information about services should be injected into pod's
    /// environment variables, matching the syntax of Docker links.
    /// Optional: Defaults to true.
    /// +optional
    #[getter]
    fn enable_service_links(&self) -> ::core::option::Option<bool> {
        self.0.enable_service_links
    }

    /// PreemptionPolicy is the Policy for preempting pods with lower priority.
    /// One of Never, PreemptLowerPriority.
    /// Defaults to PreemptLowerPriority if unset.
    /// +optional
    #[getter]
    fn preemption_policy(&self) -> ::core::option::Option<::std::string::String> {
        self.0.preemption_policy.clone()
    }

    /// Overhead represents the resource overhead associated with running a pod for a given RuntimeClass.
    /// This field will be autopopulated at admission time by the RuntimeClass admission controller. If
    /// the RuntimeClass admission controller is enabled, overhead must not be set in Pod create requests.
    /// The RuntimeClass admission controller will reject Pod create requests which have the overhead already
    /// set. If RuntimeClass is configured and selected in the PodSpec, Overhead will be set to the value
    /// defined in the corresponding RuntimeClass, otherwise it will remain unset and treated as zero.
    /// More info: https://git.k8s.io/enhancements/keps/sig-node/688-pod-overhead/README.md
    /// +optional
    #[getter]
    fn overhead(
        &self,
    ) -> ::std::collections::HashMap<::std::string::String, PyQuantity> {
        self.0
            .overhead
            .iter()
            .map(|(k, v)| (k.clone(), PyQuantity::from(v.clone())))
            .collect()
    }

    /// TopologySpreadConstraints describes how a group of pods ought to spread across topology
    /// domains. Scheduler will schedule pods in a way which abides by the constraints.
    /// All topologySpreadConstraints are ANDed.
    /// +optional
    /// +patchMergeKey=topologyKey
    /// +patchStrategy=merge
    /// +listType=map
    /// +listMapKey=topologyKey
    /// +listMapKey=whenUnsatisfiable
    #[getter]
    fn topology_spread_constraints(
        &self,
    ) -> ::std::vec::Vec<PyTopologySpreadConstraint> {
        self.0
            .topology_spread_constraints
            .iter()
            .cloned()
            .map(PyTopologySpreadConstraint::from)
            .collect()
    }

    /// If true the pod's hostname will be configured as the pod's FQDN, rather than the leaf name (the default).
    /// In Linux containers, this means setting the FQDN in the hostname field of the kernel (the nodename field of struct utsname).
    /// In Windows containers, this means setting the registry value of hostname for the registry key HKEY_LOCAL_MACHINE\\SYSTEM\\CurrentControlSet\\Services\\Tcpip\\Parameters to FQDN.
    /// If a pod does not have FQDN, this has no effect.
    /// Default to false.
    /// +optional
    #[getter]
    fn set_hostname_as_fqdn(&self) -> ::core::option::Option<bool> {
        self.0.set_hostname_as_fqdn
    }

    /// Specifies the OS of the containers in the pod.
    /// Some pod and container fields are restricted if this is set.
    ///
    /// If the OS field is set to linux, the following fields must be unset:
    /// -securityContext.windowsOptions
    ///
    /// If the OS field is set to windows, following fields must be unset:
    /// - spec.hostPID
    /// - spec.hostIPC
    /// - spec.hostUsers
    /// - spec.resources
    /// - spec.securityContext.appArmorProfile
    /// - spec.securityContext.seLinuxOptions
    /// - spec.securityContext.seccompProfile
    /// - spec.securityContext.fsGroup
    /// - spec.securityContext.fsGroupChangePolicy
    /// - spec.securityContext.sysctls
    /// - spec.shareProcessNamespace
    /// - spec.securityContext.runAsUser
    /// - spec.securityContext.runAsGroup
    /// - spec.securityContext.supplementalGroups
    /// - spec.securityContext.supplementalGroupsPolicy
    /// - spec.containers[*].securityContext.appArmorProfile
    /// - spec.containers[*].securityContext.seLinuxOptions
    /// - spec.containers[*].securityContext.seccompProfile
    /// - spec.containers[*].securityContext.capabilities
    /// - spec.containers[*].securityContext.readOnlyRootFilesystem
    /// - spec.containers[*].securityContext.privileged
    /// - spec.containers[*].securityContext.allowPrivilegeEscalation
    /// - spec.containers[*].securityContext.procMount
    /// - spec.containers[*].securityContext.runAsUser
    /// - spec.containers[*].securityContext.runAsGroup
    /// +optional
    #[getter]
    fn os(&self) -> ::core::option::Option<PyPodOS> {
        self.0.os.clone().into_option().map(PyPodOS::from)
    }

    /// Use the host's user namespace.
    /// Optional: Default to true.
    /// If set to true or not present, the pod will be run in the host user namespace, useful
    /// for when the pod needs a feature only available to the host user namespace, such as
    /// loading a kernel module with CAP_SYS_MODULE.
    /// When set to false, a new userns is created for the pod. Setting false is useful for
    /// mitigating container breakout vulnerabilities even allowing users to run their
    /// containers as root without actually having root privileges on the host.
    /// +k8s:conversion-gen=false
    /// +optional
    #[getter]
    fn host_users(&self) -> ::core::option::Option<bool> {
        self.0.host_users
    }

    /// SchedulingGates is an opaque list of values that if specified will block scheduling the pod.
    /// If schedulingGates is not empty, the pod will stay in the SchedulingGated state and the
    /// scheduler will not attempt to schedule the pod.
    ///
    /// SchedulingGates can only be set at pod creation time, and be removed only afterwards.
    ///
    /// +patchMergeKey=name
    /// +patchStrategy=merge
    /// +listType=map
    /// +listMapKey=name
    /// +optional
    #[getter]
    fn scheduling_gates(&self) -> ::std::vec::Vec<PyPodSchedulingGate> {
        self.0.scheduling_gates.iter().cloned().map(PyPodSchedulingGate::from).collect()
    }

    /// ResourceClaims defines which ResourceClaims must be allocated
    /// and reserved before the Pod is allowed to start. The resources
    /// will be made available to those containers which consume them
    /// by name.
    ///
    /// This is a stable field but requires that the
    /// DynamicResourceAllocation feature gate is enabled.
    ///
    /// This field is immutable.
    ///
    /// +patchMergeKey=name
    /// +patchStrategy=merge,retainKeys
    /// +listType=map
    /// +listMapKey=name
    /// +featureGate=DynamicResourceAllocation
    /// +optional
    #[getter]
    fn resource_claims(&self) -> ::std::vec::Vec<PyPodResourceClaim> {
        self.0.resource_claims.iter().cloned().map(PyPodResourceClaim::from).collect()
    }

    /// Resources is the total amount of CPU and Memory resources required by all
    /// containers in the pod. It supports specifying Requests and Limits for
    /// "cpu", "memory" and "hugepages-" resource names only. ResourceClaims are not supported.
    ///
    /// This field enables fine-grained control over resource allocation for the
    /// entire pod, allowing resource sharing among containers in a pod.
    /// TODO: For beta graduation, expand this comment with a detailed explanation.
    ///
    /// This is an alpha field and requires enabling the PodLevelResources feature
    /// gate.
    ///
    /// +featureGate=PodLevelResources
    /// +optional
    #[getter]
    fn resources(&self) -> ::core::option::Option<PyResourceRequirements> {
        self.0.resources.clone().into_option().map(PyResourceRequirements::from)
    }

    /// HostnameOverride specifies an explicit override for the pod's hostname as perceived by the pod.
    /// This field only specifies the pod's hostname and does not affect its DNS records.
    /// When this field is set to a non-empty string:
    /// - It takes precedence over the values set in `hostname` and `subdomain`.
    /// - The Pod's hostname will be set to this value.
    /// - `setHostnameAsFQDN` must be nil or set to false.
    /// - `hostNetwork` must be set to false.
    ///
    /// This field must be a valid DNS subdomain as defined in RFC 1123 and contain at most 64 characters.
    /// Requires the HostnameOverride feature gate to be enabled.
    ///
    /// +featureGate=HostnameOverride
    /// +optional
    #[getter]
    fn hostname_override(&self) -> ::core::option::Option<::std::string::String> {
        self.0.hostname_override.clone()
    }

    /// SchedulingGroup provides a reference to the immediate scheduling runtime
    /// grouping object that this Pod belongs to.
    /// This field is used by the scheduler to identify the group and apply the
    /// correct group scheduling policies. The association with a group also
    /// impacts other lifecycle aspects of a Pod that are relevant in a wider context
    /// of scheduling like preemption, resource attachment, etc. If not specified,
    /// the Pod is treated as a single unit in all of these aspects.
    /// The group object referenced by this field may not exist at the time the
    /// Pod is created.
    /// This field is immutable, but a group object with the same name may be
    /// recreated with different policies. Doing this during pod scheduling
    /// may result in the placement not conforming to the expected policies.
    ///
    /// +featureGate=GenericWorkload
    /// +optional
    #[getter]
    fn scheduling_group(&self) -> ::core::option::Option<PyPodSchedulingGroup> {
        self.0.scheduling_group.clone().into_option().map(PyPodSchedulingGroup::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("volumes", false),
                ("init_containers", false),
                ("containers", false),
                ("ephemeral_containers", false),
                ("restart_policy", false),
                ("termination_grace_period_seconds", false),
                ("active_deadline_seconds", false),
                ("dns_policy", false),
                ("node_selector", false),
                ("service_account_name", false),
                ("service_account", false),
                ("automount_service_account_token", false),
                ("node_name", false),
                ("host_network", false),
                ("host_pid", false),
                ("host_ipc", false),
                ("share_process_namespace", false),
                ("security_context", false),
                ("image_pull_secrets", false),
                ("hostname", false),
                ("subdomain", false),
                ("affinity", false),
                ("scheduler_name", false),
                ("tolerations", false),
                ("host_aliases", false),
                ("priority_class_name", false),
                ("priority", false),
                ("dns_config", false),
                ("readiness_gates", false),
                ("runtime_class_name", false),
                ("enable_service_links", false),
                ("preemption_policy", false),
                ("overhead", false),
                ("topology_spread_constraints", false),
                ("set_hostname_as_fqdn", false),
                ("os", false),
                ("host_users", false),
                ("scheduling_gates", false),
                ("resource_claims", false),
                ("resources", false),
                ("hostname_override", false),
                ("scheduling_group", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::PodSpec> for PyPodSpec {
    fn from(value: super::k8s::io::api::core::v1::PodSpec) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyPodSpec> for super::k8s::io::api::core::v1::PodSpec {
    fn from(value: PyPodSpec) -> Self {
        value.0
    }
}

/// PortStatus represents the error condition of a service port
#[::pyo3::pyclass(
    name = "PortStatus",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyPortStatus(pub super::k8s::io::api::core::v1::PortStatus);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyPortStatus {
    /// Port is the port number of the service port of which status is recorded here
    #[getter]
    fn port(&self) -> ::core::option::Option<i32> {
        self.0.port
    }

    /// Protocol is the protocol of the service port of which status is recorded here
    /// The supported values are: "TCP", "UDP", "SCTP"
    #[getter]
    fn protocol(&self) -> ::core::option::Option<::std::string::String> {
        self.0.protocol.clone()
    }

    /// Error is to record the problem with the service port
    /// The format of the error shall comply with the following rules:
    /// - built-in error values shall be specified in this file and those shall use
    /// CamelCase names
    /// - cloud provider specific error values must have names that comply with the
    /// format foo.example.com/CamelCase.
    /// ---
    /// The regex it matches is (dns1123SubdomainFmt/)?(qualifiedNameFmt)
    /// +optional
    /// +kubebuilder:validation:Required
    /// +kubebuilder:validation:Pattern=`^([a-z0-9]([-a-z0-9]*[a-z0-9])?(\.[a-z0-9]([-a-z0-9]*[a-z0-9])?)*/)?(([A-Za-z0-9][-A-Za-z0-9_.]*)?[A-Za-z0-9])$`
    /// +kubebuilder:validation:MaxLength=316
    #[getter]
    fn error(&self) -> ::core::option::Option<::std::string::String> {
        self.0.error.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("port", false), ("protocol", false), ("error", false)],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::PortStatus> for PyPortStatus {
    fn from(value: super::k8s::io::api::core::v1::PortStatus) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyPortStatus> for super::k8s::io::api::core::v1::PortStatus {
    fn from(value: PyPortStatus) -> Self {
        value.0
    }
}

/// PortworxVolumeSource represents a Portworx volume resource.
#[::pyo3::pyclass(
    name = "PortworxVolumeSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyPortworxVolumeSource(
    pub super::k8s::io::api::core::v1::PortworxVolumeSource,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyPortworxVolumeSource {
    #[new]
    #[pyo3(signature = (*, volume_id = None, fs_type = None, read_only = None))]
    fn new(
        volume_id: ::core::option::Option<::std::string::String>,
        fs_type: ::core::option::Option<::std::string::String>,
        read_only: ::core::option::Option<bool>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::PortworxVolumeSource as ::core::default::Default>::default();
        {
            let value = volume_id;
            inner.volume_id = value;
        }
        {
            let value = fs_type;
            inner.fs_type = value;
        }
        {
            let value = read_only;
            inner.read_only = value;
        }
        Self(inner)
    }

    /// volumeID uniquely identifies a Portworx volume
    #[getter]
    fn volume_id(&self) -> ::core::option::Option<::std::string::String> {
        self.0.volume_id.clone()
    }

    /// fSType represents the filesystem type to mount
    /// Must be a filesystem type supported by the host operating system.
    /// Ex. "ext4", "xfs". Implicitly inferred to be "ext4" if unspecified.
    #[getter]
    fn fs_type(&self) -> ::core::option::Option<::std::string::String> {
        self.0.fs_type.clone()
    }

    /// readOnly defaults to false (read/write). ReadOnly here will force
    /// the ReadOnly setting in VolumeMounts.
    /// +optional
    #[getter]
    fn read_only(&self) -> ::core::option::Option<bool> {
        self.0.read_only
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("volume_id", false), ("fs_type", false), ("read_only", false)],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::PortworxVolumeSource>
for PyPortworxVolumeSource {
    fn from(value: super::k8s::io::api::core::v1::PortworxVolumeSource) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyPortworxVolumeSource>
for super::k8s::io::api::core::v1::PortworxVolumeSource {
    fn from(value: PyPortworxVolumeSource) -> Self {
        value.0
    }
}

/// An empty preferred scheduling term matches all objects with implicit weight 0
/// (i.e. it's a no-op). A null preferred scheduling term matches no objects (i.e. is also a no-op).
#[::pyo3::pyclass(
    name = "PreferredSchedulingTerm",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyPreferredSchedulingTerm(
    pub super::k8s::io::api::core::v1::PreferredSchedulingTerm,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyPreferredSchedulingTerm {
    #[new]
    #[pyo3(signature = (*, weight = None, preference = None))]
    fn new(
        weight: ::core::option::Option<i32>,
        preference: ::core::option::Option<PyNodeSelectorTerm>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::PreferredSchedulingTerm as ::core::default::Default>::default();
        {
            let value = weight;
            inner.weight = value;
        }
        {
            let value = preference;
            inner.preference = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        Self(inner)
    }

    /// Weight associated with matching the corresponding nodeSelectorTerm, in the range 1-100.
    #[getter]
    fn weight(&self) -> ::core::option::Option<i32> {
        self.0.weight
    }

    /// A node selector term, associated with the corresponding weight.
    #[getter]
    fn preference(&self) -> ::core::option::Option<PyNodeSelectorTerm> {
        self.0.preference.clone().into_option().map(PyNodeSelectorTerm::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("weight", false), ("preference", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::PreferredSchedulingTerm>
for PyPreferredSchedulingTerm {
    fn from(value: super::k8s::io::api::core::v1::PreferredSchedulingTerm) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyPreferredSchedulingTerm>
for super::k8s::io::api::core::v1::PreferredSchedulingTerm {
    fn from(value: PyPreferredSchedulingTerm) -> Self {
        value.0
    }
}

/// Probe describes a health check to be performed against a container to determine whether it is
/// alive or ready to receive traffic.
#[::pyo3::pyclass(
    name = "Probe",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyProbe(pub super::k8s::io::api::core::v1::Probe);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyProbe {
    #[new]
    #[pyo3(
        signature = (
            *,
            handler = None,
            initial_delay_seconds = None,
            timeout_seconds = None,
            period_seconds = None,
            success_threshold = None,
            failure_threshold = None,
            termination_grace_period_seconds = None
        )
    )]
    fn new(
        handler: ::core::option::Option<PyProbeHandler>,
        initial_delay_seconds: ::core::option::Option<i32>,
        timeout_seconds: ::core::option::Option<i32>,
        period_seconds: ::core::option::Option<i32>,
        success_threshold: ::core::option::Option<i32>,
        failure_threshold: ::core::option::Option<i32>,
        termination_grace_period_seconds: ::core::option::Option<i64>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::Probe as ::core::default::Default>::default();
        {
            let value = handler;
            inner.handler = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = initial_delay_seconds;
            inner.initial_delay_seconds = value;
        }
        {
            let value = timeout_seconds;
            inner.timeout_seconds = value;
        }
        {
            let value = period_seconds;
            inner.period_seconds = value;
        }
        {
            let value = success_threshold;
            inner.success_threshold = value;
        }
        {
            let value = failure_threshold;
            inner.failure_threshold = value;
        }
        {
            let value = termination_grace_period_seconds;
            inner.termination_grace_period_seconds = value;
        }
        Self(inner)
    }

    /// The action taken to determine the health of a container
    #[getter]
    fn handler(&self) -> ::core::option::Option<PyProbeHandler> {
        self.0.handler.clone().into_option().map(PyProbeHandler::from)
    }

    /// Number of seconds after the container has started before liveness probes are initiated.
    /// More info: https://kubernetes.io/docs/concepts/workloads/pods/pod-lifecycle#container-probes
    /// +optional
    #[getter]
    fn initial_delay_seconds(&self) -> ::core::option::Option<i32> {
        self.0.initial_delay_seconds
    }

    /// Number of seconds after which the probe times out.
    /// Defaults to 1 second. Minimum value is 1.
    /// More info: https://kubernetes.io/docs/concepts/workloads/pods/pod-lifecycle#container-probes
    /// +optional
    #[getter]
    fn timeout_seconds(&self) -> ::core::option::Option<i32> {
        self.0.timeout_seconds
    }

    /// How often (in seconds) to perform the probe.
    /// Default to 10 seconds. Minimum value is 1.
    /// +optional
    #[getter]
    fn period_seconds(&self) -> ::core::option::Option<i32> {
        self.0.period_seconds
    }

    /// Minimum consecutive successes for the probe to be considered successful after having failed.
    /// Defaults to 1. Must be 1 for liveness and startup. Minimum value is 1.
    /// +optional
    #[getter]
    fn success_threshold(&self) -> ::core::option::Option<i32> {
        self.0.success_threshold
    }

    /// Minimum consecutive failures for the probe to be considered failed after having succeeded.
    /// Defaults to 3. Minimum value is 1.
    /// +optional
    #[getter]
    fn failure_threshold(&self) -> ::core::option::Option<i32> {
        self.0.failure_threshold
    }

    /// Optional duration in seconds the pod needs to terminate gracefully upon probe failure.
    /// The grace period is the duration in seconds after the processes running in the pod are sent
    /// a termination signal and the time when the processes are forcibly halted with a kill signal.
    /// Set this value longer than the expected cleanup time for your process.
    /// If this value is nil, the pod's terminationGracePeriodSeconds will be used. Otherwise, this
    /// value overrides the value provided by the pod spec.
    /// Value must be non-negative integer. The value zero indicates stop immediately via
    /// the kill signal (no opportunity to shut down).
    /// This is a beta field and requires enabling ProbeTerminationGracePeriod feature gate.
    /// Minimum value is 1. spec.terminationGracePeriodSeconds is used if unset.
    /// +optional
    #[getter]
    fn termination_grace_period_seconds(&self) -> ::core::option::Option<i64> {
        self.0.termination_grace_period_seconds
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("handler", false),
                ("initial_delay_seconds", false),
                ("timeout_seconds", false),
                ("period_seconds", false),
                ("success_threshold", false),
                ("failure_threshold", false),
                ("termination_grace_period_seconds", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::Probe> for PyProbe {
    fn from(value: super::k8s::io::api::core::v1::Probe) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyProbe> for super::k8s::io::api::core::v1::Probe {
    fn from(value: PyProbe) -> Self {
        value.0
    }
}

/// ProbeHandler defines a specific action that should be taken in a probe.
/// One and only one of the fields must be specified.
#[::pyo3::pyclass(
    name = "ProbeHandler",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyProbeHandler(pub super::k8s::io::api::core::v1::ProbeHandler);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyProbeHandler {
    #[new]
    #[pyo3(
        signature = (*, exec = None, http_get = None, tcp_socket = None, grpc = None)
    )]
    fn new(
        exec: ::core::option::Option<PyExecAction>,
        http_get: ::core::option::Option<PyHTTPGetAction>,
        tcp_socket: ::core::option::Option<PyTCPSocketAction>,
        grpc: ::core::option::Option<PyGRPCAction>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::ProbeHandler as ::core::default::Default>::default();
        {
            let value = exec;
            inner.exec = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = http_get;
            inner.http_get = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = tcp_socket;
            inner.tcp_socket = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = grpc;
            inner.grpc = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        Self(inner)
    }

    /// Exec specifies a command to execute in the container.
    /// +optional
    #[getter]
    fn exec(&self) -> ::core::option::Option<PyExecAction> {
        self.0.exec.clone().into_option().map(PyExecAction::from)
    }

    /// HTTPGet specifies an HTTP GET request to perform.
    /// +optional
    #[getter]
    fn http_get(&self) -> ::core::option::Option<PyHTTPGetAction> {
        self.0.http_get.clone().into_option().map(PyHTTPGetAction::from)
    }

    /// TCPSocket specifies a connection to a TCP port.
    /// +optional
    #[getter]
    fn tcp_socket(&self) -> ::core::option::Option<PyTCPSocketAction> {
        self.0.tcp_socket.clone().into_option().map(PyTCPSocketAction::from)
    }

    /// GRPC specifies a GRPC HealthCheckRequest.
    /// +optional
    #[getter]
    fn grpc(&self) -> ::core::option::Option<PyGRPCAction> {
        self.0.grpc.clone().into_option().map(PyGRPCAction::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("exec", false),
                ("http_get", false),
                ("tcp_socket", false),
                ("grpc", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::ProbeHandler>
for PyProbeHandler {
    fn from(value: super::k8s::io::api::core::v1::ProbeHandler) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyProbeHandler>
for super::k8s::io::api::core::v1::ProbeHandler {
    fn from(value: PyProbeHandler) -> Self {
        value.0
    }
}

/// Represents a projected volume source
#[::pyo3::pyclass(
    name = "ProjectedVolumeSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyProjectedVolumeSource(
    pub super::k8s::io::api::core::v1::ProjectedVolumeSource,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyProjectedVolumeSource {
    #[new]
    #[pyo3(signature = (*, sources = None, default_mode = None))]
    fn new(
        sources: ::core::option::Option<::std::vec::Vec<PyVolumeProjection>>,
        default_mode: ::core::option::Option<i32>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::ProjectedVolumeSource as ::core::default::Default>::default();
        if let ::core::option::Option::Some(value) = sources {
            inner.sources = value.into_iter().map(::core::convert::Into::into).collect();
        }
        {
            let value = default_mode;
            inner.default_mode = value;
        }
        Self(inner)
    }

    /// sources is the list of volume projections. Each entry in this list
    /// handles one source.
    /// +optional
    /// +listType=atomic
    #[getter]
    fn sources(&self) -> ::std::vec::Vec<PyVolumeProjection> {
        self.0.sources.iter().cloned().map(PyVolumeProjection::from).collect()
    }

    /// defaultMode are the mode bits used to set permissions on created files by default.
    /// Must be an octal value between 0000 and 0777 or a decimal value between 0 and 511.
    /// YAML accepts both octal and decimal values, JSON requires decimal values for mode bits.
    /// Directories within the path are not affected by this setting.
    /// This might be in conflict with other options that affect the file
    /// mode, like fsGroup, and the result can be other mode bits set.
    /// +optional
    #[getter]
    fn default_mode(&self) -> ::core::option::Option<i32> {
        self.0.default_mode
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("sources", false), ("default_mode", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::ProjectedVolumeSource>
for PyProjectedVolumeSource {
    fn from(value: super::k8s::io::api::core::v1::ProjectedVolumeSource) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyProjectedVolumeSource>
for super::k8s::io::api::core::v1::ProjectedVolumeSource {
    fn from(value: PyProjectedVolumeSource) -> Self {
        value.0
    }
}

/// Represents a Quobyte mount that lasts the lifetime of a pod.
/// Quobyte volumes do not support ownership management or SELinux relabeling.
#[::pyo3::pyclass(
    name = "QuobyteVolumeSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyQuobyteVolumeSource(pub super::k8s::io::api::core::v1::QuobyteVolumeSource);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyQuobyteVolumeSource {
    #[new]
    #[pyo3(
        signature = (
            *,
            registry = None,
            volume = None,
            read_only = None,
            user = None,
            group = None,
            tenant = None
        )
    )]
    fn new(
        registry: ::core::option::Option<::std::string::String>,
        volume: ::core::option::Option<::std::string::String>,
        read_only: ::core::option::Option<bool>,
        user: ::core::option::Option<::std::string::String>,
        group: ::core::option::Option<::std::string::String>,
        tenant: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::QuobyteVolumeSource as ::core::default::Default>::default();
        {
            let value = registry;
            inner.registry = value;
        }
        {
            let value = volume;
            inner.volume = value;
        }
        {
            let value = read_only;
            inner.read_only = value;
        }
        {
            let value = user;
            inner.user = value;
        }
        {
            let value = group;
            inner.group = value;
        }
        {
            let value = tenant;
            inner.tenant = value;
        }
        Self(inner)
    }

    /// registry represents a single or multiple Quobyte Registry services
    /// specified as a string as host:port pair (multiple entries are separated with commas)
    /// which acts as the central registry for volumes
    #[getter]
    fn registry(&self) -> ::core::option::Option<::std::string::String> {
        self.0.registry.clone()
    }

    /// volume is a string that references an already created Quobyte volume by name.
    #[getter]
    fn volume(&self) -> ::core::option::Option<::std::string::String> {
        self.0.volume.clone()
    }

    /// readOnly here will force the Quobyte volume to be mounted with read-only permissions.
    /// Defaults to false.
    /// +optional
    #[getter]
    fn read_only(&self) -> ::core::option::Option<bool> {
        self.0.read_only
    }

    /// user to map volume access to
    /// Defaults to serivceaccount user
    /// +optional
    #[getter]
    fn user(&self) -> ::core::option::Option<::std::string::String> {
        self.0.user.clone()
    }

    /// group to map volume access to
    /// Default is no group
    /// +optional
    #[getter]
    fn group(&self) -> ::core::option::Option<::std::string::String> {
        self.0.group.clone()
    }

    /// tenant owning the given Quobyte volume in the Backend
    /// Used with dynamically provisioned Quobyte volumes, value is set by the plugin
    /// +optional
    #[getter]
    fn tenant(&self) -> ::core::option::Option<::std::string::String> {
        self.0.tenant.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("registry", false),
                ("volume", false),
                ("read_only", false),
                ("user", false),
                ("group", false),
                ("tenant", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::QuobyteVolumeSource>
for PyQuobyteVolumeSource {
    fn from(value: super::k8s::io::api::core::v1::QuobyteVolumeSource) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyQuobyteVolumeSource>
for super::k8s::io::api::core::v1::QuobyteVolumeSource {
    fn from(value: PyQuobyteVolumeSource) -> Self {
        value.0
    }
}

/// Represents a Rados Block Device mount that lasts the lifetime of a pod.
/// RBD volumes support ownership management and SELinux relabeling.
#[::pyo3::pyclass(
    name = "RBDVolumeSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyRBDVolumeSource(pub super::k8s::io::api::core::v1::RBDVolumeSource);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyRBDVolumeSource {
    #[new]
    #[pyo3(
        signature = (
            *,
            monitors = None,
            image = None,
            fs_type = None,
            pool = None,
            user = None,
            keyring = None,
            secret_ref = None,
            read_only = None
        )
    )]
    fn new(
        monitors: ::core::option::Option<::std::vec::Vec<::std::string::String>>,
        image: ::core::option::Option<::std::string::String>,
        fs_type: ::core::option::Option<::std::string::String>,
        pool: ::core::option::Option<::std::string::String>,
        user: ::core::option::Option<::std::string::String>,
        keyring: ::core::option::Option<::std::string::String>,
        secret_ref: ::core::option::Option<PyLocalObjectReference>,
        read_only: ::core::option::Option<bool>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::RBDVolumeSource as ::core::default::Default>::default();
        if let ::core::option::Option::Some(value) = monitors {
            inner.monitors = value;
        }
        {
            let value = image;
            inner.image = value;
        }
        {
            let value = fs_type;
            inner.fs_type = value;
        }
        {
            let value = pool;
            inner.pool = value;
        }
        {
            let value = user;
            inner.user = value;
        }
        {
            let value = keyring;
            inner.keyring = value;
        }
        {
            let value = secret_ref;
            inner.secret_ref = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = read_only;
            inner.read_only = value;
        }
        Self(inner)
    }

    /// monitors is a collection of Ceph monitors.
    /// More info: https://examples.k8s.io/volumes/rbd/README.md#how-to-use-it
    /// +listType=atomic
    #[getter]
    fn monitors(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.monitors.clone()
    }

    /// image is the rados image name.
    /// More info: https://examples.k8s.io/volumes/rbd/README.md#how-to-use-it
    #[getter]
    fn image(&self) -> ::core::option::Option<::std::string::String> {
        self.0.image.clone()
    }

    /// fsType is the filesystem type of the volume that you want to mount.
    /// Tip: Ensure that the filesystem type is supported by the host operating system.
    /// Examples: "ext4", "xfs", "ntfs". Implicitly inferred to be "ext4" if unspecified.
    /// More info: https://kubernetes.io/docs/concepts/storage/volumes#rbd
    /// TODO: how do we prevent errors in the filesystem from compromising the machine
    /// +optional
    #[getter]
    fn fs_type(&self) -> ::core::option::Option<::std::string::String> {
        self.0.fs_type.clone()
    }

    /// pool is the rados pool name.
    /// Default is rbd.
    /// More info: https://examples.k8s.io/volumes/rbd/README.md#how-to-use-it
    /// +optional
    /// +default="rbd"
    #[getter]
    fn pool(&self) -> ::core::option::Option<::std::string::String> {
        self.0.pool.clone()
    }

    /// user is the rados user name.
    /// Default is admin.
    /// More info: https://examples.k8s.io/volumes/rbd/README.md#how-to-use-it
    /// +optional
    /// +default="admin"
    #[getter]
    fn user(&self) -> ::core::option::Option<::std::string::String> {
        self.0.user.clone()
    }

    /// keyring is the path to key ring for RBDUser.
    /// Default is /etc/ceph/keyring.
    /// More info: https://examples.k8s.io/volumes/rbd/README.md#how-to-use-it
    /// +optional
    /// +default="/etc/ceph/keyring"
    #[getter]
    fn keyring(&self) -> ::core::option::Option<::std::string::String> {
        self.0.keyring.clone()
    }

    /// secretRef is name of the authentication secret for RBDUser. If provided
    /// overrides keyring.
    /// Default is nil.
    /// More info: https://examples.k8s.io/volumes/rbd/README.md#how-to-use-it
    /// +optional
    #[getter]
    fn secret_ref(&self) -> ::core::option::Option<PyLocalObjectReference> {
        self.0.secret_ref.clone().into_option().map(PyLocalObjectReference::from)
    }

    /// readOnly here will force the ReadOnly setting in VolumeMounts.
    /// Defaults to false.
    /// More info: https://examples.k8s.io/volumes/rbd/README.md#how-to-use-it
    /// +optional
    #[getter]
    fn read_only(&self) -> ::core::option::Option<bool> {
        self.0.read_only
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("monitors", false),
                ("image", false),
                ("fs_type", false),
                ("pool", false),
                ("user", false),
                ("keyring", false),
                ("secret_ref", false),
                ("read_only", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::RBDVolumeSource>
for PyRBDVolumeSource {
    fn from(value: super::k8s::io::api::core::v1::RBDVolumeSource) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyRBDVolumeSource>
for super::k8s::io::api::core::v1::RBDVolumeSource {
    fn from(value: PyRBDVolumeSource) -> Self {
        value.0
    }
}

/// ResourceClaim references one entry in PodSpec.ResourceClaims.
#[::pyo3::pyclass(
    name = "ResourceClaim",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyResourceClaim(pub super::k8s::io::api::core::v1::ResourceClaim);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyResourceClaim {
    #[new]
    #[pyo3(signature = (*, name = None, request = None))]
    fn new(
        name: ::core::option::Option<::std::string::String>,
        request: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::ResourceClaim as ::core::default::Default>::default();
        {
            let value = name;
            inner.name = value;
        }
        {
            let value = request;
            inner.request = value;
        }
        Self(inner)
    }

    /// Name must match the name of one entry in pod.spec.resourceClaims of
    /// the Pod where this field is used. It makes that resource available
    /// inside a container.
    #[getter]
    fn name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.name.clone()
    }

    /// Request is the name chosen for a request in the referenced claim.
    /// If empty, everything from the claim is made available, otherwise
    /// only the result of this request.
    ///
    /// +optional
    #[getter]
    fn request(&self) -> ::core::option::Option<::std::string::String> {
        self.0.request.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("name", false), ("request", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::ResourceClaim>
for PyResourceClaim {
    fn from(value: super::k8s::io::api::core::v1::ResourceClaim) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyResourceClaim>
for super::k8s::io::api::core::v1::ResourceClaim {
    fn from(value: PyResourceClaim) -> Self {
        value.0
    }
}

/// ResourceFieldSelector represents container resources (cpu, memory) and their output format
/// +structType=atomic
#[::pyo3::pyclass(
    name = "ResourceFieldSelector",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyResourceFieldSelector(
    pub super::k8s::io::api::core::v1::ResourceFieldSelector,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyResourceFieldSelector {
    #[new]
    #[pyo3(signature = (*, container_name = None, resource = None, divisor = None))]
    fn new(
        container_name: ::core::option::Option<::std::string::String>,
        resource: ::core::option::Option<::std::string::String>,
        divisor: ::core::option::Option<PyQuantity>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::ResourceFieldSelector as ::core::default::Default>::default();
        {
            let value = container_name;
            inner.container_name = value;
        }
        {
            let value = resource;
            inner.resource = value;
        }
        {
            let value = divisor;
            inner.divisor = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        Self(inner)
    }

    /// Container name: required for volumes, optional for env vars
    /// +optional
    #[getter]
    fn container_name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.container_name.clone()
    }

    /// Required: resource to select
    #[getter]
    fn resource(&self) -> ::core::option::Option<::std::string::String> {
        self.0.resource.clone()
    }

    /// Specifies the output format of the exposed resources, defaults to "1"
    /// +optional
    #[getter]
    fn divisor(&self) -> ::core::option::Option<PyQuantity> {
        self.0.divisor.clone().into_option().map(PyQuantity::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("container_name", false), ("resource", false), ("divisor", false)],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::ResourceFieldSelector>
for PyResourceFieldSelector {
    fn from(value: super::k8s::io::api::core::v1::ResourceFieldSelector) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyResourceFieldSelector>
for super::k8s::io::api::core::v1::ResourceFieldSelector {
    fn from(value: PyResourceFieldSelector) -> Self {
        value.0
    }
}

/// ResourceRequirements describes the compute resource requirements.
#[::pyo3::pyclass(
    name = "ResourceRequirements",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyResourceRequirements(
    pub super::k8s::io::api::core::v1::ResourceRequirements,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyResourceRequirements {
    #[new]
    #[pyo3(signature = (*, limits = None, requests = None, claims = None))]
    fn new(
        limits: ::core::option::Option<
            ::std::collections::HashMap<::std::string::String, PyQuantity>,
        >,
        requests: ::core::option::Option<
            ::std::collections::HashMap<::std::string::String, PyQuantity>,
        >,
        claims: ::core::option::Option<::std::vec::Vec<PyResourceClaim>>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::ResourceRequirements as ::core::default::Default>::default();
        if let ::core::option::Option::Some(value) = limits {
            inner.limits = value
                .into_iter()
                .map(|(k, v)| (k, ::core::convert::Into::into(v)))
                .collect();
        }
        if let ::core::option::Option::Some(value) = requests {
            inner.requests = value
                .into_iter()
                .map(|(k, v)| (k, ::core::convert::Into::into(v)))
                .collect();
        }
        if let ::core::option::Option::Some(value) = claims {
            inner.claims = value.into_iter().map(::core::convert::Into::into).collect();
        }
        Self(inner)
    }

    /// Limits describes the maximum amount of compute resources allowed.
    /// More info: https://kubernetes.io/docs/concepts/configuration/manage-resources-containers/
    /// +optional
    #[getter]
    fn limits(&self) -> ::std::collections::HashMap<::std::string::String, PyQuantity> {
        self.0
            .limits
            .iter()
            .map(|(k, v)| (k.clone(), PyQuantity::from(v.clone())))
            .collect()
    }

    /// Requests describes the minimum amount of compute resources required.
    /// If Requests is omitted for a container, it defaults to Limits if that is explicitly specified,
    /// otherwise to an implementation-defined value. Requests cannot exceed Limits.
    /// More info: https://kubernetes.io/docs/concepts/configuration/manage-resources-containers/
    /// +optional
    #[getter]
    fn requests(
        &self,
    ) -> ::std::collections::HashMap<::std::string::String, PyQuantity> {
        self.0
            .requests
            .iter()
            .map(|(k, v)| (k.clone(), PyQuantity::from(v.clone())))
            .collect()
    }

    /// Claims lists the names of resources, defined in spec.resourceClaims,
    /// that are used by this container.
    ///
    /// This field depends on the
    /// DynamicResourceAllocation feature gate.
    ///
    /// This field is immutable. It can only be set for containers.
    ///
    /// +listType=map
    /// +listMapKey=name
    /// +featureGate=DynamicResourceAllocation
    /// +optional
    #[getter]
    fn claims(&self) -> ::std::vec::Vec<PyResourceClaim> {
        self.0.claims.iter().cloned().map(PyResourceClaim::from).collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("limits", false), ("requests", false), ("claims", false)],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::ResourceRequirements>
for PyResourceRequirements {
    fn from(value: super::k8s::io::api::core::v1::ResourceRequirements) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyResourceRequirements>
for super::k8s::io::api::core::v1::ResourceRequirements {
    fn from(value: PyResourceRequirements) -> Self {
        value.0
    }
}

/// SELinuxOptions are the labels to be applied to the container
#[::pyo3::pyclass(
    name = "SELinuxOptions",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PySELinuxOptions(pub super::k8s::io::api::core::v1::SELinuxOptions);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PySELinuxOptions {
    #[new]
    #[pyo3(signature = (*, user = None, role = None, r#type = None, level = None))]
    fn new(
        user: ::core::option::Option<::std::string::String>,
        role: ::core::option::Option<::std::string::String>,
        r#type: ::core::option::Option<::std::string::String>,
        level: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::SELinuxOptions as ::core::default::Default>::default();
        {
            let value = user;
            inner.user = value;
        }
        {
            let value = role;
            inner.role = value;
        }
        {
            let value = r#type;
            inner.r#type = value;
        }
        {
            let value = level;
            inner.level = value;
        }
        Self(inner)
    }

    /// User is a SELinux user label that applies to the container.
    /// +optional
    #[getter]
    fn user(&self) -> ::core::option::Option<::std::string::String> {
        self.0.user.clone()
    }

    /// Role is a SELinux role label that applies to the container.
    /// +optional
    #[getter]
    fn role(&self) -> ::core::option::Option<::std::string::String> {
        self.0.role.clone()
    }

    /// Type is a SELinux type label that applies to the container.
    /// +optional
    #[getter]
    fn r#type(&self) -> ::core::option::Option<::std::string::String> {
        self.0.r#type.clone()
    }

    /// Level is SELinux level label that applies to the container.
    /// +optional
    #[getter]
    fn level(&self) -> ::core::option::Option<::std::string::String> {
        self.0.level.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("user", false), ("role", false), ("type", false), ("level", false)],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::SELinuxOptions>
for PySELinuxOptions {
    fn from(value: super::k8s::io::api::core::v1::SELinuxOptions) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PySELinuxOptions>
for super::k8s::io::api::core::v1::SELinuxOptions {
    fn from(value: PySELinuxOptions) -> Self {
        value.0
    }
}

/// ScaleIOVolumeSource represents a persistent ScaleIO volume
#[::pyo3::pyclass(
    name = "ScaleIOVolumeSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyScaleIOVolumeSource(pub super::k8s::io::api::core::v1::ScaleIOVolumeSource);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyScaleIOVolumeSource {
    #[new]
    #[pyo3(
        signature = (
            *,
            gateway = None,
            system = None,
            secret_ref = None,
            ssl_enabled = None,
            protection_domain = None,
            storage_pool = None,
            storage_mode = None,
            volume_name = None,
            fs_type = None,
            read_only = None
        )
    )]
    fn new(
        gateway: ::core::option::Option<::std::string::String>,
        system: ::core::option::Option<::std::string::String>,
        secret_ref: ::core::option::Option<PyLocalObjectReference>,
        ssl_enabled: ::core::option::Option<bool>,
        protection_domain: ::core::option::Option<::std::string::String>,
        storage_pool: ::core::option::Option<::std::string::String>,
        storage_mode: ::core::option::Option<::std::string::String>,
        volume_name: ::core::option::Option<::std::string::String>,
        fs_type: ::core::option::Option<::std::string::String>,
        read_only: ::core::option::Option<bool>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::ScaleIOVolumeSource as ::core::default::Default>::default();
        {
            let value = gateway;
            inner.gateway = value;
        }
        {
            let value = system;
            inner.system = value;
        }
        {
            let value = secret_ref;
            inner.secret_ref = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = ssl_enabled;
            inner.ssl_enabled = value;
        }
        {
            let value = protection_domain;
            inner.protection_domain = value;
        }
        {
            let value = storage_pool;
            inner.storage_pool = value;
        }
        {
            let value = storage_mode;
            inner.storage_mode = value;
        }
        {
            let value = volume_name;
            inner.volume_name = value;
        }
        {
            let value = fs_type;
            inner.fs_type = value;
        }
        {
            let value = read_only;
            inner.read_only = value;
        }
        Self(inner)
    }

    /// gateway is the host address of the ScaleIO API Gateway.
    #[getter]
    fn gateway(&self) -> ::core::option::Option<::std::string::String> {
        self.0.gateway.clone()
    }

    /// system is the name of the storage system as configured in ScaleIO.
    #[getter]
    fn system(&self) -> ::core::option::Option<::std::string::String> {
        self.0.system.clone()
    }

    /// secretRef references to the secret for ScaleIO user and other
    /// sensitive information. If this is not provided, Login operation will fail.
    #[getter]
    fn secret_ref(&self) -> ::core::option::Option<PyLocalObjectReference> {
        self.0.secret_ref.clone().into_option().map(PyLocalObjectReference::from)
    }

    /// sslEnabled Flag enable/disable SSL communication with Gateway, default false
    /// +optional
    #[getter]
    fn ssl_enabled(&self) -> ::core::option::Option<bool> {
        self.0.ssl_enabled
    }

    /// protectionDomain is the name of the ScaleIO Protection Domain for the configured storage.
    /// +optional
    #[getter]
    fn protection_domain(&self) -> ::core::option::Option<::std::string::String> {
        self.0.protection_domain.clone()
    }

    /// storagePool is the ScaleIO Storage Pool associated with the protection domain.
    /// +optional
    #[getter]
    fn storage_pool(&self) -> ::core::option::Option<::std::string::String> {
        self.0.storage_pool.clone()
    }

    /// storageMode indicates whether the storage for a volume should be ThickProvisioned or ThinProvisioned.
    /// Default is ThinProvisioned.
    /// +optional
    /// +default="ThinProvisioned"
    #[getter]
    fn storage_mode(&self) -> ::core::option::Option<::std::string::String> {
        self.0.storage_mode.clone()
    }

    /// volumeName is the name of a volume already created in the ScaleIO system
    /// that is associated with this volume source.
    #[getter]
    fn volume_name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.volume_name.clone()
    }

    /// fsType is the filesystem type to mount.
    /// Must be a filesystem type supported by the host operating system.
    /// Ex. "ext4", "xfs", "ntfs".
    /// Default is "xfs".
    /// +optional
    /// +default="xfs"
    #[getter]
    fn fs_type(&self) -> ::core::option::Option<::std::string::String> {
        self.0.fs_type.clone()
    }

    /// readOnly Defaults to false (read/write). ReadOnly here will force
    /// the ReadOnly setting in VolumeMounts.
    /// +optional
    #[getter]
    fn read_only(&self) -> ::core::option::Option<bool> {
        self.0.read_only
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("gateway", false),
                ("system", false),
                ("secret_ref", false),
                ("ssl_enabled", false),
                ("protection_domain", false),
                ("storage_pool", false),
                ("storage_mode", false),
                ("volume_name", false),
                ("fs_type", false),
                ("read_only", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::ScaleIOVolumeSource>
for PyScaleIOVolumeSource {
    fn from(value: super::k8s::io::api::core::v1::ScaleIOVolumeSource) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyScaleIOVolumeSource>
for super::k8s::io::api::core::v1::ScaleIOVolumeSource {
    fn from(value: PyScaleIOVolumeSource) -> Self {
        value.0
    }
}

/// SeccompProfile defines a pod/container's seccomp profile settings.
/// Only one profile source may be set.
/// +union
#[::pyo3::pyclass(
    name = "SeccompProfile",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PySeccompProfile(pub super::k8s::io::api::core::v1::SeccompProfile);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PySeccompProfile {
    #[new]
    #[pyo3(signature = (*, r#type = None, localhost_profile = None))]
    fn new(
        r#type: ::core::option::Option<::std::string::String>,
        localhost_profile: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::SeccompProfile as ::core::default::Default>::default();
        {
            let value = r#type;
            inner.r#type = value;
        }
        {
            let value = localhost_profile;
            inner.localhost_profile = value;
        }
        Self(inner)
    }

    /// type indicates which kind of seccomp profile will be applied.
    /// Valid options are:
    ///
    /// Localhost - a profile defined in a file on the node should be used.
    /// RuntimeDefault - the container runtime default profile should be used.
    /// Unconfined - no profile should be applied.
    /// +unionDiscriminator
    #[getter]
    fn r#type(&self) -> ::core::option::Option<::std::string::String> {
        self.0.r#type.clone()
    }

    /// localhostProfile indicates a profile defined in a file on the node should be used.
    /// The profile must be preconfigured on the node to work.
    /// Must be a descending path, relative to the kubelet's configured seccomp profile location.
    /// Must be set if type is "Localhost". Must NOT be set for any other type.
    /// +optional
    #[getter]
    fn localhost_profile(&self) -> ::core::option::Option<::std::string::String> {
        self.0.localhost_profile.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("type", false), ("localhost_profile", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::SeccompProfile>
for PySeccompProfile {
    fn from(value: super::k8s::io::api::core::v1::SeccompProfile) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PySeccompProfile>
for super::k8s::io::api::core::v1::SeccompProfile {
    fn from(value: PySeccompProfile) -> Self {
        value.0
    }
}

/// SecretEnvSource selects a Secret to populate the environment
/// variables with.
///
/// The contents of the target Secret's Data field will represent the
/// key-value pairs as environment variables.
#[::pyo3::pyclass(
    name = "SecretEnvSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PySecretEnvSource(pub super::k8s::io::api::core::v1::SecretEnvSource);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PySecretEnvSource {
    #[new]
    #[pyo3(signature = (*, local_object_reference = None, optional = None))]
    fn new(
        local_object_reference: ::core::option::Option<PyLocalObjectReference>,
        optional: ::core::option::Option<bool>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::SecretEnvSource as ::core::default::Default>::default();
        {
            let value = local_object_reference;
            inner.local_object_reference = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = optional;
            inner.optional = value;
        }
        Self(inner)
    }

    /// The Secret to select from.
    #[getter]
    fn local_object_reference(&self) -> ::core::option::Option<PyLocalObjectReference> {
        self.0
            .local_object_reference
            .clone()
            .into_option()
            .map(PyLocalObjectReference::from)
    }

    /// Specify whether the Secret must be defined
    /// +optional
    #[getter]
    fn optional(&self) -> ::core::option::Option<bool> {
        self.0.optional
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("local_object_reference", false), ("optional", false)],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::SecretEnvSource>
for PySecretEnvSource {
    fn from(value: super::k8s::io::api::core::v1::SecretEnvSource) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PySecretEnvSource>
for super::k8s::io::api::core::v1::SecretEnvSource {
    fn from(value: PySecretEnvSource) -> Self {
        value.0
    }
}

/// SecretKeySelector selects a key of a Secret.
/// +structType=atomic
#[::pyo3::pyclass(
    name = "SecretKeySelector",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PySecretKeySelector(pub super::k8s::io::api::core::v1::SecretKeySelector);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PySecretKeySelector {
    #[new]
    #[pyo3(signature = (*, local_object_reference = None, key = None, optional = None))]
    fn new(
        local_object_reference: ::core::option::Option<PyLocalObjectReference>,
        key: ::core::option::Option<::std::string::String>,
        optional: ::core::option::Option<bool>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::SecretKeySelector as ::core::default::Default>::default();
        {
            let value = local_object_reference;
            inner.local_object_reference = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = key;
            inner.key = value;
        }
        {
            let value = optional;
            inner.optional = value;
        }
        Self(inner)
    }

    /// The name of the secret in the pod's namespace to select from.
    #[getter]
    fn local_object_reference(&self) -> ::core::option::Option<PyLocalObjectReference> {
        self.0
            .local_object_reference
            .clone()
            .into_option()
            .map(PyLocalObjectReference::from)
    }

    /// The key of the secret to select from.  Must be a valid secret key.
    #[getter]
    fn key(&self) -> ::core::option::Option<::std::string::String> {
        self.0.key.clone()
    }

    /// Specify whether the Secret or its key must be defined
    /// +optional
    #[getter]
    fn optional(&self) -> ::core::option::Option<bool> {
        self.0.optional
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("local_object_reference", false), ("key", false), ("optional", false)],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::SecretKeySelector>
for PySecretKeySelector {
    fn from(value: super::k8s::io::api::core::v1::SecretKeySelector) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PySecretKeySelector>
for super::k8s::io::api::core::v1::SecretKeySelector {
    fn from(value: PySecretKeySelector) -> Self {
        value.0
    }
}

/// Adapts a secret into a projected volume.
///
/// The contents of the target Secret's Data field will be presented in a
/// projected volume as files using the keys in the Data field as the file names.
/// Note that this is identical to a secret volume source without the default
/// mode.
#[::pyo3::pyclass(
    name = "SecretProjection",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PySecretProjection(pub super::k8s::io::api::core::v1::SecretProjection);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PySecretProjection {
    #[new]
    #[pyo3(
        signature = (*, local_object_reference = None, items = None, optional = None)
    )]
    fn new(
        local_object_reference: ::core::option::Option<PyLocalObjectReference>,
        items: ::core::option::Option<::std::vec::Vec<PyKeyToPath>>,
        optional: ::core::option::Option<bool>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::SecretProjection as ::core::default::Default>::default();
        {
            let value = local_object_reference;
            inner.local_object_reference = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        if let ::core::option::Option::Some(value) = items {
            inner.items = value.into_iter().map(::core::convert::Into::into).collect();
        }
        {
            let value = optional;
            inner.optional = value;
        }
        Self(inner)
    }

    #[getter]
    fn local_object_reference(&self) -> ::core::option::Option<PyLocalObjectReference> {
        self.0
            .local_object_reference
            .clone()
            .into_option()
            .map(PyLocalObjectReference::from)
    }

    /// items if unspecified, each key-value pair in the Data field of the referenced
    /// Secret will be projected into the volume as a file whose name is the
    /// key and content is the value. If specified, the listed keys will be
    /// projected into the specified paths, and unlisted keys will not be
    /// present. If a key is specified which is not present in the Secret,
    /// the volume setup will error unless it is marked optional. Paths must be
    /// relative and may not contain the '..' path or start with '..'.
    /// +optional
    /// +listType=atomic
    #[getter]
    fn items(&self) -> ::std::vec::Vec<PyKeyToPath> {
        self.0.items.iter().cloned().map(PyKeyToPath::from).collect()
    }

    /// optional field specify whether the Secret or its key must be defined
    /// +optional
    #[getter]
    fn optional(&self) -> ::core::option::Option<bool> {
        self.0.optional
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("local_object_reference", false), ("items", false), ("optional", false)],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::SecretProjection>
for PySecretProjection {
    fn from(value: super::k8s::io::api::core::v1::SecretProjection) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PySecretProjection>
for super::k8s::io::api::core::v1::SecretProjection {
    fn from(value: PySecretProjection) -> Self {
        value.0
    }
}

/// Adapts a Secret into a volume.
///
/// The contents of the target Secret's Data field will be presented in a volume
/// as files using the keys in the Data field as the file names.
/// Secret volumes support ownership management and SELinux relabeling.
#[::pyo3::pyclass(
    name = "SecretVolumeSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PySecretVolumeSource(pub super::k8s::io::api::core::v1::SecretVolumeSource);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PySecretVolumeSource {
    #[new]
    #[pyo3(
        signature = (
            *,
            secret_name = None,
            items = None,
            default_mode = None,
            optional = None
        )
    )]
    fn new(
        secret_name: ::core::option::Option<::std::string::String>,
        items: ::core::option::Option<::std::vec::Vec<PyKeyToPath>>,
        default_mode: ::core::option::Option<i32>,
        optional: ::core::option::Option<bool>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::SecretVolumeSource as ::core::default::Default>::default();
        {
            let value = secret_name;
            inner.secret_name = value;
        }
        if let ::core::option::Option::Some(value) = items {
            inner.items = value.into_iter().map(::core::convert::Into::into).collect();
        }
        {
            let value = default_mode;
            inner.default_mode = value;
        }
        {
            let value = optional;
            inner.optional = value;
        }
        Self(inner)
    }

    /// secretName is the name of the secret in the pod's namespace to use.
    /// More info: https://kubernetes.io/docs/concepts/storage/volumes#secret
    /// +optional
    #[getter]
    fn secret_name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.secret_name.clone()
    }

    /// items If unspecified, each key-value pair in the Data field of the referenced
    /// Secret will be projected into the volume as a file whose name is the
    /// key and content is the value. If specified, the listed keys will be
    /// projected into the specified paths, and unlisted keys will not be
    /// present. If a key is specified which is not present in the Secret,
    /// the volume setup will error unless it is marked optional. Paths must be
    /// relative and may not contain the '..' path or start with '..'.
    /// +optional
    /// +listType=atomic
    #[getter]
    fn items(&self) -> ::std::vec::Vec<PyKeyToPath> {
        self.0.items.iter().cloned().map(PyKeyToPath::from).collect()
    }

    /// defaultMode is Optional: mode bits used to set permissions on created files by default.
    /// Must be an octal value between 0000 and 0777 or a decimal value between 0 and 511.
    /// YAML accepts both octal and decimal values, JSON requires decimal values
    /// for mode bits. Defaults to 0644.
    /// Directories within the path are not affected by this setting.
    /// This might be in conflict with other options that affect the file
    /// mode, like fsGroup, and the result can be other mode bits set.
    /// +optional
    #[getter]
    fn default_mode(&self) -> ::core::option::Option<i32> {
        self.0.default_mode
    }

    /// optional field specify whether the Secret or its keys must be defined
    /// +optional
    #[getter]
    fn optional(&self) -> ::core::option::Option<bool> {
        self.0.optional
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("secret_name", false),
                ("items", false),
                ("default_mode", false),
                ("optional", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::SecretVolumeSource>
for PySecretVolumeSource {
    fn from(value: super::k8s::io::api::core::v1::SecretVolumeSource) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PySecretVolumeSource>
for super::k8s::io::api::core::v1::SecretVolumeSource {
    fn from(value: PySecretVolumeSource) -> Self {
        value.0
    }
}

/// SecurityContext holds security configuration that will be applied to a container.
/// Some fields are present in both SecurityContext and PodSecurityContext.  When both
/// are set, the values in SecurityContext take precedence.
#[::pyo3::pyclass(
    name = "SecurityContext",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PySecurityContext(pub super::k8s::io::api::core::v1::SecurityContext);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PySecurityContext {
    #[new]
    #[pyo3(
        signature = (
            *,
            capabilities = None,
            privileged = None,
            se_linux_options = None,
            windows_options = None,
            run_as_user = None,
            run_as_group = None,
            run_as_non_root = None,
            read_only_root_filesystem = None,
            allow_privilege_escalation = None,
            proc_mount = None,
            seccomp_profile = None,
            app_armor_profile = None
        )
    )]
    fn new(
        capabilities: ::core::option::Option<PyCapabilities>,
        privileged: ::core::option::Option<bool>,
        se_linux_options: ::core::option::Option<PySELinuxOptions>,
        windows_options: ::core::option::Option<PyWindowsSecurityContextOptions>,
        run_as_user: ::core::option::Option<i64>,
        run_as_group: ::core::option::Option<i64>,
        run_as_non_root: ::core::option::Option<bool>,
        read_only_root_filesystem: ::core::option::Option<bool>,
        allow_privilege_escalation: ::core::option::Option<bool>,
        proc_mount: ::core::option::Option<::std::string::String>,
        seccomp_profile: ::core::option::Option<PySeccompProfile>,
        app_armor_profile: ::core::option::Option<PyAppArmorProfile>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::SecurityContext as ::core::default::Default>::default();
        {
            let value = capabilities;
            inner.capabilities = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = privileged;
            inner.privileged = value;
        }
        {
            let value = se_linux_options;
            inner.se_linux_options = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = windows_options;
            inner.windows_options = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = run_as_user;
            inner.run_as_user = value;
        }
        {
            let value = run_as_group;
            inner.run_as_group = value;
        }
        {
            let value = run_as_non_root;
            inner.run_as_non_root = value;
        }
        {
            let value = read_only_root_filesystem;
            inner.read_only_root_filesystem = value;
        }
        {
            let value = allow_privilege_escalation;
            inner.allow_privilege_escalation = value;
        }
        {
            let value = proc_mount;
            inner.proc_mount = value;
        }
        {
            let value = seccomp_profile;
            inner.seccomp_profile = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = app_armor_profile;
            inner.app_armor_profile = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        Self(inner)
    }

    /// The capabilities to add/drop when running containers.
    /// Defaults to the default set of capabilities granted by the container runtime.
    /// Note that this field cannot be set when spec.os.name is windows.
    /// +optional
    #[getter]
    fn capabilities(&self) -> ::core::option::Option<PyCapabilities> {
        self.0.capabilities.clone().into_option().map(PyCapabilities::from)
    }

    /// Run container in privileged mode.
    /// Processes in privileged containers are essentially equivalent to root on the host.
    /// Defaults to false.
    /// Note that this field cannot be set when spec.os.name is windows.
    /// +optional
    #[getter]
    fn privileged(&self) -> ::core::option::Option<bool> {
        self.0.privileged
    }

    /// The SELinux context to be applied to the container.
    /// If unspecified, the container runtime will allocate a random SELinux context for each
    /// container.  May also be set in PodSecurityContext.  If set in both SecurityContext and
    /// PodSecurityContext, the value specified in SecurityContext takes precedence.
    /// Note that this field cannot be set when spec.os.name is windows.
    /// +optional
    #[getter]
    fn se_linux_options(&self) -> ::core::option::Option<PySELinuxOptions> {
        self.0.se_linux_options.clone().into_option().map(PySELinuxOptions::from)
    }

    /// The Windows specific settings applied to all containers.
    /// If unspecified, the options from the PodSecurityContext will be used.
    /// If set in both SecurityContext and PodSecurityContext, the value specified in SecurityContext takes precedence.
    /// Note that this field cannot be set when spec.os.name is linux.
    /// +optional
    #[getter]
    fn windows_options(
        &self,
    ) -> ::core::option::Option<PyWindowsSecurityContextOptions> {
        self.0
            .windows_options
            .clone()
            .into_option()
            .map(PyWindowsSecurityContextOptions::from)
    }

    /// The UID to run the entrypoint of the container process.
    /// Defaults to user specified in image metadata if unspecified.
    /// May also be set in PodSecurityContext.  If set in both SecurityContext and
    /// PodSecurityContext, the value specified in SecurityContext takes precedence.
    /// Note that this field cannot be set when spec.os.name is windows.
    /// +optional
    #[getter]
    fn run_as_user(&self) -> ::core::option::Option<i64> {
        self.0.run_as_user
    }

    /// The GID to run the entrypoint of the container process.
    /// Uses runtime default if unset.
    /// May also be set in PodSecurityContext.  If set in both SecurityContext and
    /// PodSecurityContext, the value specified in SecurityContext takes precedence.
    /// Note that this field cannot be set when spec.os.name is windows.
    /// +optional
    #[getter]
    fn run_as_group(&self) -> ::core::option::Option<i64> {
        self.0.run_as_group
    }

    /// Indicates that the container must run as a non-root user.
    /// If true, the Kubelet will validate the image at runtime to ensure that it
    /// does not run as UID 0 (root) and fail to start the container if it does.
    /// If unset or false, no such validation will be performed.
    /// May also be set in PodSecurityContext.  If set in both SecurityContext and
    /// PodSecurityContext, the value specified in SecurityContext takes precedence.
    /// +optional
    #[getter]
    fn run_as_non_root(&self) -> ::core::option::Option<bool> {
        self.0.run_as_non_root
    }

    /// Whether this container has a read-only root filesystem.
    /// Default is false.
    /// Note that this field cannot be set when spec.os.name is windows.
    /// +optional
    #[getter]
    fn read_only_root_filesystem(&self) -> ::core::option::Option<bool> {
        self.0.read_only_root_filesystem
    }

    /// AllowPrivilegeEscalation controls whether a process can gain more
    /// privileges than its parent process. This bool directly controls if
    /// the no_new_privs flag will be set on the container process.
    /// AllowPrivilegeEscalation is true always when the container is:
    /// 1) run as Privileged
    /// 2) has CAP_SYS_ADMIN
    /// Note that this field cannot be set when spec.os.name is windows.
    /// +optional
    #[getter]
    fn allow_privilege_escalation(&self) -> ::core::option::Option<bool> {
        self.0.allow_privilege_escalation
    }

    /// procMount denotes the type of proc mount to use for the containers.
    /// The default value is Default which uses the container runtime defaults for
    /// readonly paths and masked paths.
    /// Note that this field cannot be set when spec.os.name is windows.
    /// +optional
    #[getter]
    fn proc_mount(&self) -> ::core::option::Option<::std::string::String> {
        self.0.proc_mount.clone()
    }

    /// The seccomp options to use by this container. If seccomp options are
    /// provided at both the pod & container level, the container options
    /// override the pod options.
    /// Note that this field cannot be set when spec.os.name is windows.
    /// +optional
    #[getter]
    fn seccomp_profile(&self) -> ::core::option::Option<PySeccompProfile> {
        self.0.seccomp_profile.clone().into_option().map(PySeccompProfile::from)
    }

    /// appArmorProfile is the AppArmor options to use by this container. If set, this profile
    /// overrides the pod's appArmorProfile.
    /// Note that this field cannot be set when spec.os.name is windows.
    /// +optional
    #[getter]
    fn app_armor_profile(&self) -> ::core::option::Option<PyAppArmorProfile> {
        self.0.app_armor_profile.clone().into_option().map(PyAppArmorProfile::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("capabilities", false),
                ("privileged", false),
                ("se_linux_options", false),
                ("windows_options", false),
                ("run_as_user", false),
                ("run_as_group", false),
                ("run_as_non_root", false),
                ("read_only_root_filesystem", false),
                ("allow_privilege_escalation", false),
                ("proc_mount", false),
                ("seccomp_profile", false),
                ("app_armor_profile", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::SecurityContext>
for PySecurityContext {
    fn from(value: super::k8s::io::api::core::v1::SecurityContext) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PySecurityContext>
for super::k8s::io::api::core::v1::SecurityContext {
    fn from(value: PySecurityContext) -> Self {
        value.0
    }
}

/// Service is a named abstraction of software service (for example, mysql) consisting of local port
/// (for example 3306) that the proxy listens on, and the selector that determines which pods
/// will answer requests sent through the proxy.
#[::pyo3::pyclass(
    name = "Service",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyService(pub super::k8s::io::api::core::v1::Service);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyService {
    /// Standard object's metadata.
    /// More info: https://git.k8s.io/community/contributors/devel/sig-architecture/api-conventions.md#metadata
    /// +optional
    #[getter]
    fn metadata(&self) -> ::core::option::Option<PyObjectMeta> {
        self.0.metadata.clone().into_option().map(PyObjectMeta::from)
    }

    /// Spec defines the behavior of a service.
    /// https://git.k8s.io/community/contributors/devel/sig-architecture/api-conventions.md#spec-and-status
    /// +optional
    #[getter]
    fn spec(&self) -> ::core::option::Option<PyServiceSpec> {
        self.0.spec.clone().into_option().map(PyServiceSpec::from)
    }

    /// Most recently observed status of the service.
    /// Populated by the system.
    /// Read-only.
    /// More info: https://git.k8s.io/community/contributors/devel/sig-architecture/api-conventions.md#spec-and-status
    /// +optional
    #[getter]
    fn status(&self) -> ::core::option::Option<PyServiceStatus> {
        self.0.status.clone().into_option().map(PyServiceStatus::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("metadata", false), ("spec", false), ("status", false)],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::Service> for PyService {
    fn from(value: super::k8s::io::api::core::v1::Service) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyService> for super::k8s::io::api::core::v1::Service {
    fn from(value: PyService) -> Self {
        value.0
    }
}

/// ServiceAccountTokenProjection represents a projected service account token
/// volume. This projection can be used to insert a service account token into
/// the pods runtime filesystem for use against APIs (Kubernetes API Server or
/// otherwise).
#[::pyo3::pyclass(
    name = "ServiceAccountTokenProjection",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyServiceAccountTokenProjection(
    pub super::k8s::io::api::core::v1::ServiceAccountTokenProjection,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyServiceAccountTokenProjection {
    #[new]
    #[pyo3(signature = (*, audience = None, expiration_seconds = None, path = None))]
    fn new(
        audience: ::core::option::Option<::std::string::String>,
        expiration_seconds: ::core::option::Option<i64>,
        path: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::ServiceAccountTokenProjection as ::core::default::Default>::default();
        {
            let value = audience;
            inner.audience = value;
        }
        {
            let value = expiration_seconds;
            inner.expiration_seconds = value;
        }
        {
            let value = path;
            inner.path = value;
        }
        Self(inner)
    }

    /// audience is the intended audience of the token. A recipient of a token
    /// must identify itself with an identifier specified in the audience of the
    /// token, and otherwise should reject the token. The audience defaults to the
    /// identifier of the apiserver.
    /// +optional
    #[getter]
    fn audience(&self) -> ::core::option::Option<::std::string::String> {
        self.0.audience.clone()
    }

    /// expirationSeconds is the requested duration of validity of the service
    /// account token. As the token approaches expiration, the kubelet volume
    /// plugin will proactively rotate the service account token. The kubelet will
    /// start trying to rotate the token if the token is older than 80 percent of
    /// its time to live or if the token is older than 24 hours.Defaults to 1 hour
    /// and must be at least 10 minutes.
    /// +optional
    #[getter]
    fn expiration_seconds(&self) -> ::core::option::Option<i64> {
        self.0.expiration_seconds
    }

    /// path is the path relative to the mount point of the file to project the
    /// token into.
    #[getter]
    fn path(&self) -> ::core::option::Option<::std::string::String> {
        self.0.path.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("audience", false), ("expiration_seconds", false), ("path", false)],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::ServiceAccountTokenProjection>
for PyServiceAccountTokenProjection {
    fn from(
        value: super::k8s::io::api::core::v1::ServiceAccountTokenProjection,
    ) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyServiceAccountTokenProjection>
for super::k8s::io::api::core::v1::ServiceAccountTokenProjection {
    fn from(value: PyServiceAccountTokenProjection) -> Self {
        value.0
    }
}

/// ServicePort contains information on service's port.
#[::pyo3::pyclass(
    name = "ServicePort",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyServicePort(pub super::k8s::io::api::core::v1::ServicePort);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyServicePort {
    /// The name of this port within the service. This must be a DNS_LABEL.
    /// All ports within a ServiceSpec must have unique names. When considering
    /// the endpoints for a Service, this must match the 'name' field in the
    /// EndpointPort.
    /// Optional if only one ServicePort is defined on this service.
    /// +optional
    #[getter]
    fn name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.name.clone()
    }

    /// The IP protocol for this port. Supports "TCP", "UDP", and "SCTP".
    /// Default is TCP.
    /// +default="TCP"
    /// +optional
    #[getter]
    fn protocol(&self) -> ::core::option::Option<::std::string::String> {
        self.0.protocol.clone()
    }

    /// The application protocol for this port.
    /// This is used as a hint for implementations to offer richer behavior for protocols that they understand.
    /// This field follows standard Kubernetes label syntax.
    /// Valid values are either:
    ///
    /// * Un-prefixed protocol names - reserved for IANA standard service names (as per
    /// RFC-6335 and https://www.iana.org/assignments/service-names).
    ///
    /// * Kubernetes-defined prefixed names:
    /// * 'kubernetes.io/h2c' - HTTP/2 prior knowledge over cleartext as described in https://www.rfc-editor.org/rfc/rfc9113.html#name-starting-http-2-with-prior-
    /// * 'kubernetes.io/ws'  - WebSocket over cleartext as described in https://www.rfc-editor.org/rfc/rfc6455
    /// * 'kubernetes.io/wss' - WebSocket over TLS as described in https://www.rfc-editor.org/rfc/rfc6455
    ///
    /// * Other protocols should use implementation-defined prefixed names such as
    /// mycompany.com/my-custom-protocol.
    /// +optional
    #[getter]
    fn app_protocol(&self) -> ::core::option::Option<::std::string::String> {
        self.0.app_protocol.clone()
    }

    /// The port that will be exposed by this service.
    #[getter]
    fn port(&self) -> ::core::option::Option<i32> {
        self.0.port
    }

    /// Number or name of the port to access on the pods targeted by the service.
    /// Number must be in the range 1 to 65535. Name must be an IANA_SVC_NAME.
    /// If this is a string, it will be looked up as a named port in the
    /// target Pod's container ports. If this is not specified, the value
    /// of the 'port' field is used (an identity map).
    /// This field is ignored for services with clusterIP=None, and should be
    /// omitted or set equal to the 'port' field.
    /// More info: https://kubernetes.io/docs/concepts/services-networking/service/#defining-a-service
    /// +optional
    #[getter]
    fn target_port(&self) -> ::core::option::Option<PyIntOrString> {
        self.0.target_port.clone().into_option().map(PyIntOrString::from)
    }

    /// The port on each node on which this service is exposed when type is
    /// NodePort or LoadBalancer.  Usually assigned by the system. If a value is
    /// specified, in-range, and not in use it will be used, otherwise the
    /// operation will fail.  If not specified, a port will be allocated if this
    /// Service requires one.  If this field is specified when creating a
    /// Service which does not need it, creation will fail. This field will be
    /// wiped when updating a Service to no longer need it (e.g. changing type
    /// from NodePort to ClusterIP).
    /// More info: https://kubernetes.io/docs/concepts/services-networking/service/#type-nodeport
    /// +optional
    #[getter]
    fn node_port(&self) -> ::core::option::Option<i32> {
        self.0.node_port
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("name", false),
                ("protocol", false),
                ("app_protocol", false),
                ("port", false),
                ("target_port", false),
                ("node_port", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::ServicePort>
for PyServicePort {
    fn from(value: super::k8s::io::api::core::v1::ServicePort) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyServicePort>
for super::k8s::io::api::core::v1::ServicePort {
    fn from(value: PyServicePort) -> Self {
        value.0
    }
}

/// ServiceSpec describes the attributes that a user creates on a service.
#[::pyo3::pyclass(
    name = "ServiceSpec",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyServiceSpec(pub super::k8s::io::api::core::v1::ServiceSpec);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyServiceSpec {
    /// The list of ports that are exposed by this service.
    /// More info: https://kubernetes.io/docs/concepts/services-networking/service/#virtual-ips-and-service-proxies
    /// +patchMergeKey=port
    /// +patchStrategy=merge
    /// +listType=map
    /// +listMapKey=port
    /// +listMapKey=protocol
    #[getter]
    fn ports(&self) -> ::std::vec::Vec<PyServicePort> {
        self.0.ports.iter().cloned().map(PyServicePort::from).collect()
    }

    /// Route service traffic to pods with label keys and values matching this
    /// selector. If empty or not present, the service is assumed to have an
    /// external process managing its endpoints, which Kubernetes will not
    /// modify. Only applies to types ClusterIP, NodePort, and LoadBalancer.
    /// Ignored if type is ExternalName.
    /// More info: https://kubernetes.io/docs/concepts/services-networking/service/
    /// +optional
    /// +mapType=atomic
    #[getter]
    fn selector(
        &self,
    ) -> ::std::collections::HashMap<::std::string::String, ::std::string::String> {
        self.0
            .selector
            .iter()
            .map(|(k, v)| (
                ::core::clone::Clone::clone(k),
                ::core::clone::Clone::clone(v),
            ))
            .collect()
    }

    /// clusterIP is the IP address of the service and is usually assigned
    /// randomly. If an address is specified manually, is in-range (as per
    /// system configuration), and is not in use, it will be allocated to the
    /// service; otherwise creation of the service will fail. This field may not
    /// be changed through updates unless the type field is also being changed
    /// to ExternalName (which requires this field to be blank) or the type
    /// field is being changed from ExternalName (in which case this field may
    /// optionally be specified, as describe above).  Valid values are "None",
    /// empty string (""), or a valid IP address. Setting this to "None" makes a
    /// "headless service" (no virtual IP), which is useful when direct endpoint
    /// connections are preferred and proxying is not required.  Only applies to
    /// types ClusterIP, NodePort, and LoadBalancer. If this field is specified
    /// when creating a Service of type ExternalName, creation will fail. This
    /// field will be wiped when updating a Service to type ExternalName.
    /// More info: https://kubernetes.io/docs/concepts/services-networking/service/#virtual-ips-and-service-proxies
    /// +optional
    #[getter]
    fn cluster_ip(&self) -> ::core::option::Option<::std::string::String> {
        self.0.cluster_ip.clone()
    }

    /// ClusterIPs is a list of IP addresses assigned to this service, and are
    /// usually assigned randomly.  If an address is specified manually, is
    /// in-range (as per system configuration), and is not in use, it will be
    /// allocated to the service; otherwise creation of the service will fail.
    /// This field may not be changed through updates unless the type field is
    /// also being changed to ExternalName (which requires this field to be
    /// empty) or the type field is being changed from ExternalName (in which
    /// case this field may optionally be specified, as describe above).  Valid
    /// values are "None", empty string (""), or a valid IP address.  Setting
    /// this to "None" makes a "headless service" (no virtual IP), which is
    /// useful when direct endpoint connections are preferred and proxying is
    /// not required.  Only applies to types ClusterIP, NodePort, and
    /// LoadBalancer. If this field is specified when creating a Service of type
    /// ExternalName, creation will fail. This field will be wiped when updating
    /// a Service to type ExternalName.  If this field is not specified, it will
    /// be initialized from the clusterIP field.  If this field is specified,
    /// clients must ensure that clusterIPs[0] and clusterIP have the same
    /// value.
    ///
    /// This field may hold a maximum of two entries (dual-stack IPs, in either order).
    /// These IPs must correspond to the values of the ipFamilies field. Both
    /// clusterIPs and ipFamilies are governed by the ipFamilyPolicy field.
    /// More info: https://kubernetes.io/docs/concepts/services-networking/service/#virtual-ips-and-service-proxies
    /// +listType=atomic
    /// +optional
    #[getter]
    fn cluster_ips(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.cluster_i_ps.clone()
    }

    /// type determines how the Service is exposed. Defaults to ClusterIP. Valid
    /// options are ExternalName, ClusterIP, NodePort, and LoadBalancer.
    /// "ClusterIP" allocates a cluster-internal IP address for load-balancing
    /// to endpoints. Endpoints are determined by the selector or if that is not
    /// specified, by manual construction of an Endpoints object or
    /// EndpointSlice objects. If clusterIP is "None", no virtual IP is
    /// allocated and the endpoints are published as a set of endpoints rather
    /// than a virtual IP.
    /// "NodePort" builds on ClusterIP and allocates a port on every node which
    /// routes to the same endpoints as the clusterIP.
    /// "LoadBalancer" builds on NodePort and creates an external load-balancer
    /// (if supported in the current cloud) which routes to the same endpoints
    /// as the clusterIP.
    /// "ExternalName" aliases this service to the specified externalName.
    /// Several other fields do not apply to ExternalName services.
    /// More info: https://kubernetes.io/docs/concepts/services-networking/service/#publishing-services-service-types
    /// +optional
    #[getter]
    fn r#type(&self) -> ::core::option::Option<::std::string::String> {
        self.0.r#type.clone()
    }

    /// externalIPs is a list of IP addresses for which nodes in the cluster
    /// will also accept traffic for this service.  These IPs are not managed by
    /// Kubernetes.  The user is responsible for ensuring that traffic arrives
    /// at a node with this IP.  A common example is external load-balancers
    /// that are not part of the Kubernetes system.
    /// +optional
    /// +listType=atomic
    #[getter]
    fn external_ips(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.external_i_ps.clone()
    }

    /// Supports "ClientIP" and "None". Used to maintain session affinity.
    /// Enable client IP based session affinity.
    /// Must be ClientIP or None.
    /// Defaults to None.
    /// More info: https://kubernetes.io/docs/concepts/services-networking/service/#virtual-ips-and-service-proxies
    /// +optional
    #[getter]
    fn session_affinity(&self) -> ::core::option::Option<::std::string::String> {
        self.0.session_affinity.clone()
    }

    /// Only applies to Service Type: LoadBalancer.
    /// This feature depends on whether the underlying cloud-provider supports specifying
    /// the loadBalancerIP when a load balancer is created.
    /// This field will be ignored if the cloud-provider does not support the feature.
    /// Deprecated: This field was under-specified and its meaning varies across implementations.
    /// Using it is non-portable and it may not support dual-stack.
    /// Users are encouraged to use implementation-specific annotations when available.
    /// +optional
    #[getter]
    fn load_balancer_ip(&self) -> ::core::option::Option<::std::string::String> {
        self.0.load_balancer_ip.clone()
    }

    /// If specified and supported by the platform, this will restrict traffic through the cloud-provider
    /// load-balancer will be restricted to the specified client IPs. This field will be ignored if the
    /// cloud-provider does not support the feature."
    /// More info: https://kubernetes.io/docs/tasks/access-application-cluster/create-external-load-balancer/
    /// +optional
    /// +listType=atomic
    #[getter]
    fn load_balancer_source_ranges(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.load_balancer_source_ranges.clone()
    }

    /// externalName is the external reference that discovery mechanisms will
    /// return as an alias for this service (e.g. a DNS CNAME record). No
    /// proxying will be involved.  Must be a lowercase RFC-1123 hostname
    /// (https://tools.ietf.org/html/rfc1123) and requires `type` to be "ExternalName".
    /// +optional
    #[getter]
    fn external_name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.external_name.clone()
    }

    /// externalTrafficPolicy describes how nodes distribute service traffic they
    /// receive on one of the Service's "externally-facing" addresses (NodePorts,
    /// ExternalIPs, and LoadBalancer IPs). If set to "Local", the proxy will configure
    /// the service in a way that assumes that external load balancers will take care
    /// of balancing the service traffic between nodes, and so each node will deliver
    /// traffic only to the node-local endpoints of the service, without masquerading
    /// the client source IP. (Traffic mistakenly sent to a node with no endpoints will
    /// be dropped.) The default value, "Cluster", uses the standard behavior of
    /// routing to all endpoints evenly (possibly modified by topology and other
    /// features). Note that traffic sent to an External IP or LoadBalancer IP from
    /// within the cluster will always get "Cluster" semantics, but clients sending to
    /// a NodePort from within the cluster may need to take traffic policy into account
    /// when picking a node.
    /// +optional
    #[getter]
    fn external_traffic_policy(&self) -> ::core::option::Option<::std::string::String> {
        self.0.external_traffic_policy.clone()
    }

    /// healthCheckNodePort specifies the healthcheck nodePort for the service.
    /// This only applies when type is set to LoadBalancer and
    /// externalTrafficPolicy is set to Local. If a value is specified, is
    /// in-range, and is not in use, it will be used.  If not specified, a value
    /// will be automatically allocated.  External systems (e.g. load-balancers)
    /// can use this port to determine if a given node holds endpoints for this
    /// service or not.  If this field is specified when creating a Service
    /// which does not need it, creation will fail. This field will be wiped
    /// when updating a Service to no longer need it (e.g. changing type).
    /// This field cannot be updated once set.
    /// +optional
    #[getter]
    fn health_check_node_port(&self) -> ::core::option::Option<i32> {
        self.0.health_check_node_port
    }

    /// publishNotReadyAddresses indicates that any agent which deals with endpoints for this
    /// Service should disregard any indications of ready/not-ready.
    /// The primary use case for setting this field is for a StatefulSet's Headless Service to
    /// propagate SRV DNS records for its Pods for the purpose of peer discovery.
    /// The Kubernetes controllers that generate Endpoints and EndpointSlice resources for
    /// Services interpret this to mean that all endpoints are considered "ready" even if the
    /// Pods themselves are not. Agents which consume only Kubernetes generated endpoints
    /// through the Endpoints or EndpointSlice resources can safely assume this behavior.
    /// +optional
    #[getter]
    fn publish_not_ready_addresses(&self) -> ::core::option::Option<bool> {
        self.0.publish_not_ready_addresses
    }

    /// sessionAffinityConfig contains the configurations of session affinity.
    /// +optional
    #[getter]
    fn session_affinity_config(
        &self,
    ) -> ::core::option::Option<PySessionAffinityConfig> {
        self.0
            .session_affinity_config
            .clone()
            .into_option()
            .map(PySessionAffinityConfig::from)
    }

    /// IPFamilies is a list of IP families (e.g. IPv4, IPv6) assigned to this
    /// service. This field is usually assigned automatically based on cluster
    /// configuration and the ipFamilyPolicy field. If this field is specified
    /// manually, the requested family is available in the cluster,
    /// and ipFamilyPolicy allows it, it will be used; otherwise creation of
    /// the service will fail. This field is conditionally mutable: it allows
    /// for adding or removing a secondary IP family, but it does not allow
    /// changing the primary IP family of the Service. Valid values are "IPv4"
    /// and "IPv6".  This field only applies to Services of types ClusterIP,
    /// NodePort, and LoadBalancer, and does apply to "headless" services.
    /// This field will be wiped when updating a Service to type ExternalName.
    ///
    /// This field may hold a maximum of two entries (dual-stack families, in
    /// either order).  These families must correspond to the values of the
    /// clusterIPs field, if specified. Both clusterIPs and ipFamilies are
    /// governed by the ipFamilyPolicy field.
    /// +listType=atomic
    /// +optional
    #[getter]
    fn ip_families(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.ip_families.clone()
    }

    /// IPFamilyPolicy represents the dual-stack-ness requested or required by
    /// this Service. If there is no value provided, then this field will be set
    /// to SingleStack. Services can be "SingleStack" (a single IP family),
    /// "PreferDualStack" (two IP families on dual-stack configured clusters or
    /// a single IP family on single-stack clusters), or "RequireDualStack"
    /// (two IP families on dual-stack configured clusters, otherwise fail). The
    /// ipFamilies and clusterIPs fields depend on the value of this field. This
    /// field will be wiped when updating a service to type ExternalName.
    /// +optional
    #[getter]
    fn ip_family_policy(&self) -> ::core::option::Option<::std::string::String> {
        self.0.ip_family_policy.clone()
    }

    /// allocateLoadBalancerNodePorts defines if NodePorts will be automatically
    /// allocated for services with type LoadBalancer.  Default is "true". It
    /// may be set to "false" if the cluster load-balancer does not rely on
    /// NodePorts.  If the caller requests specific NodePorts (by specifying a
    /// value), those requests will be respected, regardless of this field.
    /// This field may only be set for services with type LoadBalancer and will
    /// be cleared if the type is changed to any other type.
    /// +optional
    #[getter]
    fn allocate_load_balancer_node_ports(&self) -> ::core::option::Option<bool> {
        self.0.allocate_load_balancer_node_ports
    }

    /// loadBalancerClass is the class of the load balancer implementation this Service belongs to.
    /// If specified, the value of this field must be a label-style identifier, with an optional prefix,
    /// e.g. "internal-vip" or "example.com/internal-vip". Unprefixed names are reserved for end-users.
    /// This field can only be set when the Service type is 'LoadBalancer'. If not set, the default load
    /// balancer implementation is used, today this is typically done through the cloud provider integration,
    /// but should apply for any default implementation. If set, it is assumed that a load balancer
    /// implementation is watching for Services with a matching class. Any default load balancer
    /// implementation (e.g. cloud providers) should ignore Services that set this field.
    /// This field can only be set when creating or updating a Service to type 'LoadBalancer'.
    /// Once set, it can not be changed. This field will be wiped when a service is updated to a non 'LoadBalancer' type.
    /// +optional
    #[getter]
    fn load_balancer_class(&self) -> ::core::option::Option<::std::string::String> {
        self.0.load_balancer_class.clone()
    }

    /// InternalTrafficPolicy describes how nodes distribute service traffic they
    /// receive on the ClusterIP. If set to "Local", the proxy will assume that pods
    /// only want to talk to endpoints of the service on the same node as the pod,
    /// dropping the traffic if there are no local endpoints. The default value,
    /// "Cluster", uses the standard behavior of routing to all endpoints evenly
    /// (possibly modified by topology and other features).
    /// +optional
    #[getter]
    fn internal_traffic_policy(&self) -> ::core::option::Option<::std::string::String> {
        self.0.internal_traffic_policy.clone()
    }

    /// TrafficDistribution offers a way to express preferences for how traffic
    /// is distributed to Service endpoints. Implementations can use this field
    /// as a hint, but are not required to guarantee strict adherence. If the
    /// field is not set, the implementation will apply its default routing
    /// strategy. If set to "PreferClose", implementations should prioritize
    /// endpoints that are in the same zone.
    /// +optional
    #[getter]
    fn traffic_distribution(&self) -> ::core::option::Option<::std::string::String> {
        self.0.traffic_distribution.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("ports", false),
                ("selector", false),
                ("cluster_ip", false),
                ("cluster_ips", false),
                ("type", false),
                ("external_ips", false),
                ("session_affinity", false),
                ("load_balancer_ip", false),
                ("load_balancer_source_ranges", false),
                ("external_name", false),
                ("external_traffic_policy", false),
                ("health_check_node_port", false),
                ("publish_not_ready_addresses", false),
                ("session_affinity_config", false),
                ("ip_families", false),
                ("ip_family_policy", false),
                ("allocate_load_balancer_node_ports", false),
                ("load_balancer_class", false),
                ("internal_traffic_policy", false),
                ("traffic_distribution", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::ServiceSpec>
for PyServiceSpec {
    fn from(value: super::k8s::io::api::core::v1::ServiceSpec) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyServiceSpec>
for super::k8s::io::api::core::v1::ServiceSpec {
    fn from(value: PyServiceSpec) -> Self {
        value.0
    }
}

/// ServiceStatus represents the current status of a service.
#[::pyo3::pyclass(
    name = "ServiceStatus",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyServiceStatus(pub super::k8s::io::api::core::v1::ServiceStatus);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyServiceStatus {
    /// LoadBalancer contains the current status of the load-balancer,
    /// if one is present.
    /// +optional
    #[getter]
    fn load_balancer(&self) -> ::core::option::Option<PyLoadBalancerStatus> {
        self.0.load_balancer.clone().into_option().map(PyLoadBalancerStatus::from)
    }

    /// Current service state
    /// +optional
    /// +patchMergeKey=type
    /// +patchStrategy=merge
    /// +listType=map
    /// +listMapKey=type
    #[getter]
    fn conditions(&self) -> ::std::vec::Vec<PyCondition> {
        self.0.conditions.iter().cloned().map(PyCondition::from).collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("load_balancer", false), ("conditions", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::ServiceStatus>
for PyServiceStatus {
    fn from(value: super::k8s::io::api::core::v1::ServiceStatus) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyServiceStatus>
for super::k8s::io::api::core::v1::ServiceStatus {
    fn from(value: PyServiceStatus) -> Self {
        value.0
    }
}

/// SessionAffinityConfig represents the configurations of session affinity.
#[::pyo3::pyclass(
    name = "SessionAffinityConfig",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PySessionAffinityConfig(
    pub super::k8s::io::api::core::v1::SessionAffinityConfig,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PySessionAffinityConfig {
    /// clientIP contains the configurations of Client IP based session affinity.
    /// +optional
    #[getter]
    fn client_ip(&self) -> ::core::option::Option<PyClientIPConfig> {
        self.0.client_ip.clone().into_option().map(PyClientIPConfig::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("client_ip", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::SessionAffinityConfig>
for PySessionAffinityConfig {
    fn from(value: super::k8s::io::api::core::v1::SessionAffinityConfig) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PySessionAffinityConfig>
for super::k8s::io::api::core::v1::SessionAffinityConfig {
    fn from(value: PySessionAffinityConfig) -> Self {
        value.0
    }
}

/// SleepAction describes a "sleep" action.
#[::pyo3::pyclass(
    name = "SleepAction",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PySleepAction(pub super::k8s::io::api::core::v1::SleepAction);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PySleepAction {
    #[new]
    #[pyo3(signature = (*, seconds = None))]
    fn new(seconds: ::core::option::Option<i64>) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::SleepAction as ::core::default::Default>::default();
        {
            let value = seconds;
            inner.seconds = value;
        }
        Self(inner)
    }

    /// Seconds is the number of seconds to sleep.
    #[getter]
    fn seconds(&self) -> ::core::option::Option<i64> {
        self.0.seconds
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("seconds", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::SleepAction>
for PySleepAction {
    fn from(value: super::k8s::io::api::core::v1::SleepAction) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PySleepAction>
for super::k8s::io::api::core::v1::SleepAction {
    fn from(value: PySleepAction) -> Self {
        value.0
    }
}

/// Represents a StorageOS persistent volume resource.
#[::pyo3::pyclass(
    name = "StorageOSVolumeSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyStorageOSVolumeSource(
    pub super::k8s::io::api::core::v1::StorageOSVolumeSource,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyStorageOSVolumeSource {
    #[new]
    #[pyo3(
        signature = (
            *,
            volume_name = None,
            volume_namespace = None,
            fs_type = None,
            read_only = None,
            secret_ref = None
        )
    )]
    fn new(
        volume_name: ::core::option::Option<::std::string::String>,
        volume_namespace: ::core::option::Option<::std::string::String>,
        fs_type: ::core::option::Option<::std::string::String>,
        read_only: ::core::option::Option<bool>,
        secret_ref: ::core::option::Option<PyLocalObjectReference>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::StorageOSVolumeSource as ::core::default::Default>::default();
        {
            let value = volume_name;
            inner.volume_name = value;
        }
        {
            let value = volume_namespace;
            inner.volume_namespace = value;
        }
        {
            let value = fs_type;
            inner.fs_type = value;
        }
        {
            let value = read_only;
            inner.read_only = value;
        }
        {
            let value = secret_ref;
            inner.secret_ref = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        Self(inner)
    }

    /// volumeName is the human-readable name of the StorageOS volume.  Volume
    /// names are only unique within a namespace.
    #[getter]
    fn volume_name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.volume_name.clone()
    }

    /// volumeNamespace specifies the scope of the volume within StorageOS.  If no
    /// namespace is specified then the Pod's namespace will be used.  This allows the
    /// Kubernetes name scoping to be mirrored within StorageOS for tighter integration.
    /// Set VolumeName to any name to override the default behaviour.
    /// Set to "default" if you are not using namespaces within StorageOS.
    /// Namespaces that do not pre-exist within StorageOS will be created.
    /// +optional
    #[getter]
    fn volume_namespace(&self) -> ::core::option::Option<::std::string::String> {
        self.0.volume_namespace.clone()
    }

    /// fsType is the filesystem type to mount.
    /// Must be a filesystem type supported by the host operating system.
    /// Ex. "ext4", "xfs", "ntfs". Implicitly inferred to be "ext4" if unspecified.
    /// +optional
    #[getter]
    fn fs_type(&self) -> ::core::option::Option<::std::string::String> {
        self.0.fs_type.clone()
    }

    /// readOnly defaults to false (read/write). ReadOnly here will force
    /// the ReadOnly setting in VolumeMounts.
    /// +optional
    #[getter]
    fn read_only(&self) -> ::core::option::Option<bool> {
        self.0.read_only
    }

    /// secretRef specifies the secret to use for obtaining the StorageOS API
    /// credentials.  If not specified, default values will be attempted.
    /// +optional
    #[getter]
    fn secret_ref(&self) -> ::core::option::Option<PyLocalObjectReference> {
        self.0.secret_ref.clone().into_option().map(PyLocalObjectReference::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("volume_name", false),
                ("volume_namespace", false),
                ("fs_type", false),
                ("read_only", false),
                ("secret_ref", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::StorageOSVolumeSource>
for PyStorageOSVolumeSource {
    fn from(value: super::k8s::io::api::core::v1::StorageOSVolumeSource) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyStorageOSVolumeSource>
for super::k8s::io::api::core::v1::StorageOSVolumeSource {
    fn from(value: PyStorageOSVolumeSource) -> Self {
        value.0
    }
}

/// Sysctl defines a kernel parameter to be set
#[::pyo3::pyclass(
    name = "Sysctl",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PySysctl(pub super::k8s::io::api::core::v1::Sysctl);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PySysctl {
    #[new]
    #[pyo3(signature = (*, name = None, value = None))]
    fn new(
        name: ::core::option::Option<::std::string::String>,
        value: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::Sysctl as ::core::default::Default>::default();
        {
            let value = name;
            inner.name = value;
        }
        {
            inner.value = value;
        }
        Self(inner)
    }

    /// Name of a property to set
    #[getter]
    fn name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.name.clone()
    }

    /// Value of a property to set
    #[getter]
    fn value(&self) -> ::core::option::Option<::std::string::String> {
        self.0.value.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("name", false), ("value", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::Sysctl> for PySysctl {
    fn from(value: super::k8s::io::api::core::v1::Sysctl) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PySysctl> for super::k8s::io::api::core::v1::Sysctl {
    fn from(value: PySysctl) -> Self {
        value.0
    }
}

/// TCPSocketAction describes an action based on opening a socket
#[::pyo3::pyclass(
    name = "TCPSocketAction",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyTCPSocketAction(pub super::k8s::io::api::core::v1::TCPSocketAction);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyTCPSocketAction {
    #[new]
    #[pyo3(signature = (*, port = None, host = None))]
    fn new(
        port: ::core::option::Option<PyIntOrString>,
        host: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::TCPSocketAction as ::core::default::Default>::default();
        {
            let value = port;
            inner.port = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = host;
            inner.host = value;
        }
        Self(inner)
    }

    /// Number or name of the port to access on the container.
    /// Number must be in the range 1 to 65535.
    /// Name must be an IANA_SVC_NAME.
    #[getter]
    fn port(&self) -> ::core::option::Option<PyIntOrString> {
        self.0.port.clone().into_option().map(PyIntOrString::from)
    }

    /// Optional: Host name to connect to, defaults to the pod IP.
    /// +optional
    #[getter]
    fn host(&self) -> ::core::option::Option<::std::string::String> {
        self.0.host.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("port", false), ("host", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::TCPSocketAction>
for PyTCPSocketAction {
    fn from(value: super::k8s::io::api::core::v1::TCPSocketAction) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyTCPSocketAction>
for super::k8s::io::api::core::v1::TCPSocketAction {
    fn from(value: PyTCPSocketAction) -> Self {
        value.0
    }
}

/// The pod this Toleration is attached to tolerates any taint that matches
/// the triple <key,value,effect> using the matching operator <operator>.
#[::pyo3::pyclass(
    name = "Toleration",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyToleration(pub super::k8s::io::api::core::v1::Toleration);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyToleration {
    #[new]
    #[pyo3(
        signature = (
            *,
            key = None,
            operator = None,
            value = None,
            effect = None,
            toleration_seconds = None
        )
    )]
    fn new(
        key: ::core::option::Option<::std::string::String>,
        operator: ::core::option::Option<::std::string::String>,
        value: ::core::option::Option<::std::string::String>,
        effect: ::core::option::Option<::std::string::String>,
        toleration_seconds: ::core::option::Option<i64>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::Toleration as ::core::default::Default>::default();
        {
            let value = key;
            inner.key = value;
        }
        {
            let value = operator;
            inner.operator = value;
        }
        {
            inner.value = value;
        }
        {
            let value = effect;
            inner.effect = value;
        }
        {
            let value = toleration_seconds;
            inner.toleration_seconds = value;
        }
        Self(inner)
    }

    /// Key is the taint key that the toleration applies to. Empty means match all taint keys.
    /// If the key is empty, operator must be Exists; this combination means to match all values and all keys.
    /// +optional
    #[getter]
    fn key(&self) -> ::core::option::Option<::std::string::String> {
        self.0.key.clone()
    }

    /// Operator represents a key's relationship to the value.
    /// Valid operators are Exists, Equal, Lt, and Gt. Defaults to Equal.
    /// Exists is equivalent to wildcard for value, so that a pod can
    /// tolerate all taints of a particular category.
    /// Lt and Gt perform numeric comparisons (requires feature gate TaintTolerationComparisonOperators).
    /// +optional
    #[getter]
    fn operator(&self) -> ::core::option::Option<::std::string::String> {
        self.0.operator.clone()
    }

    /// Value is the taint value the toleration matches to.
    /// If the operator is Exists, the value should be empty, otherwise just a regular string.
    /// +optional
    #[getter]
    fn value(&self) -> ::core::option::Option<::std::string::String> {
        self.0.value.clone()
    }

    /// Effect indicates the taint effect to match. Empty means match all taint effects.
    /// When specified, allowed values are NoSchedule, PreferNoSchedule and NoExecute.
    /// +optional
    #[getter]
    fn effect(&self) -> ::core::option::Option<::std::string::String> {
        self.0.effect.clone()
    }

    /// TolerationSeconds represents the period of time the toleration (which must be
    /// of effect NoExecute, otherwise this field is ignored) tolerates the taint. By default,
    /// it is not set, which means tolerate the taint forever (do not evict). Zero and
    /// negative values will be treated as 0 (evict immediately) by the system.
    /// +optional
    #[getter]
    fn toleration_seconds(&self) -> ::core::option::Option<i64> {
        self.0.toleration_seconds
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("key", false),
                ("operator", false),
                ("value", false),
                ("effect", false),
                ("toleration_seconds", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::Toleration> for PyToleration {
    fn from(value: super::k8s::io::api::core::v1::Toleration) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyToleration> for super::k8s::io::api::core::v1::Toleration {
    fn from(value: PyToleration) -> Self {
        value.0
    }
}

/// TopologySpreadConstraint specifies how to spread matching pods among the given topology.
#[::pyo3::pyclass(
    name = "TopologySpreadConstraint",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyTopologySpreadConstraint(
    pub super::k8s::io::api::core::v1::TopologySpreadConstraint,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyTopologySpreadConstraint {
    #[new]
    #[pyo3(
        signature = (
            *,
            max_skew = None,
            topology_key = None,
            when_unsatisfiable = None,
            label_selector = None,
            min_domains = None,
            node_affinity_policy = None,
            node_taints_policy = None,
            match_label_keys = None
        )
    )]
    fn new(
        max_skew: ::core::option::Option<i32>,
        topology_key: ::core::option::Option<::std::string::String>,
        when_unsatisfiable: ::core::option::Option<::std::string::String>,
        label_selector: ::core::option::Option<PyLabelSelector>,
        min_domains: ::core::option::Option<i32>,
        node_affinity_policy: ::core::option::Option<::std::string::String>,
        node_taints_policy: ::core::option::Option<::std::string::String>,
        match_label_keys: ::core::option::Option<::std::vec::Vec<::std::string::String>>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::TopologySpreadConstraint as ::core::default::Default>::default();
        {
            let value = max_skew;
            inner.max_skew = value;
        }
        {
            let value = topology_key;
            inner.topology_key = value;
        }
        {
            let value = when_unsatisfiable;
            inner.when_unsatisfiable = value;
        }
        {
            let value = label_selector;
            inner.label_selector = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = min_domains;
            inner.min_domains = value;
        }
        {
            let value = node_affinity_policy;
            inner.node_affinity_policy = value;
        }
        {
            let value = node_taints_policy;
            inner.node_taints_policy = value;
        }
        if let ::core::option::Option::Some(value) = match_label_keys {
            inner.match_label_keys = value;
        }
        Self(inner)
    }

    /// MaxSkew describes the degree to which pods may be unevenly distributed.
    /// When `whenUnsatisfiable=DoNotSchedule`, it is the maximum permitted difference
    /// between the number of matching pods in the target topology and the global minimum.
    /// The global minimum is the minimum number of matching pods in an eligible domain
    /// or zero if the number of eligible domains is less than MinDomains.
    /// For example, in a 3-zone cluster, MaxSkew is set to 1, and pods with the same
    /// labelSelector spread as 2/2/1:
    /// In this case, the global minimum is 1.
    /// +-------+-------+-------+
    /// | zone1 | zone2 | zone3 |
    /// +-------+-------+-------+
    /// |  P P  |  P P  |   P   |
    /// +-------+-------+-------+
    /// - if MaxSkew is 1, incoming pod can only be scheduled to zone3 to become 2/2/2;
    /// scheduling it onto zone1(zone2) would make the ActualSkew(3-1) on zone1(zone2)
    /// violate MaxSkew(1).
    /// - if MaxSkew is 2, incoming pod can be scheduled onto any zone.
    /// When `whenUnsatisfiable=ScheduleAnyway`, it is used to give higher precedence
    /// to topologies that satisfy it.
    /// It's a required field. Default value is 1 and 0 is not allowed.
    #[getter]
    fn max_skew(&self) -> ::core::option::Option<i32> {
        self.0.max_skew
    }

    /// TopologyKey is the key of node labels. Nodes that have a label with this key
    /// and identical values are considered to be in the same topology.
    /// We consider each <key, value> as a "bucket", and try to put balanced number
    /// of pods into each bucket.
    /// We define a domain as a particular instance of a topology.
    /// Also, we define an eligible domain as a domain whose nodes meet the requirements of
    /// nodeAffinityPolicy and nodeTaintsPolicy.
    /// e.g. If TopologyKey is "kubernetes.io/hostname", each Node is a domain of that topology.
    /// And, if TopologyKey is "topology.kubernetes.io/zone", each zone is a domain of that topology.
    /// It's a required field.
    #[getter]
    fn topology_key(&self) -> ::core::option::Option<::std::string::String> {
        self.0.topology_key.clone()
    }

    /// WhenUnsatisfiable indicates how to deal with a pod if it doesn't satisfy
    /// the spread constraint.
    /// - DoNotSchedule (default) tells the scheduler not to schedule it.
    /// - ScheduleAnyway tells the scheduler to schedule the pod in any location,
    /// but giving higher precedence to topologies that would help reduce the
    /// skew.
    /// A constraint is considered "Unsatisfiable" for an incoming pod
    /// if and only if every possible node assignment for that pod would violate
    /// "MaxSkew" on some topology.
    /// For example, in a 3-zone cluster, MaxSkew is set to 1, and pods with the same
    /// labelSelector spread as 3/1/1:
    /// +-------+-------+-------+
    /// | zone1 | zone2 | zone3 |
    /// +-------+-------+-------+
    /// | P P P |   P   |   P   |
    /// +-------+-------+-------+
    /// If WhenUnsatisfiable is set to DoNotSchedule, incoming pod can only be scheduled
    /// to zone2(zone3) to become 3/2/1(3/1/2) as ActualSkew(2-1) on zone2(zone3) satisfies
    /// MaxSkew(1). In other words, the cluster can still be imbalanced, but scheduler
    /// won't make it *more* imbalanced.
    /// It's a required field.
    #[getter]
    fn when_unsatisfiable(&self) -> ::core::option::Option<::std::string::String> {
        self.0.when_unsatisfiable.clone()
    }

    /// LabelSelector is used to find matching pods.
    /// Pods that match this label selector are counted to determine the number of pods
    /// in their corresponding topology domain.
    /// +optional
    #[getter]
    fn label_selector(&self) -> ::core::option::Option<PyLabelSelector> {
        self.0.label_selector.clone().into_option().map(PyLabelSelector::from)
    }

    /// MinDomains indicates a minimum number of eligible domains.
    /// When the number of eligible domains with matching topology keys is less than minDomains,
    /// Pod Topology Spread treats "global minimum" as 0, and then the calculation of Skew is performed.
    /// And when the number of eligible domains with matching topology keys equals or greater than minDomains,
    /// this value has no effect on scheduling.
    /// As a result, when the number of eligible domains is less than minDomains,
    /// scheduler won't schedule more than maxSkew Pods to those domains.
    /// If value is nil, the constraint behaves as if MinDomains is equal to 1.
    /// Valid values are integers greater than 0.
    /// When value is not nil, WhenUnsatisfiable must be DoNotSchedule.
    ///
    /// For example, in a 3-zone cluster, MaxSkew is set to 2, MinDomains is set to 5 and pods with the same
    /// labelSelector spread as 2/2/2:
    /// +-------+-------+-------+
    /// | zone1 | zone2 | zone3 |
    /// +-------+-------+-------+
    /// |  P P  |  P P  |  P P  |
    /// +-------+-------+-------+
    /// The number of domains is less than 5(MinDomains), so "global minimum" is treated as 0.
    /// In this situation, new pod with the same labelSelector cannot be scheduled,
    /// because computed skew will be 3(3 - 0) if new Pod is scheduled to any of the three zones,
    /// it will violate MaxSkew.
    /// +optional
    #[getter]
    fn min_domains(&self) -> ::core::option::Option<i32> {
        self.0.min_domains
    }

    /// NodeAffinityPolicy indicates how we will treat Pod's nodeAffinity/nodeSelector
    /// when calculating pod topology spread skew. Options are:
    /// - Honor: only nodes matching nodeAffinity/nodeSelector are included in the calculations.
    /// - Ignore: nodeAffinity/nodeSelector are ignored. All nodes are included in the calculations.
    ///
    /// If this value is nil, the behavior is equivalent to the Honor policy.
    /// +optional
    #[getter]
    fn node_affinity_policy(&self) -> ::core::option::Option<::std::string::String> {
        self.0.node_affinity_policy.clone()
    }

    /// NodeTaintsPolicy indicates how we will treat node taints when calculating
    /// pod topology spread skew. Options are:
    /// - Honor: nodes without taints, along with tainted nodes for which the incoming pod
    /// has a toleration, are included.
    /// - Ignore: node taints are ignored. All nodes are included.
    ///
    /// If this value is nil, the behavior is equivalent to the Ignore policy.
    /// +optional
    #[getter]
    fn node_taints_policy(&self) -> ::core::option::Option<::std::string::String> {
        self.0.node_taints_policy.clone()
    }

    /// MatchLabelKeys is a set of pod label keys to select the pods over which
    /// spreading will be calculated. The keys are used to lookup values from the
    /// incoming pod labels, those key-value labels are ANDed with labelSelector
    /// to select the group of existing pods over which spreading will be calculated
    /// for the incoming pod. The same key is forbidden to exist in both MatchLabelKeys and LabelSelector.
    /// MatchLabelKeys cannot be set when LabelSelector isn't set.
    /// Keys that don't exist in the incoming pod labels will
    /// be ignored. A null or empty list means only match against labelSelector.
    ///
    /// This is a beta field and requires the MatchLabelKeysInPodTopologySpread feature gate to be enabled (enabled by default).
    /// +listType=atomic
    /// +optional
    #[getter]
    fn match_label_keys(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.match_label_keys.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("max_skew", false),
                ("topology_key", false),
                ("when_unsatisfiable", false),
                ("label_selector", false),
                ("min_domains", false),
                ("node_affinity_policy", false),
                ("node_taints_policy", false),
                ("match_label_keys", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::TopologySpreadConstraint>
for PyTopologySpreadConstraint {
    fn from(value: super::k8s::io::api::core::v1::TopologySpreadConstraint) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyTopologySpreadConstraint>
for super::k8s::io::api::core::v1::TopologySpreadConstraint {
    fn from(value: PyTopologySpreadConstraint) -> Self {
        value.0
    }
}

/// TypedLocalObjectReference contains enough information to let you locate the
/// typed referenced object inside the same namespace.
/// ---
/// New uses of this type are discouraged because of difficulty describing its usage when embedded in APIs.
/// 1. Invalid usage help.  It is impossible to add specific help for individual usage.  In most embedded usages, there are particular
/// restrictions like, "must refer only to types A and B" or "UID not honored" or "name must be restricted".
/// Those cannot be well described when embedded.
/// 2. Inconsistent validation.  Because the usages are different, the validation rules are different by usage, which makes it hard for users to predict what will happen.
/// 3. The fields are both imprecise and overly precise.  Kind is not a precise mapping to a URL. This can produce ambiguity
/// during interpretation and require a REST mapping.  In most cases, the dependency is on the group,resource tuple
/// and the version of the actual struct is irrelevant.
/// 4. We cannot easily change it.  Because this type is embedded in many locations, updates to this type
/// will affect numerous schemas.  Don't make new APIs embed an underspecified API type they do not control.
///
/// Instead of using this type, create a locally provided and used type that is well-focused on your reference.
/// For example, ServiceReferences for admission registration: https://github.com/kubernetes/api/blob/release-1.17/admissionregistration/v1/types.go#L533 .
/// +structType=atomic
#[::pyo3::pyclass(
    name = "TypedLocalObjectReference",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyTypedLocalObjectReference(
    pub super::k8s::io::api::core::v1::TypedLocalObjectReference,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyTypedLocalObjectReference {
    #[new]
    #[pyo3(signature = (*, api_group = None, kind = None, name = None))]
    fn new(
        api_group: ::core::option::Option<::std::string::String>,
        kind: ::core::option::Option<::std::string::String>,
        name: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::TypedLocalObjectReference as ::core::default::Default>::default();
        {
            let value = api_group;
            inner.api_group = value;
        }
        {
            let value = kind;
            inner.kind = value;
        }
        {
            let value = name;
            inner.name = value;
        }
        Self(inner)
    }

    /// APIGroup is the group for the resource being referenced.
    /// If APIGroup is not specified, the specified Kind must be in the core API group.
    /// For any other third-party types, APIGroup is required.
    /// +optional
    #[getter]
    fn api_group(&self) -> ::core::option::Option<::std::string::String> {
        self.0.api_group.clone()
    }

    /// Kind is the type of resource being referenced
    #[getter]
    fn kind(&self) -> ::core::option::Option<::std::string::String> {
        self.0.kind.clone()
    }

    /// Name is the name of resource being referenced
    #[getter]
    fn name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.name.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("api_group", false), ("kind", false), ("name", false)],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::TypedLocalObjectReference>
for PyTypedLocalObjectReference {
    fn from(value: super::k8s::io::api::core::v1::TypedLocalObjectReference) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyTypedLocalObjectReference>
for super::k8s::io::api::core::v1::TypedLocalObjectReference {
    fn from(value: PyTypedLocalObjectReference) -> Self {
        value.0
    }
}

/// TypedObjectReference contains enough information to let you locate the typed referenced object
#[::pyo3::pyclass(
    name = "TypedObjectReference",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyTypedObjectReference(
    pub super::k8s::io::api::core::v1::TypedObjectReference,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyTypedObjectReference {
    #[new]
    #[pyo3(
        signature = (*, api_group = None, kind = None, name = None, namespace = None)
    )]
    fn new(
        api_group: ::core::option::Option<::std::string::String>,
        kind: ::core::option::Option<::std::string::String>,
        name: ::core::option::Option<::std::string::String>,
        namespace: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::TypedObjectReference as ::core::default::Default>::default();
        {
            let value = api_group;
            inner.api_group = value;
        }
        {
            let value = kind;
            inner.kind = value;
        }
        {
            let value = name;
            inner.name = value;
        }
        {
            let value = namespace;
            inner.namespace = value;
        }
        Self(inner)
    }

    /// APIGroup is the group for the resource being referenced.
    /// If APIGroup is not specified, the specified Kind must be in the core API group.
    /// For any other third-party types, APIGroup is required.
    /// +optional
    #[getter]
    fn api_group(&self) -> ::core::option::Option<::std::string::String> {
        self.0.api_group.clone()
    }

    /// Kind is the type of resource being referenced
    #[getter]
    fn kind(&self) -> ::core::option::Option<::std::string::String> {
        self.0.kind.clone()
    }

    /// Name is the name of resource being referenced
    #[getter]
    fn name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.name.clone()
    }

    /// Namespace is the namespace of resource being referenced
    /// Note that when a namespace is specified, a gateway.networking.k8s.io/ReferenceGrant object is required in the referent namespace to allow that namespace's owner to accept the reference. See the ReferenceGrant documentation for details.
    /// (Alpha) This field requires the CrossNamespaceVolumeDataSource feature gate to be enabled.
    /// +featureGate=CrossNamespaceVolumeDataSource
    /// +optional
    #[getter]
    fn namespace(&self) -> ::core::option::Option<::std::string::String> {
        self.0.namespace.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("api_group", false),
                ("kind", false),
                ("name", false),
                ("namespace", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::TypedObjectReference>
for PyTypedObjectReference {
    fn from(value: super::k8s::io::api::core::v1::TypedObjectReference) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyTypedObjectReference>
for super::k8s::io::api::core::v1::TypedObjectReference {
    fn from(value: PyTypedObjectReference) -> Self {
        value.0
    }
}

/// Volume represents a named volume in a pod that may be accessed by any container in the pod.
#[::pyo3::pyclass(
    name = "Volume",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyVolume(pub super::k8s::io::api::core::v1::Volume);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyVolume {
    #[new]
    #[pyo3(signature = (*, name = None, volume_source = None))]
    fn new(
        name: ::core::option::Option<::std::string::String>,
        volume_source: ::core::option::Option<PyVolumeSource>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::Volume as ::core::default::Default>::default();
        {
            let value = name;
            inner.name = value;
        }
        {
            let value = volume_source;
            inner.volume_source = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        Self(inner)
    }

    /// name of the volume.
    /// Must be a DNS_LABEL and unique within the pod.
    /// More info: https://kubernetes.io/docs/concepts/overview/working-with-objects/names/#names
    #[getter]
    fn name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.name.clone()
    }

    /// volumeSource represents the location and type of the mounted volume.
    /// If not specified, the Volume is implied to be an EmptyDir.
    /// This implied behavior is deprecated and will be removed in a future version.
    #[getter]
    fn volume_source(&self) -> ::core::option::Option<PyVolumeSource> {
        self.0.volume_source.clone().into_option().map(PyVolumeSource::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("name", false), ("volume_source", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::Volume> for PyVolume {
    fn from(value: super::k8s::io::api::core::v1::Volume) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyVolume> for super::k8s::io::api::core::v1::Volume {
    fn from(value: PyVolume) -> Self {
        value.0
    }
}

/// volumeDevice describes a mapping of a raw block device within a container.
#[::pyo3::pyclass(
    name = "VolumeDevice",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyVolumeDevice(pub super::k8s::io::api::core::v1::VolumeDevice);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyVolumeDevice {
    #[new]
    #[pyo3(signature = (*, name = None, device_path = None))]
    fn new(
        name: ::core::option::Option<::std::string::String>,
        device_path: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::VolumeDevice as ::core::default::Default>::default();
        {
            let value = name;
            inner.name = value;
        }
        {
            let value = device_path;
            inner.device_path = value;
        }
        Self(inner)
    }

    /// name must match the name of a persistentVolumeClaim in the pod
    #[getter]
    fn name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.name.clone()
    }

    /// devicePath is the path inside of the container that the device will be mapped to.
    #[getter]
    fn device_path(&self) -> ::core::option::Option<::std::string::String> {
        self.0.device_path.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("name", false), ("device_path", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::VolumeDevice>
for PyVolumeDevice {
    fn from(value: super::k8s::io::api::core::v1::VolumeDevice) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyVolumeDevice>
for super::k8s::io::api::core::v1::VolumeDevice {
    fn from(value: PyVolumeDevice) -> Self {
        value.0
    }
}

/// VolumeMount describes a mounting of a Volume within a container.
#[::pyo3::pyclass(
    name = "VolumeMount",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyVolumeMount(pub super::k8s::io::api::core::v1::VolumeMount);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyVolumeMount {
    #[new]
    #[pyo3(
        signature = (
            *,
            name = None,
            read_only = None,
            recursive_read_only = None,
            mount_path = None,
            sub_path = None,
            mount_propagation = None,
            sub_path_expr = None
        )
    )]
    fn new(
        name: ::core::option::Option<::std::string::String>,
        read_only: ::core::option::Option<bool>,
        recursive_read_only: ::core::option::Option<::std::string::String>,
        mount_path: ::core::option::Option<::std::string::String>,
        sub_path: ::core::option::Option<::std::string::String>,
        mount_propagation: ::core::option::Option<::std::string::String>,
        sub_path_expr: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::VolumeMount as ::core::default::Default>::default();
        {
            let value = name;
            inner.name = value;
        }
        {
            let value = read_only;
            inner.read_only = value;
        }
        {
            let value = recursive_read_only;
            inner.recursive_read_only = value;
        }
        {
            let value = mount_path;
            inner.mount_path = value;
        }
        {
            let value = sub_path;
            inner.sub_path = value;
        }
        {
            let value = mount_propagation;
            inner.mount_propagation = value;
        }
        {
            let value = sub_path_expr;
            inner.sub_path_expr = value;
        }
        Self(inner)
    }

    /// This must match the Name of a Volume.
    #[getter]
    fn name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.name.clone()
    }

    /// Mounted read-only if true, read-write otherwise (false or unspecified).
    /// Defaults to false.
    /// +optional
    #[getter]
    fn read_only(&self) -> ::core::option::Option<bool> {
        self.0.read_only
    }

    /// RecursiveReadOnly specifies whether read-only mounts should be handled
    /// recursively.
    ///
    /// If ReadOnly is false, this field has no meaning and must be unspecified.
    ///
    /// If ReadOnly is true, and this field is set to Disabled, the mount is not made
    /// recursively read-only.  If this field is set to IfPossible, the mount is made
    /// recursively read-only, if it is supported by the container runtime.  If this
    /// field is set to Enabled, the mount is made recursively read-only if it is
    /// supported by the container runtime, otherwise the pod will not be started and
    /// an error will be generated to indicate the reason.
    ///
    /// If this field is set to IfPossible or Enabled, MountPropagation must be set to
    /// None (or be unspecified, which defaults to None).
    ///
    /// If this field is not specified, it is treated as an equivalent of Disabled.
    /// +optional
    #[getter]
    fn recursive_read_only(&self) -> ::core::option::Option<::std::string::String> {
        self.0.recursive_read_only.clone()
    }

    /// Path within the container at which the volume should be mounted.  Must
    /// not contain ':'.
    #[getter]
    fn mount_path(&self) -> ::core::option::Option<::std::string::String> {
        self.0.mount_path.clone()
    }

    /// Path within the volume from which the container's volume should be mounted.
    /// Defaults to "" (volume's root).
    /// +optional
    #[getter]
    fn sub_path(&self) -> ::core::option::Option<::std::string::String> {
        self.0.sub_path.clone()
    }

    /// mountPropagation determines how mounts are propagated from the host
    /// to container and the other way around.
    /// When not set, MountPropagationNone is used.
    /// This field is beta in 1.10.
    /// When RecursiveReadOnly is set to IfPossible or to Enabled, MountPropagation must be None or unspecified
    /// (which defaults to None).
    /// +optional
    #[getter]
    fn mount_propagation(&self) -> ::core::option::Option<::std::string::String> {
        self.0.mount_propagation.clone()
    }

    /// Expanded path within the volume from which the container's volume should be mounted.
    /// Behaves similarly to SubPath but environment variable references $(VAR_NAME) are expanded using the container's environment.
    /// Defaults to "" (volume's root).
    /// SubPathExpr and SubPath are mutually exclusive.
    /// +optional
    #[getter]
    fn sub_path_expr(&self) -> ::core::option::Option<::std::string::String> {
        self.0.sub_path_expr.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("name", false),
                ("read_only", false),
                ("recursive_read_only", false),
                ("mount_path", false),
                ("sub_path", false),
                ("mount_propagation", false),
                ("sub_path_expr", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::VolumeMount>
for PyVolumeMount {
    fn from(value: super::k8s::io::api::core::v1::VolumeMount) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyVolumeMount>
for super::k8s::io::api::core::v1::VolumeMount {
    fn from(value: PyVolumeMount) -> Self {
        value.0
    }
}

/// Projection that may be projected along with other supported volume types.
/// Exactly one of these fields must be set.
#[::pyo3::pyclass(
    name = "VolumeProjection",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyVolumeProjection(pub super::k8s::io::api::core::v1::VolumeProjection);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyVolumeProjection {
    #[new]
    #[pyo3(
        signature = (
            *,
            secret = None,
            downward_api = None,
            config_map = None,
            service_account_token = None,
            cluster_trust_bundle = None,
            pod_certificate = None
        )
    )]
    fn new(
        secret: ::core::option::Option<PySecretProjection>,
        downward_api: ::core::option::Option<PyDownwardAPIProjection>,
        config_map: ::core::option::Option<PyConfigMapProjection>,
        service_account_token: ::core::option::Option<PyServiceAccountTokenProjection>,
        cluster_trust_bundle: ::core::option::Option<PyClusterTrustBundleProjection>,
        pod_certificate: ::core::option::Option<PyPodCertificateProjection>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::VolumeProjection as ::core::default::Default>::default();
        {
            let value = secret;
            inner.secret = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = downward_api;
            inner.downward_api = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = config_map;
            inner.config_map = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = service_account_token;
            inner.service_account_token = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = cluster_trust_bundle;
            inner.cluster_trust_bundle = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = pod_certificate;
            inner.pod_certificate = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        Self(inner)
    }

    /// secret information about the secret data to project
    /// +optional
    #[getter]
    fn secret(&self) -> ::core::option::Option<PySecretProjection> {
        self.0.secret.clone().into_option().map(PySecretProjection::from)
    }

    /// downwardAPI information about the downwardAPI data to project
    /// +optional
    #[getter]
    fn downward_api(&self) -> ::core::option::Option<PyDownwardAPIProjection> {
        self.0.downward_api.clone().into_option().map(PyDownwardAPIProjection::from)
    }

    /// configMap information about the configMap data to project
    /// +optional
    #[getter]
    fn config_map(&self) -> ::core::option::Option<PyConfigMapProjection> {
        self.0.config_map.clone().into_option().map(PyConfigMapProjection::from)
    }

    /// serviceAccountToken is information about the serviceAccountToken data to project
    /// +optional
    #[getter]
    fn service_account_token(
        &self,
    ) -> ::core::option::Option<PyServiceAccountTokenProjection> {
        self.0
            .service_account_token
            .clone()
            .into_option()
            .map(PyServiceAccountTokenProjection::from)
    }

    /// ClusterTrustBundle allows a pod to access the `.spec.trustBundle` field
    /// of ClusterTrustBundle objects in an auto-updating file.
    ///
    /// Alpha, gated by the ClusterTrustBundleProjection feature gate.
    ///
    /// ClusterTrustBundle objects can either be selected by name, or by the
    /// combination of signer name and a label selector.
    ///
    /// Kubelet performs aggressive normalization of the PEM contents written
    /// into the pod filesystem.  Esoteric PEM features such as inter-block
    /// comments and block headers are stripped.  Certificates are deduplicated.
    /// The ordering of certificates within the file is arbitrary, and Kubelet
    /// may change the order over time.
    ///
    /// +featureGate=ClusterTrustBundleProjection
    /// +optional
    #[getter]
    fn cluster_trust_bundle(
        &self,
    ) -> ::core::option::Option<PyClusterTrustBundleProjection> {
        self.0
            .cluster_trust_bundle
            .clone()
            .into_option()
            .map(PyClusterTrustBundleProjection::from)
    }

    /// Projects an auto-rotating credential bundle (private key and certificate
    /// chain) that the pod can use either as a TLS client or server.
    ///
    /// Kubelet generates a private key and uses it to send a
    /// PodCertificateRequest to the named signer.  Once the signer approves the
    /// request and issues a certificate chain, Kubelet writes the key and
    /// certificate chain to the pod filesystem.  The pod does not start until
    /// certificates have been issued for each podCertificate projected volume
    /// source in its spec.
    ///
    /// Kubelet will begin trying to rotate the certificate at the time indicated
    /// by the signer using the PodCertificateRequest.Status.BeginRefreshAt
    /// timestamp.
    ///
    /// Kubelet can write a single file, indicated by the credentialBundlePath
    /// field, or separate files, indicated by the keyPath and
    /// certificateChainPath fields.
    ///
    /// The credential bundle is a single file in PEM format.  The first PEM
    /// entry is the private key (in PKCS#8 format), and the remaining PEM
    /// entries are the certificate chain issued by the signer (typically,
    /// signers will return their certificate chain in leaf-to-root order).
    ///
    /// Prefer using the credential bundle format, since your application code
    /// can read it atomically.  If you use keyPath and certificateChainPath,
    /// your application must make two separate file reads. If these coincide
    /// with a certificate rotation, it is possible that the private key and leaf
    /// certificate you read may not correspond to each other.  Your application
    /// will need to check for this condition, and re-read until they are
    /// consistent.
    ///
    /// The named signer controls chooses the format of the certificate it
    /// issues; consult the signer implementation's documentation to learn how to
    /// use the certificates it issues.
    ///
    /// +featureGate=PodCertificateProjection
    /// +optional
    #[getter]
    fn pod_certificate(&self) -> ::core::option::Option<PyPodCertificateProjection> {
        self.0
            .pod_certificate
            .clone()
            .into_option()
            .map(PyPodCertificateProjection::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("secret", false),
                ("downward_api", false),
                ("config_map", false),
                ("service_account_token", false),
                ("cluster_trust_bundle", false),
                ("pod_certificate", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::VolumeProjection>
for PyVolumeProjection {
    fn from(value: super::k8s::io::api::core::v1::VolumeProjection) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyVolumeProjection>
for super::k8s::io::api::core::v1::VolumeProjection {
    fn from(value: PyVolumeProjection) -> Self {
        value.0
    }
}

/// VolumeResourceRequirements describes the storage resource requirements for a volume.
#[::pyo3::pyclass(
    name = "VolumeResourceRequirements",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyVolumeResourceRequirements(
    pub super::k8s::io::api::core::v1::VolumeResourceRequirements,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyVolumeResourceRequirements {
    #[new]
    #[pyo3(signature = (*, limits = None, requests = None))]
    fn new(
        limits: ::core::option::Option<
            ::std::collections::HashMap<::std::string::String, PyQuantity>,
        >,
        requests: ::core::option::Option<
            ::std::collections::HashMap<::std::string::String, PyQuantity>,
        >,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::VolumeResourceRequirements as ::core::default::Default>::default();
        if let ::core::option::Option::Some(value) = limits {
            inner.limits = value
                .into_iter()
                .map(|(k, v)| (k, ::core::convert::Into::into(v)))
                .collect();
        }
        if let ::core::option::Option::Some(value) = requests {
            inner.requests = value
                .into_iter()
                .map(|(k, v)| (k, ::core::convert::Into::into(v)))
                .collect();
        }
        Self(inner)
    }

    /// Limits describes the maximum amount of compute resources allowed.
    /// More info: https://kubernetes.io/docs/concepts/configuration/manage-resources-containers/
    /// +optional
    #[getter]
    fn limits(&self) -> ::std::collections::HashMap<::std::string::String, PyQuantity> {
        self.0
            .limits
            .iter()
            .map(|(k, v)| (k.clone(), PyQuantity::from(v.clone())))
            .collect()
    }

    /// Requests describes the minimum amount of compute resources required.
    /// If Requests is omitted for a container, it defaults to Limits if that is explicitly specified,
    /// otherwise to an implementation-defined value. Requests cannot exceed Limits.
    /// More info: https://kubernetes.io/docs/concepts/configuration/manage-resources-containers/
    /// +optional
    #[getter]
    fn requests(
        &self,
    ) -> ::std::collections::HashMap<::std::string::String, PyQuantity> {
        self.0
            .requests
            .iter()
            .map(|(k, v)| (k.clone(), PyQuantity::from(v.clone())))
            .collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("limits", false), ("requests", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::VolumeResourceRequirements>
for PyVolumeResourceRequirements {
    fn from(value: super::k8s::io::api::core::v1::VolumeResourceRequirements) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyVolumeResourceRequirements>
for super::k8s::io::api::core::v1::VolumeResourceRequirements {
    fn from(value: PyVolumeResourceRequirements) -> Self {
        value.0
    }
}

/// Represents the source of a volume to mount.
/// Only one of its members may be specified.
#[::pyo3::pyclass(
    name = "VolumeSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyVolumeSource(pub super::k8s::io::api::core::v1::VolumeSource);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyVolumeSource {
    #[new]
    #[pyo3(
        signature = (
            *,
            host_path = None,
            empty_dir = None,
            gce_persistent_disk = None,
            aws_elastic_block_store = None,
            git_repo = None,
            secret = None,
            nfs = None,
            iscsi = None,
            glusterfs = None,
            persistent_volume_claim = None,
            rbd = None,
            flex_volume = None,
            cinder = None,
            cephfs = None,
            flocker = None,
            downward_api = None,
            fc = None,
            azure_file = None,
            config_map = None,
            vsphere_volume = None,
            quobyte = None,
            azure_disk = None,
            photon_persistent_disk = None,
            projected = None,
            portworx_volume = None,
            scale_io = None,
            storageos = None,
            csi = None,
            ephemeral = None,
            image = None
        )
    )]
    fn new(
        host_path: ::core::option::Option<PyHostPathVolumeSource>,
        empty_dir: ::core::option::Option<PyEmptyDirVolumeSource>,
        gce_persistent_disk: ::core::option::Option<PyGCEPersistentDiskVolumeSource>,
        aws_elastic_block_store: ::core::option::Option<
            PyAWSElasticBlockStoreVolumeSource,
        >,
        git_repo: ::core::option::Option<PyGitRepoVolumeSource>,
        secret: ::core::option::Option<PySecretVolumeSource>,
        nfs: ::core::option::Option<PyNFSVolumeSource>,
        iscsi: ::core::option::Option<PyISCSIVolumeSource>,
        glusterfs: ::core::option::Option<PyGlusterfsVolumeSource>,
        persistent_volume_claim: ::core::option::Option<
            PyPersistentVolumeClaimVolumeSource,
        >,
        rbd: ::core::option::Option<PyRBDVolumeSource>,
        flex_volume: ::core::option::Option<PyFlexVolumeSource>,
        cinder: ::core::option::Option<PyCinderVolumeSource>,
        cephfs: ::core::option::Option<PyCephFSVolumeSource>,
        flocker: ::core::option::Option<PyFlockerVolumeSource>,
        downward_api: ::core::option::Option<PyDownwardAPIVolumeSource>,
        fc: ::core::option::Option<PyFCVolumeSource>,
        azure_file: ::core::option::Option<PyAzureFileVolumeSource>,
        config_map: ::core::option::Option<PyConfigMapVolumeSource>,
        vsphere_volume: ::core::option::Option<PyVsphereVirtualDiskVolumeSource>,
        quobyte: ::core::option::Option<PyQuobyteVolumeSource>,
        azure_disk: ::core::option::Option<PyAzureDiskVolumeSource>,
        photon_persistent_disk: ::core::option::Option<
            PyPhotonPersistentDiskVolumeSource,
        >,
        projected: ::core::option::Option<PyProjectedVolumeSource>,
        portworx_volume: ::core::option::Option<PyPortworxVolumeSource>,
        scale_io: ::core::option::Option<PyScaleIOVolumeSource>,
        storageos: ::core::option::Option<PyStorageOSVolumeSource>,
        csi: ::core::option::Option<PyCSIVolumeSource>,
        ephemeral: ::core::option::Option<PyEphemeralVolumeSource>,
        image: ::core::option::Option<PyImageVolumeSource>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::VolumeSource as ::core::default::Default>::default();
        {
            let value = host_path;
            inner.host_path = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = empty_dir;
            inner.empty_dir = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = gce_persistent_disk;
            inner.gce_persistent_disk = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = aws_elastic_block_store;
            inner.aws_elastic_block_store = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = git_repo;
            inner.git_repo = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = secret;
            inner.secret = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = nfs;
            inner.nfs = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = iscsi;
            inner.iscsi = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = glusterfs;
            inner.glusterfs = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = persistent_volume_claim;
            inner.persistent_volume_claim = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = rbd;
            inner.rbd = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = flex_volume;
            inner.flex_volume = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = cinder;
            inner.cinder = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = cephfs;
            inner.cephfs = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = flocker;
            inner.flocker = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = downward_api;
            inner.downward_api = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = fc;
            inner.fc = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = azure_file;
            inner.azure_file = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = config_map;
            inner.config_map = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = vsphere_volume;
            inner.vsphere_volume = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = quobyte;
            inner.quobyte = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = azure_disk;
            inner.azure_disk = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = photon_persistent_disk;
            inner.photon_persistent_disk = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = projected;
            inner.projected = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = portworx_volume;
            inner.portworx_volume = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = scale_io;
            inner.scale_io = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = storageos;
            inner.storageos = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = csi;
            inner.csi = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = ephemeral;
            inner.ephemeral = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = image;
            inner.image = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        Self(inner)
    }

    /// hostPath represents a pre-existing file or directory on the host
    /// machine that is directly exposed to the container. This is generally
    /// used for system agents or other privileged things that are allowed
    /// to see the host machine. Most containers will NOT need this.
    /// More info: https://kubernetes.io/docs/concepts/storage/volumes#hostpath
    /// ---
    /// TODO(jonesdl) We need to restrict who can use host directory mounts and who can/can not
    /// mount host directories as read/write.
    /// +optional
    #[getter]
    fn host_path(&self) -> ::core::option::Option<PyHostPathVolumeSource> {
        self.0.host_path.clone().into_option().map(PyHostPathVolumeSource::from)
    }

    /// emptyDir represents a temporary directory that shares a pod's lifetime.
    /// More info: https://kubernetes.io/docs/concepts/storage/volumes#emptydir
    /// +optional
    #[getter]
    fn empty_dir(&self) -> ::core::option::Option<PyEmptyDirVolumeSource> {
        self.0.empty_dir.clone().into_option().map(PyEmptyDirVolumeSource::from)
    }

    /// gcePersistentDisk represents a GCE Disk resource that is attached to a
    /// kubelet's host machine and then exposed to the pod.
    /// Deprecated: GCEPersistentDisk is deprecated. All operations for the in-tree
    /// gcePersistentDisk type are redirected to the pd.csi.storage.gke.io CSI driver.
    /// More info: https://kubernetes.io/docs/concepts/storage/volumes#gcepersistentdisk
    /// +optional
    #[getter]
    fn gce_persistent_disk(
        &self,
    ) -> ::core::option::Option<PyGCEPersistentDiskVolumeSource> {
        self.0
            .gce_persistent_disk
            .clone()
            .into_option()
            .map(PyGCEPersistentDiskVolumeSource::from)
    }

    /// awsElasticBlockStore represents an AWS Disk resource that is attached to a
    /// kubelet's host machine and then exposed to the pod.
    /// Deprecated: AWSElasticBlockStore is deprecated. All operations for the in-tree
    /// awsElasticBlockStore type are redirected to the ebs.csi.aws.com CSI driver.
    /// More info: https://kubernetes.io/docs/concepts/storage/volumes#awselasticblockstore
    /// +optional
    #[getter]
    fn aws_elastic_block_store(
        &self,
    ) -> ::core::option::Option<PyAWSElasticBlockStoreVolumeSource> {
        self.0
            .aws_elastic_block_store
            .clone()
            .into_option()
            .map(PyAWSElasticBlockStoreVolumeSource::from)
    }

    /// gitRepo represents a git repository at a particular revision.
    /// Deprecated: GitRepo is deprecated. To provision a container with a git repo, mount an
    /// EmptyDir into an InitContainer that clones the repo using git, then mount the EmptyDir
    /// into the Pod's container.
    /// +optional
    #[getter]
    fn git_repo(&self) -> ::core::option::Option<PyGitRepoVolumeSource> {
        self.0.git_repo.clone().into_option().map(PyGitRepoVolumeSource::from)
    }

    /// secret represents a secret that should populate this volume.
    /// More info: https://kubernetes.io/docs/concepts/storage/volumes#secret
    /// +optional
    #[getter]
    fn secret(&self) -> ::core::option::Option<PySecretVolumeSource> {
        self.0.secret.clone().into_option().map(PySecretVolumeSource::from)
    }

    /// nfs represents an NFS mount on the host that shares a pod's lifetime
    /// More info: https://kubernetes.io/docs/concepts/storage/volumes#nfs
    /// +optional
    #[getter]
    fn nfs(&self) -> ::core::option::Option<PyNFSVolumeSource> {
        self.0.nfs.clone().into_option().map(PyNFSVolumeSource::from)
    }

    /// iscsi represents an ISCSI Disk resource that is attached to a
    /// kubelet's host machine and then exposed to the pod.
    /// More info: https://kubernetes.io/docs/concepts/storage/volumes/#iscsi
    /// +optional
    #[getter]
    fn iscsi(&self) -> ::core::option::Option<PyISCSIVolumeSource> {
        self.0.iscsi.clone().into_option().map(PyISCSIVolumeSource::from)
    }

    /// glusterfs represents a Glusterfs mount on the host that shares a pod's lifetime.
    /// Deprecated: Glusterfs is deprecated and the in-tree glusterfs type is no longer supported.
    /// +optional
    #[getter]
    fn glusterfs(&self) -> ::core::option::Option<PyGlusterfsVolumeSource> {
        self.0.glusterfs.clone().into_option().map(PyGlusterfsVolumeSource::from)
    }

    /// persistentVolumeClaimVolumeSource represents a reference to a
    /// PersistentVolumeClaim in the same namespace.
    /// More info: https://kubernetes.io/docs/concepts/storage/persistent-volumes#persistentvolumeclaims
    /// +optional
    #[getter]
    fn persistent_volume_claim(
        &self,
    ) -> ::core::option::Option<PyPersistentVolumeClaimVolumeSource> {
        self.0
            .persistent_volume_claim
            .clone()
            .into_option()
            .map(PyPersistentVolumeClaimVolumeSource::from)
    }

    /// rbd represents a Rados Block Device mount on the host that shares a pod's lifetime.
    /// Deprecated: RBD is deprecated and the in-tree rbd type is no longer supported.
    /// +optional
    #[getter]
    fn rbd(&self) -> ::core::option::Option<PyRBDVolumeSource> {
        self.0.rbd.clone().into_option().map(PyRBDVolumeSource::from)
    }

    /// flexVolume represents a generic volume resource that is
    /// provisioned/attached using an exec based plugin.
    /// Deprecated: FlexVolume is deprecated. Consider using a CSIDriver instead.
    /// +optional
    #[getter]
    fn flex_volume(&self) -> ::core::option::Option<PyFlexVolumeSource> {
        self.0.flex_volume.clone().into_option().map(PyFlexVolumeSource::from)
    }

    /// cinder represents a cinder volume attached and mounted on kubelets host machine.
    /// Deprecated: Cinder is deprecated. All operations for the in-tree cinder type
    /// are redirected to the cinder.csi.openstack.org CSI driver.
    /// More info: https://examples.k8s.io/mysql-cinder-pd/README.md
    /// +optional
    #[getter]
    fn cinder(&self) -> ::core::option::Option<PyCinderVolumeSource> {
        self.0.cinder.clone().into_option().map(PyCinderVolumeSource::from)
    }

    /// cephFS represents a Ceph FS mount on the host that shares a pod's lifetime.
    /// Deprecated: CephFS is deprecated and the in-tree cephfs type is no longer supported.
    /// +optional
    #[getter]
    fn cephfs(&self) -> ::core::option::Option<PyCephFSVolumeSource> {
        self.0.cephfs.clone().into_option().map(PyCephFSVolumeSource::from)
    }

    /// flocker represents a Flocker volume attached to a kubelet's host machine. This depends on the Flocker control service being running.
    /// Deprecated: Flocker is deprecated and the in-tree flocker type is no longer supported.
    /// +optional
    #[getter]
    fn flocker(&self) -> ::core::option::Option<PyFlockerVolumeSource> {
        self.0.flocker.clone().into_option().map(PyFlockerVolumeSource::from)
    }

    /// downwardAPI represents downward API about the pod that should populate this volume
    /// +optional
    #[getter]
    fn downward_api(&self) -> ::core::option::Option<PyDownwardAPIVolumeSource> {
        self.0.downward_api.clone().into_option().map(PyDownwardAPIVolumeSource::from)
    }

    /// fc represents a Fibre Channel resource that is attached to a kubelet's host machine and then exposed to the pod.
    /// +optional
    #[getter]
    fn fc(&self) -> ::core::option::Option<PyFCVolumeSource> {
        self.0.fc.clone().into_option().map(PyFCVolumeSource::from)
    }

    /// azureFile represents an Azure File Service mount on the host and bind mount to the pod.
    /// Deprecated: AzureFile is deprecated. All operations for the in-tree azureFile type
    /// are redirected to the file.csi.azure.com CSI driver.
    /// +optional
    #[getter]
    fn azure_file(&self) -> ::core::option::Option<PyAzureFileVolumeSource> {
        self.0.azure_file.clone().into_option().map(PyAzureFileVolumeSource::from)
    }

    /// configMap represents a configMap that should populate this volume
    /// +optional
    #[getter]
    fn config_map(&self) -> ::core::option::Option<PyConfigMapVolumeSource> {
        self.0.config_map.clone().into_option().map(PyConfigMapVolumeSource::from)
    }

    /// vsphereVolume represents a vSphere volume attached and mounted on kubelets host machine.
    /// Deprecated: VsphereVolume is deprecated. All operations for the in-tree vsphereVolume type
    /// are redirected to the csi.vsphere.vmware.com CSI driver.
    /// +optional
    #[getter]
    fn vsphere_volume(
        &self,
    ) -> ::core::option::Option<PyVsphereVirtualDiskVolumeSource> {
        self.0
            .vsphere_volume
            .clone()
            .into_option()
            .map(PyVsphereVirtualDiskVolumeSource::from)
    }

    /// quobyte represents a Quobyte mount on the host that shares a pod's lifetime.
    /// Deprecated: Quobyte is deprecated and the in-tree quobyte type is no longer supported.
    /// +optional
    #[getter]
    fn quobyte(&self) -> ::core::option::Option<PyQuobyteVolumeSource> {
        self.0.quobyte.clone().into_option().map(PyQuobyteVolumeSource::from)
    }

    /// azureDisk represents an Azure Data Disk mount on the host and bind mount to the pod.
    /// Deprecated: AzureDisk is deprecated. All operations for the in-tree azureDisk type
    /// are redirected to the disk.csi.azure.com CSI driver.
    /// +optional
    #[getter]
    fn azure_disk(&self) -> ::core::option::Option<PyAzureDiskVolumeSource> {
        self.0.azure_disk.clone().into_option().map(PyAzureDiskVolumeSource::from)
    }

    /// photonPersistentDisk represents a PhotonController persistent disk attached and mounted on kubelets host machine.
    /// Deprecated: PhotonPersistentDisk is deprecated and the in-tree photonPersistentDisk type is no longer supported.
    #[getter]
    fn photon_persistent_disk(
        &self,
    ) -> ::core::option::Option<PyPhotonPersistentDiskVolumeSource> {
        self.0
            .photon_persistent_disk
            .clone()
            .into_option()
            .map(PyPhotonPersistentDiskVolumeSource::from)
    }

    /// projected items for all in one resources secrets, configmaps, and downward API
    #[getter]
    fn projected(&self) -> ::core::option::Option<PyProjectedVolumeSource> {
        self.0.projected.clone().into_option().map(PyProjectedVolumeSource::from)
    }

    /// portworxVolume represents a portworx volume attached and mounted on kubelets host machine.
    /// Deprecated: PortworxVolume is deprecated. All operations for the in-tree portworxVolume type
    /// are redirected to the pxd.portworx.com CSI driver.
    /// +optional
    #[getter]
    fn portworx_volume(&self) -> ::core::option::Option<PyPortworxVolumeSource> {
        self.0.portworx_volume.clone().into_option().map(PyPortworxVolumeSource::from)
    }

    /// scaleIO represents a ScaleIO persistent volume attached and mounted on Kubernetes nodes.
    /// Deprecated: ScaleIO is deprecated and the in-tree scaleIO type is no longer supported.
    /// +optional
    #[getter]
    fn scale_io(&self) -> ::core::option::Option<PyScaleIOVolumeSource> {
        self.0.scale_io.clone().into_option().map(PyScaleIOVolumeSource::from)
    }

    /// storageOS represents a StorageOS volume attached and mounted on Kubernetes nodes.
    /// Deprecated: StorageOS is deprecated and the in-tree storageos type is no longer supported.
    /// +optional
    #[getter]
    fn storageos(&self) -> ::core::option::Option<PyStorageOSVolumeSource> {
        self.0.storageos.clone().into_option().map(PyStorageOSVolumeSource::from)
    }

    /// csi (Container Storage Interface) represents ephemeral storage that is handled by certain external CSI drivers.
    /// +optional
    #[getter]
    fn csi(&self) -> ::core::option::Option<PyCSIVolumeSource> {
        self.0.csi.clone().into_option().map(PyCSIVolumeSource::from)
    }

    /// ephemeral represents a volume that is handled by a cluster storage driver.
    /// The volume's lifecycle is tied to the pod that defines it - it will be created before the pod starts,
    /// and deleted when the pod is removed.
    ///
    /// Use this if:
    /// a) the volume is only needed while the pod runs,
    /// b) features of normal volumes like restoring from snapshot or capacity
    /// tracking are needed,
    /// c) the storage driver is specified through a storage class, and
    /// d) the storage driver supports dynamic volume provisioning through
    /// a PersistentVolumeClaim (see EphemeralVolumeSource for more
    /// information on the connection between this volume type
    /// and PersistentVolumeClaim).
    ///
    /// Use PersistentVolumeClaim or one of the vendor-specific
    /// APIs for volumes that persist for longer than the lifecycle
    /// of an individual pod.
    ///
    /// Use CSI for light-weight local ephemeral volumes if the CSI driver is meant to
    /// be used that way - see the documentation of the driver for
    /// more information.
    ///
    /// A pod can use both types of ephemeral volumes and
    /// persistent volumes at the same time.
    ///
    /// +optional
    #[getter]
    fn ephemeral(&self) -> ::core::option::Option<PyEphemeralVolumeSource> {
        self.0.ephemeral.clone().into_option().map(PyEphemeralVolumeSource::from)
    }

    /// image represents an OCI object (a container image or artifact) pulled and mounted on the kubelet's host machine.
    /// The volume is resolved at pod startup depending on which PullPolicy value is provided:
    ///
    /// - Always: the kubelet always attempts to pull the reference. Container creation will fail If the pull fails.
    /// - Never: the kubelet never pulls the reference and only uses a local image or artifact. Container creation will fail if the reference isn't present.
    /// - IfNotPresent: the kubelet pulls if the reference isn't already present on disk. Container creation will fail if the reference isn't present and the pull fails.
    ///
    /// The volume gets re-resolved if the pod gets deleted and recreated, which means that new remote content will become available on pod recreation.
    /// A failure to resolve or pull the image during pod startup will block containers from starting and may add significant latency. Failures will be retried using normal volume backoff and will be reported on the pod reason and message.
    /// The types of objects that may be mounted by this volume are defined by the container runtime implementation on a host machine and at minimum must include all valid types supported by the container image field.
    /// The OCI object gets mounted in a single directory (spec.containers[*].volumeMounts.mountPath) by merging the manifest layers in the same way as for container images.
    /// The volume will be mounted read-only (ro).
    /// Sub path mounts for containers are not supported (spec.containers[*].volumeMounts.subpath) before 1.33.
    /// The field spec.securityContext.fsGroupChangePolicy has no effect on this volume type.
    /// +optional
    #[getter]
    fn image(&self) -> ::core::option::Option<PyImageVolumeSource> {
        self.0.image.clone().into_option().map(PyImageVolumeSource::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("host_path", false),
                ("empty_dir", false),
                ("gce_persistent_disk", false),
                ("aws_elastic_block_store", false),
                ("git_repo", false),
                ("secret", false),
                ("nfs", false),
                ("iscsi", false),
                ("glusterfs", false),
                ("persistent_volume_claim", false),
                ("rbd", false),
                ("flex_volume", false),
                ("cinder", false),
                ("cephfs", false),
                ("flocker", false),
                ("downward_api", false),
                ("fc", false),
                ("azure_file", false),
                ("config_map", false),
                ("vsphere_volume", false),
                ("quobyte", false),
                ("azure_disk", false),
                ("photon_persistent_disk", false),
                ("projected", false),
                ("portworx_volume", false),
                ("scale_io", false),
                ("storageos", false),
                ("csi", false),
                ("ephemeral", false),
                ("image", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::VolumeSource>
for PyVolumeSource {
    fn from(value: super::k8s::io::api::core::v1::VolumeSource) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyVolumeSource>
for super::k8s::io::api::core::v1::VolumeSource {
    fn from(value: PyVolumeSource) -> Self {
        value.0
    }
}

/// Represents a vSphere volume resource.
#[::pyo3::pyclass(
    name = "VsphereVirtualDiskVolumeSource",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyVsphereVirtualDiskVolumeSource(
    pub super::k8s::io::api::core::v1::VsphereVirtualDiskVolumeSource,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyVsphereVirtualDiskVolumeSource {
    #[new]
    #[pyo3(
        signature = (
            *,
            volume_path = None,
            fs_type = None,
            storage_policy_name = None,
            storage_policy_id = None
        )
    )]
    fn new(
        volume_path: ::core::option::Option<::std::string::String>,
        fs_type: ::core::option::Option<::std::string::String>,
        storage_policy_name: ::core::option::Option<::std::string::String>,
        storage_policy_id: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::VsphereVirtualDiskVolumeSource as ::core::default::Default>::default();
        {
            let value = volume_path;
            inner.volume_path = value;
        }
        {
            let value = fs_type;
            inner.fs_type = value;
        }
        {
            let value = storage_policy_name;
            inner.storage_policy_name = value;
        }
        {
            let value = storage_policy_id;
            inner.storage_policy_id = value;
        }
        Self(inner)
    }

    /// volumePath is the path that identifies vSphere volume vmdk
    #[getter]
    fn volume_path(&self) -> ::core::option::Option<::std::string::String> {
        self.0.volume_path.clone()
    }

    /// fsType is filesystem type to mount.
    /// Must be a filesystem type supported by the host operating system.
    /// Ex. "ext4", "xfs", "ntfs". Implicitly inferred to be "ext4" if unspecified.
    /// +optional
    #[getter]
    fn fs_type(&self) -> ::core::option::Option<::std::string::String> {
        self.0.fs_type.clone()
    }

    /// storagePolicyName is the storage Policy Based Management (SPBM) profile name.
    /// +optional
    #[getter]
    fn storage_policy_name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.storage_policy_name.clone()
    }

    /// storagePolicyID is the storage Policy Based Management (SPBM) profile ID associated with the StoragePolicyName.
    /// +optional
    #[getter]
    fn storage_policy_id(&self) -> ::core::option::Option<::std::string::String> {
        self.0.storage_policy_id.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("volume_path", false),
                ("fs_type", false),
                ("storage_policy_name", false),
                ("storage_policy_id", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::VsphereVirtualDiskVolumeSource>
for PyVsphereVirtualDiskVolumeSource {
    fn from(
        value: super::k8s::io::api::core::v1::VsphereVirtualDiskVolumeSource,
    ) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyVsphereVirtualDiskVolumeSource>
for super::k8s::io::api::core::v1::VsphereVirtualDiskVolumeSource {
    fn from(value: PyVsphereVirtualDiskVolumeSource) -> Self {
        value.0
    }
}

/// The weights of all of the matched WeightedPodAffinityTerm fields are added per-node to find the most preferred node(s)
#[::pyo3::pyclass(
    name = "WeightedPodAffinityTerm",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyWeightedPodAffinityTerm(
    pub super::k8s::io::api::core::v1::WeightedPodAffinityTerm,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyWeightedPodAffinityTerm {
    #[new]
    #[pyo3(signature = (*, weight = None, pod_affinity_term = None))]
    fn new(
        weight: ::core::option::Option<i32>,
        pod_affinity_term: ::core::option::Option<PyPodAffinityTerm>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::WeightedPodAffinityTerm as ::core::default::Default>::default();
        {
            let value = weight;
            inner.weight = value;
        }
        {
            let value = pod_affinity_term;
            inner.pod_affinity_term = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        Self(inner)
    }

    /// weight associated with matching the corresponding podAffinityTerm,
    /// in the range 1-100.
    #[getter]
    fn weight(&self) -> ::core::option::Option<i32> {
        self.0.weight
    }

    /// Required. A pod affinity term, associated with the corresponding weight.
    #[getter]
    fn pod_affinity_term(&self) -> ::core::option::Option<PyPodAffinityTerm> {
        self.0.pod_affinity_term.clone().into_option().map(PyPodAffinityTerm::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("weight", false), ("pod_affinity_term", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::WeightedPodAffinityTerm>
for PyWeightedPodAffinityTerm {
    fn from(value: super::k8s::io::api::core::v1::WeightedPodAffinityTerm) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyWeightedPodAffinityTerm>
for super::k8s::io::api::core::v1::WeightedPodAffinityTerm {
    fn from(value: PyWeightedPodAffinityTerm) -> Self {
        value.0
    }
}

/// WindowsSecurityContextOptions contain Windows-specific options and credentials.
#[::pyo3::pyclass(
    name = "WindowsSecurityContextOptions",
    eq,
    frozen,
    module = "armada_client._core.core",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyWindowsSecurityContextOptions(
    pub super::k8s::io::api::core::v1::WindowsSecurityContextOptions,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyWindowsSecurityContextOptions {
    #[new]
    #[pyo3(
        signature = (
            *,
            gmsa_credential_spec_name = None,
            gmsa_credential_spec = None,
            run_as_user_name = None,
            host_process = None
        )
    )]
    fn new(
        gmsa_credential_spec_name: ::core::option::Option<::std::string::String>,
        gmsa_credential_spec: ::core::option::Option<::std::string::String>,
        run_as_user_name: ::core::option::Option<::std::string::String>,
        host_process: ::core::option::Option<bool>,
    ) -> Self {
        let mut inner = <super::k8s::io::api::core::v1::WindowsSecurityContextOptions as ::core::default::Default>::default();
        {
            let value = gmsa_credential_spec_name;
            inner.gmsa_credential_spec_name = value;
        }
        {
            let value = gmsa_credential_spec;
            inner.gmsa_credential_spec = value;
        }
        {
            let value = run_as_user_name;
            inner.run_as_user_name = value;
        }
        {
            let value = host_process;
            inner.host_process = value;
        }
        Self(inner)
    }

    /// GMSACredentialSpecName is the name of the GMSA credential spec to use.
    /// +optional
    #[getter]
    fn gmsa_credential_spec_name(
        &self,
    ) -> ::core::option::Option<::std::string::String> {
        self.0.gmsa_credential_spec_name.clone()
    }

    /// GMSACredentialSpec is where the GMSA admission webhook
    /// (https://github.com/kubernetes-sigs/windows-gmsa) inlines the contents of the
    /// GMSA credential spec named by the GMSACredentialSpecName field.
    /// +optional
    #[getter]
    fn gmsa_credential_spec(&self) -> ::core::option::Option<::std::string::String> {
        self.0.gmsa_credential_spec.clone()
    }

    /// The UserName in Windows to run the entrypoint of the container process.
    /// Defaults to the user specified in image metadata if unspecified.
    /// May also be set in PodSecurityContext. If set in both SecurityContext and
    /// PodSecurityContext, the value specified in SecurityContext takes precedence.
    /// +optional
    #[getter]
    fn run_as_user_name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.run_as_user_name.clone()
    }

    /// HostProcess determines if a container should be run as a 'Host Process' container.
    /// All of a Pod's containers must have the same effective HostProcess value
    /// (it is not allowed to have a mix of HostProcess containers and non-HostProcess containers).
    /// In addition, if HostProcess is true then HostNetwork must also be set to true.
    /// +optional
    #[getter]
    fn host_process(&self) -> ::core::option::Option<bool> {
        self.0.host_process
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("gmsa_credential_spec_name", false),
                ("gmsa_credential_spec", false),
                ("run_as_user_name", false),
                ("host_process", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::core::v1::WindowsSecurityContextOptions>
for PyWindowsSecurityContextOptions {
    fn from(
        value: super::k8s::io::api::core::v1::WindowsSecurityContextOptions,
    ) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyWindowsSecurityContextOptions>
for super::k8s::io::api::core::v1::WindowsSecurityContextOptions {
    fn from(value: PyWindowsSecurityContextOptions) -> Self {
        value.0
    }
}

/// HTTPIngressPath associates a path with a backend. Incoming urls matching the
/// path are forwarded to the backend.
#[::pyo3::pyclass(
    name = "HTTPIngressPath",
    eq,
    frozen,
    module = "armada_client._core.networking",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyHTTPIngressPath(pub super::k8s::io::api::networking::v1::HTTPIngressPath);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyHTTPIngressPath {
    /// path is matched against the path of an incoming request. Currently it can
    /// contain characters disallowed from the conventional "path" part of a URL
    /// as defined by RFC 3986. Paths must begin with a '/' and must be present
    /// when using PathType with value "Exact" or "Prefix".
    /// +optional
    #[getter]
    fn path(&self) -> ::core::option::Option<::std::string::String> {
        self.0.path.clone()
    }

    /// pathType determines the interpretation of the path matching. PathType can
    /// be one of the following values:
    /// * Exact: Matches the URL path exactly.
    /// * Prefix: Matches based on a URL path prefix split by '/'. Matching is
    /// done on a path element by element basis. A path element refers is the
    /// list of labels in the path split by the '/' separator. A request is a
    /// match for path p if every p is an element-wise prefix of p of the
    /// request path. Note that if the last element of the path is a substring
    /// of the last element in request path, it is not a match (e.g. /foo/bar
    /// matches /foo/bar/baz, but does not match /foo/barbaz).
    /// * ImplementationSpecific: Interpretation of the Path matching is up to
    /// the IngressClass. Implementations can treat this as a separate PathType
    /// or treat it identically to Prefix or Exact path types.
    /// Implementations are required to support all path types.
    #[getter]
    fn path_type(&self) -> ::core::option::Option<::std::string::String> {
        self.0.path_type.clone()
    }

    /// backend defines the referenced service endpoint to which the traffic
    /// will be forwarded to.
    #[getter]
    fn backend(&self) -> ::core::option::Option<PyIngressBackend> {
        self.0.backend.clone().into_option().map(PyIngressBackend::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("path", false), ("path_type", false), ("backend", false)],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::networking::v1::HTTPIngressPath>
for PyHTTPIngressPath {
    fn from(value: super::k8s::io::api::networking::v1::HTTPIngressPath) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyHTTPIngressPath>
for super::k8s::io::api::networking::v1::HTTPIngressPath {
    fn from(value: PyHTTPIngressPath) -> Self {
        value.0
    }
}

/// HTTPIngressRuleValue is a list of http selectors pointing to backends.
/// In the example: http://<host>/<path>?<searchpart> -> backend where
/// where parts of the url correspond to RFC 3986, this resource will be used
/// to match against everything after the last '/' and before the first '?'
/// or '#'.
#[::pyo3::pyclass(
    name = "HTTPIngressRuleValue",
    eq,
    frozen,
    module = "armada_client._core.networking",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyHTTPIngressRuleValue(
    pub super::k8s::io::api::networking::v1::HTTPIngressRuleValue,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyHTTPIngressRuleValue {
    /// paths is a collection of paths that map requests to backends.
    /// +listType=atomic
    #[getter]
    fn paths(&self) -> ::std::vec::Vec<PyHTTPIngressPath> {
        self.0.paths.iter().cloned().map(PyHTTPIngressPath::from).collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("paths", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::networking::v1::HTTPIngressRuleValue>
for PyHTTPIngressRuleValue {
    fn from(value: super::k8s::io::api::networking::v1::HTTPIngressRuleValue) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyHTTPIngressRuleValue>
for super::k8s::io::api::networking::v1::HTTPIngressRuleValue {
    fn from(value: PyHTTPIngressRuleValue) -> Self {
        value.0
    }
}

/// Ingress is a collection of rules that allow inbound connections to reach the
/// endpoints defined by a backend. An Ingress can be configured to give services
/// externally-reachable urls, load balance traffic, terminate SSL, offer name
/// based virtual hosting etc.
#[::pyo3::pyclass(
    name = "Ingress",
    eq,
    frozen,
    module = "armada_client._core.networking",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyIngress(pub super::k8s::io::api::networking::v1::Ingress);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyIngress {
    /// Standard object's metadata.
    /// More info: https://git.k8s.io/community/contributors/devel/sig-architecture/api-conventions.md#metadata
    /// +optional
    #[getter]
    fn metadata(&self) -> ::core::option::Option<PyObjectMeta> {
        self.0.metadata.clone().into_option().map(PyObjectMeta::from)
    }

    /// spec is the desired state of the Ingress.
    /// More info: https://git.k8s.io/community/contributors/devel/sig-architecture/api-conventions.md#spec-and-status
    /// +optional
    #[getter]
    fn spec(&self) -> ::core::option::Option<PyIngressSpec> {
        self.0.spec.clone().into_option().map(PyIngressSpec::from)
    }

    /// status is the current state of the Ingress.
    /// More info: https://git.k8s.io/community/contributors/devel/sig-architecture/api-conventions.md#spec-and-status
    /// +optional
    #[getter]
    fn status(&self) -> ::core::option::Option<PyIngressStatus> {
        self.0.status.clone().into_option().map(PyIngressStatus::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("metadata", false), ("spec", false), ("status", false)],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::networking::v1::Ingress> for PyIngress {
    fn from(value: super::k8s::io::api::networking::v1::Ingress) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyIngress> for super::k8s::io::api::networking::v1::Ingress {
    fn from(value: PyIngress) -> Self {
        value.0
    }
}

/// IngressBackend describes all endpoints for a given service and port.
#[::pyo3::pyclass(
    name = "IngressBackend",
    eq,
    frozen,
    module = "armada_client._core.networking",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyIngressBackend(pub super::k8s::io::api::networking::v1::IngressBackend);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyIngressBackend {
    /// service references a service as a backend.
    /// This is a mutually exclusive setting with "Resource".
    /// +optional
    #[getter]
    fn service(&self) -> ::core::option::Option<PyIngressServiceBackend> {
        self.0.service.clone().into_option().map(PyIngressServiceBackend::from)
    }

    /// resource is an ObjectRef to another Kubernetes resource in the namespace
    /// of the Ingress object. If resource is specified, a service.Name and
    /// service.Port must not be specified.
    /// This is a mutually exclusive setting with "Service".
    /// +optional
    #[getter]
    fn resource(&self) -> ::core::option::Option<PyTypedLocalObjectReference> {
        self.0.resource.clone().into_option().map(PyTypedLocalObjectReference::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("service", false), ("resource", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::networking::v1::IngressBackend>
for PyIngressBackend {
    fn from(value: super::k8s::io::api::networking::v1::IngressBackend) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyIngressBackend>
for super::k8s::io::api::networking::v1::IngressBackend {
    fn from(value: PyIngressBackend) -> Self {
        value.0
    }
}

/// IngressLoadBalancerIngress represents the status of a load-balancer ingress point.
#[::pyo3::pyclass(
    name = "IngressLoadBalancerIngress",
    eq,
    frozen,
    module = "armada_client._core.networking",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyIngressLoadBalancerIngress(
    pub super::k8s::io::api::networking::v1::IngressLoadBalancerIngress,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyIngressLoadBalancerIngress {
    /// ip is set for load-balancer ingress points that are IP based.
    /// +optional
    #[getter]
    fn ip(&self) -> ::core::option::Option<::std::string::String> {
        self.0.ip.clone()
    }

    /// hostname is set for load-balancer ingress points that are DNS based.
    /// +optional
    #[getter]
    fn hostname(&self) -> ::core::option::Option<::std::string::String> {
        self.0.hostname.clone()
    }

    /// ports provides information about the ports exposed by this LoadBalancer.
    /// +listType=atomic
    /// +optional
    #[getter]
    fn ports(&self) -> ::std::vec::Vec<PyIngressPortStatus> {
        self.0.ports.iter().cloned().map(PyIngressPortStatus::from).collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("ip", false), ("hostname", false), ("ports", false)],
        )
    }
}

impl ::core::convert::From<
    super::k8s::io::api::networking::v1::IngressLoadBalancerIngress,
> for PyIngressLoadBalancerIngress {
    fn from(
        value: super::k8s::io::api::networking::v1::IngressLoadBalancerIngress,
    ) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyIngressLoadBalancerIngress>
for super::k8s::io::api::networking::v1::IngressLoadBalancerIngress {
    fn from(value: PyIngressLoadBalancerIngress) -> Self {
        value.0
    }
}

/// IngressLoadBalancerStatus represents the status of a load-balancer.
#[::pyo3::pyclass(
    name = "IngressLoadBalancerStatus",
    eq,
    frozen,
    module = "armada_client._core.networking",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyIngressLoadBalancerStatus(
    pub super::k8s::io::api::networking::v1::IngressLoadBalancerStatus,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyIngressLoadBalancerStatus {
    /// ingress is a list containing ingress points for the load-balancer.
    /// +optional
    /// +listType=atomic
    #[getter]
    fn ingress(&self) -> ::std::vec::Vec<PyIngressLoadBalancerIngress> {
        self.0.ingress.iter().cloned().map(PyIngressLoadBalancerIngress::from).collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("ingress", false)])
    }
}

impl ::core::convert::From<
    super::k8s::io::api::networking::v1::IngressLoadBalancerStatus,
> for PyIngressLoadBalancerStatus {
    fn from(
        value: super::k8s::io::api::networking::v1::IngressLoadBalancerStatus,
    ) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyIngressLoadBalancerStatus>
for super::k8s::io::api::networking::v1::IngressLoadBalancerStatus {
    fn from(value: PyIngressLoadBalancerStatus) -> Self {
        value.0
    }
}

/// IngressPortStatus represents the error condition of a service port
#[::pyo3::pyclass(
    name = "IngressPortStatus",
    eq,
    frozen,
    module = "armada_client._core.networking",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyIngressPortStatus(
    pub super::k8s::io::api::networking::v1::IngressPortStatus,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyIngressPortStatus {
    /// port is the port number of the ingress port.
    #[getter]
    fn port(&self) -> ::core::option::Option<i32> {
        self.0.port
    }

    /// protocol is the protocol of the ingress port.
    /// The supported values are: "TCP", "UDP", "SCTP"
    #[getter]
    fn protocol(&self) -> ::core::option::Option<::std::string::String> {
        self.0.protocol.clone()
    }

    /// error is to record the problem with the service port
    /// The format of the error shall comply with the following rules:
    /// - built-in error values shall be specified in this file and those shall use
    /// CamelCase names
    /// - cloud provider specific error values must have names that comply with the
    /// format foo.example.com/CamelCase.
    /// ---
    /// The regex it matches is (dns1123SubdomainFmt/)?(qualifiedNameFmt)
    /// +optional
    /// +kubebuilder:validation:Required
    /// +kubebuilder:validation:Pattern=`^([a-z0-9]([-a-z0-9]*[a-z0-9])?(\.[a-z0-9]([-a-z0-9]*[a-z0-9])?)*/)?(([A-Za-z0-9][-A-Za-z0-9_.]*)?[A-Za-z0-9])$`
    /// +kubebuilder:validation:MaxLength=316
    #[getter]
    fn error(&self) -> ::core::option::Option<::std::string::String> {
        self.0.error.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("port", false), ("protocol", false), ("error", false)],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::networking::v1::IngressPortStatus>
for PyIngressPortStatus {
    fn from(value: super::k8s::io::api::networking::v1::IngressPortStatus) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyIngressPortStatus>
for super::k8s::io::api::networking::v1::IngressPortStatus {
    fn from(value: PyIngressPortStatus) -> Self {
        value.0
    }
}

/// IngressRule represents the rules mapping the paths under a specified host to
/// the related backend services. Incoming requests are first evaluated for a host
/// match, then routed to the backend associated with the matching IngressRuleValue.
#[::pyo3::pyclass(
    name = "IngressRule",
    eq,
    frozen,
    module = "armada_client._core.networking",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyIngressRule(pub super::k8s::io::api::networking::v1::IngressRule);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyIngressRule {
    /// host is the fully qualified domain name of a network host, as defined by RFC 3986.
    /// Note the following deviations from the "host" part of the
    /// URI as defined in RFC 3986:
    /// 1. IPs are not allowed. Currently an IngressRuleValue can only apply to
    /// the IP in the Spec of the parent Ingress.
    /// 2. The `:` delimiter is not respected because ports are not allowed.
    /// Currently the port of an Ingress is implicitly :80 for http and
    /// :443 for https.
    /// Both these may change in the future.
    /// Incoming requests are matched against the host before the
    /// IngressRuleValue. If the host is unspecified, the Ingress routes all
    /// traffic based on the specified IngressRuleValue.
    ///
    /// host can be "precise" which is a domain name without the terminating dot of
    /// a network host (e.g. "foo.bar.com") or "wildcard", which is a domain name
    /// prefixed with a single wildcard label (e.g. "*.foo.com").
    /// The wildcard character '*' must appear by itself as the first DNS label and
    /// matches only a single label. You cannot have a wildcard label by itself (e.g. Host == "*").
    /// Requests will be matched against the Host field in the following way:
    /// 1. If host is precise, the request matches this rule if the http host header is equal to Host.
    /// 2. If host is a wildcard, then the request matches this rule if the http host header
    /// is to equal to the suffix (removing the first label) of the wildcard rule.
    /// +optional
    #[getter]
    fn host(&self) -> ::core::option::Option<::std::string::String> {
        self.0.host.clone()
    }

    /// IngressRuleValue represents a rule to route requests for this IngressRule.
    /// If unspecified, the rule defaults to a http catch-all. Whether that sends
    /// just traffic matching the host to the default backend or all traffic to the
    /// default backend, is left to the controller fulfilling the Ingress. Http is
    /// currently the only supported IngressRuleValue.
    /// +optional
    #[getter]
    fn ingress_rule_value(&self) -> ::core::option::Option<PyIngressRuleValue> {
        self.0.ingress_rule_value.clone().into_option().map(PyIngressRuleValue::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("host", false), ("ingress_rule_value", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::networking::v1::IngressRule>
for PyIngressRule {
    fn from(value: super::k8s::io::api::networking::v1::IngressRule) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyIngressRule>
for super::k8s::io::api::networking::v1::IngressRule {
    fn from(value: PyIngressRule) -> Self {
        value.0
    }
}

/// IngressRuleValue represents a rule to apply against incoming requests. If the
/// rule is satisfied, the request is routed to the specified backend. Currently
/// mixing different types of rules in a single Ingress is disallowed, so exactly
/// one of the following must be set.
#[::pyo3::pyclass(
    name = "IngressRuleValue",
    eq,
    frozen,
    module = "armada_client._core.networking",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyIngressRuleValue(pub super::k8s::io::api::networking::v1::IngressRuleValue);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyIngressRuleValue {
    /// +optional
    #[getter]
    fn http(&self) -> ::core::option::Option<PyHTTPIngressRuleValue> {
        self.0.http.clone().into_option().map(PyHTTPIngressRuleValue::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("http", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::networking::v1::IngressRuleValue>
for PyIngressRuleValue {
    fn from(value: super::k8s::io::api::networking::v1::IngressRuleValue) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyIngressRuleValue>
for super::k8s::io::api::networking::v1::IngressRuleValue {
    fn from(value: PyIngressRuleValue) -> Self {
        value.0
    }
}

/// IngressServiceBackend references a Kubernetes Service as a Backend.
#[::pyo3::pyclass(
    name = "IngressServiceBackend",
    eq,
    frozen,
    module = "armada_client._core.networking",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyIngressServiceBackend(
    pub super::k8s::io::api::networking::v1::IngressServiceBackend,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyIngressServiceBackend {
    /// name is the referenced service. The service must exist in
    /// the same namespace as the Ingress object.
    #[getter]
    fn name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.name.clone()
    }

    /// port of the referenced service. A port name or port number
    /// is required for a IngressServiceBackend.
    #[getter]
    fn port(&self) -> ::core::option::Option<PyServiceBackendPort> {
        self.0.port.clone().into_option().map(PyServiceBackendPort::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("name", false), ("port", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::networking::v1::IngressServiceBackend>
for PyIngressServiceBackend {
    fn from(value: super::k8s::io::api::networking::v1::IngressServiceBackend) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyIngressServiceBackend>
for super::k8s::io::api::networking::v1::IngressServiceBackend {
    fn from(value: PyIngressServiceBackend) -> Self {
        value.0
    }
}

/// IngressSpec describes the Ingress the user wishes to exist.
#[::pyo3::pyclass(
    name = "IngressSpec",
    eq,
    frozen,
    module = "armada_client._core.networking",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyIngressSpec(pub super::k8s::io::api::networking::v1::IngressSpec);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyIngressSpec {
    /// ingressClassName is the name of an IngressClass cluster resource. Ingress
    /// controller implementations use this field to know whether they should be
    /// serving this Ingress resource, by a transitive connection
    /// (controller -> IngressClass -> Ingress resource). Although the
    /// `kubernetes.io/ingress.class` annotation (simple constant name) was never
    /// formally defined, it was widely supported by Ingress controllers to create
    /// a direct binding between Ingress controller and Ingress resources. Newly
    /// created Ingress resources should prefer using the field. However, even
    /// though the annotation is officially deprecated, for backwards compatibility
    /// reasons, ingress controllers should still honor that annotation if present.
    /// +optional
    #[getter]
    fn ingress_class_name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.ingress_class_name.clone()
    }

    /// defaultBackend is the backend that should handle requests that don't
    /// match any rule. If Rules are not specified, DefaultBackend must be specified.
    /// If DefaultBackend is not set, the handling of requests that do not match any
    /// of the rules will be up to the Ingress controller.
    /// +optional
    #[getter]
    fn default_backend(&self) -> ::core::option::Option<PyIngressBackend> {
        self.0.default_backend.clone().into_option().map(PyIngressBackend::from)
    }

    /// tls represents the TLS configuration. Currently the Ingress only supports a
    /// single TLS port, 443. If multiple members of this list specify different hosts,
    /// they will be multiplexed on the same port according to the hostname specified
    /// through the SNI TLS extension, if the ingress controller fulfilling the
    /// ingress supports SNI.
    /// +listType=atomic
    /// +optional
    #[getter]
    fn tls(&self) -> ::std::vec::Vec<PyIngressTLS> {
        self.0.tls.iter().cloned().map(PyIngressTLS::from).collect()
    }

    /// rules is a list of host rules used to configure the Ingress. If unspecified,
    /// or no rule matches, all traffic is sent to the default backend.
    /// +listType=atomic
    /// +optional
    #[getter]
    fn rules(&self) -> ::std::vec::Vec<PyIngressRule> {
        self.0.rules.iter().cloned().map(PyIngressRule::from).collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("ingress_class_name", false),
                ("default_backend", false),
                ("tls", false),
                ("rules", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::api::networking::v1::IngressSpec>
for PyIngressSpec {
    fn from(value: super::k8s::io::api::networking::v1::IngressSpec) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyIngressSpec>
for super::k8s::io::api::networking::v1::IngressSpec {
    fn from(value: PyIngressSpec) -> Self {
        value.0
    }
}

/// IngressStatus describe the current state of the Ingress.
#[::pyo3::pyclass(
    name = "IngressStatus",
    eq,
    frozen,
    module = "armada_client._core.networking",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyIngressStatus(pub super::k8s::io::api::networking::v1::IngressStatus);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyIngressStatus {
    /// loadBalancer contains the current status of the load-balancer.
    /// +optional
    #[getter]
    fn load_balancer(&self) -> ::core::option::Option<PyIngressLoadBalancerStatus> {
        self.0.load_balancer.clone().into_option().map(PyIngressLoadBalancerStatus::from)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("load_balancer", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::networking::v1::IngressStatus>
for PyIngressStatus {
    fn from(value: super::k8s::io::api::networking::v1::IngressStatus) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyIngressStatus>
for super::k8s::io::api::networking::v1::IngressStatus {
    fn from(value: PyIngressStatus) -> Self {
        value.0
    }
}

/// IngressTLS describes the transport layer security associated with an ingress.
#[::pyo3::pyclass(
    name = "IngressTLS",
    eq,
    frozen,
    module = "armada_client._core.networking",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyIngressTLS(pub super::k8s::io::api::networking::v1::IngressTLS);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyIngressTLS {
    /// hosts is a list of hosts included in the TLS certificate. The values in
    /// this list must match the name/s used in the tlsSecret. Defaults to the
    /// wildcard host setting for the loadbalancer controller fulfilling this
    /// Ingress, if left unspecified.
    /// +listType=atomic
    /// +optional
    #[getter]
    fn hosts(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.hosts.clone()
    }

    /// secretName is the name of the secret used to terminate TLS traffic on
    /// port 443. Field is left optional to allow TLS routing based on SNI
    /// hostname alone. If the SNI host in a listener conflicts with the "Host"
    /// header field used by an IngressRule, the SNI host is used for termination
    /// and value of the "Host" header is used for routing.
    /// +optional
    #[getter]
    fn secret_name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.secret_name.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("hosts", false), ("secret_name", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::networking::v1::IngressTLS>
for PyIngressTLS {
    fn from(value: super::k8s::io::api::networking::v1::IngressTLS) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyIngressTLS>
for super::k8s::io::api::networking::v1::IngressTLS {
    fn from(value: PyIngressTLS) -> Self {
        value.0
    }
}

/// ServiceBackendPort is the service port being referenced.
/// +structType=atomic
#[::pyo3::pyclass(
    name = "ServiceBackendPort",
    eq,
    frozen,
    module = "armada_client._core.networking",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyServiceBackendPort(
    pub super::k8s::io::api::networking::v1::ServiceBackendPort,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyServiceBackendPort {
    /// name is the name of the port on the Service.
    /// This is a mutually exclusive setting with "Number".
    /// +optional
    #[getter]
    fn name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.name.clone()
    }

    /// number is the numerical port number (e.g. 80) on the Service.
    /// This is a mutually exclusive setting with "Name".
    /// +optional
    #[getter]
    fn number(&self) -> ::core::option::Option<i32> {
        self.0.number
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("name", false), ("number", false)])
    }
}

impl ::core::convert::From<super::k8s::io::api::networking::v1::ServiceBackendPort>
for PyServiceBackendPort {
    fn from(value: super::k8s::io::api::networking::v1::ServiceBackendPort) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyServiceBackendPort>
for super::k8s::io::api::networking::v1::ServiceBackendPort {
    fn from(value: PyServiceBackendPort) -> Self {
        value.0
    }
}

/// Condition contains details for one aspect of the current state of this API Resource.
/// ---
/// This struct is intended for direct use as an array at the field path .status.conditions.  For example,
///
/// type FooStatus struct{
/// // Represents the observations of a foo's current state.
/// // Known .status.conditions.type are: "Available", "Progressing", and "Degraded"
/// // +patchMergeKey=type
/// // +patchStrategy=merge
/// // +listType=map
/// // +listMapKey=type
/// Conditions []metav1.Condition `json:"conditions,omitempty" patchStrategy:"merge" patchMergeKey:"type" protobuf:"bytes,1,rep,name=conditions"`
///
/// // other fields
/// }
#[::pyo3::pyclass(
    name = "Condition",
    eq,
    frozen,
    module = "armada_client._core.meta",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyCondition(pub super::k8s::io::apimachinery::pkg::apis::meta::v1::Condition);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyCondition {
    /// type of condition in CamelCase or in foo.example.com/CamelCase.
    /// ---
    /// Many .condition.type values are consistent across resources like Available, but because arbitrary conditions can be
    /// useful (see .node.status.conditions), the ability to deconflict is important.
    /// The regex it matches is (dns1123SubdomainFmt/)?(qualifiedNameFmt)
    /// +required
    /// +kubebuilder:validation:Required
    /// +kubebuilder:validation:Pattern=`^([a-z0-9]([-a-z0-9]*[a-z0-9])?(\.[a-z0-9]([-a-z0-9]*[a-z0-9])?)*/)?(([A-Za-z0-9][-A-Za-z0-9_.]*)?[A-Za-z0-9])$`
    /// +kubebuilder:validation:MaxLength=316
    #[getter]
    fn r#type(&self) -> ::core::option::Option<::std::string::String> {
        self.0.r#type.clone()
    }

    /// status of the condition, one of True, False, Unknown.
    /// +required
    /// +kubebuilder:validation:Required
    /// +kubebuilder:validation:Enum=True;False;Unknown
    #[getter]
    fn status(&self) -> ::core::option::Option<::std::string::String> {
        self.0.status.clone()
    }

    /// observedGeneration represents the .metadata.generation that the condition was set based upon.
    /// For instance, if .metadata.generation is currently 12, but the .status.conditions[x].observedGeneration is 9, the condition is out of date
    /// with respect to the current state of the instance.
    /// +optional
    /// +kubebuilder:validation:Minimum=0
    #[getter]
    fn observed_generation(&self) -> ::core::option::Option<i64> {
        self.0.observed_generation
    }

    /// lastTransitionTime is the last time the condition transitioned from one status to another.
    /// This should be when the underlying condition changed.  If that is not known, then using the time when the API field changed is acceptable.
    /// +required
    /// +kubebuilder:validation:Required
    /// +kubebuilder:validation:Type=string
    /// +kubebuilder:validation:Format=date-time
    #[getter]
    fn last_transition_time(&self) -> ::core::option::Option<PyTime> {
        self.0.last_transition_time.clone().into_option().map(PyTime::from)
    }

    /// reason contains a programmatic identifier indicating the reason for the condition's last transition.
    /// Producers of specific condition types may define expected values and meanings for this field,
    /// and whether the values are considered a guaranteed API.
    /// The value should be a CamelCase string.
    /// This field may not be empty.
    /// +required
    /// +kubebuilder:validation:Required
    /// +kubebuilder:validation:MaxLength=1024
    /// +kubebuilder:validation:MinLength=1
    /// +kubebuilder:validation:Pattern=`^[A-Za-z]([A-Za-z0-9_,:]*[A-Za-z0-9_])?$`
    #[getter]
    fn reason(&self) -> ::core::option::Option<::std::string::String> {
        self.0.reason.clone()
    }

    /// message is a human readable message indicating details about the transition.
    /// This may be an empty string.
    /// +required
    /// +kubebuilder:validation:Required
    /// +kubebuilder:validation:MaxLength=32768
    #[getter]
    fn message(&self) -> ::core::option::Option<::std::string::String> {
        self.0.message.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("type", false),
                ("status", false),
                ("observed_generation", false),
                ("last_transition_time", false),
                ("reason", false),
                ("message", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::apimachinery::pkg::apis::meta::v1::Condition>
for PyCondition {
    fn from(
        value: super::k8s::io::apimachinery::pkg::apis::meta::v1::Condition,
    ) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyCondition>
for super::k8s::io::apimachinery::pkg::apis::meta::v1::Condition {
    fn from(value: PyCondition) -> Self {
        value.0
    }
}

/// FieldsV1 stores a set of fields in a data structure like a Trie, in JSON format.
///
/// Each key is either a '.' representing the field itself, and will always map to an empty set,
/// or a string representing a sub-field or item. The string will follow one of these four formats:
/// 'f:<name>', where <name> is the name of a field in a struct, or key in a map
/// 'v:<value>', where <value> is the exact json formatted value of a list item
/// 'i:<index>', where <index> is position of a item in a list
/// 'k:<keys>', where <keys> is a map of  a list item's key fields to their unique values
/// If a key maps to an empty Fields value, the field that key represents is part of the set.
///
/// The exact format is defined in sigs.k8s.io/structured-merge-diff
/// +k8s:deepcopy-gen=false
/// +protobuf.options.marshal=false
/// +protobuf.options.(gogoproto.goproto_stringer)=false
#[::pyo3::pyclass(
    name = "FieldsV1",
    eq,
    frozen,
    module = "armada_client._core.meta",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyFieldsV1(pub super::k8s::io::apimachinery::pkg::apis::meta::v1::FieldsV1);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyFieldsV1 {
    #[new]
    #[pyo3(signature = (*, raw = None))]
    fn new(raw: ::core::option::Option<::pyo3::pybacked::PyBackedBytes>) -> Self {
        let mut inner = <super::k8s::io::apimachinery::pkg::apis::meta::v1::FieldsV1 as ::core::default::Default>::default();
        {
            let value = raw;
            inner.raw = value.map(|v| v.to_vec());
        }
        Self(inner)
    }

    /// Raw is the underlying serialization of this object.
    ///
    /// Deprecated: Direct access to this field is deprecated. Use GetRawBytes, GetRawString, SetRawBytes, SetRawString, GetRawReader, NewFieldsV1 instead.
    #[getter]
    fn raw(&self) -> ::core::option::Option<::std::borrow::Cow<'_, [u8]>> {
        self.0.raw.as_deref().map(::std::borrow::Cow::Borrowed)
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("raw", false)])
    }
}

impl ::core::convert::From<super::k8s::io::apimachinery::pkg::apis::meta::v1::FieldsV1>
for PyFieldsV1 {
    fn from(value: super::k8s::io::apimachinery::pkg::apis::meta::v1::FieldsV1) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyFieldsV1>
for super::k8s::io::apimachinery::pkg::apis::meta::v1::FieldsV1 {
    fn from(value: PyFieldsV1) -> Self {
        value.0
    }
}

/// A label selector is a label query over a set of resources. The result of matchLabels and
/// matchExpressions are ANDed. An empty label selector matches all objects. A null
/// label selector matches no objects.
/// +structType=atomic
#[::pyo3::pyclass(
    name = "LabelSelector",
    eq,
    frozen,
    module = "armada_client._core.meta",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyLabelSelector(
    pub super::k8s::io::apimachinery::pkg::apis::meta::v1::LabelSelector,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyLabelSelector {
    #[new]
    #[pyo3(signature = (*, match_labels = None, match_expressions = None))]
    fn new(
        match_labels: ::core::option::Option<
            ::std::collections::HashMap<::std::string::String, ::std::string::String>,
        >,
        match_expressions: ::core::option::Option<
            ::std::vec::Vec<PyLabelSelectorRequirement>,
        >,
    ) -> Self {
        let mut inner = <super::k8s::io::apimachinery::pkg::apis::meta::v1::LabelSelector as ::core::default::Default>::default();
        if let ::core::option::Option::Some(value) = match_labels {
            inner.match_labels = value.into_iter().collect();
        }
        if let ::core::option::Option::Some(value) = match_expressions {
            inner.match_expressions = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        Self(inner)
    }

    /// matchLabels is a map of {key,value} pairs. A single {key,value} in the matchLabels
    /// map is equivalent to an element of matchExpressions, whose key field is "key", the
    /// operator is "In", and the values array contains only "value". The requirements are ANDed.
    /// +optional
    #[getter]
    fn match_labels(
        &self,
    ) -> ::std::collections::HashMap<::std::string::String, ::std::string::String> {
        self.0
            .match_labels
            .iter()
            .map(|(k, v)| (
                ::core::clone::Clone::clone(k),
                ::core::clone::Clone::clone(v),
            ))
            .collect()
    }

    /// matchExpressions is a list of label selector requirements. The requirements are ANDed.
    /// +optional
    /// +listType=atomic
    #[getter]
    fn match_expressions(&self) -> ::std::vec::Vec<PyLabelSelectorRequirement> {
        self.0
            .match_expressions
            .iter()
            .cloned()
            .map(PyLabelSelectorRequirement::from)
            .collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("match_labels", false), ("match_expressions", false)],
        )
    }
}

impl ::core::convert::From<
    super::k8s::io::apimachinery::pkg::apis::meta::v1::LabelSelector,
> for PyLabelSelector {
    fn from(
        value: super::k8s::io::apimachinery::pkg::apis::meta::v1::LabelSelector,
    ) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyLabelSelector>
for super::k8s::io::apimachinery::pkg::apis::meta::v1::LabelSelector {
    fn from(value: PyLabelSelector) -> Self {
        value.0
    }
}

/// A label selector requirement is a selector that contains values, a key, and an operator that
/// relates the key and values.
#[::pyo3::pyclass(
    name = "LabelSelectorRequirement",
    eq,
    frozen,
    module = "armada_client._core.meta",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyLabelSelectorRequirement(
    pub super::k8s::io::apimachinery::pkg::apis::meta::v1::LabelSelectorRequirement,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyLabelSelectorRequirement {
    #[new]
    #[pyo3(signature = (*, key = None, operator = None, values = None))]
    fn new(
        key: ::core::option::Option<::std::string::String>,
        operator: ::core::option::Option<::std::string::String>,
        values: ::core::option::Option<::std::vec::Vec<::std::string::String>>,
    ) -> Self {
        let mut inner = <super::k8s::io::apimachinery::pkg::apis::meta::v1::LabelSelectorRequirement as ::core::default::Default>::default();
        {
            let value = key;
            inner.key = value;
        }
        {
            let value = operator;
            inner.operator = value;
        }
        if let ::core::option::Option::Some(value) = values {
            inner.values = value;
        }
        Self(inner)
    }

    /// key is the label key that the selector applies to.
    #[getter]
    fn key(&self) -> ::core::option::Option<::std::string::String> {
        self.0.key.clone()
    }

    /// operator represents a key's relationship to a set of values.
    /// Valid operators are In, NotIn, Exists and DoesNotExist.
    #[getter]
    fn operator(&self) -> ::core::option::Option<::std::string::String> {
        self.0.operator.clone()
    }

    /// values is an array of string values. If the operator is In or NotIn,
    /// the values array must be non-empty. If the operator is Exists or DoesNotExist,
    /// the values array must be empty. This array is replaced during a strategic
    /// merge patch.
    /// +optional
    /// +listType=atomic
    #[getter]
    fn values(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.values.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[("key", false), ("operator", false), ("values", false)],
        )
    }
}

impl ::core::convert::From<
    super::k8s::io::apimachinery::pkg::apis::meta::v1::LabelSelectorRequirement,
> for PyLabelSelectorRequirement {
    fn from(
        value: super::k8s::io::apimachinery::pkg::apis::meta::v1::LabelSelectorRequirement,
    ) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyLabelSelectorRequirement>
for super::k8s::io::apimachinery::pkg::apis::meta::v1::LabelSelectorRequirement {
    fn from(value: PyLabelSelectorRequirement) -> Self {
        value.0
    }
}

/// ManagedFieldsEntry is a workflow-id, a FieldSet and the group version of the resource
/// that the fieldset applies to.
#[::pyo3::pyclass(
    name = "ManagedFieldsEntry",
    eq,
    frozen,
    module = "armada_client._core.meta",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyManagedFieldsEntry(
    pub super::k8s::io::apimachinery::pkg::apis::meta::v1::ManagedFieldsEntry,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyManagedFieldsEntry {
    #[new]
    #[pyo3(
        signature = (
            *,
            manager = None,
            operation = None,
            api_version = None,
            time = None,
            fields_type = None,
            fields_v1 = None,
            subresource = None
        )
    )]
    fn new(
        manager: ::core::option::Option<::std::string::String>,
        operation: ::core::option::Option<::std::string::String>,
        api_version: ::core::option::Option<::std::string::String>,
        time: ::core::option::Option<PyTime>,
        fields_type: ::core::option::Option<::std::string::String>,
        fields_v1: ::core::option::Option<PyFieldsV1>,
        subresource: ::core::option::Option<::std::string::String>,
    ) -> Self {
        let mut inner = <super::k8s::io::apimachinery::pkg::apis::meta::v1::ManagedFieldsEntry as ::core::default::Default>::default();
        {
            let value = manager;
            inner.manager = value;
        }
        {
            let value = operation;
            inner.operation = value;
        }
        {
            let value = api_version;
            inner.api_version = value;
        }
        {
            let value = time;
            inner.time = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = fields_type;
            inner.fields_type = value;
        }
        {
            let value = fields_v1;
            inner.fields_v1 = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = subresource;
            inner.subresource = value;
        }
        Self(inner)
    }

    /// Manager is an identifier of the workflow managing these fields.
    #[getter]
    fn manager(&self) -> ::core::option::Option<::std::string::String> {
        self.0.manager.clone()
    }

    /// Operation is the type of operation which lead to this ManagedFieldsEntry being created.
    /// The only valid values for this field are 'Apply' and 'Update'.
    #[getter]
    fn operation(&self) -> ::core::option::Option<::std::string::String> {
        self.0.operation.clone()
    }

    /// APIVersion defines the version of this resource that this field set
    /// applies to. The format is "group/version" just like the top-level
    /// APIVersion field. It is necessary to track the version of a field
    /// set because it cannot be automatically converted.
    #[getter]
    fn api_version(&self) -> ::core::option::Option<::std::string::String> {
        self.0.api_version.clone()
    }

    /// Time is the timestamp of when the ManagedFields entry was added. The
    /// timestamp will also be updated if a field is added, the manager
    /// changes any of the owned fields value or removes a field. The
    /// timestamp does not update when a field is removed from the entry
    /// because another manager took it over.
    /// +optional
    #[getter]
    fn time(&self) -> ::core::option::Option<PyTime> {
        self.0.time.clone().into_option().map(PyTime::from)
    }

    /// FieldsType is the discriminator for the different fields format and version.
    /// There is currently only one possible value: "FieldsV1"
    #[getter]
    fn fields_type(&self) -> ::core::option::Option<::std::string::String> {
        self.0.fields_type.clone()
    }

    /// FieldsV1 holds the first JSON version format as described in the "FieldsV1" type.
    /// +optional
    #[getter]
    fn fields_v1(&self) -> ::core::option::Option<PyFieldsV1> {
        self.0.fields_v1.clone().into_option().map(PyFieldsV1::from)
    }

    /// Subresource is the name of the subresource used to update that object, or
    /// empty string if the object was updated through the main resource. The
    /// value of this field is used to distinguish between managers, even if they
    /// share the same name. For example, a status update will be distinct from a
    /// regular update using the same manager name.
    /// Note that the APIVersion field is not related to the Subresource field and
    /// it always corresponds to the version of the main resource.
    #[getter]
    fn subresource(&self) -> ::core::option::Option<::std::string::String> {
        self.0.subresource.clone()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("manager", false),
                ("operation", false),
                ("api_version", false),
                ("time", false),
                ("fields_type", false),
                ("fields_v1", false),
                ("subresource", false),
            ],
        )
    }
}

impl ::core::convert::From<
    super::k8s::io::apimachinery::pkg::apis::meta::v1::ManagedFieldsEntry,
> for PyManagedFieldsEntry {
    fn from(
        value: super::k8s::io::apimachinery::pkg::apis::meta::v1::ManagedFieldsEntry,
    ) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyManagedFieldsEntry>
for super::k8s::io::apimachinery::pkg::apis::meta::v1::ManagedFieldsEntry {
    fn from(value: PyManagedFieldsEntry) -> Self {
        value.0
    }
}

/// ObjectMeta is metadata that all persisted resources must have, which includes all objects
/// users must create.
#[::pyo3::pyclass(
    name = "ObjectMeta",
    eq,
    frozen,
    module = "armada_client._core.meta",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyObjectMeta(
    pub super::k8s::io::apimachinery::pkg::apis::meta::v1::ObjectMeta,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyObjectMeta {
    #[new]
    #[pyo3(
        signature = (
            *,
            name = None,
            generate_name = None,
            namespace = None,
            self_link = None,
            uid = None,
            resource_version = None,
            generation = None,
            creation_timestamp = None,
            deletion_timestamp = None,
            deletion_grace_period_seconds = None,
            labels = None,
            annotations = None,
            owner_references = None,
            finalizers = None,
            managed_fields = None
        )
    )]
    fn new(
        name: ::core::option::Option<::std::string::String>,
        generate_name: ::core::option::Option<::std::string::String>,
        namespace: ::core::option::Option<::std::string::String>,
        self_link: ::core::option::Option<::std::string::String>,
        uid: ::core::option::Option<::std::string::String>,
        resource_version: ::core::option::Option<::std::string::String>,
        generation: ::core::option::Option<i64>,
        creation_timestamp: ::core::option::Option<PyTime>,
        deletion_timestamp: ::core::option::Option<PyTime>,
        deletion_grace_period_seconds: ::core::option::Option<i64>,
        labels: ::core::option::Option<
            ::std::collections::HashMap<::std::string::String, ::std::string::String>,
        >,
        annotations: ::core::option::Option<
            ::std::collections::HashMap<::std::string::String, ::std::string::String>,
        >,
        owner_references: ::core::option::Option<::std::vec::Vec<PyOwnerReference>>,
        finalizers: ::core::option::Option<::std::vec::Vec<::std::string::String>>,
        managed_fields: ::core::option::Option<::std::vec::Vec<PyManagedFieldsEntry>>,
    ) -> Self {
        let mut inner = <super::k8s::io::apimachinery::pkg::apis::meta::v1::ObjectMeta as ::core::default::Default>::default();
        {
            let value = name;
            inner.name = value;
        }
        {
            let value = generate_name;
            inner.generate_name = value;
        }
        {
            let value = namespace;
            inner.namespace = value;
        }
        {
            let value = self_link;
            inner.self_link = value;
        }
        {
            let value = uid;
            inner.uid = value;
        }
        {
            let value = resource_version;
            inner.resource_version = value;
        }
        {
            let value = generation;
            inner.generation = value;
        }
        {
            let value = creation_timestamp;
            inner.creation_timestamp = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = deletion_timestamp;
            inner.deletion_timestamp = value
                .map(|w| ::buffa::MessageField::some(w.into()))
                .unwrap_or_default();
        }
        {
            let value = deletion_grace_period_seconds;
            inner.deletion_grace_period_seconds = value;
        }
        if let ::core::option::Option::Some(value) = labels {
            inner.labels = value.into_iter().collect();
        }
        if let ::core::option::Option::Some(value) = annotations {
            inner.annotations = value.into_iter().collect();
        }
        if let ::core::option::Option::Some(value) = owner_references {
            inner.owner_references = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        if let ::core::option::Option::Some(value) = finalizers {
            inner.finalizers = value;
        }
        if let ::core::option::Option::Some(value) = managed_fields {
            inner.managed_fields = value
                .into_iter()
                .map(::core::convert::Into::into)
                .collect();
        }
        Self(inner)
    }

    /// Name must be unique within a namespace. Is required when creating resources, although
    /// some resources may allow a client to request the generation of an appropriate name
    /// automatically. Name is primarily intended for creation idempotence and configuration
    /// definition.
    /// Cannot be updated.
    /// More info: https://kubernetes.io/docs/concepts/overview/working-with-objects/names#names
    /// +optional
    #[getter]
    fn name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.name.clone()
    }

    /// GenerateName is an optional prefix, used by the server, to generate a unique
    /// name ONLY IF the Name field has not been provided.
    /// If this field is used, the name returned to the client will be different
    /// than the name passed. This value will also be combined with a unique suffix.
    /// The provided value has the same validation rules as the Name field,
    /// and may be truncated by the length of the suffix required to make the value
    /// unique on the server.
    ///
    /// If this field is specified and the generated name exists, the server will return a 409.
    ///
    /// Applied only if Name is not specified.
    /// More info: https://git.k8s.io/community/contributors/devel/sig-architecture/api-conventions.md#idempotency
    /// +optional
    #[getter]
    fn generate_name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.generate_name.clone()
    }

    /// Namespace defines the space within which each name must be unique. An empty namespace is
    /// equivalent to the "default" namespace, but "default" is the canonical representation.
    /// Not all objects are required to be scoped to a namespace - the value of this field for
    /// those objects will be empty.
    ///
    /// Must be a DNS_LABEL.
    /// Cannot be updated.
    /// More info: https://kubernetes.io/docs/concepts/overview/working-with-objects/namespaces
    /// +optional
    #[getter]
    fn namespace(&self) -> ::core::option::Option<::std::string::String> {
        self.0.namespace.clone()
    }

    /// Deprecated: selfLink is a legacy read-only field that is no longer populated by the system.
    /// +optional
    #[getter]
    fn self_link(&self) -> ::core::option::Option<::std::string::String> {
        self.0.self_link.clone()
    }

    /// UID is the unique in time and space value for this object. It is typically generated by
    /// the server on successful creation of a resource and is not allowed to change on PUT
    /// operations.
    ///
    /// Populated by the system.
    /// Read-only.
    /// More info: https://kubernetes.io/docs/concepts/overview/working-with-objects/names#uids
    /// +optional
    #[getter]
    fn uid(&self) -> ::core::option::Option<::std::string::String> {
        self.0.uid.clone()
    }

    /// An opaque value that represents the internal version of this object that can
    /// be used by clients to determine when objects have changed. May be used for optimistic
    /// concurrency, change detection, and the watch operation on a resource or set of resources.
    /// Clients must treat these values as opaque and passed unmodified back to the server.
    /// They may only be valid for a particular resource or set of resources.
    ///
    /// Populated by the system.
    /// Read-only.
    /// Value must be treated as opaque by clients and .
    /// More info: https://git.k8s.io/community/contributors/devel/sig-architecture/api-conventions.md#concurrency-control-and-consistency
    /// +optional
    #[getter]
    fn resource_version(&self) -> ::core::option::Option<::std::string::String> {
        self.0.resource_version.clone()
    }

    /// A sequence number representing a specific generation of the desired state.
    /// Populated by the system. Read-only.
    /// +optional
    #[getter]
    fn generation(&self) -> ::core::option::Option<i64> {
        self.0.generation
    }

    /// CreationTimestamp is a timestamp representing the server time when this object was
    /// created. It is not guaranteed to be set in happens-before order across separate operations.
    /// Clients may not set this value. It is represented in RFC3339 form and is in UTC.
    ///
    /// Populated by the system.
    /// Read-only.
    /// Null for lists.
    /// More info: https://git.k8s.io/community/contributors/devel/sig-architecture/api-conventions.md#metadata
    /// +optional
    #[getter]
    fn creation_timestamp(&self) -> ::core::option::Option<PyTime> {
        self.0.creation_timestamp.clone().into_option().map(PyTime::from)
    }

    /// DeletionTimestamp is RFC 3339 date and time at which this resource will be deleted. This
    /// field is set by the server when a graceful deletion is requested by the user, and is not
    /// directly settable by a client. The resource is expected to be deleted (no longer visible
    /// from resource lists, and not reachable by name) after the time in this field, once the
    /// finalizers list is empty. As long as the finalizers list contains items, deletion is blocked.
    /// Once the deletionTimestamp is set, this value may not be unset or be set further into the
    /// future, although it may be shortened or the resource may be deleted prior to this time.
    /// For example, a user may request that a pod is deleted in 30 seconds. The Kubelet will react
    /// by sending a graceful termination signal to the containers in the pod. After that 30 seconds,
    /// the Kubelet will send a hard termination signal (SIGKILL) to the container and after cleanup,
    /// remove the pod from the API. In the presence of network partitions, this object may still
    /// exist after this timestamp, until an administrator or automated process can determine the
    /// resource is fully terminated.
    /// If not set, graceful deletion of the object has not been requested.
    ///
    /// Populated by the system when a graceful deletion is requested.
    /// Read-only.
    /// More info: https://git.k8s.io/community/contributors/devel/sig-architecture/api-conventions.md#metadata
    /// +optional
    #[getter]
    fn deletion_timestamp(&self) -> ::core::option::Option<PyTime> {
        self.0.deletion_timestamp.clone().into_option().map(PyTime::from)
    }

    /// Number of seconds allowed for this object to gracefully terminate before
    /// it will be removed from the system. Only set when deletionTimestamp is also set.
    /// May only be shortened.
    /// Read-only.
    /// +optional
    #[getter]
    fn deletion_grace_period_seconds(&self) -> ::core::option::Option<i64> {
        self.0.deletion_grace_period_seconds
    }

    /// Map of string keys and values that can be used to organize and categorize
    /// (scope and select) objects. May match selectors of replication controllers
    /// and services.
    /// More info: https://kubernetes.io/docs/concepts/overview/working-with-objects/labels
    /// +optional
    #[getter]
    fn labels(
        &self,
    ) -> ::std::collections::HashMap<::std::string::String, ::std::string::String> {
        self.0
            .labels
            .iter()
            .map(|(k, v)| (
                ::core::clone::Clone::clone(k),
                ::core::clone::Clone::clone(v),
            ))
            .collect()
    }

    /// Annotations is an unstructured key value map stored with a resource that may be
    /// set by external tools to store and retrieve arbitrary metadata. They are not
    /// queryable and should be preserved when modifying objects.
    /// More info: https://kubernetes.io/docs/concepts/overview/working-with-objects/annotations
    /// +optional
    #[getter]
    fn annotations(
        &self,
    ) -> ::std::collections::HashMap<::std::string::String, ::std::string::String> {
        self.0
            .annotations
            .iter()
            .map(|(k, v)| (
                ::core::clone::Clone::clone(k),
                ::core::clone::Clone::clone(v),
            ))
            .collect()
    }

    /// List of objects depended by this object. If ALL objects in the list have
    /// been deleted, this object will be garbage collected. If this object is managed by a controller,
    /// then an entry in this list will point to this controller, with the controller field set to true.
    /// There cannot be more than one managing controller.
    /// +optional
    /// +patchMergeKey=uid
    /// +patchStrategy=merge
    /// +listType=map
    /// +listMapKey=uid
    #[getter]
    fn owner_references(&self) -> ::std::vec::Vec<PyOwnerReference> {
        self.0.owner_references.iter().cloned().map(PyOwnerReference::from).collect()
    }

    /// Must be empty before the object is deleted from the registry. Each entry
    /// is an identifier for the responsible component that will remove the entry
    /// from the list. If the deletionTimestamp of the object is non-nil, entries
    /// in this list can only be removed.
    /// Finalizers may be processed and removed in any order.  Order is NOT enforced
    /// because it introduces significant risk of stuck finalizers.
    /// finalizers is a shared field, any actor with permission can reorder it.
    /// If the finalizer list is processed in order, then this can lead to a situation
    /// in which the component responsible for the first finalizer in the list is
    /// waiting for a signal (field value, external system, or other) produced by a
    /// component responsible for a finalizer later in the list, resulting in a deadlock.
    /// Without enforced ordering finalizers are free to order amongst themselves and
    /// are not vulnerable to ordering changes in the list.
    /// +optional
    /// +patchStrategy=merge
    /// +listType=set
    #[getter]
    fn finalizers(&self) -> ::std::vec::Vec<::std::string::String> {
        self.0.finalizers.clone()
    }

    /// ManagedFields maps workflow-id and version to the set of fields
    /// that are managed by that workflow. This is mostly for internal
    /// housekeeping, and users typically shouldn't need to set or
    /// understand this field. A workflow can be the user's name, a
    /// controller's name, or the name of a specific apply path like
    /// "ci-cd". The set of fields is always in the version that the
    /// workflow used when modifying the object.
    ///
    /// +optional
    /// +listType=atomic
    #[getter]
    fn managed_fields(&self) -> ::std::vec::Vec<PyManagedFieldsEntry> {
        self.0.managed_fields.iter().cloned().map(PyManagedFieldsEntry::from).collect()
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("name", false),
                ("generate_name", false),
                ("namespace", false),
                ("self_link", false),
                ("uid", false),
                ("resource_version", false),
                ("generation", false),
                ("creation_timestamp", false),
                ("deletion_timestamp", false),
                ("deletion_grace_period_seconds", false),
                ("labels", false),
                ("annotations", false),
                ("owner_references", false),
                ("finalizers", false),
                ("managed_fields", false),
            ],
        )
    }
}

impl ::core::convert::From<super::k8s::io::apimachinery::pkg::apis::meta::v1::ObjectMeta>
for PyObjectMeta {
    fn from(
        value: super::k8s::io::apimachinery::pkg::apis::meta::v1::ObjectMeta,
    ) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyObjectMeta>
for super::k8s::io::apimachinery::pkg::apis::meta::v1::ObjectMeta {
    fn from(value: PyObjectMeta) -> Self {
        value.0
    }
}

/// OwnerReference contains enough information to let you identify an owning
/// object. An owning object must be in the same namespace as the dependent, or
/// be cluster-scoped, so there is no namespace field.
/// +structType=atomic
#[::pyo3::pyclass(
    name = "OwnerReference",
    eq,
    frozen,
    module = "armada_client._core.meta",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyOwnerReference(
    pub super::k8s::io::apimachinery::pkg::apis::meta::v1::OwnerReference,
);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyOwnerReference {
    #[new]
    #[pyo3(
        signature = (
            *,
            api_version = None,
            kind = None,
            name = None,
            uid = None,
            controller = None,
            block_owner_deletion = None
        )
    )]
    fn new(
        api_version: ::core::option::Option<::std::string::String>,
        kind: ::core::option::Option<::std::string::String>,
        name: ::core::option::Option<::std::string::String>,
        uid: ::core::option::Option<::std::string::String>,
        controller: ::core::option::Option<bool>,
        block_owner_deletion: ::core::option::Option<bool>,
    ) -> Self {
        let mut inner = <super::k8s::io::apimachinery::pkg::apis::meta::v1::OwnerReference as ::core::default::Default>::default();
        {
            let value = api_version;
            inner.api_version = value;
        }
        {
            let value = kind;
            inner.kind = value;
        }
        {
            let value = name;
            inner.name = value;
        }
        {
            let value = uid;
            inner.uid = value;
        }
        {
            let value = controller;
            inner.controller = value;
        }
        {
            let value = block_owner_deletion;
            inner.block_owner_deletion = value;
        }
        Self(inner)
    }

    /// API version of the referent.
    #[getter]
    fn api_version(&self) -> ::core::option::Option<::std::string::String> {
        self.0.api_version.clone()
    }

    /// Kind of the referent.
    /// More info: https://git.k8s.io/community/contributors/devel/sig-architecture/api-conventions.md#types-kinds
    #[getter]
    fn kind(&self) -> ::core::option::Option<::std::string::String> {
        self.0.kind.clone()
    }

    /// Name of the referent.
    /// More info: https://kubernetes.io/docs/concepts/overview/working-with-objects/names#names
    #[getter]
    fn name(&self) -> ::core::option::Option<::std::string::String> {
        self.0.name.clone()
    }

    /// UID of the referent.
    /// More info: https://kubernetes.io/docs/concepts/overview/working-with-objects/names#uids
    #[getter]
    fn uid(&self) -> ::core::option::Option<::std::string::String> {
        self.0.uid.clone()
    }

    /// If true, this reference points to the managing controller.
    /// +optional
    #[getter]
    fn controller(&self) -> ::core::option::Option<bool> {
        self.0.controller
    }

    /// If true, AND if the owner has the "foregroundDeletion" finalizer, then
    /// the owner cannot be deleted from the key-value store until this
    /// reference is removed.
    /// See https://kubernetes.io/docs/concepts/architecture/garbage-collection/#foreground-deletion
    /// for how the garbage collector interacts with this field and enforces the foreground deletion.
    /// Defaults to false.
    /// To set this field, a user needs "delete" permission of the owner,
    /// otherwise 422 (Unprocessable Entity) will be returned.
    /// +optional
    #[getter]
    fn block_owner_deletion(&self) -> ::core::option::Option<bool> {
        self.0.block_owner_deletion
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(
            slf.as_any(),
            &[
                ("api_version", false),
                ("kind", false),
                ("name", false),
                ("uid", false),
                ("controller", false),
                ("block_owner_deletion", false),
            ],
        )
    }
}

impl ::core::convert::From<
    super::k8s::io::apimachinery::pkg::apis::meta::v1::OwnerReference,
> for PyOwnerReference {
    fn from(
        value: super::k8s::io::apimachinery::pkg::apis::meta::v1::OwnerReference,
    ) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyOwnerReference>
for super::k8s::io::apimachinery::pkg::apis::meta::v1::OwnerReference {
    fn from(value: PyOwnerReference) -> Self {
        value.0
    }
}

/// Time is a wrapper around time.Time which supports correct
/// marshaling to YAML and JSON.  Wrappers are provided for many
/// of the factory methods that the time package offers.
///
/// +protobuf.options.marshal=false
/// +protobuf.as=Timestamp
/// +protobuf.options.(gogoproto.goproto_stringer)=false
#[::pyo3::pyclass(
    name = "Time",
    eq,
    frozen,
    module = "armada_client._core.meta",
    from_py_object
)]
#[derive(Clone, Debug, PartialEq)]
pub struct PyTime(pub super::k8s::io::apimachinery::pkg::apis::meta::v1::Time);
#[allow(clippy::too_many_arguments, clippy::useless_conversion)]
#[::pyo3::pymethods]
impl PyTime {
    #[new]
    #[pyo3(signature = (*, seconds = None, nanos = None))]
    fn new(
        seconds: ::core::option::Option<i64>,
        nanos: ::core::option::Option<i32>,
    ) -> Self {
        let mut inner = <super::k8s::io::apimachinery::pkg::apis::meta::v1::Time as ::core::default::Default>::default();
        {
            let value = seconds;
            inner.seconds = value;
        }
        {
            let value = nanos;
            inner.nanos = value;
        }
        Self(inner)
    }

    /// Represents seconds of UTC time since Unix epoch
    /// 1970-01-01T00:00:00Z. Must be from 0001-01-01T00:00:00Z to
    /// 9999-12-31T23:59:59Z inclusive.
    #[getter]
    fn seconds(&self) -> ::core::option::Option<i64> {
        self.0.seconds
    }

    /// Non-negative fractions of a second at nanosecond resolution. Negative
    /// second values with fractions must still have non-negative nanos values
    /// that count forward in time. Must be from 0 to 999,999,999
    /// inclusive. This field may be limited in precision depending on context.
    #[getter]
    fn nanos(&self) -> ::core::option::Option<i32> {
        self.0.nanos
    }

    fn __repr__(
        slf: &::pyo3::Bound<'_, Self>,
    ) -> ::pyo3::PyResult<::std::string::String> {
        __python_repr(slf.as_any(), &[("seconds", false), ("nanos", false)])
    }
}

impl ::core::convert::From<super::k8s::io::apimachinery::pkg::apis::meta::v1::Time>
for PyTime {
    fn from(value: super::k8s::io::apimachinery::pkg::apis::meta::v1::Time) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyTime>
for super::k8s::io::apimachinery::pkg::apis::meta::v1::Time {
    fn from(value: PyTime) -> Self {
        value.0
    }
}

/// `k8s.io.apimachinery.pkg.api.resource.Quantity`: str in Python.
#[derive(Clone, Debug)]
pub struct PyQuantity(pub super::k8s::io::apimachinery::pkg::api::resource::Quantity);
impl ::core::convert::From<super::k8s::io::apimachinery::pkg::api::resource::Quantity>
for PyQuantity {
    fn from(value: super::k8s::io::apimachinery::pkg::api::resource::Quantity) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyQuantity>
for super::k8s::io::apimachinery::pkg::api::resource::Quantity {
    fn from(value: PyQuantity) -> Self {
        value.0
    }
}

impl<'a, 'py> ::pyo3::FromPyObject<'a, 'py> for PyQuantity {
    type Error = ::pyo3::PyErr;
    const INPUT_TYPE: ::pyo3::inspect::PyStaticExpr = ::pyo3::type_hint_identifier!(
        "builtins", "str"
    );
    fn extract(obj: ::pyo3::Borrowed<'a, 'py, ::pyo3::PyAny>) -> ::pyo3::PyResult<Self> {
        let mut value = <super::k8s::io::apimachinery::pkg::api::resource::Quantity as ::core::default::Default>::default();
        if let ::core::result::Result::Ok(field) = ::pyo3::types::PyAnyMethods::extract::<
            ::std::string::String,
        >(&*obj) {
            value.string = ::core::option::Option::Some(field);
            return ::core::result::Result::Ok(Self(value));
        }
        ::core::result::Result::Err(
            ::pyo3::exceptions::PyTypeError::new_err("expected str"),
        )
    }
}

impl<'py> ::pyo3::IntoPyObject<'py> for PyQuantity {
    type Target = ::pyo3::PyAny;
    type Output = ::pyo3::Bound<'py, ::pyo3::PyAny>;
    type Error = ::pyo3::PyErr;
    const OUTPUT_TYPE: ::pyo3::inspect::PyStaticExpr = ::pyo3::type_hint_identifier!(
        "builtins", "str"
    );
    fn into_pyobject(self, py: ::pyo3::Python<'py>) -> ::pyo3::PyResult<Self::Output> {
        if let ::core::option::Option::Some(field) = self.0.string {
            return ::pyo3::IntoPyObjectExt::into_bound_py_any(field, py);
        }
        ::pyo3::IntoPyObjectExt::into_bound_py_any(
            <::std::string::String as ::core::default::Default>::default(),
            py,
        )
    }
}

/// `k8s.io.apimachinery.pkg.util.intstr.IntOrString`: int | str in Python.
#[derive(Clone, Debug)]
pub struct PyIntOrString(
    pub super::k8s::io::apimachinery::pkg::util::intstr::IntOrString,
);
impl ::core::convert::From<super::k8s::io::apimachinery::pkg::util::intstr::IntOrString>
for PyIntOrString {
    fn from(
        value: super::k8s::io::apimachinery::pkg::util::intstr::IntOrString,
    ) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyIntOrString>
for super::k8s::io::apimachinery::pkg::util::intstr::IntOrString {
    fn from(value: PyIntOrString) -> Self {
        value.0
    }
}

impl<'a, 'py> ::pyo3::FromPyObject<'a, 'py> for PyIntOrString {
    type Error = ::pyo3::PyErr;
    const INPUT_TYPE: ::pyo3::inspect::PyStaticExpr = ::pyo3::inspect::PyStaticExpr::BinOp {
        left: &::pyo3::type_hint_identifier!("builtins", "int"),
        op: ::pyo3::inspect::PyStaticOperator::BitOr,
        right: &::pyo3::type_hint_identifier!("builtins", "str"),
    };

    fn extract(obj: ::pyo3::Borrowed<'a, 'py, ::pyo3::PyAny>) -> ::pyo3::PyResult<Self> {
        let mut value = <super::k8s::io::apimachinery::pkg::util::intstr::IntOrString as ::core::default::Default>::default();
        if let ::core::result::Result::Ok(field) = ::pyo3::types::PyAnyMethods::extract::<
            i32,
        >(&*obj) {
            value.int_val = ::core::option::Option::Some(field);
            value.r#type = ::core::option::Option::Some(0);
            return ::core::result::Result::Ok(Self(value));
        }
        if let ::core::result::Result::Ok(field) = ::pyo3::types::PyAnyMethods::extract::<
            ::std::string::String,
        >(&*obj) {
            value.str_val = ::core::option::Option::Some(field);
            value.r#type = ::core::option::Option::Some(1);
            return ::core::result::Result::Ok(Self(value));
        }
        ::core::result::Result::Err(
            ::pyo3::exceptions::PyTypeError::new_err("expected int | str"),
        )
    }
}

impl<'py> ::pyo3::IntoPyObject<'py> for PyIntOrString {
    type Target = ::pyo3::PyAny;
    type Output = ::pyo3::Bound<'py, ::pyo3::PyAny>;
    type Error = ::pyo3::PyErr;
    const OUTPUT_TYPE: ::pyo3::inspect::PyStaticExpr = ::pyo3::inspect::PyStaticExpr::BinOp {
        left: &::pyo3::type_hint_identifier!("builtins", "int"),
        op: ::pyo3::inspect::PyStaticOperator::BitOr,
        right: &::pyo3::type_hint_identifier!("builtins", "str"),
    };

    fn into_pyobject(self, py: ::pyo3::Python<'py>) -> ::pyo3::PyResult<Self::Output> {
        match self.0.r#type.unwrap_or_default() {
            1 => {
                ::pyo3::IntoPyObjectExt::into_bound_py_any(
                    self.0.str_val.unwrap_or_default(),
                    py,
                )
            }
            _ => {
                ::pyo3::IntoPyObjectExt::into_bound_py_any(
                    self.0.int_val.unwrap_or_default(),
                    py,
                )
            }
        }
    }
}

/// A `google.protobuf.Timestamp`: a timezone-aware `datetime.datetime` in Python.
#[derive(Clone, Debug)]
pub struct PyTimestamp(pub ::buffa_types::google::protobuf::Timestamp);
impl ::core::convert::From<::buffa_types::google::protobuf::Timestamp> for PyTimestamp {
    fn from(value: ::buffa_types::google::protobuf::Timestamp) -> Self {
        Self(value)
    }
}

impl ::core::convert::From<PyTimestamp> for ::buffa_types::google::protobuf::Timestamp {
    fn from(value: PyTimestamp) -> Self {
        value.0
    }
}

impl<'a, 'py> ::pyo3::FromPyObject<'a, 'py> for PyTimestamp {
    type Error = ::pyo3::PyErr;
    const INPUT_TYPE: ::pyo3::inspect::PyStaticExpr = ::pyo3::type_hint_identifier!(
        "datetime", "datetime"
    );
    fn extract(obj: ::pyo3::Borrowed<'a, 'py, ::pyo3::PyAny>) -> ::pyo3::PyResult<Self> {
        let time: ::std::time::SystemTime = ::pyo3::types::PyAnyMethods::extract(&*obj)?;
        let (seconds, nanos) = match time.duration_since(::std::time::UNIX_EPOCH) {
            Ok(since) => (since.as_secs() as i64, since.subsec_nanos() as i32),
            Err(before) => {
                let before = before.duration();
                match before.subsec_nanos() {
                    0 => (-(before.as_secs() as i64), 0),
                    nanos => {
                        (-(before.as_secs() as i64) - 1, 1_000_000_000 - nanos as i32)
                    }
                }
            }
        };
        let mut timestamp = <::buffa_types::google::protobuf::Timestamp as ::core::default::Default>::default();
        timestamp.seconds = seconds;
        timestamp.nanos = nanos;
        ::core::result::Result::Ok(Self(timestamp))
    }
}

impl<'py> ::pyo3::IntoPyObject<'py> for PyTimestamp {
    type Target = ::pyo3::PyAny;
    type Output = ::pyo3::Bound<'py, ::pyo3::PyAny>;
    type Error = ::pyo3::PyErr;
    const OUTPUT_TYPE: ::pyo3::inspect::PyStaticExpr = ::pyo3::type_hint_identifier!(
        "datetime", "datetime"
    );
    fn into_pyobject(self, py: ::pyo3::Python<'py>) -> ::pyo3::PyResult<Self::Output> {
        let nanos = ::std::time::Duration::from_nanos(self.0.nanos.max(0) as u64);
        let seconds = ::std::time::Duration::from_secs(self.0.seconds.unsigned_abs());
        let time = match self.0.seconds >= 0 {
            true => ::std::time::UNIX_EPOCH.checked_add(seconds),
            false => ::std::time::UNIX_EPOCH.checked_sub(seconds),
        }
            .and_then(|time| time.checked_add(nanos))
            .ok_or_else(|| ::pyo3::exceptions::PyOverflowError::new_err(
                "timestamp out of range",
            ))?;
        ::core::result::Result::Ok(
            ::pyo3::IntoPyObject::into_pyobject(time, py)?.into_any(),
        )
    }
}

/// The Python class of `T`, as an attribute of the class that it is declared in.
pub struct PyNestedClass<T>(
    ::pyo3::Py<::pyo3::types::PyType>,
    ::core::marker::PhantomData<T>,
);
impl<'py, T: ::pyo3::IntoPyObject<'py>> ::pyo3::IntoPyObject<'py> for PyNestedClass<T> {
    type Target = ::pyo3::types::PyType;
    type Output = ::pyo3::Bound<'py, ::pyo3::types::PyType>;
    type Error = ::core::convert::Infallible;
    const OUTPUT_TYPE: ::pyo3::inspect::PyStaticExpr = ::pyo3::inspect::PyStaticExpr::Subscript {
        value: &::pyo3::type_hint_identifier!("builtins", "type"),
        slice: &T::OUTPUT_TYPE,
    };

    fn into_pyobject(
        self,
        py: ::pyo3::Python<'py>,
    ) -> ::core::result::Result<Self::Output, Self::Error> {
        ::core::result::Result::Ok(self.0.into_bound(py))
    }
}

/// `Name(field=value, …)` without the `None` fields; a redacted field shows `'***'`.
fn __python_repr(
    obj: &::pyo3::Bound<'_, ::pyo3::PyAny>,
    fields: &[(&str, bool)],
) -> ::pyo3::PyResult<::std::string::String> {
    use ::pyo3::types::{PyAnyMethods, PyTypeMethods};
    let mut shown = ::std::vec::Vec::with_capacity(fields.len());
    for (field, redact) in fields {
        let value = obj.getattr(*field)?;
        if value.is_none() {
            continue;
        }
        if *redact {
            shown.push(::std::format!("{field}='***'"));
        } else {
            shown.push(::std::format!("{field}={}", value.repr() ?));
        }
    }
    Ok(::std::format!("{}({})", obj.get_type().name() ?, shown.join(", ")))
}
