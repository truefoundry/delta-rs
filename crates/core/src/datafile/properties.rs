//! Engine-agnostic Delta read configuration.
//!
//! [`ReaderProperties`] centralizes construction of DataFusion's
//! [`TableParquetOptions`](datafusion::config::TableParquetOptions) for Delta
//! scans, so read/parquet-IO config (future: per-file decryption) lives in one
//! place. Read-side counterpart to `WriterProperties`.

/// Identifier of the parquet encryption factory registered by the query server
/// (`column_encryption::FACTORY_ID` in deltafusion-query-server).
#[cfg(feature = "parquet_encryption")]
const PARQUET_ENCRYPTION_FACTORY_ID: &str = "tfy-column-dek";

/// Whether the query server's column-decryption toggle is on.
///
/// Mirrors `TRACE_ENCRYPTION_ENABLED` in deltafusion-query-server, whose clap
/// bool parser accepts only the exact values `true` and `false`.
#[cfg(feature = "parquet_encryption")]
fn column_decryption_enabled() -> bool {
    std::env::var("TRACE_ENCRYPTION_ENABLED").as_deref() == Ok("true")
}

/// Engine-agnostic parquet read configuration for a Delta scan.
// Future fields (e.g. per-file decryption) attach here.
#[derive(Clone, Debug, Default)]
pub struct ReaderProperties {}

#[cfg(feature = "datafusion")]
impl ReaderProperties {
    /// Build DataFusion's `TableParquetOptions` for a `ParquetSource`, inheriting
    /// the session's parquet execution settings.
    ///
    /// INT96 timestamps are read as microseconds, the precision of Delta timestamps,
    /// unless the session sets `coerce_int96`.
    pub fn to_table_parquet_options(
        &self,
        session: &dyn datafusion::catalog::Session,
    ) -> datafusion::config::TableParquetOptions {
        let mut global = session.config().options().execution.parquet.clone();
        global.coerce_int96.get_or_insert_with(|| "us".to_string());
        let mut options = datafusion::config::TableParquetOptions {
            global,
            ..Default::default()
        };
        // The query server registers this factory in its RuntimeEnv only when
        // `TRACE_ENCRYPTION_ENABLED=true`. DataFusion's Delta scan does not read
        // a session-level factory id on its own, so attach it here only when the
        // toggle is on; otherwise every plaintext scan would require a factory.
        #[cfg(feature = "parquet_encryption")]
        if column_decryption_enabled() {
            options.crypto.factory_id = Some(PARQUET_ENCRYPTION_FACTORY_ID.to_string());
        }
        options
    }
}
