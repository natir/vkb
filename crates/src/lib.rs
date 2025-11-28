//! Variant Knowledge Base

/* std use */

/* crate use */

/* module declaration */
pub mod catalog;
pub mod config;
pub mod error;
pub mod iceberg;
pub mod parser;
pub mod variant_id;

#[cfg(feature = "bin")]
pub mod cli;

#[cfg(feature = "request")]
pub mod request;

#[cfg(feature = "rest_api")]
pub mod rest_api;

/* project use */

#[cfg(test)]
mod tests {
    /* std use */

    /* crate use */

    /* project use */
}
