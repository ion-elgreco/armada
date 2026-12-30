"""The generated bindings against the grpc-go test server (`ARMADA_TESTSERVER`)."""

import asyncio
import base64
import http.server
import json
import os
import shutil
import subprocess
import tempfile
import threading

import armada_client
from armada_client import auth, core, models

server = subprocess.Popen([os.environ["ARMADA_TESTSERVER"]], stdout=subprocess.PIPE, text=True)
try:
    address = server.stdout.readline().strip()
    client = armada_client.ArmadaClient(f"http://{address}", token="secret")

    serving = models.HealthCheckResponse.ServingStatus.SERVING
    assert client.submit.health().status == serving
    # A type declared in a message is also an attribute of its class.
    assert models.HealthCheckResponse.ServingStatus is models.HealthCheckResponseServingStatus

    # The Kubernetes wrappers of a scalar are plain values.
    resources = core.ResourceRequirements(requests={"cpu": "120m"})
    assert resources.requests == {"cpu": "120m"}
    assert core.TCPSocketAction(port=8080).port == 8080
    assert core.TCPSocketAction(port="http").port == "http"

    # A proto2 k8s message in a proto3 request.
    pod = core.PodSpec(containers=[core.Container(image="alpine:3", resources=resources)])
    item = models.JobSubmitRequestItem(pod_specs=[pod])
    response = client.submit.submit_jobs("q", "js", [item])
    assert response.job_response_items[0].job_id == "q/js/0/alpine:3/Bearer secret"

    # The queue and the job set are required.
    try:
        client.submit.submit_jobs()
        raise AssertionError("no error")
    except TypeError:
        pass

    # A gRPC status is the exception of its code.
    try:
        client.submit.get_queue("missing")
        raise AssertionError("no error")
    except armada_client.NotFoundError as error:
        assert (error.code, error.status) == ("not_found", 404), (error.code, error.status)
    # The same RPC name on another service is another call.
    try:
        client.queue.get_queue("x")
        raise AssertionError("no error")
    except armada_client.UnimplementedError:
        pass

    # Server streaming, blocking.
    events = client.event.get_job_set_events("q", "js")
    assert [message.id for message in events] == ["0", "1", "2"]

    # The helpers: the event of a message, a stream that goes on after a dropped connection,
    # and the queues as a list.
    events = list(armada_client.watch_events(client, "flaky", "js", watch=False))
    assert [(event.id, event.type, event.job_id) for event in events] == [
        ("0", "submitted", "job-0"),
        ("1", "submitted", "job-1"),
        ("2", "submitted", "job-2"),
    ], events
    assert [queue.name for queue in armada_client.list_queues(client)] == ["a", "b"]

    async def main():
        assert (await client.submit.health_async()).status == serving
        ids = []
        async for message in client.event.get_job_set_events_async("q", "js"):
            ids.append(message.id)
        assert ids == ["0", "1", "2"]
        # The stream ends in the server's error.
        stream = client.event.get_job_set_events_async("q", "js", error_if_missing=True)
        try:
            async for message in stream:
                pass
            raise AssertionError("no error")
        except armada_client.NotFoundError as error:
            assert error.code == "not_found"
        watched = armada_client.watch_events_async(client, "flaky", "js", watch=False)
        assert [event.id async for event in watched] == ["0", "1", "2"]
        queues = await armada_client.list_queues_async(client)
        assert [queue.name for queue in queues] == ["a", "b"]

    asyncio.run(main())

    # The token providers, against a stand-in for the identity provider and the Kubernetes API.
    seen = []

    class Provider(http.server.BaseHTTPRequestHandler):
        def answer(self, body):
            data = json.dumps(body).encode()
            self.send_response(200)
            self.send_header("content-type", "application/json")
            self.send_header("content-length", str(len(data)))
            self.end_headers()
            self.wfile.write(data)

        def do_GET(self):
            issuer = f"http://{self.headers['host']}"
            self.answer({"issuer": issuer, "token_endpoint": f"{issuer}/token"})

        def do_POST(self):
            body = self.rfile.read(int(self.headers["content-length"])).decode()
            seen.append((self.path, self.headers.get("authorization"), body))
            if self.path.startswith("/api/v1/"):
                self.answer({"status": {"token": "k8s-token"}})
            else:
                self.answer({"access_token": f"token-{len(seen)}", "expires_in": 3600})

        def log_message(self, *args):
            pass

    provider = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Provider)
    threading.Thread(target=provider.serve_forever, daemon=True).start()
    issuer = f"http://127.0.0.1:{provider.server_port}"

    def authorization(token_provider, calls=1):
        # The test server answers a submit with the `Authorization` that it got.
        signed = armada_client.ArmadaClient(f"http://{address}", token_provider=token_provider)
        for _ in range(calls):
            response = signed.submit.submit_jobs("q", "js", [item])
        return response.job_response_items[0].job_id.rsplit("/", 1)[1]

    def decode(value):
        return base64.urlsafe_b64decode(value + "=" * (-len(value) % 4))

    assert authorization(auth.basic_auth("u", "p")) == "Basic dTpw"

    # Client credentials: the token endpoint of the discovery document, one token for two calls.
    credentials = auth.oidc_client_credentials(issuer, "client", "secret", ["armada"])
    assert authorization(credentials, calls=2) == "Bearer token-1"
    form = "client_id=client&scope=armada&grant_type=client_credentials&client_secret=secret"
    assert seen == [("/token", None, form)], seen

    seen.clear()
    assert authorization(auth.oidc_password(issuer, "client", "user", "pw")) == "Bearer token-1"
    assert seen[0][2] == "client_id=client&grant_type=password&username=user&password=pw", seen

    with tempfile.TemporaryDirectory() as account:
        with open(f"{account}/token", "w") as file:
            file.write("pod-token\n")
        # A certificate of no server: the stand-in is plain HTTP, so nothing is checked against it.
        shutil.copy(os.path.join(os.path.dirname(__file__), "ca.crt"), f"{account}/ca.crt")

        seen.clear()
        kubernetes = auth.oidc_kubernetes(issuer, "client", token_path=f"{account}/token")
        assert authorization(kubernetes) == "Bearer token-1"
        form = "client_id=client&grant_type=kubernetes&client_assertion=pod-token"
        assert seen == [("/connect/token", None, form)], seen

        seen.clear()
        native = auth.kubernetes_native(
            600, service_account="sa", namespace="ns", api_url=issuer, service_account_dir=account
        )
        scheme, value = authorization(native).split(" ")
        assert scheme == "KubernetesAuth"
        sent = json.loads(decode(value))
        assert sent["token"] == "k8s-token"
        assert decode(sent["ca"]).startswith(b"-----BEGIN CERTIFICATE-----")
        path, own, body = seen[0]
        assert path == "/api/v1/namespaces/ns/serviceaccounts/sa/token"
        assert own == "Bearer pod-token"
        assert json.loads(body)["spec"] == {"expirationSeconds": 600}
    provider.shutdown()

    print("ok")
finally:
    server.kill()
