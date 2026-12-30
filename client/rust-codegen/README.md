# Exploration: generating the Rust and Python clients with olai-codegen

Goal: a Rust client generated from the protos, speaking gRPC through ConnectRPC, and a
Python client that only exposes the Rust one through PyO3 and `pyo3-async-runtimes`.

Tools: `buf`, the BSR plugin `anthropics/buffa` v0.9.2, `protoc-gen-connect-rust` 0.10.0 on PATH
(`cargo install connectrpc-codegen@0.10.0`; the registry only has the plugin of 0.7), `buffa`
0.9, `connectrpc` 0.10, and `trestle` built from the branch `feat/codegen-python-nested-classes`
of open-lakehouse/trestle (olai-codegen 0.0.21 plus the changes below; the released one cannot
generate this). `olai-http` is a git dependency on the branch of open-lakehouse/trestle#640
until a release accepts connectrpc 0.10.

## Layout

| Path | What | State |
|---|---|---|
| `crates/armada-client/src/models/_gen` | buffa models of `api` and the k8s packages, and their PyO3 classes (feature `python`) | compiles |
| `crates/armada-client/src/connect` | connect-rust service clients | compiles, tested |
| `crates/armada-client/src/codegen` | olai-codegen adapters, builders and root client (feature `olai-adapters`) | compiles, tested |
| `crates/armada-python` | the extension module `armada_client._core` (generated `src/codegen`, hand-written `src/auth.rs`, `auth.py` and `helpers.py`) and the Python package | builds, tested on Python 3.12 |
| `testserver` | grpc-go server with Armada's stubs, for the tests | |
| `generate.sh` | regenerates all of it | |
| `justfile` | the recipes: `just` lists them | |

Hand-written: `armada-client/src/lib.rs`, `models/mod.rs` (2 lines), `connect/mod.rs`,
`armada-python/src/{lib,auth}.rs`, `python/armada_client/{auth,helpers}.py`, `python/armada_client/__init__.py`, the two `Cargo.toml` and the
tests. Everything else is generated.

## Tests

The recipes need `just`, `uv`, `go` and Python 3.12+.

```sh
just develop          # the venv, then maturin develop
just generate-stubs   # the stubs of armada_client._core, from PyO3's introspection, as in unitycatalog-rs
just test-rust        # crates/armada-client/tests/grpc_interop.rs
just test-python      # crates/armada-python/tests/test_grpc.py
just wheel            # the wheel in target/wheels, and the Python test from it (PROFILE=release for a release build)
```

Both tests call `testserver`, which the recipes build. The Rust one covers the connect-rust
clients, the olai-codegen adapters and the generated root client `ArmadaClient`, in gRPC mode
against grpc-go.

Covered by both: unary calls, a `google.protobuf.Empty` request, a proto2 k8s `PodSpec` in a
proto3 request, a bearer token, a gRPC status from the trailers, server streaming, a stream
that ends in an error, and the same RPC name on two services. Python reads a stream with `for`
and with `async for`; the `_async` methods return an `asyncio.Future` made by
`pyo3-async-runtimes`. The Python test also covers the exception of a status, the helpers and
the token providers, against a stand-in for the identity provider and the Kubernetes API.

```python
import armada_client
from armada_client import auth, core, models

client = armada_client.ArmadaClient("http://localhost:50051", token="...")
resources = core.ResourceRequirements(requests={"cpu": "120m"})
pod = core.PodSpec(containers=[core.Container(image="alpine:3", resources=resources)])
item = models.JobSubmitRequestItem(pod_specs=[pod])
try:
    client.submit.submit_jobs("queue", "job-set", [item])
except armada_client.NotFoundError:          # one class per gRPC code
    ...
assert client.submit.health().status == models.HealthCheckResponse.ServingStatus.SERVING

# Hand-written, in helpers.py: the event of a message, reconnecting, and the queues as a list.
for event in armada_client.watch_events(client, "queue", "job-set"):
    print(event.type, event.job_id)          # "submitted", "running", "failed", ...
queues = armada_client.list_queues(client)

# Hand-written, in auth.rs: the providers of the Go client that need no browser.
auth.basic_auth("user", "password")
auth.oidc_client_credentials("https://idp", "client", "secret", ["armada"])
auth.oidc_password("https://idp", "client", "user", "password")
auth.oidc_kubernetes("https://idp", "client")           # the pod's service account token
auth.kubernetes_native(3600)                            # a TokenRequest, sent with the cluster CA
armada_client.ArmadaClient(url, token_provider=auth.basic_auth("user", "password"))
```

## Done in trestle

A stack of 25 pull requests on open-lakehouse/trestle, #636, #620 to #635, #638 to #641 and
#643 to #647
(https://github.com/open-lakehouse/trestle/stack/637), in review.

1. An RPC needs no `google.api.http` rule for a Connect-only client.
2. Server-streaming RPCs are streams in the Connect adapter and its builders.
3. Builder parameters: unsigned integers, nested messages, repeated enums, `Empty` requests.
4. The root client can be built on the Connect clients (`aggregate_protocol`), in a set wire
   protocol (`connect_protocol: grpc`); `service_clients: true` gives a client per service
   (`client.submit`, `client.queue`), since `Submit` and `QueueService` share method names; a
   Python-only `trestle.yaml` no longer panics.
5. `models.layout: package` mounts every package in use by its segments (the k8s ones sit at
   other depths than `api`), with Python classes for all of them; proto2 `optional` fields;
   `Timestamp` as `datetime`; maps with other key types or enum values; Python methods of
   server-streaming RPCs return an iterator / async iterator.

6. trestle writes the connect-rust plugin into `buf.gen.yaml` for a Connect Rust client, not
   only for a server.
7. Snake-case names for builder arguments, `with_*` setters and Python arguments and attributes
   (`volumeID` → `volume_id`); `required_fields: annotated`, where a plain proto3 field is an
   optional argument; `error_module` for Connect clients (the Rust `Error` and its reading for
   the Python exceptions, with the error details).
8. `module_names` names the Python module of a proto package: `api` is `armada_client.models`.
   The module file of the old name is removed.
9. `value_types`: a message that only wraps a scalar is that value in Python. The Kubernetes
   `Quantity` is a `str` and `IntOrString` an `int | str`.

10. olai-http accepts connectrpc 0.7 to 0.10, the generated adapter and the Python wrappers
    build over buffa 0.9 and connectrpc 0.10, and `idiomatic_field_names` addresses the snake
    case fields that buffa then writes: `JobSetRequest { error_if_missing: true, .. }`.
11. The Python exceptions of a Connect client are one class per gRPC code
    (`AlreadyExistsError`, `InvalidArgumentError`), not per HTTP status.
12. A type declared in a message is an attribute of its Python class
    (`HealthCheckResponse.ServingStatus`), next to the flat name.

## Done in Armada's protos

The request fields that a call cannot do without are marked
`(google.api.field_behavior) = REQUIRED` in `pkg/api/{submit,event,job}.proto`: they are the
positional arguments, and the rest are keyword arguments and `with_*` setters. Armada's own
generated code is not regenerated from them yet.

## Still open

- **Interactive sign-in.** The device and PKCE flows of the Go client, which open a browser,
  and its cache of refresh tokens, are not here. `kubernetes_native` was only run against a
  stand-in for the Kubernetes API over plain HTTP, not in a cluster.
- **buf templates.** `generate.sh` still runs its own `buf.gen.yaml` and `buf.gen.connect.yaml`
  and hands trestle a descriptor. The template that trestle writes has the same plugins since
  open-lakehouse/trestle#647, but not the `types:` filter that keeps the models to what the
  services use.
- **Dependencies.** `olai-http` from git until it is released with the connectrpc range, and a
  trestle built from the stack.
- **Packaging.** `just wheel` builds a wheel for this machine. Nothing builds the wheels of the
  other platforms or publishes them.
- **Armada's own generated code.** The Go, Java, Scala and .NET code is not regenerated from
  the protos with `field_behavior`, and `mage proto` was not run with them.

Costs to weigh:

- The buffa models are 162k lines plus 22k of PyO3 classes, with only the types that the
  services use (`types:` in `buf.gen.yaml`; about twice that without it), against 14k lines for the prost
  ones of the current client. buffa writes out what prost derives in macros (encoding,
  decoding), a borrowed view type per message (which the Connect clients need) and JSON, and
  repeats the k8s comments on each. A clean build of the extension takes over ten minutes.
