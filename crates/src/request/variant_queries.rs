//! Variant queries

/* std use */

/* crate use */

/* project use */
use crate::error;

pub async fn sequence(
    ctx: datafusion::execution::context::SessionContext,
    table_name: &str,
    reference_name: &str,
    start: u32,
    reference_bases: &str,
    alternate_bases: &str,
) -> error::Result<Vec<datafusion::common::arrow::array::RecordBatch>> {
    let mut df = ctx
        .table(datafusion::common::TableReference::from(table_name))
        .await?;

    df = df.filter(
        datafusion::prelude::col("chromosome").eq(datafusion::prelude::lit(reference_name)),
    )?;
    df = df.filter(datafusion::prelude::col("start").eq(datafusion::prelude::lit(start)))?;
    df = df.filter(
        datafusion::prelude::col("reference").eq(datafusion::prelude::lit(reference_bases)),
    )?;
    df = df.filter(
        datafusion::prelude::col("alternate").eq(datafusion::prelude::lit(alternate_bases)),
    )?;

    let result = df.collect().await?;

    Ok(result)
}

pub async fn range(
    ctx: datafusion::execution::context::SessionContext,
    table_name: &str,
    reference_name: &str,
    start: u32,
    end: u32,
    _variant_type: Option<&str>,
    _alternate_bases: Option<&str>,
) -> error::Result<Vec<datafusion::common::arrow::array::RecordBatch>> {
    let df = ctx
        .table(datafusion::common::TableReference::from(table_name))
        .await?;
    let df = df
        .filter(
            datafusion::prelude::col("chromosome").eq(datafusion::prelude::lit(reference_name)),
        )?
        .filter(datafusion::prelude::or(
            datafusion::prelude::and(
                datafusion::prelude::col("start").gt_eq(datafusion::prelude::lit(start)),
                datafusion::prelude::col("start").lt_eq(datafusion::prelude::lit(end)),
            ),
            datafusion::prelude::and(
                datafusion::prelude::col("end").gt_eq(datafusion::prelude::lit(start)),
                datafusion::prelude::col("end").lt_eq(datafusion::prelude::lit(end)),
            ),
        ))?;

    let result = df.collect().await?;

    Ok(result)
}

#[cfg(test)]
mod tests {
    /* std use */

    /* crate use */

    /* project use */
}
