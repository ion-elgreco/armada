//! `armada_client._core.auth`: the token providers that are made in Rust, for
//! `ArmadaClient(url, token_provider=...)`. Hand-written; the generated extension module exports
//! [`auth`] as its submodule (`submodules` of `trestle.yaml`).
//!
//! They are the providers of Armada's Go client (`pkg/client/auth`) that need no browser: basic
//! authentication, the OpenID Connect client credentials, password and Kubernetes grants, and
//! the Kubernetes service account token.

use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use futures::future::BoxFuture;
use olai_http::RequestSigner;
use olai_http::reqwest::{self, RequestBuilder};
use pyo3::prelude::*;

use crate::codegen::RustTokenProvider;

/// The token providers that are made in Rust.
#[pymodule]
pub mod auth {
    #[pymodule_export]
    use super::{
        basic_auth, kubernetes_native, oidc_client_credentials, oidc_kubernetes, oidc_password,
    };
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

/// Where a pod finds its service account.
const SERVICE_ACCOUNT_DIR: &str = "/var/run/secrets/kubernetes.io/serviceaccount";

/// A token is fetched again this long before it expires.
const EXPIRY_MARGIN: Duration = Duration::from_secs(30);

fn error(message: String) -> olai_http::Error {
    olai_http::Error::Generic {
        source: message.into(),
    }
}

/// How a token is fetched.
#[derive(Clone)]
enum Flow {
    /// The OAuth 2.0 client credentials grant.
    ClientCredentials { client_secret: String },
    /// The OAuth 2.0 password grant.
    Password { username: String, password: String },
    /// Armada's `kubernetes` grant: the pod's service account token is the client assertion,
    /// sent to `<provider>/connect/token`.
    Kubernetes { token_path: String },
    /// A token of the pod's service account from the Kubernetes API (a `TokenRequest`), sent
    /// with the cluster CA as `KubernetesAuth`: the server's Kubernetes authentication.
    KubernetesNative {
        api_url: String,
        directory: String,
        namespace: String,
        service_account: String,
        expiry: i64,
    },
}

/// Signs each request with a token of `flow`, kept until shortly before it expires.
struct TokenSigner {
    flow: Flow,
    provider_url: String,
    client_id: String,
    scopes: Vec<String>,
    http: reqwest::Client,
    /// The `Authorization` value and when it stops being used.
    cached: tokio::sync::Mutex<Option<(String, Option<Instant>)>>,
}

// The secrets stay out of logs.
impl std::fmt::Debug for TokenSigner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let flow = match self.flow {
            Flow::ClientCredentials { .. } => "client_credentials",
            Flow::Password { .. } => "password",
            Flow::Kubernetes { .. } => "kubernetes",
            Flow::KubernetesNative { .. } => "kubernetes_native",
        };
        f.debug_struct("TokenSigner")
            .field("flow", &flow)
            .field("provider_url", &self.provider_url)
            .field("client_id", &self.client_id)
            .finish_non_exhaustive()
    }
}

impl TokenSigner {
    fn provider(
        flow: Flow,
        provider_url: String,
        client_id: String,
        scopes: Option<Vec<String>>,
    ) -> RustTokenProvider {
        RustTokenProvider::new(Arc::new(Self {
            flow,
            provider_url: provider_url.trim_end_matches('/').to_string(),
            client_id,
            scopes: scopes.unwrap_or_default(),
            http: reqwest::Client::new(),
            cached: Default::default(),
        }))
    }

    /// The token endpoint that the provider's OpenID Connect discovery document names.
    async fn token_endpoint(&self) -> olai_http::Result<String> {
        let url = format!("{}/.well-known/openid-configuration", self.provider_url);
        let document = get_json(self.http.get(&url), &url).await?;
        document["token_endpoint"]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| error(format!("{url} names no token_endpoint")))
    }

    /// Posts a grant to `url` and reads the access token of the answer.
    async fn grant(
        &self,
        url: &str,
        fields: &[(&str, &str)],
    ) -> olai_http::Result<(String, Option<Instant>)> {
        // The serializer is not `Send`: it is done with before the request is awaited.
        let body = {
            let scope = self.scopes.join(" ");
            let mut form = url::form_urlencoded::Serializer::new(String::new());
            form.append_pair("client_id", &self.client_id);
            if !scope.is_empty() {
                form.append_pair("scope", &scope);
            }
            for (name, value) in fields {
                form.append_pair(name, value);
            }
            form.finish()
        };
        let request = (self.http.post(url))
            .header("content-type", "application/x-www-form-urlencoded")
            .body(body);
        let answer = get_json(request, url).await?;
        let token = answer["access_token"]
            .as_str()
            .ok_or_else(|| error(format!("{url} gave no access_token")))?;
        // The lifetime that the answer states, else the one in the token.
        let expires = match answer["expires_in"].as_u64() {
            Some(seconds) if seconds > 0 => Some(Instant::now() + Duration::from_secs(seconds)),
            _ => jwt_expiry(token),
        };
        Ok((format!("Bearer {token}"), expires))
    }

    /// A new `Authorization` value and when it expires.
    async fn fetch(&self) -> olai_http::Result<(String, Option<Instant>)> {
        match &self.flow {
            Flow::ClientCredentials { client_secret } => {
                let url = self.token_endpoint().await?;
                let fields = [
                    ("grant_type", "client_credentials"),
                    ("client_secret", client_secret.as_str()),
                ];
                self.grant(&url, &fields).await
            }
            Flow::Password { username, password } => {
                let url = self.token_endpoint().await?;
                let fields = [
                    ("grant_type", "password"),
                    ("username", username.as_str()),
                    ("password", password.as_str()),
                ];
                self.grant(&url, &fields).await
            }
            Flow::Kubernetes { token_path } => {
                let assertion = read(token_path).await?;
                let url = format!("{}/connect/token", self.provider_url);
                let fields = [
                    ("grant_type", "kubernetes"),
                    ("client_assertion", assertion.trim()),
                ];
                self.grant(&url, &fields).await
            }
            Flow::KubernetesNative {
                api_url,
                directory,
                namespace,
                service_account,
                expiry,
            } => {
                let own = read(&format!("{directory}/token")).await?;
                let ca = read(&format!("{directory}/ca.crt")).await?;
                // The API server's certificate is signed by the cluster CA.
                let http = reqwest::Client::builder()
                    .add_root_certificate(reqwest::Certificate::from_pem(ca.as_bytes())?)
                    .build()?;
                let url = format!(
                    "{}/api/v1/namespaces/{namespace}/serviceaccounts/{service_account}/token",
                    api_url.trim_end_matches('/')
                );
                let request = serde_json::json!({
                    "apiVersion": "authentication.k8s.io/v1",
                    "kind": "TokenRequest",
                    "spec": {"expirationSeconds": expiry},
                });
                let request = (http.post(&url))
                    .bearer_auth(own.trim())
                    .header("content-type", "application/json")
                    .body(request.to_string());
                let answer = get_json(request, &url).await?;
                let token = answer["status"]["token"]
                    .as_str()
                    .ok_or_else(|| error(format!("{url} gave no token")))?;
                // As the Go client sends it: the token and the CA, each base64url without padding.
                let body = serde_json::json!({"token": token, "ca": URL_SAFE_NO_PAD.encode(&ca)});
                let value = format!(
                    "KubernetesAuth {}",
                    URL_SAFE_NO_PAD.encode(body.to_string())
                );
                Ok((value, jwt_expiry(token)))
            }
        }
    }
}

impl RequestSigner for TokenSigner {
    fn sign<'a>(&'a self, req: RequestBuilder) -> BoxFuture<'a, olai_http::Result<RequestBuilder>> {
        Box::pin(async move {
            let mut cached = self.cached.lock().await;
            let fresh = matches!(&*cached, Some((_, expires)) if expires.is_none_or(|at| Instant::now() + EXPIRY_MARGIN < at));
            if !fresh {
                *cached = Some(self.fetch().await?);
            }
            let value = cached
                .as_ref()
                .map(|(value, _)| value.clone())
                .unwrap_or_default();
            Ok(req.header("authorization", value))
        })
    }
}

/// Sends `request` and reads the JSON of a successful answer.
async fn get_json(request: RequestBuilder, url: &str) -> olai_http::Result<serde_json::Value> {
    let response = request.send().await?;
    let status = response.status();
    let body = response.text().await?;
    if !status.is_success() {
        return Err(error(format!("{url} answered {status}: {body}")));
    }
    serde_json::from_str(&body).map_err(|e| error(format!("{url} gave no JSON: {e}")))
}

async fn read(path: &str) -> olai_http::Result<String> {
    tokio::fs::read_to_string(path)
        .await
        .map_err(|e| error(format!("cannot read {path}: {e}")))
}

/// When the JWT `token` expires (its `exp`), if it is one.
fn jwt_expiry(token: &str) -> Option<Instant> {
    let payload = URL_SAFE_NO_PAD.decode(token.split('.').nth(1)?).ok()?;
    let exp = serde_json::from_slice::<serde_json::Value>(&payload).ok()?["exp"].as_u64()?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
    Some(Instant::now() + Duration::from_secs(exp.saturating_sub(now)))
}

/// OpenID Connect client credentials: a token of the provider at `provider_url` for the client
/// `client_id`, fetched again before it expires. As `openIdClientCredentialsConnect` of the Go
/// client.
#[pyfunction]
#[pyo3(signature = (provider_url, client_id, client_secret, scopes = None))]
fn oidc_client_credentials(
    provider_url: String,
    client_id: String,
    client_secret: String,
    scopes: Option<Vec<String>>,
) -> RustTokenProvider {
    TokenSigner::provider(
        Flow::ClientCredentials { client_secret },
        provider_url,
        client_id,
        scopes,
    )
}

/// OpenID Connect password grant: a token for the user `username`. As `openIdPasswordConnect`
/// of the Go client, without its cache of the refresh token.
#[pyfunction]
#[pyo3(signature = (provider_url, client_id, username, password, scopes = None))]
fn oidc_password(
    provider_url: String,
    client_id: String,
    username: String,
    password: String,
    scopes: Option<Vec<String>>,
) -> RustTokenProvider {
    TokenSigner::provider(
        Flow::Password { username, password },
        provider_url,
        client_id,
        scopes,
    )
}

/// The `kubernetes` grant of Armada's OpenID Connect provider: the service account token of the
/// pod (`token_path`, by default the one that Kubernetes mounts) is exchanged at
/// `<provider_url>/connect/token`. As `openIdKubernetesConnect` of the Go client.
#[pyfunction]
#[pyo3(signature = (provider_url, client_id, scopes = None, *, token_path = None))]
fn oidc_kubernetes(
    provider_url: String,
    client_id: String,
    scopes: Option<Vec<String>>,
    token_path: Option<String>,
) -> RustTokenProvider {
    let token_path = token_path.unwrap_or_else(|| format!("{SERVICE_ACCOUNT_DIR}/token"));
    TokenSigner::provider(
        Flow::Kubernetes { token_path },
        provider_url,
        client_id,
        scopes,
    )
}

/// Kubernetes authentication from inside a pod: a token of the pod's service account that
/// lasts `expiry` seconds, asked of the Kubernetes API and sent with the cluster CA. As
/// `kubernetesAuth` of the Go client.
///
/// The service account and the namespace default to the environment variables
/// `SERVICE_ACCOUNT` and `POD_NAMESPACE`, the API to `KUBERNETES_SERVICE_HOST` and
/// `KUBERNETES_SERVICE_PORT`, and `service_account_dir` to the directory that Kubernetes
/// mounts.
#[pyfunction]
#[pyo3(signature = (expiry, *, service_account = None, namespace = None, api_url = None, service_account_dir = None))]
fn kubernetes_native(
    expiry: i64,
    service_account: Option<String>,
    namespace: Option<String>,
    api_url: Option<String>,
    service_account_dir: Option<String>,
) -> PyResult<RustTokenProvider> {
    let env = |name: &str| {
        std::env::var(name).map_err(|_| {
            pyo3::exceptions::PyValueError::new_err(format!(
                "the environment variable {name} is not set"
            ))
        })
    };
    let flow = Flow::KubernetesNative {
        api_url: match api_url {
            Some(url) => url,
            None => format!(
                "https://{}:{}",
                env("KUBERNETES_SERVICE_HOST")?,
                env("KUBERNETES_SERVICE_PORT")?
            ),
        },
        directory: service_account_dir.unwrap_or_else(|| SERVICE_ACCOUNT_DIR.to_string()),
        namespace: match namespace {
            Some(namespace) => namespace,
            None => env("POD_NAMESPACE")?,
        },
        service_account: match service_account {
            Some(account) => account,
            None => env("SERVICE_ACCOUNT")?,
        },
        expiry,
    };
    Ok(TokenSigner::provider(
        flow,
        String::new(),
        String::new(),
        None,
    ))
}
