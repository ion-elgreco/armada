"""The token providers of `ArmadaClient(url, token_provider=...)`.

The providers of Armada's Go client that need no browser: basic authentication, the OpenID
Connect client credentials, password and Kubernetes grants, and the Kubernetes service account
token.
"""

from armada_client._core.auth import (
    basic_auth,
    kubernetes_native,
    oidc_client_credentials,
    oidc_kubernetes,
    oidc_password,
)

__all__ = [
    "basic_auth",
    "kubernetes_native",
    "oidc_client_credentials",
    "oidc_kubernetes",
    "oidc_password",
]
