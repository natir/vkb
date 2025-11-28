//! Error definition of vkb

/* std use */

/* crate use */

/* project use */

/// Enum to define error
#[derive(std::fmt::Debug, thiserror::Error)]
pub enum Error {
    #[error("vkb can't found configuration file in your warehouse, are you run init subcommand ?")]
    MissingConfigFile,

    #[error("usage of VkbId required a genome reference path")]
    VkbIdNeedReference,

    #[error("Reference name {chr} isn't present in reference offset file")]
    VkbIdMissingRefName { chr: String },

    #[error(transparent)]
    Figment(#[from] figment::Error),

    #[cfg(feature = "request")]
    #[error(transparent)]
    DataFusion(#[from] datafusion::error::DataFusionError),

    #[cfg(feature = "rest_api")]
    #[error(transparent)]
    IpAddrParse(#[from] core::net::AddrParseError),

    #[error(transparent)]
    Log(#[from] log::SetLoggerError),

    #[error(transparent)]
    Iceberg(#[from] iceberg_rust::error::Error),

    #[error(transparent)]
    IcebergSql(#[from] iceberg_sql_catalog::error::Error),

    #[error(transparent)]
    Sqlx(#[from] sqlx::error::Error),

    #[error(transparent)]
    StdIo(#[from] std::io::Error),
}

/// Alias of result
pub type Result<T> = anyhow::Result<T>;
