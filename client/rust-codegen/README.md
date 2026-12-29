# Exploration: generating the Rust and Python clients with olai-codegen

Goal: a Rust client generated from the protos, speaking gRPC through ConnectRPC, and a
Python client that only exposes the Rust one through PyO3 and `pyo3-async-runtimes`.

Tools: `buf`, the BSR plugins `anthropics/buffa` and `anthropics/connect-rust` at v0.7.0,
`connectrpc` 0.7, `olai-http` 0.0.15, and `trestle` built from the branch
`fix/codegen-python-stale-modules` of open-lakehouse/trestle (olai-codegen 0.0.21 plus the changes
below; the released one cannot generate this).

## Layout

| Path | What | State |
|---|---|---|
| `crates/armada-client/src/models/_gen` | buffa models of `api` and the k8s packages, and their PyO3 classes (feature `python`) | compiles |
| `crates/armada-client/src/connect` | connect-rust service clients | compiles, tested |
| `crates/armada-client/src/codegen` | olai-codegen adapters, builders and root client (feature `olai-adapters`) | compiles, tested |
| `crates/armada-python` | the extension module `armada_client._core` (generated `src/codegen`, hand-written `src/auth.rs`) and the Python package | builds, tested on Python 3.12 |
| `testserver` | grpc-go server with Armada's stubs, for the tests | |
| `generate.sh` | regenerates all of it | |
| `justfile` | the recipes: `just` lists them | |

Hand-written: `armada-client/src/lib.rs`, `models/mod.rs` (2 lines), `connect/mod.rs`,
`armada-python/src/{lib,auth}.rs`, `python/armada_client/__init__.py`, the two `Cargo.toml` and the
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
proto3 request, a bearer token, a gRPC status from the trailers (in Python: `ApiError` with
`code == "not_found"`), server streaming, a stream that ends in an error, and the same RPC
name on two services. Python reads a stream with `for` and with `async for`; the `_async`
methods return an `asyncio.Future` made by `pyo3-async-runtimes`.

```python
client = armada_client.ArmadaClient("http://localhost:50051", token="...")
resources = core.ResourceRequirements(requests={"cpu": "120m"})
pod = core.PodSpec(containers=[core.Container(image="alpine:3", resources=resources)])
item = models.JobSubmitRequestItem(pod_specs=[pod])
client.submit.submit_jobs("queue", "job-set", [item])
async for message in client.event.get_job_set_events_async("queue", "job-set", watch=True):
    ...
# Basic authentication: the hand-written provider of crates/armada-python/src/auth.rs.
armada_client.ArmadaClient(url, token_provider=auth.basic_auth("user", "password"))
```

## Done in trestle

A stack of 18 pull requests on open-lakehouse/trestle, #636, #620 to #635, #638 and #639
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

## Done in Armada's protos

The request fields that a call cannot do without are marked
`(google.api.field_behavior) = REQUIRED` in `pkg/api/{submit,event,job}.proto`: they are the
positional arguments, and the rest are keyword arguments and `with_*` setters. Armada's own
generated code is not regenerated from them yet.

## Still open

- **Names.** Nested types are parent-qualified (`HealthCheckResponseServingStatus`). Rust model
  fields keep the proto names (`errorIfMissing`): buffa has `idiomatic_field_names=true` for
  snake case since 0.9, and this is on 0.7: the Connect transport of olai-http 0.0.15 needs
  connectrpc 0.7, which needs buffa 0.7.
- **Conveniences of the current client.** No event type on an event message, no reconnecting
  event stream, no `get_queues()` as a list: those would be a hand-written layer.
- **Errors.** The exception classes are named after HTTP statuses, reached through the code's
  Connect HTTP status.
- **buf templates.** `generate.sh` still runs its own `buf.gen.yaml` and `buf.gen.connect.yaml`
  and hands trestle a descriptor: the template that trestle writes also has the local
  `protoc-gen-buffa-packaging` plugin, which was not installed here.
- **Auth.** Bearer tokens are generated; basic auth is hand-written (`auth.rs`, 45 lines).
  The current clients have no Kerberos either; only the server reads it.
- **Packaging.** `just wheel` builds a wheel for this machine. Nothing builds the wheels of the
  other platforms or publishes them.

Costs to weigh:

- The buffa models are 182k lines plus 22k of PyO3 classes, with only the types that the
  services use (`types:` in `buf.gen.yaml`; 345k without it), against 14k lines for the prost
  ones of the current client. buffa writes out what prost derives in macros (encoding,
  decoding), a borrowed view type per message (which the Connect clients need) and JSON, and
  repeats the k8s comments on each. A clean build of the extension takes over ten minutes.
- buffa keeps proto field names, a different public API from the prost client.
