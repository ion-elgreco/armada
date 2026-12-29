// @generated — do not edit by hand.
//! Errors of the generated clients.

/// The result of a client call.
pub type Result<T, E = Error> = ::core::result::Result<T, E>;
/// The error of a client call.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// The server answered with an error status, or the call got no answer.
    Rpc(::connectrpc::ConnectError),
    /// The transport could not be built.
    Transport(::olai_http::Error),
    /// The base URL is not a URL.
    Url(::url::ParseError),
}

impl Error {
    /// The code of an error answer.
    pub fn code(&self) -> Option<::connectrpc::ErrorCode> {
        match self {
            Error::Rpc(e) => Some(e.code),
            #[allow(unreachable_patterns)]
            _ => None,
        }
    }

    /// Whether the server answered `not_found`.
    pub fn is_not_found(&self) -> bool {
        self.code() == Some(::connectrpc::ErrorCode::NotFound)
    }
}

impl ::std::fmt::Display for Error {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match self {
            Error::Rpc(e) => ::std::fmt::Display::fmt(e, f),
            Error::Transport(e) => write!(f, "request failed: {e}"),
            Error::Url(e) => write!(f, "invalid URL: {e}"),
        }
    }
}

impl ::std::error::Error for Error {
    fn source(&self) -> Option<&(dyn ::std::error::Error + 'static)> {
        match self {
            Error::Rpc(e) => Some(e),
            Error::Transport(e) => Some(e),
            Error::Url(e) => Some(e),
        }
    }
}

impl ::core::convert::From<::connectrpc::ConnectError> for Error {
    fn from(e: ::connectrpc::ConnectError) -> Self {
        Error::Rpc(e)
    }
}

impl ::core::convert::From<::olai_http::Error> for Error {
    fn from(e: ::olai_http::Error) -> Self {
        Error::Transport(e)
    }
}

impl ::core::convert::From<::url::ParseError> for Error {
    fn from(e: ::url::ParseError) -> Self {
        Error::Url(e)
    }
}

/// The error of a call of a Connect client.
pub fn from_connect_error(e: ::connectrpc::ConnectError) -> Error {
    Error::Rpc(e)
}
