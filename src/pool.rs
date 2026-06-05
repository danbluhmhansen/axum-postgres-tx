//! Pool type re-exports.
//!
//! This module re-exports the appropriate pool type based on the enabled feature.

#[cfg(feature = "bb8")]
pub use bb8_postgres::bb8::Pool;

#[cfg(feature = "deadpool")]
pub use deadpool_postgres::Pool;
