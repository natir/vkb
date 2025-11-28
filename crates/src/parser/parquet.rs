//! Parquet parsing

/* std use */

/* crate use */

use futures::StreamExt as _;

/* project use */
use crate::error;

pub fn stream(
    mut stream: parquet::arrow::async_reader::ParquetRecordBatchStream<tokio::fs::File>,
) -> impl futures::Stream<Item = Result<arrow_array::RecordBatch, arrow_schema::ArrowError>> {
    futures::stream::poll_fn(move |ctx| match stream.poll_next_unpin(ctx) {
        futures::task::Poll::Ready(Some(Ok(obj))) => futures::task::Poll::Ready(Some(Ok(obj))),
        futures::task::Poll::Ready(Some(Err(e))) => futures::task::Poll::Ready(Some(Err(
            arrow_schema::ArrowError::ExternalError(Box::new(e)),
        ))),
        futures::task::Poll::Ready(None) => futures::task::Poll::Ready(None),
        futures::task::Poll::Pending => futures::task::Poll::Pending,
    })
}

pub fn path2record_batch(
    reader_stream: parquet::arrow::async_reader::ParquetRecordBatchStream<tokio::fs::File>,
) -> error::Result<
    Box<
        dyn futures::Stream<Item = Result<arrow_array::RecordBatch, arrow_schema::ArrowError>>
            + std::marker::Unpin
            + std::marker::Send,
    >,
> {
    Ok(Box::new(stream(reader_stream)))
}
