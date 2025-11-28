//! Csv parsing

/* std use */

use std::io::BufRead as _;

/* crate use */

/* project use */
use crate::error;

pub fn reader2record_batch(
    reader: Box<dyn tokio::io::AsyncBufRead + std::marker::Unpin + std::marker::Send>,
    schema: arrow_schema::SchemaRef,
    header: bool,
    delimiter: u8,
) -> error::Result<
    Box<
        dyn futures::Stream<Item = Result<arrow_array::RecordBatch, arrow_schema::ArrowError>>
            + std::marker::Unpin
            + std::marker::Send,
    >,
> {
    let csv_decoder = arrow_csv::ReaderBuilder::new(schema)
        .with_header(header)
        .with_delimiter(delimiter)
        .build_decoder();

    Ok(Box::new(decode_stream(csv_decoder, reader)))
}

fn decode_stream<R>(
    mut decoder: arrow_csv::reader::Decoder,
    mut reader: R,
) -> impl futures::Stream<Item = Result<arrow_array::RecordBatch, arrow_schema::ArrowError>>
where
    R: tokio::io::AsyncBufRead + std::marker::Unpin,
{
    futures::stream::poll_fn(move |cx| {
        loop {
            let b = match std::task::ready!(std::pin::Pin::new(&mut reader).poll_fill_buf(cx)) {
                Ok(b) => b,
                Err(e) => return futures::task::Poll::Ready(Some(Err(e.into()))),
            };
            let decoded = match decoder.decode(b) {
                // Note: the decoder needs to be called with an empty
                // array to delimit the final record
                Ok(0) => break,
                Ok(decoded) => decoded,
                Err(e) => return futures::task::Poll::Ready(Some(Err(e))),
            };
            std::pin::Pin::new(&mut reader).consume(decoded);
        }

        futures::task::Poll::Ready(decoder.flush().transpose())
    })
}

/// Static hash map that associate a column name to an arrow schema
pub fn columns() -> &'static std::collections::HashMap<&'static str, arrow_schema::Field> {
    static COLUMNS_MAP: std::sync::OnceLock<std::collections::HashMap<&str, arrow_schema::Field>> =
        std::sync::OnceLock::new();

    COLUMNS_MAP.get_or_init(|| {
        let mut map = std::collections::HashMap::new();

        map.insert(
            "chromosome",
            arrow_schema::Field::new("chromosome", arrow_schema::DataType::Utf8, false),
        );

        map.insert(
            "start",
            arrow_schema::Field::new("start", arrow_schema::DataType::Int64, false),
        );

        map.insert(
            "end",
            arrow_schema::Field::new("end", arrow_schema::DataType::Int64, false),
        );

        map.insert(
            "reference",
            arrow_schema::Field::new("reference", arrow_schema::DataType::Utf8, false),
        );

        map.insert(
            "alternate",
            arrow_schema::Field::new("alternate", arrow_schema::DataType::Utf8, false),
        );

        map.insert(
            "second_chromosome",
            arrow_schema::Field::new("second_chromosome", arrow_schema::DataType::Utf8, true),
        );

        map.insert(
            "second_start",
            arrow_schema::Field::new("second_start", arrow_schema::DataType::Int64, true),
        );

        map.insert(
            "second_end",
            arrow_schema::Field::new("second_end", arrow_schema::DataType::Int64, true),
        );

        map.insert(
            "variant_class",
            arrow_schema::Field::new("variant_class", arrow_schema::DataType::Utf8, false),
        );

        map.insert(
            "an",
            arrow_schema::Field::new("an", arrow_schema::DataType::Int64, true),
        );

        map.insert(
            "gnomad_af",
            arrow_schema::Field::new("gnomad_af", arrow_schema::DataType::Float64, true),
        );

        map.insert(
            "gnomad_an",
            arrow_schema::Field::new("gnomad_an", arrow_schema::DataType::Int64, true),
        );

        map.insert(
            "gnomad_ac",
            arrow_schema::Field::new("gnomad_ac", arrow_schema::DataType::Int64, true),
        );

        map.insert(
            "clinvar_clnsig",
            arrow_schema::Field::new("clinvar_clnsig", arrow_schema::DataType::Utf8, true),
        );

        map.insert(
            "impact",
            arrow_schema::Field::new("impact", arrow_schema::DataType::Utf8, true),
        );

        map.insert(
            "effect",
            arrow_schema::Field::new("effect", arrow_schema::DataType::Utf8, true),
        );

        map.insert(
            "gene_id",
            arrow_schema::Field::new("gene_id", arrow_schema::DataType::Utf8, true),
        );

        map.insert(
            "transcript_id",
            arrow_schema::Field::new("transcript_id", arrow_schema::DataType::Utf8, true),
        );

        map.insert(
            "annotsv_impact",
            arrow_schema::Field::new("annotsv_impact", arrow_schema::DataType::Utf8, true),
        );

        map.insert(
            "annotsv_effect",
            arrow_schema::Field::new("annotsv_effect", arrow_schema::DataType::Utf8, true),
        );

        map.insert(
            "annotsv_gene_id",
            arrow_schema::Field::new("annotsv_gene_id", arrow_schema::DataType::Utf8, true),
        );

        map.insert(
            "annotsv_transcript_id",
            arrow_schema::Field::new("annotsv_transcript_id", arrow_schema::DataType::Utf8, true),
        );

        map.insert(
            "canonical",
            arrow_schema::Field::new("canonical", arrow_schema::DataType::Boolean, true),
        );

        map.insert(
            "sample_name",
            arrow_schema::Field::new("sample_name", arrow_schema::DataType::Utf8, true),
        );

        map.insert(
            "genotype",
            arrow_schema::Field::new("genotype", arrow_schema::DataType::Utf8, false),
        );

        map.insert(
            "inheritance",
            arrow_schema::Field::new("inheritance", arrow_schema::DataType::Utf8, false),
        );

        map.insert(
            "ac",
            arrow_schema::Field::new("ac", arrow_schema::DataType::Int64, true),
        );

        map.insert(
            "af",
            arrow_schema::Field::new("af", arrow_schema::DataType::Float64, true),
        );

        map.insert(
            "affected",
            arrow_schema::Field::new("affected", arrow_schema::DataType::Boolean, true),
        );

        map.insert(
            "preindication",
            arrow_schema::Field::new("preindication", arrow_schema::DataType::Utf8, false),
        );

        map.insert(
            "hpos",
            arrow_schema::Field::new("hpos", arrow_schema::DataType::Utf8, false),
        );

        map.insert(
            "karyotypic_sex",
            arrow_schema::Field::new("karyotypic_sex", arrow_schema::DataType::Utf8, false),
        );

        map.insert(
            "vkb_ac",
            arrow_schema::Field::new("vkb_ac", arrow_schema::DataType::Int64, false),
        );

        map
    })
}

/// Load reference offset file
pub fn load_reference_offset<P>(
    reference_offset_path: P,
) -> error::Result<std::collections::HashMap<String, u64, rustc_hash::FxBuildHasher>>
where
    P: std::convert::AsRef<std::path::Path>,
{
    let mut ref2offset = rustc_hash::FxHashMap::default();
    let input = std::fs::File::open(reference_offset_path)
        .map(|f| Box::new(f) as Box<dyn std::io::Read>)
        .map(niffler::get_reader)?
        .map(|o| std::io::BufReader::new(o.0))?;

    let mut reader = input.lines();
    while let Some(Ok(line)) = reader.next() {
        let fields: Vec<_> = line.split(',').collect();

        ref2offset.insert(fields[0].to_string(), fields[1].parse()?);
    }

    Ok(ref2offset)
}

#[cfg(test)]
mod tests {
    /* std use */

    /* crate use */

    /* project use */
}
