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

/// Engine-agnostic parquet read configuration for a Delta scan.
// Future fields (e.g. per-file decryption) attach here.
#[derive(Clone, Debug, Default)]
pub struct ReaderProperties {}

#[cfg(feature = "datafusion")]
impl ReaderProperties {
    /// Build DataFusion's `TableParquetOptions` for a `ParquetSource`, inheriting
    /// the session's parquet execution settings.
    pub fn to_table_parquet_options(
        &self,
        session: &dyn datafusion::catalog::Session,
    ) -> datafusion::config::TableParquetOptions {
        let mut options = datafusion::config::TableParquetOptions {
            global: session.config().options().execution.parquet.clone(),
            ..Default::default()
        };
        // The query server registers this factory in its RuntimeEnv. DataFusion's
        // Delta scan does not read a session-level factory id on its own.
        #[cfg(feature = "parquet_encryption")]
        {
            options.crypto.factory_id = Some(PARQUET_ENCRYPTION_FACTORY_ID.to_string());
        }
        options
    }
}
