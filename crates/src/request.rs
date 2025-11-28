//! Tools to request catalog

/* std use */

/* crate use */

/* module declaration */
pub mod variant_queries;

/* project use */
use crate::error;

/* public reexport */

pub async fn sessions(
    catalog: std::sync::Arc<dyn iceberg_rust::catalog::Catalog>,
    namespace: &str,
    tables_names: &[&str],
) -> error::Result<datafusion::execution::context::SessionContext> {
    let session_state = datafusion::execution::session_state::SessionStateBuilder::new()
        .with_optimizer_rules(vec![
            std::sync::Arc::new(
                datafusion::optimizer::eliminate_nested_union::EliminateNestedUnion::new(),
            ),
            std::sync::Arc::new(
                datafusion::optimizer::simplify_expressions::SimplifyExpressions::new(),
            ),
            std::sync::Arc::new(
                datafusion::optimizer::replace_distinct_aggregate::ReplaceDistinctWithAggregate::new()
	    ),
            std::sync::Arc::new(
                datafusion::optimizer::eliminate_join::EliminateJoin::new()),
	    std::sync::Arc::new(
		datafusion::optimizer::decorrelate_predicate_subquery::DecorrelatePredicateSubquery::new()),
            std::sync::Arc::new(
                datafusion::optimizer::scalar_subquery_to_join::ScalarSubqueryToJoin::new()),
            std::sync::Arc::new(
                datafusion::optimizer::decorrelate_lateral_join::DecorrelateLateralJoin::new()),
	    std::sync::Arc::new(
                datafusion::optimizer::extract_equijoin_predicate::ExtractEquijoinPredicate::new()),
	    std::sync::Arc::new(
                datafusion::optimizer::eliminate_duplicated_expr::EliminateDuplicatedExpr::new()),
	    std::sync::Arc::new(
                datafusion::optimizer::eliminate_filter::EliminateFilter::new()),
	    std::sync::Arc::new(
                datafusion::optimizer::eliminate_cross_join::EliminateCrossJoin::new()),
	    std::sync::Arc::new(
                datafusion::optimizer::eliminate_limit::EliminateLimit::new()),
	    std::sync::Arc::new(
                datafusion::optimizer::propagate_empty_relation::PropagateEmptyRelation::new()),
	    std::sync::Arc::new(
                datafusion::optimizer::eliminate_one_union::EliminateOneUnion::new()),
	    std::sync::Arc::new(
		datafusion::optimizer::filter_null_join_keys::FilterNullJoinKeys {}),
	    std::sync::Arc::new(
                datafusion::optimizer::eliminate_outer_join::EliminateOuterJoin::new()),
	    std::sync::Arc::new(
                datafusion::optimizer::push_down_limit::PushDownLimit::new()),
	    // Push down filter seems generate error in request
	    // std::sync::Arc::new(
	    //                 datafusion::optimizer::push_down_filter::PushDownFilter::new()),
	    std::sync::Arc::new(
                datafusion::optimizer::single_distinct_to_groupby::SingleDistinctToGroupBy::new()),
	    std::sync::Arc::new(
                datafusion::optimizer::eliminate_group_by_constant::EliminateGroupByConstant::new()),
	    std::sync::Arc::new(
                datafusion::optimizer::common_subexpr_eliminate::CommonSubexprEliminate::new()),
	    std::sync::Arc::new(
                datafusion::optimizer::optimize_projections::OptimizeProjections::new()),
        ])
        .build();

    let ctx = datafusion::execution::context::SessionContext::from(session_state);

    for table_name in tables_names {
        let table_id = iceberg_rust::catalog::identifier::Identifier::new(
            &[namespace.to_string()],
            table_name,
        );

        let table = match catalog.clone().load_tabular(&table_id).await? {
            iceberg_rust::catalog::tabular::Tabular::Table(t) => t,
            _ => anyhow::bail!("View or MaterializeView are not support"),
        };

        let datafusion_table =
            std::sync::Arc::new(datafusion_iceberg::DataFusionTable::from(table));

        ctx.register_table(*table_name, datafusion_table)?;
    }

    Ok(ctx)
}
