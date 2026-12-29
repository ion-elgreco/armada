//! The connect-rust generated clients, in gRPC mode, against grpc-go with Armada's stubs
//! (`../../testserver`). Set `ARMADA_TESTSERVER` to a built binary of it, or the test builds
//! it with `go run` from the repository root.

use std::process::Stdio;

use armada_client::connect::api::{EventClient, QueueServiceClient, SubmitClient};
use armada_client::models::api::{
    self, __buffa::oneof::event_message::Events, health_check_response::ServingStatus,
};
use armada_client::models::k8s::io::api::core::v1::{Container, PodSpec};
use connectrpc::client::{ClientConfig, ClientTransport, HttpClient};
use connectrpc::{ErrorCode, Protocol};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, Command};

async fn start_server() -> (Child, http::Uri) {
    let mut command = match std::env::var_os("ARMADA_TESTSERVER") {
        Some(binary) => Command::new(binary),
        None => {
            let mut go = Command::new("go");
            go.args(["run", "./client/rust-codegen/testserver"])
                .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../.."));
            go
        }
    };
    let mut child = command
        .stdout(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .expect("start the test server");
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let address = lines.next_line().await.unwrap().expect("server address");
    (child, format!("http://{address}").parse().unwrap())
}

fn grpc(uri: &http::Uri) -> ClientConfig {
    ClientConfig::new(uri.clone())
        .with_protocol(Protocol::Grpc)
        .with_default_header("authorization", "Bearer secret")
}

async fn exercise<T>(transport: T, uri: &http::Uri)
where
    T: ClientTransport,
    T::ResponseBody: Unpin,
    <T::ResponseBody as http_body::Body>::Error: std::fmt::Display,
{
    let submit = SubmitClient::new(transport.clone(), grpc(uri));

    // Unary, with a google.protobuf.Empty request.
    let health = submit.health(Default::default()).await.unwrap().into_owned();
    assert_eq!(health.status, ServingStatus::SERVING);

    // Unary, with a proto2 k8s message inside the proto3 request, and a header.
    let request = api::JobSubmitRequest {
        queue: "q".into(),
        job_set_id: "js".into(),
        job_request_items: vec![api::JobSubmitRequestItem {
            pod_specs: vec![PodSpec {
                containers: vec![Container {
                    image: Some("alpine:3".into()),
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        }],
        ..Default::default()
    };
    let response = submit.submit_jobs(request).await.unwrap().into_owned();
    assert_eq!(
        response.job_response_items[0].job_id,
        "q/js/0/alpine:3/Bearer secret"
    );

    // A gRPC status from the trailers.
    let request = api::QueueGetRequest {
        name: "missing".into(),
        ..Default::default()
    };
    let error = submit.get_queue(request).await.unwrap_err();
    assert_eq!(error.code, ErrorCode::NotFound);
    assert_eq!(error.message.as_deref(), Some("queue \"missing\" does not exist"));

    // A service the server does not have.
    let queues = QueueServiceClient::new(transport.clone(), grpc(uri));
    let error = queues.get_queue(Default::default()).await.unwrap_err();
    assert_eq!(error.code, ErrorCode::Unimplemented);

    // Server streaming, with a oneof.
    let events = EventClient::new(transport.clone(), grpc(uri));
    let request = api::JobSetRequest {
        queue: "q".into(),
        id: "js".into(),
        ..Default::default()
    };
    let mut stream = events.get_job_set_events(request).await.unwrap();
    let mut job_ids = Vec::new();
    while let Some(message) = stream.message().await.unwrap() {
        let message = message.to_owned_message();
        match message.message.events.as_ref().unwrap() {
            Events::Submitted(event) => job_ids.push(event.job_id.clone()),
            _ => panic!("unexpected event"),
        }
    }
    assert_eq!(job_ids, ["job-0", "job-1", "job-2"]);

    // Server streaming that ends in an error status.
    let request = api::JobSetRequest {
        errorIfMissing: true,
        ..Default::default()
    };
    let mut stream = events.get_job_set_events(request).await.unwrap();
    let mut received = 0;
    let error = loop {
        match stream.message().await {
            Ok(Some(_)) => received += 1,
            Ok(None) => panic!("stream ended without the error"),
            Err(error) => break error,
        }
    };
    assert_eq!(received, 3);
    assert_eq!(error.code, ErrorCode::NotFound);
}

#[tokio::test]
async fn connectrpc_http2_transport() {
    let (_server, uri) = start_server().await;
    exercise(HttpClient::plaintext_http2_only(), &uri).await;
}

/// The transport that the olai-codegen adapters default to.
#[tokio::test]
async fn olai_cloud_transport() {
    let (_server, uri) = start_server().await;
    let options = olai_http::ClientOptions::new()
        .with_allow_http(true)
        .with_http2_only();
    let client = olai_http::CloudClient::new_unauthenticated_with_options(&options, Default::default(), None).unwrap();
    exercise(olai_http::connectrpc::CloudTransport::new(client), &uri).await;
}

/// The olai-codegen adapters over the connect-rust clients.
#[cfg(feature = "olai-adapters")]
#[tokio::test]
async fn olai_adapters() {
    use armada_client::codegen::event::EventConnectClient;
    use armada_client::codegen::submit::SubmitConnectClient;
    use futures::TryStreamExt;

    let (_server, uri) = start_server().await;
    let transport = HttpClient::plaintext_http2_only();

    let submit = SubmitConnectClient::from_transport(transport.clone(), grpc(&uri));
    let health = submit.health(&Default::default()).await.unwrap();
    assert_eq!(health.status, ServingStatus::SERVING);
    let request = api::QueueGetRequest {
        name: "missing".into(),
        ..Default::default()
    };
    let armada_client::Error::Rpc(error) = submit.get_queue(&request).await.unwrap_err() else {
        panic!("not an RPC error")
    };
    assert_eq!(error.code, ErrorCode::NotFound);

    let events = EventConnectClient::from_transport(transport, grpc(&uri));
    let request = api::JobSetRequest {
        queue: "q".into(),
        id: "js".into(),
        ..Default::default()
    };
    let stream = events.get_job_set_events(&request).await.unwrap();
    let ids: Vec<String> = stream.map_ok(|message| message.id).try_collect().await.unwrap();
    assert_eq!(ids, ["0", "1", "2"]);

    // The status in the trailers ends the stream as an error, after the messages.
    let request = api::JobSetRequest {
        errorIfMissing: true,
        ..Default::default()
    };
    let mut stream = events.get_job_set_events(&request).await.unwrap();
    let mut received = 0;
    let error = loop {
        match stream.try_next().await {
            Ok(Some(_)) => received += 1,
            Ok(None) => panic!("stream ended without the error"),
            Err(armada_client::Error::Rpc(error)) => break error,
            Err(error) => panic!("{error}"),
        }
    };
    assert_eq!((received, error.code), (3, ErrorCode::NotFound));
}

/// The generated root client, as the Python bindings use it.
#[cfg(feature = "olai-adapters")]
#[tokio::test]
async fn root_client() {
    use futures::TryStreamExt;

    let (_server, uri) = start_server().await;
    let base_url: url::Url = uri.to_string().parse().unwrap();
    let client = armada_client::ArmadaClient::new_with_token(base_url, "secret");

    let health = client.submit().health().await.unwrap();
    assert_eq!(health.status, ServingStatus::SERVING);

    let pod_spec = PodSpec {
        containers: vec![Container {
            image: Some("alpine:3".into()),
            ..Default::default()
        }],
        ..Default::default()
    };
    let item = api::JobSubmitRequestItem {
        pod_specs: vec![pod_spec],
        ..Default::default()
    };
    let response = client
        .submit()
        .submit_jobs()
        .with_queue("q".to_string())
        .with_job_set_id("js".to_string())
        .with_job_request_items([item])
        .await
        .unwrap();
    assert_eq!(
        response.job_response_items[0].job_id,
        "q/js/0/alpine:3/Bearer secret"
    );

    // The same RPC name on another service is a different call.
    let armada_client::Error::Rpc(error) = client
        .queue()
        .get_queue()
        .with_name("x".to_string())
        .await
        .unwrap_err()
    else {
        panic!("not an RPC error")
    };
    assert_eq!(error.code, ErrorCode::Unimplemented);
    assert_eq!(client
            .submit()
            .get_queue("x")
            .await
            .unwrap()
            .name, "x");

    let events = client.event().get_job_set_events("q", "js");
    let ids: Vec<String> = events
        .into_stream()
        .map_ok(|message| message.id)
        .try_collect()
        .await
        .unwrap();
    assert_eq!(ids, ["0", "1", "2"]);
    let collected = client
        .event()
        .get_job_set_events("q", "js")
        .await
        .unwrap();
    assert_eq!(collected.len(), 3);
}
