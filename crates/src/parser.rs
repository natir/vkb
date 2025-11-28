//! File parsing related tools

/* std use */
use std::io::Read as _;

/* crate use */
use ::parquet::arrow as parquet_arrow;

use itertools::Itertools as _;

/* module declaration */
pub mod csv;
pub mod fasta;
pub mod parquet;

/* project use */
use crate::catalog;
use crate::error;

/* public reexport */

pub enum Format {
    Brotli, // Not support
    Bzip2,
    Deflate, // Not support
    Gzip,
    Lz4,  // Not support
    Lzma, // Alias to Xz
    Xz,
    Zlib,
    Zstd,
    Deflate64, // Not Support
    Parquet,
    No,
}

impl Format {
    pub fn from_bytes(bytes: &[u8]) -> Format {
        match bytes {
            [0x42, 0x5a, 0x68, ..] => Format::Bzip2,
            [0x1f, 0x8b, ..] => Format::Gzip,
            [0x04, 0x22, 0x4b, 0x18, ..] => Format::Lz4,
            [0xfd, 0x37, 0x7a, 0x58, 0x5a, ..] => Format::Xz,
            [0x78, 0x01, ..] => Format::Zlib,
            [0x78, 0x5e, ..] => Format::Zlib,
            [0x78, 0x9c, ..] => Format::Zlib,
            [0x78, 0xdb, ..] => Format::Zlib,
            [0x78, 0x20, ..] => Format::Zlib,
            [0x78, 0x7d, ..] => Format::Zlib,
            [0x78, 0xbb, ..] => Format::Zlib,
            [0x78, 0xf9, ..] => Format::Zlib,
            [0x28, 0xb5, 0x2f, 0xfd, ..] => Format::Zstd,
            [0x50, 0x41, 0x52, 0x31, ..] => Format::Parquet,
            _ => Format::No,
        }
    }
}
pub async fn path2reader<P>(
    input_path: P,
) -> error::Result<(
    Box<dyn tokio::io::AsyncBufRead + std::marker::Unpin + std::marker::Send>,
    Format,
)>
where
    P: std::convert::AsRef<std::path::Path>,
{
    match path2format(&input_path)? {
        Format::Brotli => panic!("Brotli isn't support"),
        Format::Bzip2 => Ok((
            Box::new(tokio::io::BufReader::new(
                async_compression::tokio::bufread::BzDecoder::new(tokio::io::BufReader::new(
                    tokio::fs::File::open(input_path).await?,
                )),
            )),
            Format::Bzip2,
        )),
        Format::Deflate => panic!("Deflate isn't support"),
        Format::Gzip => Ok((
            Box::new(tokio::io::BufReader::new(
                async_compression::tokio::bufread::GzipDecoder::new(tokio::io::BufReader::new(
                    tokio::fs::File::open(input_path).await?,
                )),
            )),
            Format::Gzip,
        )),
        Format::Lz4 => panic!("Lz4 isn't support"),
        Format::Lzma | Format::Xz => Ok((
            Box::new(tokio::io::BufReader::new(
                async_compression::tokio::bufread::XzDecoder::new(tokio::io::BufReader::new(
                    tokio::fs::File::open(input_path).await?,
                )),
            )),
            Format::Xz,
        )),
        Format::Zlib => Ok((
            Box::new(tokio::io::BufReader::new(
                async_compression::tokio::bufread::ZlibDecoder::new(tokio::io::BufReader::new(
                    tokio::fs::File::open(input_path).await?,
                )),
            )),
            Format::Zlib,
        )),
        Format::Zstd => Ok((
            Box::new(tokio::io::BufReader::new(
                async_compression::tokio::bufread::ZstdDecoder::new(tokio::io::BufReader::new(
                    tokio::fs::File::open(input_path).await?,
                )),
            )),
            Format::Zstd,
        )),
        Format::Deflate64 => panic!("Deflate64 isn't support"),
        Format::Parquet => Ok((
            Box::new(tokio::io::BufReader::new(tokio::io::BufReader::new(
                tokio::fs::File::open(input_path).await?,
            ))),
            Format::Parquet,
        )),
        Format::No => Ok((
            Box::new(tokio::io::BufReader::new(tokio::io::BufReader::new(
                tokio::fs::File::open(input_path).await?,
            ))),
            Format::No,
        )),
    }
}

pub async fn path2recordbatchstream<P>(
    input_path: P,
    tables: Vec<catalog::Table>,
    ignore_columns: rustc_hash::FxHashSet<String>,
    header_option: Option<bool>,
    delimiter_option: Option<u8>,
) -> error::Result<
    Box<
        dyn futures::Stream<Item = Result<arrow_array::RecordBatch, arrow_schema::ArrowError>>
            + std::marker::Unpin
            + std::marker::Send
            + 'static,
    >,
>
where
    P: std::convert::AsRef<std::path::Path>,
{
    let header = header_option.unwrap_or(true);
    let delimiter = delimiter_option.unwrap_or(b',');

    let columns: Vec<_> = tables
        .iter()
        .flat_map(catalog::Table::to_name_slice)
        .unique()
        .filter(|name| {
            let proxy = name.to_string();
            !ignore_columns.contains(&proxy)
        })
        .map(|name| csv::columns()[name].clone())
        .collect();

    let schema = std::sync::Arc::new(arrow_schema::Schema::new(columns));

    match path2reader(&input_path).await? {
        (
            reader,
            Format::Bzip2 | Format::Gzip | Format::Lzma | Format::Zlib | Format::Zstd | Format::No,
        ) => csv::reader2record_batch(reader, schema, header, delimiter),
        (_, Format::Parquet) => {
            let reader = tokio::fs::File::open(input_path).await?;
            let reader_stream = parquet_arrow::ParquetRecordBatchStreamBuilder::new_with_options(
                reader,
                parquet_arrow::arrow_reader::ArrowReaderOptions::new().with_schema(schema),
            )
            .await?
            .build()?;

            parquet::path2record_batch(reader_stream)
        }

        (_, _) => panic!("Compression format not support"),
    }
}

fn path2format<P>(input_path: P) -> error::Result<Format>
where
    P: std::convert::AsRef<std::path::Path>,
{
    let mut buffer = [0u8; 5];

    let mut reader = std::fs::File::open(input_path)?;
    reader.read_exact(&mut buffer)?;

    Ok(Format::from_bytes(&buffer))
}

#[cfg(test)]
mod tests {
    /* std use */

    /* crate use */

    /* project use */
}
