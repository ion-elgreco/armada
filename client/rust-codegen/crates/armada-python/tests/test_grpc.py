"""The generated bindings against the grpc-go test server (`ARMADA_TESTSERVER`)."""

import asyncio
import os
import subprocess

import armada_client
from armada_client import core, models
from armada_client._core import auth

server = subprocess.Popen(
    [os.environ["ARMADA_TESTSERVER"]], stdout=subprocess.PIPE, text=True
)
try:
    address = server.stdout.readline().strip()
    client = armada_client.ArmadaClient(f"http://{address}", token="secret")

    assert (
        client.submit.health().status == models.HealthCheckResponseServingStatus.SERVING
    )

    # The Kubernetes wrappers of a scalar are plain values.
    resources = core.ResourceRequirements(requests={"cpu": "120m"})
    assert resources.requests == {"cpu": "120m"}
    assert core.TCPSocketAction(port=8080).port == 8080
    assert core.TCPSocketAction(port="http").port == "http"

    # A proto2 k8s message in a proto3 request.
    pod = core.PodSpec(
        containers=[core.Container(image="alpine:3", resources=resources)]
    )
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
    except armada_client.ApiError as error:
        assert (error.code, error.status) == ("not_found", 404), (
            error.code,
            error.status,
        )

    # Server streaming, blocking.
    events = client.event.get_job_set_events("q", "js")
    assert [message.id for message in events] == ["0", "1", "2"]

    async def main():
        assert (
            await client.submit.health_async()
        ).status == models.HealthCheckResponseServingStatus.SERVING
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
        except armada_client.ApiError as error:
            assert error.code == "not_found"

    # Basic authentication, from the hand-written provider.
    basic = armada_client.ArmadaClient(
        f"http://{address}", token_provider=auth.basic_auth("u", "p")
    )
    response = basic.submit.submit_jobs("q", "js", [item])
    assert response.job_response_items[0].job_id.endswith("/Basic dTpw")

    asyncio.run(main())
    print("ok")
finally:
    server.kill()
