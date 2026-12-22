//! The error of a client built on this one, its failures read as `$kind`.

/// Defines `Error` and `Result` in the calling crate; it needs `thiserror` and `groove_types`.
#[macro_export]
macro_rules! remote_error {
    ($kind:expr) => {
        #[derive(Debug, ::thiserror::Error)]
        pub enum Error {
            #[error("{0}")]
            Http(#[from] $crate::Error),
            #[error("{host} refused the query: {message}")]
            Refused { host: String, message: String },
            #[error("{0}")]
            Invalid(String),
        }

        impl From<Error> for ::groove_types::Error {
            fn from(e: Error) -> Self {
                let kind = match e {
                    Error::Http(_) | Error::Refused { .. } => $kind,
                    Error::Invalid(_) => ::groove_types::ErrorKind::Invalid,
                };
                ::groove_types::Error::new(kind, e.to_string())
            }
        }

        pub type Result<T> = std::result::Result<T, Error>;
    };
}
