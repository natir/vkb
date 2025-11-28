//! Command Line Interface of vkb

/* std use */

/* crate use */
pub mod aggregate;
pub mod convert;
pub mod csv2unified;
pub mod init;

#[cfg(feature = "rest_api")]
pub mod beacon;

/* project use */
use crate::error;

#[derive(clap::Parser, std::fmt::Debug)]
#[clap(
    name = "vkb",
    bin_name = "vkb",
    version = "0.1.0",
    author = "Pierre Marijon <pierre@marijon.fr>"
)]
pub struct Arguments {
    // Specific parameter
    /// Warehouse path
    #[clap(short = 'w', long = "warehouse")]
    warehouse_path: std::path::PathBuf,

    /// SubCommand command
    #[clap(subcommand)]
    subcommand: SubCommand,

    // Generic parameter
    /// Number of threads use if not set try to use maximum
    #[clap(short = 't', long = "thread")]
    threads: Option<usize>,

    /// Silence all output
    #[clap(short = 'q', long = "quiet")]
    quiet: bool,

    /// Verbose mode (-v, -vv, -vvv, etc)
    #[clap(short = 'v', long = "verbosity", action = clap::ArgAction::Count)]
    verbosity: u8,

    /// Timestamp (sec, ms, ns, none)
    #[clap(short = 'T', long = "timestamp")]
    ts: Option<stderrlog::Timestamp>,
}

impl Arguments {
    /// Warehouse path
    pub fn warehouse(&self) -> &std::path::PathBuf {
        &self.warehouse_path
    }

    /// Subcommand
    pub fn subcommand(&self) -> &SubCommand {
        &self.subcommand
    }

    /// Get number of threads
    pub fn threads(&self) -> error::Result<usize> {
        Ok(self
            .threads
            .unwrap_or(std::thread::available_parallelism()?.get()))
    }

    /// Get verbosity level
    pub fn verbosity(&self) -> usize {
        self.verbosity as usize
    }

    /// Get quiet
    pub fn quiet(&self) -> bool {
        self.quiet
    }

    /// Get timestamp granularity
    pub fn timestamp(&self) -> stderrlog::Timestamp {
        self.ts.unwrap_or(stderrlog::Timestamp::Off)
    }
}

#[derive(clap::Subcommand, std::fmt::Debug, std::clone::Clone)]
pub enum SubCommand {
    /// Intialize a vkb warehouse
    Init(init::Init),

    /// Insert classic bioinformatic information in exploded catalog
    Convert(convert::Convert),

    /// Generate a unified table from exploded catalog
    Aggregate(aggregate::Aggregate),

    /// Use a csv to populate unified table
    Csv2unified(csv2unified::Csv2unified),

    #[cfg(feature = "rest_api")]
    /// Start a beacon REST server on unified catalog
    Beacon(beacon::Beacon),
}
