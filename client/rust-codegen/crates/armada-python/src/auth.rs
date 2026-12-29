//! `armada_client._core.auth`: the token providers that are made in Rust, for
//! `ArmadaClient(url, token_provider=...)`. Hand-written; the generated extension module exports
//! [`auth`] as its submodule (`submodules` of `trestle.yaml`).

use std::sync::Arc;

use futures::future::BoxFuture;
use olai_http::RequestSigner;
use olai_http::reqwest::RequestBuilder;
use pyo3::prelude::*;

use crate::codegen::RustTokenProvider;

/// The token providers that are made in Rust.
#[pymodule]
pub mod auth {
    #[pymodule_export]
    use super::basic_auth;
}

/// Signs each request with HTTP basic authentication.
struct BasicAuth {
    user: String,
    password: String,
}

// The password stays out of logs.
impl std::fmt::Debug for BasicAuth {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BasicAuth")
            .field("user", &self.user)
            .finish_non_exhaustive()
    }
}

impl RequestSigner for BasicAuth {
    fn sign<'a>(&'a self, req: RequestBuilder) -> BoxFuture<'a, olai_http::Result<RequestBuilder>> {
        Box::pin(async move { Ok(req.basic_auth(&self.user, Some(&self.password))) })
    }
}

/// HTTP basic authentication, for an Armada server with `basicAuth` enabled.
#[pyfunction]
fn basic_auth(user: String, password: String) -> RustTokenProvider {
    RustTokenProvider::new(Arc::new(BasicAuth { user, password }))
}
