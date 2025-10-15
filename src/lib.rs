#![deny(clippy::unwrap_used)]
#![warn(clippy::impl_trait_in_params)]

use axum_core::response::{IntoResponse, Response};
use bb8_postgres::{
    PostgresConnectionManager,
    bb8::{PooledConnection, RunError},
    tokio_postgres::{self, NoTls, Transaction},
};
use http::StatusCode;
use thiserror::Error;

mod extension;
pub mod layer;
pub mod tx;

#[derive(Debug, Error)]
pub enum Error {
    #[error(transparent)]
    Pool(#[from] RunError<tokio_postgres::Error>),
    #[error(transparent)]
    Db(#[from] tokio_postgres::Error),
    #[error("required extension not registered")]
    MissingExtension,
    #[error("Tx extractor used multiple times in the same handler/middleware")]
    OverlappingExtractors,
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        (StatusCode::INTERNAL_SERVER_ERROR, self.to_string()).into_response()
    }
}

type Pool = bb8_postgres::bb8::Pool<PostgresConnectionManager<NoTls>>;

struct OwnedTx {
    // NOTE: must be declared in this order so that trans's destructor runs first
    tx: Transaction<'static>,
    // Use a Box so that Connection's address is stable
    _conn: Box<PooledConnection<'static, PostgresConnectionManager<NoTls>>>,
}

impl OwnedTx {
    // SAFETY: As a result of the transmute, the transaction must still be dropped when the caller is dropped.
    async fn new(
        conn: PooledConnection<'static, PostgresConnectionManager<NoTls>>,
        read_only: bool,
    ) -> Result<OwnedTx, tokio_postgres::Error> {
        let mut conn = Box::new(conn);
        let tx = conn
            .build_transaction()
            .read_only(read_only)
            .start()
            .await?;
        let tx = unsafe {
            std::mem::transmute::<tokio_postgres::Transaction<'_>, tokio_postgres::Transaction<'_>>(
                tx,
            )
        };
        Ok(OwnedTx { tx, _conn: conn })
    }
}
