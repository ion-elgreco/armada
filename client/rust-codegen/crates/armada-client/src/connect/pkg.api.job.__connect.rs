///Shorthand for `OwnedView<JobStatusRequestView<'static>>`.
pub type OwnedJobStatusRequestView = ::buffa::view::OwnedView<
    crate::models::api::__buffa::view::JobStatusRequestView<'static>,
>;
///Shorthand for `OwnedView<JobStatusResponseView<'static>>`.
pub type OwnedJobStatusResponseView = ::buffa::view::OwnedView<
    crate::models::api::__buffa::view::JobStatusResponseView<'static>,
>;
///Shorthand for `OwnedView<JobStatusUsingExternalJobUriRequestView<'static>>`.
pub type OwnedJobStatusUsingExternalJobUriRequestView = ::buffa::view::OwnedView<
    crate::models::api::__buffa::view::JobStatusUsingExternalJobUriRequestView<'static>,
>;
///Shorthand for `OwnedView<JobDetailsRequestView<'static>>`.
pub type OwnedJobDetailsRequestView = ::buffa::view::OwnedView<
    crate::models::api::__buffa::view::JobDetailsRequestView<'static>,
>;
///Shorthand for `OwnedView<JobDetailsResponseView<'static>>`.
pub type OwnedJobDetailsResponseView = ::buffa::view::OwnedView<
    crate::models::api::__buffa::view::JobDetailsResponseView<'static>,
>;
///Shorthand for `OwnedView<JobErrorsRequestView<'static>>`.
pub type OwnedJobErrorsRequestView = ::buffa::view::OwnedView<
    crate::models::api::__buffa::view::JobErrorsRequestView<'static>,
>;
///Shorthand for `OwnedView<JobErrorsResponseView<'static>>`.
pub type OwnedJobErrorsResponseView = ::buffa::view::OwnedView<
    crate::models::api::__buffa::view::JobErrorsResponseView<'static>,
>;
///Shorthand for `OwnedView<JobRunDetailsRequestView<'static>>`.
pub type OwnedJobRunDetailsRequestView = ::buffa::view::OwnedView<
    crate::models::api::__buffa::view::JobRunDetailsRequestView<'static>,
>;
///Shorthand for `OwnedView<JobRunDetailsResponseView<'static>>`.
pub type OwnedJobRunDetailsResponseView = ::buffa::view::OwnedView<
    crate::models::api::__buffa::view::JobRunDetailsResponseView<'static>,
>;
///Shorthand for `OwnedView<GetActiveQueuesRequestView<'static>>`.
pub type OwnedGetActiveQueuesRequestView = ::buffa::view::OwnedView<
    crate::models::api::__buffa::view::GetActiveQueuesRequestView<'static>,
>;
///Shorthand for `OwnedView<GetActiveQueuesResponseView<'static>>`.
pub type OwnedGetActiveQueuesResponseView = ::buffa::view::OwnedView<
    crate::models::api::__buffa::view::GetActiveQueuesResponseView<'static>,
>;
impl ::connectrpc::Encodable<crate::models::api::JobStatusResponse>
for crate::models::api::__buffa::view::JobStatusResponseView<'_> {
    fn encode(
        &self,
        codec: ::connectrpc::CodecFormat,
    ) -> ::std::result::Result<::buffa::bytes::Bytes, ::connectrpc::ConnectError> {
        ::connectrpc::__codegen::encode_view_body(self, codec)
    }
}
impl ::connectrpc::Encodable<crate::models::api::JobStatusResponse>
for ::buffa::view::OwnedView<
    crate::models::api::__buffa::view::JobStatusResponseView<'static>,
> {
    fn encode(
        &self,
        codec: ::connectrpc::CodecFormat,
    ) -> ::std::result::Result<::buffa::bytes::Bytes, ::connectrpc::ConnectError> {
        ::connectrpc::__codegen::encode_view_body(self.reborrow(), codec)
    }
    /// An `OwnedView` still holds the buffer it was decoded from, so
    /// its large fields can be handed to the response body by
    /// reference count instead of copied. The bare view impl above
    /// cannot do this: it has borrows but no buffer to name.
    fn encode_segments(
        &self,
        codec: ::connectrpc::CodecFormat,
    ) -> ::std::result::Result<::connectrpc::EncodedBody, ::connectrpc::ConnectError> {
        ::connectrpc::__codegen::encode_view_body_segments(
            self.reborrow(),
            self.bytes(),
            codec,
        )
    }
}
impl ::connectrpc::Encodable<crate::models::api::JobDetailsResponse>
for crate::models::api::__buffa::view::JobDetailsResponseView<'_> {
    fn encode(
        &self,
        codec: ::connectrpc::CodecFormat,
    ) -> ::std::result::Result<::buffa::bytes::Bytes, ::connectrpc::ConnectError> {
        ::connectrpc::__codegen::encode_view_body(self, codec)
    }
}
impl ::connectrpc::Encodable<crate::models::api::JobDetailsResponse>
for ::buffa::view::OwnedView<
    crate::models::api::__buffa::view::JobDetailsResponseView<'static>,
> {
    fn encode(
        &self,
        codec: ::connectrpc::CodecFormat,
    ) -> ::std::result::Result<::buffa::bytes::Bytes, ::connectrpc::ConnectError> {
        ::connectrpc::__codegen::encode_view_body(self.reborrow(), codec)
    }
    /// An `OwnedView` still holds the buffer it was decoded from, so
    /// its large fields can be handed to the response body by
    /// reference count instead of copied. The bare view impl above
    /// cannot do this: it has borrows but no buffer to name.
    fn encode_segments(
        &self,
        codec: ::connectrpc::CodecFormat,
    ) -> ::std::result::Result<::connectrpc::EncodedBody, ::connectrpc::ConnectError> {
        ::connectrpc::__codegen::encode_view_body_segments(
            self.reborrow(),
            self.bytes(),
            codec,
        )
    }
}
impl ::connectrpc::Encodable<crate::models::api::JobErrorsResponse>
for crate::models::api::__buffa::view::JobErrorsResponseView<'_> {
    fn encode(
        &self,
        codec: ::connectrpc::CodecFormat,
    ) -> ::std::result::Result<::buffa::bytes::Bytes, ::connectrpc::ConnectError> {
        ::connectrpc::__codegen::encode_view_body(self, codec)
    }
}
impl ::connectrpc::Encodable<crate::models::api::JobErrorsResponse>
for ::buffa::view::OwnedView<
    crate::models::api::__buffa::view::JobErrorsResponseView<'static>,
> {
    fn encode(
        &self,
        codec: ::connectrpc::CodecFormat,
    ) -> ::std::result::Result<::buffa::bytes::Bytes, ::connectrpc::ConnectError> {
        ::connectrpc::__codegen::encode_view_body(self.reborrow(), codec)
    }
    /// An `OwnedView` still holds the buffer it was decoded from, so
    /// its large fields can be handed to the response body by
    /// reference count instead of copied. The bare view impl above
    /// cannot do this: it has borrows but no buffer to name.
    fn encode_segments(
        &self,
        codec: ::connectrpc::CodecFormat,
    ) -> ::std::result::Result<::connectrpc::EncodedBody, ::connectrpc::ConnectError> {
        ::connectrpc::__codegen::encode_view_body_segments(
            self.reborrow(),
            self.bytes(),
            codec,
        )
    }
}
impl ::connectrpc::Encodable<crate::models::api::JobRunDetailsResponse>
for crate::models::api::__buffa::view::JobRunDetailsResponseView<'_> {
    fn encode(
        &self,
        codec: ::connectrpc::CodecFormat,
    ) -> ::std::result::Result<::buffa::bytes::Bytes, ::connectrpc::ConnectError> {
        ::connectrpc::__codegen::encode_view_body(self, codec)
    }
}
impl ::connectrpc::Encodable<crate::models::api::JobRunDetailsResponse>
for ::buffa::view::OwnedView<
    crate::models::api::__buffa::view::JobRunDetailsResponseView<'static>,
> {
    fn encode(
        &self,
        codec: ::connectrpc::CodecFormat,
    ) -> ::std::result::Result<::buffa::bytes::Bytes, ::connectrpc::ConnectError> {
        ::connectrpc::__codegen::encode_view_body(self.reborrow(), codec)
    }
    /// An `OwnedView` still holds the buffer it was decoded from, so
    /// its large fields can be handed to the response body by
    /// reference count instead of copied. The bare view impl above
    /// cannot do this: it has borrows but no buffer to name.
    fn encode_segments(
        &self,
        codec: ::connectrpc::CodecFormat,
    ) -> ::std::result::Result<::connectrpc::EncodedBody, ::connectrpc::ConnectError> {
        ::connectrpc::__codegen::encode_view_body_segments(
            self.reborrow(),
            self.bytes(),
            codec,
        )
    }
}
impl ::connectrpc::Encodable<crate::models::api::GetActiveQueuesResponse>
for crate::models::api::__buffa::view::GetActiveQueuesResponseView<'_> {
    fn encode(
        &self,
        codec: ::connectrpc::CodecFormat,
    ) -> ::std::result::Result<::buffa::bytes::Bytes, ::connectrpc::ConnectError> {
        ::connectrpc::__codegen::encode_view_body(self, codec)
    }
}
impl ::connectrpc::Encodable<crate::models::api::GetActiveQueuesResponse>
for ::buffa::view::OwnedView<
    crate::models::api::__buffa::view::GetActiveQueuesResponseView<'static>,
> {
    fn encode(
        &self,
        codec: ::connectrpc::CodecFormat,
    ) -> ::std::result::Result<::buffa::bytes::Bytes, ::connectrpc::ConnectError> {
        ::connectrpc::__codegen::encode_view_body(self.reborrow(), codec)
    }
    /// An `OwnedView` still holds the buffer it was decoded from, so
    /// its large fields can be handed to the response body by
    /// reference count instead of copied. The bare view impl above
    /// cannot do this: it has borrows but no buffer to name.
    fn encode_segments(
        &self,
        codec: ::connectrpc::CodecFormat,
    ) -> ::std::result::Result<::connectrpc::EncodedBody, ::connectrpc::ConnectError> {
        ::connectrpc::__codegen::encode_view_body_segments(
            self.reborrow(),
            self.bytes(),
            codec,
        )
    }
}
/// Full service name for this service.
pub const JOBS_SERVICE_NAME: &str = "api.Jobs";
/// Static [`Spec`](::connectrpc::Spec) for the `GetJobStatus` RPC, as seen by the server; the generated client passes it with [`origin`](::connectrpc::Spec::origin) `Client` (compare across sides with [`Spec::same_method`](::connectrpc::Spec::same_method)).
pub const JOBS_GET_JOB_STATUS_SPEC: ::connectrpc::Spec = ::connectrpc::Spec::server(
        "/api.Jobs/GetJobStatus",
        ::connectrpc::StreamType::Unary,
    )
    .with_idempotency_level(::connectrpc::IdempotencyLevel::Unknown);
/// Static [`Spec`](::connectrpc::Spec) for the `GetJobStatusUsingExternalJobUri` RPC, as seen by the server; the generated client passes it with [`origin`](::connectrpc::Spec::origin) `Client` (compare across sides with [`Spec::same_method`](::connectrpc::Spec::same_method)).
pub const JOBS_GET_JOB_STATUS_USING_EXTERNAL_JOB_URI_SPEC: ::connectrpc::Spec = ::connectrpc::Spec::server(
        "/api.Jobs/GetJobStatusUsingExternalJobUri",
        ::connectrpc::StreamType::Unary,
    )
    .with_idempotency_level(::connectrpc::IdempotencyLevel::Unknown);
/// Static [`Spec`](::connectrpc::Spec) for the `GetJobDetails` RPC, as seen by the server; the generated client passes it with [`origin`](::connectrpc::Spec::origin) `Client` (compare across sides with [`Spec::same_method`](::connectrpc::Spec::same_method)).
pub const JOBS_GET_JOB_DETAILS_SPEC: ::connectrpc::Spec = ::connectrpc::Spec::server(
        "/api.Jobs/GetJobDetails",
        ::connectrpc::StreamType::Unary,
    )
    .with_idempotency_level(::connectrpc::IdempotencyLevel::Unknown);
/// Static [`Spec`](::connectrpc::Spec) for the `GetJobErrors` RPC, as seen by the server; the generated client passes it with [`origin`](::connectrpc::Spec::origin) `Client` (compare across sides with [`Spec::same_method`](::connectrpc::Spec::same_method)).
pub const JOBS_GET_JOB_ERRORS_SPEC: ::connectrpc::Spec = ::connectrpc::Spec::server(
        "/api.Jobs/GetJobErrors",
        ::connectrpc::StreamType::Unary,
    )
    .with_idempotency_level(::connectrpc::IdempotencyLevel::Unknown);
/// Static [`Spec`](::connectrpc::Spec) for the `GetJobRunDetails` RPC, as seen by the server; the generated client passes it with [`origin`](::connectrpc::Spec::origin) `Client` (compare across sides with [`Spec::same_method`](::connectrpc::Spec::same_method)).
pub const JOBS_GET_JOB_RUN_DETAILS_SPEC: ::connectrpc::Spec = ::connectrpc::Spec::server(
        "/api.Jobs/GetJobRunDetails",
        ::connectrpc::StreamType::Unary,
    )
    .with_idempotency_level(::connectrpc::IdempotencyLevel::Unknown);
/// Static [`Spec`](::connectrpc::Spec) for the `GetActiveQueues` RPC, as seen by the server; the generated client passes it with [`origin`](::connectrpc::Spec::origin) `Client` (compare across sides with [`Spec::same_method`](::connectrpc::Spec::same_method)).
pub const JOBS_GET_ACTIVE_QUEUES_SPEC: ::connectrpc::Spec = ::connectrpc::Spec::server(
        "/api.Jobs/GetActiveQueues",
        ::connectrpc::StreamType::Unary,
    )
    .with_idempotency_level(::connectrpc::IdempotencyLevel::Unknown);
/// Server trait for Jobs.
///
/// # Implementing handlers
///
/// Implement methods with plain `async fn`; the returned future satisfies
/// the `Send` bound automatically.
///
/// **Unary and server-streaming requests** arrive as
/// [`ServiceRequest<'_, Req>`](::connectrpc::ServiceRequest): a zero-copy
/// view of the request plus its body, valid for the duration of the call.
/// Fields are read directly (`request.name` is a `&str` into the decoded
/// buffer) and the borrow may be held across `.await` points. Anything
/// that must outlive the call — `tokio::spawn`, channels, server state,
/// or data captured by a returned response stream — takes owned data:
/// call `request.to_owned_message()` (or copy the specific fields)
/// first.
///
/// **Client-streaming and bidi requests** arrive as
/// [`InboundStream<Req>`](::connectrpc::InboundStream) — a
/// `ServiceStream` of [`StreamMessage`](::connectrpc::StreamMessage)s.
/// Each item owns its decoded buffer and is `Send + 'static`, so items
/// can be buffered or moved into spawned tasks; read fields zero-copy
/// through the generated accessor methods (`item.name()`) or `.view()`,
/// convert with `.to_owned_message()`, or yield an item back unchanged —
/// `StreamMessage<M>` implements `Encodable<M>`.
///
/// Request types resolved through `extern_path` (e.g. well-known types
/// from another crate) use the same wrappers; the crate that owns the
/// type must be generated with buffa ≥ 0.9.0 and views enabled so the
/// backing `HasMessageView` impl exists.
///
/// The `impl Encodable<Out>` return bound accepts the owned `Out`, the
/// generated `OutView<'_>` / `OwnedOutView`,
/// [`MaybeBorrowed`](::connectrpc::MaybeBorrowed), or
/// [`PreEncoded`](::connectrpc::PreEncoded) for handlers that encode a
/// non-`'static` view internally and pass the bytes across the handler
/// boundary. View bodies are not emitted for output types mapped via
/// `extern_path` (the impl would be an orphan); return owned for
/// WKT/extern outputs.
///
/// Server-streaming and bidi-streaming methods return
/// `ServiceStream<impl Encodable<Out> + Send + use<Self>>`. The
/// `use<Self>` precise-capturing clause excludes `&self`'s lifetime and
/// the request's lifetime (unary methods use `use<'a, Self>` and may
/// borrow from `&self`), so stream items must be `'static` and cannot
/// borrow from the request. To stream view-encoded data, encode each
/// item inside the stream body and yield
/// [`PreEncoded`](::connectrpc::PreEncoded) — see its `# Streaming
/// example` doc.
#[allow(clippy::type_complexity)]
pub trait Jobs: ::std::marker::Send + ::std::marker::Sync + 'static {
    /// Handle the GetJobStatus RPC.
    ///
    /// `'a` lets the response body borrow from `&self` (e.g. server-resident state).
    ///
    /// `request` is borrowed from the request body and is valid for the
    /// duration of the call; message fields are read directly on it
    /// (zero-copy). The response cannot borrow from `request` — use
    /// `.to_owned_message()` (or copy the specific fields) for anything
    /// returned, stored, or moved into `tokio::spawn`.
    fn get_job_status<'a>(
        &'a self,
        ctx: ::connectrpc::RequestContext,
        request: ::connectrpc::ServiceRequest<'_, crate::models::api::JobStatusRequest>,
    ) -> impl ::std::future::Future<
        Output = ::connectrpc::ServiceResult<
            impl ::connectrpc::Encodable<
                crate::models::api::JobStatusResponse,
            > + ::std::marker::Send + use<'a, Self>,
        >,
    > + ::std::marker::Send;
    /// Handle the GetJobStatusUsingExternalJobUri RPC.
    ///
    /// `'a` lets the response body borrow from `&self` (e.g. server-resident state).
    ///
    /// `request` is borrowed from the request body and is valid for the
    /// duration of the call; message fields are read directly on it
    /// (zero-copy). The response cannot borrow from `request` — use
    /// `.to_owned_message()` (or copy the specific fields) for anything
    /// returned, stored, or moved into `tokio::spawn`.
    fn get_job_status_using_external_job_uri<'a>(
        &'a self,
        ctx: ::connectrpc::RequestContext,
        request: ::connectrpc::ServiceRequest<
            '_,
            crate::models::api::JobStatusUsingExternalJobUriRequest,
        >,
    ) -> impl ::std::future::Future<
        Output = ::connectrpc::ServiceResult<
            impl ::connectrpc::Encodable<
                crate::models::api::JobStatusResponse,
            > + ::std::marker::Send + use<'a, Self>,
        >,
    > + ::std::marker::Send;
    /// Handle the GetJobDetails RPC.
    ///
    /// `'a` lets the response body borrow from `&self` (e.g. server-resident state).
    ///
    /// `request` is borrowed from the request body and is valid for the
    /// duration of the call; message fields are read directly on it
    /// (zero-copy). The response cannot borrow from `request` — use
    /// `.to_owned_message()` (or copy the specific fields) for anything
    /// returned, stored, or moved into `tokio::spawn`.
    fn get_job_details<'a>(
        &'a self,
        ctx: ::connectrpc::RequestContext,
        request: ::connectrpc::ServiceRequest<'_, crate::models::api::JobDetailsRequest>,
    ) -> impl ::std::future::Future<
        Output = ::connectrpc::ServiceResult<
            impl ::connectrpc::Encodable<
                crate::models::api::JobDetailsResponse,
            > + ::std::marker::Send + use<'a, Self>,
        >,
    > + ::std::marker::Send;
    /// Handle the GetJobErrors RPC.
    ///
    /// `'a` lets the response body borrow from `&self` (e.g. server-resident state).
    ///
    /// `request` is borrowed from the request body and is valid for the
    /// duration of the call; message fields are read directly on it
    /// (zero-copy). The response cannot borrow from `request` — use
    /// `.to_owned_message()` (or copy the specific fields) for anything
    /// returned, stored, or moved into `tokio::spawn`.
    fn get_job_errors<'a>(
        &'a self,
        ctx: ::connectrpc::RequestContext,
        request: ::connectrpc::ServiceRequest<'_, crate::models::api::JobErrorsRequest>,
    ) -> impl ::std::future::Future<
        Output = ::connectrpc::ServiceResult<
            impl ::connectrpc::Encodable<
                crate::models::api::JobErrorsResponse,
            > + ::std::marker::Send + use<'a, Self>,
        >,
    > + ::std::marker::Send;
    /// Handle the GetJobRunDetails RPC.
    ///
    /// `'a` lets the response body borrow from `&self` (e.g. server-resident state).
    ///
    /// `request` is borrowed from the request body and is valid for the
    /// duration of the call; message fields are read directly on it
    /// (zero-copy). The response cannot borrow from `request` — use
    /// `.to_owned_message()` (or copy the specific fields) for anything
    /// returned, stored, or moved into `tokio::spawn`.
    fn get_job_run_details<'a>(
        &'a self,
        ctx: ::connectrpc::RequestContext,
        request: ::connectrpc::ServiceRequest<
            '_,
            crate::models::api::JobRunDetailsRequest,
        >,
    ) -> impl ::std::future::Future<
        Output = ::connectrpc::ServiceResult<
            impl ::connectrpc::Encodable<
                crate::models::api::JobRunDetailsResponse,
            > + ::std::marker::Send + use<'a, Self>,
        >,
    > + ::std::marker::Send;
    /// Handle the GetActiveQueues RPC.
    ///
    /// `'a` lets the response body borrow from `&self` (e.g. server-resident state).
    ///
    /// `request` is borrowed from the request body and is valid for the
    /// duration of the call; message fields are read directly on it
    /// (zero-copy). The response cannot borrow from `request` — use
    /// `.to_owned_message()` (or copy the specific fields) for anything
    /// returned, stored, or moved into `tokio::spawn`.
    fn get_active_queues<'a>(
        &'a self,
        ctx: ::connectrpc::RequestContext,
        request: ::connectrpc::ServiceRequest<
            '_,
            crate::models::api::GetActiveQueuesRequest,
        >,
    ) -> impl ::std::future::Future<
        Output = ::connectrpc::ServiceResult<
            impl ::connectrpc::Encodable<
                crate::models::api::GetActiveQueuesResponse,
            > + ::std::marker::Send + use<'a, Self>,
        >,
    > + ::std::marker::Send;
}
/// Extension trait for registering a service implementation with a Router.
///
/// This trait is automatically implemented for all types that implement the service trait.
/// Prefer [`Router::add_service`](::connectrpc::Router::add_service) for
/// top-down registration; `register` remains available for compatibility
/// and cases where the service-first call shape is more convenient.
///
/// # Example
///
/// ```rust,ignore
/// use std::sync::Arc;
///
/// let service = Arc::new(MyServiceImpl);
/// let router = service.register(Router::new());
/// ```
pub trait JobsExt: Jobs {
    /// Register this service implementation with a Router.
    ///
    /// Takes ownership of the `Arc<Self>` and returns a new Router with
    /// this service's methods registered.
    fn register(
        self: ::std::sync::Arc<Self>,
        router: ::connectrpc::Router,
    ) -> ::connectrpc::Router;
}
impl<S: Jobs> JobsExt for S {
    fn register(
        self: ::std::sync::Arc<Self>,
        router: ::connectrpc::Router,
    ) -> ::connectrpc::Router {
        router
            .route_view(
                JOBS_SERVICE_NAME,
                "GetJobStatus",
                {
                    let svc = ::std::sync::Arc::clone(&self);
                    ::connectrpc::view_handler_fn(move |
                        ctx,
                        req: ::buffa::view::OwnedView<
                            crate::models::api::__buffa::view::JobStatusRequestView<
                                'static,
                            >,
                        >,
                        format|
                    {
                        let svc = ::std::sync::Arc::clone(&svc);
                        async move {
                            let sreq = ::connectrpc::ServiceRequest::<
                                crate::models::api::JobStatusRequest,
                            >::from_parts(req.reborrow(), req.bytes());
                            svc.get_job_status(ctx, sreq)
                                .await?
                                .encode::<crate::models::api::JobStatusResponse>(format)
                        }
                    })
                },
            )
            .with_spec(JOBS_GET_JOB_STATUS_SPEC)
            .route_view(
                JOBS_SERVICE_NAME,
                "GetJobStatusUsingExternalJobUri",
                {
                    let svc = ::std::sync::Arc::clone(&self);
                    ::connectrpc::view_handler_fn(move |
                        ctx,
                        req: ::buffa::view::OwnedView<
                            crate::models::api::__buffa::view::JobStatusUsingExternalJobUriRequestView<
                                'static,
                            >,
                        >,
                        format|
                    {
                        let svc = ::std::sync::Arc::clone(&svc);
                        async move {
                            let sreq = ::connectrpc::ServiceRequest::<
                                crate::models::api::JobStatusUsingExternalJobUriRequest,
                            >::from_parts(req.reborrow(), req.bytes());
                            svc.get_job_status_using_external_job_uri(ctx, sreq)
                                .await?
                                .encode::<crate::models::api::JobStatusResponse>(format)
                        }
                    })
                },
            )
            .with_spec(JOBS_GET_JOB_STATUS_USING_EXTERNAL_JOB_URI_SPEC)
            .route_view(
                JOBS_SERVICE_NAME,
                "GetJobDetails",
                {
                    let svc = ::std::sync::Arc::clone(&self);
                    ::connectrpc::view_handler_fn(move |
                        ctx,
                        req: ::buffa::view::OwnedView<
                            crate::models::api::__buffa::view::JobDetailsRequestView<
                                'static,
                            >,
                        >,
                        format|
                    {
                        let svc = ::std::sync::Arc::clone(&svc);
                        async move {
                            let sreq = ::connectrpc::ServiceRequest::<
                                crate::models::api::JobDetailsRequest,
                            >::from_parts(req.reborrow(), req.bytes());
                            svc.get_job_details(ctx, sreq)
                                .await?
                                .encode::<crate::models::api::JobDetailsResponse>(format)
                        }
                    })
                },
            )
            .with_spec(JOBS_GET_JOB_DETAILS_SPEC)
            .route_view(
                JOBS_SERVICE_NAME,
                "GetJobErrors",
                {
                    let svc = ::std::sync::Arc::clone(&self);
                    ::connectrpc::view_handler_fn(move |
                        ctx,
                        req: ::buffa::view::OwnedView<
                            crate::models::api::__buffa::view::JobErrorsRequestView<
                                'static,
                            >,
                        >,
                        format|
                    {
                        let svc = ::std::sync::Arc::clone(&svc);
                        async move {
                            let sreq = ::connectrpc::ServiceRequest::<
                                crate::models::api::JobErrorsRequest,
                            >::from_parts(req.reborrow(), req.bytes());
                            svc.get_job_errors(ctx, sreq)
                                .await?
                                .encode::<crate::models::api::JobErrorsResponse>(format)
                        }
                    })
                },
            )
            .with_spec(JOBS_GET_JOB_ERRORS_SPEC)
            .route_view(
                JOBS_SERVICE_NAME,
                "GetJobRunDetails",
                {
                    let svc = ::std::sync::Arc::clone(&self);
                    ::connectrpc::view_handler_fn(move |
                        ctx,
                        req: ::buffa::view::OwnedView<
                            crate::models::api::__buffa::view::JobRunDetailsRequestView<
                                'static,
                            >,
                        >,
                        format|
                    {
                        let svc = ::std::sync::Arc::clone(&svc);
                        async move {
                            let sreq = ::connectrpc::ServiceRequest::<
                                crate::models::api::JobRunDetailsRequest,
                            >::from_parts(req.reborrow(), req.bytes());
                            svc.get_job_run_details(ctx, sreq)
                                .await?
                                .encode::<crate::models::api::JobRunDetailsResponse>(format)
                        }
                    })
                },
            )
            .with_spec(JOBS_GET_JOB_RUN_DETAILS_SPEC)
            .route_view(
                JOBS_SERVICE_NAME,
                "GetActiveQueues",
                {
                    let svc = ::std::sync::Arc::clone(&self);
                    ::connectrpc::view_handler_fn(move |
                        ctx,
                        req: ::buffa::view::OwnedView<
                            crate::models::api::__buffa::view::GetActiveQueuesRequestView<
                                'static,
                            >,
                        >,
                        format|
                    {
                        let svc = ::std::sync::Arc::clone(&svc);
                        async move {
                            let sreq = ::connectrpc::ServiceRequest::<
                                crate::models::api::GetActiveQueuesRequest,
                            >::from_parts(req.reborrow(), req.bytes());
                            svc.get_active_queues(ctx, sreq)
                                .await?
                                .encode::<
                                    crate::models::api::GetActiveQueuesResponse,
                                >(format)
                        }
                    })
                },
            )
            .with_spec(JOBS_GET_ACTIVE_QUEUES_SPEC)
    }
}
/// Type-inference marker used by [`Router::add_service`](::connectrpc::Router::add_service).
#[doc(hidden)]
pub struct JobsRegisterMarker;
impl<S: Jobs> ::connectrpc::ServiceRegister<JobsRegisterMarker> for ::std::sync::Arc<S> {
    fn register_service(self, router: ::connectrpc::Router) -> ::connectrpc::Router {
        <S as JobsExt>::register(self, router)
    }
}
/// Monomorphic dispatcher for `Jobs`.
///
/// Unlike `.register(Router)` which type-erases each method into an `Arc<dyn ErasedHandler>` stored in a `HashMap`, this struct dispatches via a compile-time `match` on method name: no vtable, no hash lookup.
///
/// # Example
///
/// ```rust,ignore
/// use connectrpc::ConnectRpcService;
///
/// let server = JobsServer::new(MyImpl);
/// let service = ConnectRpcService::new(server);
/// // hand `service` to axum/hyper as a fallback_service
/// ```
pub struct JobsServer<T> {
    inner: ::std::sync::Arc<T>,
}
impl<T: Jobs> JobsServer<T> {
    /// Wrap a service implementation in a monomorphic dispatcher.
    pub fn new(service: T) -> Self {
        Self {
            inner: ::std::sync::Arc::new(service),
        }
    }
    /// Wrap an already-`Arc`'d service implementation.
    pub fn from_arc(inner: ::std::sync::Arc<T>) -> Self {
        Self { inner }
    }
}
impl<T> ::std::clone::Clone for JobsServer<T> {
    fn clone(&self) -> Self {
        Self {
            inner: ::std::sync::Arc::clone(&self.inner),
        }
    }
}
impl<T: Jobs> ::connectrpc::Dispatcher for JobsServer<T> {
    #[inline]
    fn lookup(
        &self,
        path: &str,
    ) -> ::std::option::Option<::connectrpc::dispatcher::codegen::MethodDescriptor> {
        let method = path.strip_prefix("api.Jobs/")?;
        match method {
            "GetJobStatus" => {
                ::std::option::Option::Some(
                    ::connectrpc::dispatcher::codegen::MethodDescriptor::unary(false)
                        .with_spec(JOBS_GET_JOB_STATUS_SPEC),
                )
            }
            "GetJobStatusUsingExternalJobUri" => {
                ::std::option::Option::Some(
                    ::connectrpc::dispatcher::codegen::MethodDescriptor::unary(false)
                        .with_spec(JOBS_GET_JOB_STATUS_USING_EXTERNAL_JOB_URI_SPEC),
                )
            }
            "GetJobDetails" => {
                ::std::option::Option::Some(
                    ::connectrpc::dispatcher::codegen::MethodDescriptor::unary(false)
                        .with_spec(JOBS_GET_JOB_DETAILS_SPEC),
                )
            }
            "GetJobErrors" => {
                ::std::option::Option::Some(
                    ::connectrpc::dispatcher::codegen::MethodDescriptor::unary(false)
                        .with_spec(JOBS_GET_JOB_ERRORS_SPEC),
                )
            }
            "GetJobRunDetails" => {
                ::std::option::Option::Some(
                    ::connectrpc::dispatcher::codegen::MethodDescriptor::unary(false)
                        .with_spec(JOBS_GET_JOB_RUN_DETAILS_SPEC),
                )
            }
            "GetActiveQueues" => {
                ::std::option::Option::Some(
                    ::connectrpc::dispatcher::codegen::MethodDescriptor::unary(false)
                        .with_spec(JOBS_GET_ACTIVE_QUEUES_SPEC),
                )
            }
            _ => ::std::option::Option::None,
        }
    }
    fn call_unary(
        &self,
        path: &str,
        ctx: ::connectrpc::RequestContext,
        request: ::connectrpc::Payload,
        format: ::connectrpc::CodecFormat,
    ) -> ::connectrpc::dispatcher::codegen::UnaryResult {
        let ::std::option::Option::Some(method) = path.strip_prefix("api.Jobs/") else {
            return ::connectrpc::dispatcher::codegen::unimplemented_unary(path);
        };
        let _ = (&ctx, &request, &format);
        match method {
            "GetJobStatus" => {
                let svc = ::std::sync::Arc::clone(&self.inner);
                ::std::boxed::Box::pin(async move {
                    let body = ::connectrpc::dispatcher::codegen::request_proto_bytes::<
                        crate::models::api::JobStatusRequest,
                    >(request.encoded()?, format)?;
                    let req: crate::models::api::__buffa::view::JobStatusRequestView<
                        '_,
                    > = ::connectrpc::dispatcher::codegen::decode_borrowed_request_view(
                        &body,
                        ctx.decode_options(),
                    )?;
                    let req = ::connectrpc::ServiceRequest::<
                        crate::models::api::JobStatusRequest,
                    >::from_parts(&req, &body);
                    svc.get_job_status(ctx, req)
                        .await?
                        .encode::<crate::models::api::JobStatusResponse>(format)
                })
            }
            "GetJobStatusUsingExternalJobUri" => {
                let svc = ::std::sync::Arc::clone(&self.inner);
                ::std::boxed::Box::pin(async move {
                    let body = ::connectrpc::dispatcher::codegen::request_proto_bytes::<
                        crate::models::api::JobStatusUsingExternalJobUriRequest,
                    >(request.encoded()?, format)?;
                    let req: crate::models::api::__buffa::view::JobStatusUsingExternalJobUriRequestView<
                        '_,
                    > = ::connectrpc::dispatcher::codegen::decode_borrowed_request_view(
                        &body,
                        ctx.decode_options(),
                    )?;
                    let req = ::connectrpc::ServiceRequest::<
                        crate::models::api::JobStatusUsingExternalJobUriRequest,
                    >::from_parts(&req, &body);
                    svc.get_job_status_using_external_job_uri(ctx, req)
                        .await?
                        .encode::<crate::models::api::JobStatusResponse>(format)
                })
            }
            "GetJobDetails" => {
                let svc = ::std::sync::Arc::clone(&self.inner);
                ::std::boxed::Box::pin(async move {
                    let body = ::connectrpc::dispatcher::codegen::request_proto_bytes::<
                        crate::models::api::JobDetailsRequest,
                    >(request.encoded()?, format)?;
                    let req: crate::models::api::__buffa::view::JobDetailsRequestView<
                        '_,
                    > = ::connectrpc::dispatcher::codegen::decode_borrowed_request_view(
                        &body,
                        ctx.decode_options(),
                    )?;
                    let req = ::connectrpc::ServiceRequest::<
                        crate::models::api::JobDetailsRequest,
                    >::from_parts(&req, &body);
                    svc.get_job_details(ctx, req)
                        .await?
                        .encode::<crate::models::api::JobDetailsResponse>(format)
                })
            }
            "GetJobErrors" => {
                let svc = ::std::sync::Arc::clone(&self.inner);
                ::std::boxed::Box::pin(async move {
                    let body = ::connectrpc::dispatcher::codegen::request_proto_bytes::<
                        crate::models::api::JobErrorsRequest,
                    >(request.encoded()?, format)?;
                    let req: crate::models::api::__buffa::view::JobErrorsRequestView<
                        '_,
                    > = ::connectrpc::dispatcher::codegen::decode_borrowed_request_view(
                        &body,
                        ctx.decode_options(),
                    )?;
                    let req = ::connectrpc::ServiceRequest::<
                        crate::models::api::JobErrorsRequest,
                    >::from_parts(&req, &body);
                    svc.get_job_errors(ctx, req)
                        .await?
                        .encode::<crate::models::api::JobErrorsResponse>(format)
                })
            }
            "GetJobRunDetails" => {
                let svc = ::std::sync::Arc::clone(&self.inner);
                ::std::boxed::Box::pin(async move {
                    let body = ::connectrpc::dispatcher::codegen::request_proto_bytes::<
                        crate::models::api::JobRunDetailsRequest,
                    >(request.encoded()?, format)?;
                    let req: crate::models::api::__buffa::view::JobRunDetailsRequestView<
                        '_,
                    > = ::connectrpc::dispatcher::codegen::decode_borrowed_request_view(
                        &body,
                        ctx.decode_options(),
                    )?;
                    let req = ::connectrpc::ServiceRequest::<
                        crate::models::api::JobRunDetailsRequest,
                    >::from_parts(&req, &body);
                    svc.get_job_run_details(ctx, req)
                        .await?
                        .encode::<crate::models::api::JobRunDetailsResponse>(format)
                })
            }
            "GetActiveQueues" => {
                let svc = ::std::sync::Arc::clone(&self.inner);
                ::std::boxed::Box::pin(async move {
                    let body = ::connectrpc::dispatcher::codegen::request_proto_bytes::<
                        crate::models::api::GetActiveQueuesRequest,
                    >(request.encoded()?, format)?;
                    let req: crate::models::api::__buffa::view::GetActiveQueuesRequestView<
                        '_,
                    > = ::connectrpc::dispatcher::codegen::decode_borrowed_request_view(
                        &body,
                        ctx.decode_options(),
                    )?;
                    let req = ::connectrpc::ServiceRequest::<
                        crate::models::api::GetActiveQueuesRequest,
                    >::from_parts(&req, &body);
                    svc.get_active_queues(ctx, req)
                        .await?
                        .encode::<crate::models::api::GetActiveQueuesResponse>(format)
                })
            }
            _ => ::connectrpc::dispatcher::codegen::unimplemented_unary(path),
        }
    }
    fn call_server_streaming(
        &self,
        path: &str,
        ctx: ::connectrpc::RequestContext,
        request: ::buffa::bytes::Bytes,
        format: ::connectrpc::CodecFormat,
    ) -> ::connectrpc::dispatcher::codegen::StreamingResult {
        let ::std::option::Option::Some(method) = path.strip_prefix("api.Jobs/") else {
            return ::connectrpc::dispatcher::codegen::unimplemented_streaming(path);
        };
        let _ = (&ctx, &request, &format);
        match method {
            _ => ::connectrpc::dispatcher::codegen::unimplemented_streaming(path),
        }
    }
    fn call_client_streaming(
        &self,
        path: &str,
        ctx: ::connectrpc::RequestContext,
        requests: ::connectrpc::dispatcher::codegen::RequestStream,
        format: ::connectrpc::CodecFormat,
    ) -> ::connectrpc::dispatcher::codegen::UnaryResult {
        let ::std::option::Option::Some(method) = path.strip_prefix("api.Jobs/") else {
            return ::connectrpc::dispatcher::codegen::unimplemented_unary(path);
        };
        let _ = (&ctx, &requests, &format);
        match method {
            _ => ::connectrpc::dispatcher::codegen::unimplemented_unary(path),
        }
    }
    fn call_bidi_streaming(
        &self,
        path: &str,
        ctx: ::connectrpc::RequestContext,
        requests: ::connectrpc::dispatcher::codegen::RequestStream,
        format: ::connectrpc::CodecFormat,
    ) -> ::connectrpc::dispatcher::codegen::StreamingResult {
        let ::std::option::Option::Some(method) = path.strip_prefix("api.Jobs/") else {
            return ::connectrpc::dispatcher::codegen::unimplemented_streaming(path);
        };
        let _ = (&ctx, &requests, &format);
        match method {
            _ => ::connectrpc::dispatcher::codegen::unimplemented_streaming(path),
        }
    }
}
/// Client for this service.
///
/// Generic over `T: ClientTransport` whose response body error type
/// converts into `Box<dyn std::error::Error + Send + Sync>` (both built-in
/// transports qualify; a function generic over this client must repeat that
/// bound as `<T::ResponseBody as connectrpc::http_body::Body>::Error:
/// Into<Box<dyn std::error::Error + Send + Sync>>`). For
/// **gRPC** (HTTP/2), use `Http2Connection` — it has honest `poll_ready`
/// and composes with `tower::balance` for multi-connection load balancing.
/// For **Connect over HTTP/1.1** (or unknown protocol), use `HttpClient`.
///
/// # Example (gRPC / HTTP/2)
///
/// ```rust,ignore
/// use connectrpc::client::{Http2Connection, ClientConfig};
/// use connectrpc::Protocol;
///
/// let uri: http::Uri = "http://localhost:8080".parse()?;
/// let conn = Http2Connection::connect_plaintext(uri.clone()).await?.shared(1024);
/// let config = ClientConfig::new(uri).with_protocol(Protocol::Grpc);
///
/// let client = JobsClient::new(conn, config);
/// let response = client.get_job_status(request).await?;
/// ```
///
/// # Example (Connect / HTTP/1.1 or ALPN)
///
/// ```rust,ignore
/// use connectrpc::client::{HttpClient, ClientConfig};
///
/// let http = HttpClient::plaintext();  // cleartext http:// only
/// let config = ClientConfig::new("http://localhost:8080".parse()?);
///
/// let client = JobsClient::new(http, config);
/// let response = client.get_job_status(request).await?;
/// ```
///
/// # Working with the response
///
/// Unary calls return [`UnaryResponse<OwnedView<FooView>>`](::connectrpc::client::UnaryResponse).
/// [`view()`](::connectrpc::client::UnaryResponse::view) borrows the response
/// message, so field access is zero-copy:
///
/// ```rust,ignore
/// let resp = client.get_job_status(request).await?;
/// let name: &str = resp.view().name;  // borrow into the response buffer
/// ```
///
/// If you need the owned struct (e.g. to store or pass by value), use
/// [`into_owned()`](::connectrpc::client::UnaryResponse::into_owned):
///
/// ```rust,ignore
/// let owned = client.get_job_status(request).await?.into_owned();
/// ```
///
/// [`into_view()`](::connectrpc::client::UnaryResponse::into_view) keeps the
/// zero-copy decoded body (an `OwnedView`) without copying; field access on it
/// goes through `.reborrow()`. Streaming responses yield one
/// [`StreamMessage`](::connectrpc::StreamMessage) per received message from
/// `.message().await` — read fields zero-copy through the generated accessor
/// methods (`msg.name()`) or `.view()`, or convert with `.to_owned_message()`.
#[derive(Clone)]
pub struct JobsClient<T> {
    transport: T,
    config: ::connectrpc::client::ClientConfig,
}
impl<T> JobsClient<T>
where
    T: ::connectrpc::client::ClientTransport,
    <T::ResponseBody as ::connectrpc::http_body::Body>::Error: ::std::convert::Into<
        ::std::boxed::Box<
            dyn ::std::error::Error + ::std::marker::Send + ::std::marker::Sync,
        >,
    >,
{
    /// Create a new client with the given transport and configuration.
    pub fn new(transport: T, config: ::connectrpc::client::ClientConfig) -> Self {
        Self { transport, config }
    }
    /// Get the client configuration.
    pub fn config(&self) -> &::connectrpc::client::ClientConfig {
        &self.config
    }
    /// Get a mutable reference to the client configuration.
    pub fn config_mut(&mut self) -> &mut ::connectrpc::client::ClientConfig {
        &mut self.config
    }
    /// Call the GetJobStatus RPC. Sends a request to /api.Jobs/GetJobStatus.
    pub async fn get_job_status(
        &self,
        request: crate::models::api::JobStatusRequest,
    ) -> ::std::result::Result<
        ::connectrpc::client::UnaryResponse<
            ::buffa::view::OwnedView<
                crate::models::api::__buffa::view::JobStatusResponseView<'static>,
            >,
        >,
        ::connectrpc::ConnectError,
    > {
        self.get_job_status_with_options(
                request,
                ::connectrpc::client::CallOptions::default(),
            )
            .await
    }
    /// Call the GetJobStatus RPC with explicit per-call options. Options override [`ClientConfig`](::connectrpc::client::ClientConfig) defaults.
    pub async fn get_job_status_with_options(
        &self,
        request: crate::models::api::JobStatusRequest,
        options: ::connectrpc::client::CallOptions,
    ) -> ::std::result::Result<
        ::connectrpc::client::UnaryResponse<
            ::buffa::view::OwnedView<
                crate::models::api::__buffa::view::JobStatusResponseView<'static>,
            >,
        >,
        ::connectrpc::ConnectError,
    > {
        ::connectrpc::client::call_unary(
                &self.transport,
                &self.config,
                JOBS_GET_JOB_STATUS_SPEC.with_origin(::connectrpc::SpecOrigin::Client),
                request,
                options,
            )
            .await
    }
    /// Call the GetJobStatusUsingExternalJobUri RPC. Sends a request to /api.Jobs/GetJobStatusUsingExternalJobUri.
    pub async fn get_job_status_using_external_job_uri(
        &self,
        request: crate::models::api::JobStatusUsingExternalJobUriRequest,
    ) -> ::std::result::Result<
        ::connectrpc::client::UnaryResponse<
            ::buffa::view::OwnedView<
                crate::models::api::__buffa::view::JobStatusResponseView<'static>,
            >,
        >,
        ::connectrpc::ConnectError,
    > {
        self.get_job_status_using_external_job_uri_with_options(
                request,
                ::connectrpc::client::CallOptions::default(),
            )
            .await
    }
    /// Call the GetJobStatusUsingExternalJobUri RPC with explicit per-call options. Options override [`ClientConfig`](::connectrpc::client::ClientConfig) defaults.
    pub async fn get_job_status_using_external_job_uri_with_options(
        &self,
        request: crate::models::api::JobStatusUsingExternalJobUriRequest,
        options: ::connectrpc::client::CallOptions,
    ) -> ::std::result::Result<
        ::connectrpc::client::UnaryResponse<
            ::buffa::view::OwnedView<
                crate::models::api::__buffa::view::JobStatusResponseView<'static>,
            >,
        >,
        ::connectrpc::ConnectError,
    > {
        ::connectrpc::client::call_unary(
                &self.transport,
                &self.config,
                JOBS_GET_JOB_STATUS_USING_EXTERNAL_JOB_URI_SPEC
                    .with_origin(::connectrpc::SpecOrigin::Client),
                request,
                options,
            )
            .await
    }
    /// Call the GetJobDetails RPC. Sends a request to /api.Jobs/GetJobDetails.
    pub async fn get_job_details(
        &self,
        request: crate::models::api::JobDetailsRequest,
    ) -> ::std::result::Result<
        ::connectrpc::client::UnaryResponse<
            ::buffa::view::OwnedView<
                crate::models::api::__buffa::view::JobDetailsResponseView<'static>,
            >,
        >,
        ::connectrpc::ConnectError,
    > {
        self.get_job_details_with_options(
                request,
                ::connectrpc::client::CallOptions::default(),
            )
            .await
    }
    /// Call the GetJobDetails RPC with explicit per-call options. Options override [`ClientConfig`](::connectrpc::client::ClientConfig) defaults.
    pub async fn get_job_details_with_options(
        &self,
        request: crate::models::api::JobDetailsRequest,
        options: ::connectrpc::client::CallOptions,
    ) -> ::std::result::Result<
        ::connectrpc::client::UnaryResponse<
            ::buffa::view::OwnedView<
                crate::models::api::__buffa::view::JobDetailsResponseView<'static>,
            >,
        >,
        ::connectrpc::ConnectError,
    > {
        ::connectrpc::client::call_unary(
                &self.transport,
                &self.config,
                JOBS_GET_JOB_DETAILS_SPEC.with_origin(::connectrpc::SpecOrigin::Client),
                request,
                options,
            )
            .await
    }
    /// Call the GetJobErrors RPC. Sends a request to /api.Jobs/GetJobErrors.
    pub async fn get_job_errors(
        &self,
        request: crate::models::api::JobErrorsRequest,
    ) -> ::std::result::Result<
        ::connectrpc::client::UnaryResponse<
            ::buffa::view::OwnedView<
                crate::models::api::__buffa::view::JobErrorsResponseView<'static>,
            >,
        >,
        ::connectrpc::ConnectError,
    > {
        self.get_job_errors_with_options(
                request,
                ::connectrpc::client::CallOptions::default(),
            )
            .await
    }
    /// Call the GetJobErrors RPC with explicit per-call options. Options override [`ClientConfig`](::connectrpc::client::ClientConfig) defaults.
    pub async fn get_job_errors_with_options(
        &self,
        request: crate::models::api::JobErrorsRequest,
        options: ::connectrpc::client::CallOptions,
    ) -> ::std::result::Result<
        ::connectrpc::client::UnaryResponse<
            ::buffa::view::OwnedView<
                crate::models::api::__buffa::view::JobErrorsResponseView<'static>,
            >,
        >,
        ::connectrpc::ConnectError,
    > {
        ::connectrpc::client::call_unary(
                &self.transport,
                &self.config,
                JOBS_GET_JOB_ERRORS_SPEC.with_origin(::connectrpc::SpecOrigin::Client),
                request,
                options,
            )
            .await
    }
    /// Call the GetJobRunDetails RPC. Sends a request to /api.Jobs/GetJobRunDetails.
    pub async fn get_job_run_details(
        &self,
        request: crate::models::api::JobRunDetailsRequest,
    ) -> ::std::result::Result<
        ::connectrpc::client::UnaryResponse<
            ::buffa::view::OwnedView<
                crate::models::api::__buffa::view::JobRunDetailsResponseView<'static>,
            >,
        >,
        ::connectrpc::ConnectError,
    > {
        self.get_job_run_details_with_options(
                request,
                ::connectrpc::client::CallOptions::default(),
            )
            .await
    }
    /// Call the GetJobRunDetails RPC with explicit per-call options. Options override [`ClientConfig`](::connectrpc::client::ClientConfig) defaults.
    pub async fn get_job_run_details_with_options(
        &self,
        request: crate::models::api::JobRunDetailsRequest,
        options: ::connectrpc::client::CallOptions,
    ) -> ::std::result::Result<
        ::connectrpc::client::UnaryResponse<
            ::buffa::view::OwnedView<
                crate::models::api::__buffa::view::JobRunDetailsResponseView<'static>,
            >,
        >,
        ::connectrpc::ConnectError,
    > {
        ::connectrpc::client::call_unary(
                &self.transport,
                &self.config,
                JOBS_GET_JOB_RUN_DETAILS_SPEC
                    .with_origin(::connectrpc::SpecOrigin::Client),
                request,
                options,
            )
            .await
    }
    /// Call the GetActiveQueues RPC. Sends a request to /api.Jobs/GetActiveQueues.
    pub async fn get_active_queues(
        &self,
        request: crate::models::api::GetActiveQueuesRequest,
    ) -> ::std::result::Result<
        ::connectrpc::client::UnaryResponse<
            ::buffa::view::OwnedView<
                crate::models::api::__buffa::view::GetActiveQueuesResponseView<'static>,
            >,
        >,
        ::connectrpc::ConnectError,
    > {
        self.get_active_queues_with_options(
                request,
                ::connectrpc::client::CallOptions::default(),
            )
            .await
    }
    /// Call the GetActiveQueues RPC with explicit per-call options. Options override [`ClientConfig`](::connectrpc::client::ClientConfig) defaults.
    pub async fn get_active_queues_with_options(
        &self,
        request: crate::models::api::GetActiveQueuesRequest,
        options: ::connectrpc::client::CallOptions,
    ) -> ::std::result::Result<
        ::connectrpc::client::UnaryResponse<
            ::buffa::view::OwnedView<
                crate::models::api::__buffa::view::GetActiveQueuesResponseView<'static>,
            >,
        >,
        ::connectrpc::ConnectError,
    > {
        ::connectrpc::client::call_unary(
                &self.transport,
                &self.config,
                JOBS_GET_ACTIVE_QUEUES_SPEC
                    .with_origin(::connectrpc::SpecOrigin::Client),
                request,
                options,
            )
            .await
    }
}
