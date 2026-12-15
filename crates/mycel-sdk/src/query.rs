use mycel::client::v1::{
    aggregate_argument, expr, query_parameter_value, query_value, value_expr, AggregateArgument,
    AggregateFunction, AggregateProjection, DepthSpec, Expr, GraphPattern, GraphQuery, NodePattern,
    OrderSpec, PropExpr, PropertyEqualsExpr, QueryParameterValue, QueryResourceLimits,
    QueryRetrievalEvidence, QueryValue, ReturnProjection, ReturnProjectionKind, SortDirection,
    TextSearchExpr, TraversalDirection, TraversalStep, TypedQueryVector, ValueExpr,
};
use prost_types::{value, Duration as ProtoDuration, Value};
use std::{collections::HashMap, time::Duration};

use crate::error::{Error, Result};

pub fn indexed_node_lookup_query(
    alias: impl Into<String>,
    label: impl Into<String>,
    property: impl Into<String>,
    value: Value,
    output_name: impl Into<String>,
) -> GraphQuery {
    let alias = alias.into();
    let output_name = default_output_name(output_name.into(), &alias);
    GraphQuery {
        r#match: Some(GraphPattern {
            start: Some(NodePattern {
                alias: alias.clone(),
                labels: vec![label.into()],
                ..Default::default()
            }),
            ..Default::default()
        }),
        r#where: Some(Expr {
            expr: Some(expr::Expr::PropertyEquals(PropertyEqualsExpr {
                alias: alias.clone(),
                name: property.into(),
                value: Some(value),
            })),
        }),
        returns: vec![node_return(alias, output_name)],
        ..Default::default()
    }
}

pub fn ordered_node_query(
    alias: impl Into<String>,
    label: impl Into<String>,
    property: impl Into<String>,
    direction: SortDirection,
    limit: i32,
) -> GraphQuery {
    let alias = alias.into();
    GraphQuery {
        r#match: Some(GraphPattern {
            start: Some(NodePattern {
                alias: alias.clone(),
                labels: vec![label.into()],
                ..Default::default()
            }),
            ..Default::default()
        }),
        returns: vec![node_return(alias.clone(), alias.clone())],
        order_by: vec![OrderSpec {
            value: Some(prop_value(alias, property)),
            direction: direction as i32,
        }],
        limit,
        ..Default::default()
    }
}

pub fn text_predicate_query(
    alias: impl Into<String>,
    label: impl Into<String>,
    property: impl Into<String>,
    text: impl Into<String>,
    output_name: impl Into<String>,
) -> GraphQuery {
    let alias = alias.into();
    let output_name = default_output_name(output_name.into(), &alias);
    GraphQuery {
        r#match: Some(GraphPattern {
            start: Some(NodePattern {
                alias: alias.clone(),
                labels: vec![label.into()],
                ..Default::default()
            }),
            ..Default::default()
        }),
        r#where: Some(Expr {
            expr: Some(expr::Expr::Text(TextSearchExpr {
                alias: alias.clone(),
                field: property.into(),
                query: text.into(),
            })),
        }),
        returns: vec![node_return(alias, output_name)],
        ..Default::default()
    }
}

#[allow(clippy::needless_update)] // Keep generated struct literals forward-compatible.
pub fn path_query(
    path_alias: impl Into<String>,
    start_alias: impl Into<String>,
    start_label: impl Into<String>,
    edge_kind: impl Into<String>,
    target_alias: impl Into<String>,
    min_depth: i32,
    max_depth: i32,
) -> GraphQuery {
    let path_alias = path_alias.into();
    GraphQuery {
        r#match: Some(GraphPattern {
            start: Some(NodePattern {
                alias: start_alias.into(),
                labels: vec![start_label.into()],
                ..Default::default()
            }),
            steps: vec![TraversalStep {
                direction: TraversalDirection::Out as i32,
                edge_kind: edge_kind.into(),
                target: Some(NodePattern {
                    alias: target_alias.into(),
                    ..Default::default()
                }),
                depth: Some(DepthSpec {
                    min_depth,
                    max_depth,
                }),
                ..Default::default()
            }],
        }),
        path_alias: path_alias.clone(),
        returns: vec![ReturnProjection {
            alias: path_alias.clone(),
            output_name: path_alias,
            kind: ReturnProjectionKind::Path as i32,
            ..Default::default()
        }],
        ..Default::default()
    }
}

pub fn aggregate_count_query(
    alias: impl Into<String>,
    label: impl Into<String>,
    output_name: impl Into<String>,
) -> GraphQuery {
    let alias = alias.into();
    let output_name = default_output_name(output_name.into(), "count");
    GraphQuery {
        r#match: Some(GraphPattern {
            start: Some(NodePattern {
                alias,
                labels: vec![label.into()],
                ..Default::default()
            }),
            ..Default::default()
        }),
        aggregate_returns: vec![AggregateProjection {
            output_name,
            function: AggregateFunction::Count as i32,
            argument: Some(aggregate_star()),
        }],
        ..Default::default()
    }
}

pub fn aggregate_property_query(
    alias: impl Into<String>,
    label: impl Into<String>,
    property: impl Into<String>,
    function: AggregateFunction,
    output_name: impl Into<String>,
) -> GraphQuery {
    let alias = alias.into();
    GraphQuery {
        r#match: Some(GraphPattern {
            start: Some(NodePattern {
                alias: alias.clone(),
                labels: vec![label.into()],
                ..Default::default()
            }),
            ..Default::default()
        }),
        aggregate_returns: vec![AggregateProjection {
            output_name: output_name.into(),
            function: function as i32,
            argument: Some(aggregate_value(prop_value(alias, property))),
        }],
        ..Default::default()
    }
}

pub fn prop_value(alias: impl Into<String>, property: impl Into<String>) -> ValueExpr {
    ValueExpr {
        expr: Some(value_expr::Expr::Prop(PropExpr {
            alias: alias.into(),
            name: property.into(),
        })),
    }
}

pub fn string_value(value: impl Into<String>) -> Value {
    Value {
        kind: Some(value::Kind::StringValue(value.into())),
    }
}

pub type QueryParameters = HashMap<String, QueryParameterValue>;

pub fn query_parameter(value: Value) -> QueryParameterValue {
    QueryParameterValue {
        value: Some(query_parameter_value::Value::ScalarOrStructured(value)),
    }
}

pub fn query_text_parameter(value: impl Into<String>) -> QueryParameterValue {
    query_parameter(string_value(value))
}

pub fn query_vector_parameter(
    embedding_type_id: impl Into<String>,
    vector: &[f32],
) -> Result<QueryParameterValue> {
    let mut encoded = Vec::with_capacity(vector.len() * 4);
    for (index, component) in vector.iter().copied().enumerate() {
        if !component.is_finite() {
            return Err(Error::Message(format!(
                "query vector component {index} must be finite"
            )));
        }
        encoded.extend_from_slice(&component.to_le_bytes());
    }
    query_vector_bytes_parameter(embedding_type_id, encoded)
}

pub fn query_vector_bytes_parameter(
    embedding_type_id: impl Into<String>,
    vector_float32_le: impl Into<Vec<u8>>,
) -> Result<QueryParameterValue> {
    let embedding_type_id = embedding_type_id.into().trim().to_string();
    let vector_float32_le = vector_float32_le.into();
    if embedding_type_id.is_empty() {
        return Err(Error::Message(
            "query vector embedding type id is required".into(),
        ));
    }
    if vector_float32_le.is_empty() || vector_float32_le.len() % 4 != 0 {
        return Err(Error::Message(
            "query vector must contain complete little-endian Float32 components".into(),
        ));
    }
    for (index, encoded) in vector_float32_le.chunks_exact(4).enumerate() {
        let component = f32::from_le_bytes(encoded.try_into().expect("exact Float32 chunk"));
        if !component.is_finite() {
            return Err(Error::Message(format!(
                "query vector component {index} must be finite"
            )));
        }
    }
    Ok(QueryParameterValue {
        value: Some(query_parameter_value::Value::TypedVector(
            TypedQueryVector {
                embedding_type_id,
                vector_float32_le,
            },
        )),
    })
}

#[derive(Clone, Debug, Default)]
pub struct QueryResourceLimitOptions {
    pub maximum_retrieval_paths: Option<u64>,
    pub maximum_term_expansions: Option<u64>,
    pub maximum_postings_or_index_entries: Option<u64>,
    pub maximum_candidates_examined: Option<u64>,
    pub maximum_vectors_scored: Option<u64>,
    pub maximum_graph_start_nodes: Option<u64>,
    pub maximum_nodes_loaded: Option<u64>,
    pub maximum_edges_loaded: Option<u64>,
    pub maximum_adjacency_calls: Option<u64>,
    pub maximum_intermediate_rows: Option<u64>,
    pub maximum_output_rows: Option<u64>,
    pub maximum_retained_memory_bytes: Option<u64>,
    pub maximum_parallel_workers: Option<u32>,
    pub maximum_traversal_depth: Option<u32>,
    pub maximum_execution_time: Option<Duration>,
}

impl QueryResourceLimitOptions {
    pub fn into_proto(self) -> Result<QueryResourceLimits> {
        for (name, value) in [
            ("maximum retrieval paths", self.maximum_retrieval_paths),
            ("maximum term expansions", self.maximum_term_expansions),
            (
                "maximum postings or index entries",
                self.maximum_postings_or_index_entries,
            ),
            (
                "maximum candidates examined",
                self.maximum_candidates_examined,
            ),
            ("maximum vectors scored", self.maximum_vectors_scored),
            ("maximum graph start nodes", self.maximum_graph_start_nodes),
            ("maximum nodes loaded", self.maximum_nodes_loaded),
            ("maximum edges loaded", self.maximum_edges_loaded),
            ("maximum adjacency calls", self.maximum_adjacency_calls),
            ("maximum intermediate rows", self.maximum_intermediate_rows),
            ("maximum output rows", self.maximum_output_rows),
            (
                "maximum retained memory bytes",
                self.maximum_retained_memory_bytes,
            ),
        ] {
            if value == Some(0) {
                return Err(Error::Message(format!(
                    "query {name} must be greater than zero"
                )));
            }
        }
        if self.maximum_parallel_workers == Some(0) || self.maximum_traversal_depth == Some(0) {
            return Err(Error::Message(
                "query worker and traversal limits must be greater than zero".into(),
            ));
        }
        let maximum_execution_time = match self.maximum_execution_time {
            Some(value) if value.is_zero() || value > Duration::from_secs(120) => {
                return Err(Error::Message(
                    "query maximum execution time must be between 1ns and 120s".into(),
                ));
            }
            Some(value) => Some(ProtoDuration {
                seconds: value.as_secs() as i64,
                nanos: value.subsec_nanos() as i32,
            }),
            None => None,
        };
        Ok(QueryResourceLimits {
            maximum_retrieval_paths: self.maximum_retrieval_paths,
            maximum_term_expansions: self.maximum_term_expansions,
            maximum_postings_or_index_entries: self.maximum_postings_or_index_entries,
            maximum_candidates_examined: self.maximum_candidates_examined,
            maximum_vectors_scored: self.maximum_vectors_scored,
            maximum_graph_start_nodes: self.maximum_graph_start_nodes,
            maximum_nodes_loaded: self.maximum_nodes_loaded,
            maximum_edges_loaded: self.maximum_edges_loaded,
            maximum_adjacency_calls: self.maximum_adjacency_calls,
            maximum_intermediate_rows: self.maximum_intermediate_rows,
            maximum_output_rows: self.maximum_output_rows,
            maximum_retained_memory_bytes: self.maximum_retained_memory_bytes,
            maximum_parallel_workers: self.maximum_parallel_workers,
            maximum_traversal_depth: self.maximum_traversal_depth,
            maximum_execution_time,
        })
    }
}

pub fn query_value_score(value: &QueryValue) -> Option<f64> {
    match value.value.as_ref()? {
        query_value::Value::Score(score) => Some(score.value),
        _ => None,
    }
}

pub fn query_value_rank(value: &QueryValue) -> Option<u32> {
    match value.value.as_ref()? {
        query_value::Value::Rank(rank) => Some(rank.value),
        _ => None,
    }
}

pub fn query_value_evidence(value: &QueryValue) -> Option<&QueryRetrievalEvidence> {
    match value.value.as_ref()? {
        query_value::Value::Evidence(evidence) => Some(evidence),
        _ => None,
    }
}

pub fn number_value(value: f64) -> Value {
    Value {
        kind: Some(value::Kind::NumberValue(value)),
    }
}

pub fn aggregate_star() -> AggregateArgument {
    AggregateArgument {
        argument: Some(aggregate_argument::Argument::Star(true)),
    }
}

pub fn aggregate_value(value: ValueExpr) -> AggregateArgument {
    AggregateArgument {
        argument: Some(aggregate_argument::Argument::Value(value)),
    }
}

#[allow(clippy::needless_update)] // Keep generated struct literals forward-compatible.
fn node_return(alias: String, output_name: String) -> ReturnProjection {
    ReturnProjection {
        alias,
        output_name,
        kind: ReturnProjectionKind::Node as i32,
        ..Default::default()
    }
}

fn default_output_name(output_name: String, fallback: &str) -> String {
    if output_name.is_empty() {
        fallback.to_string()
    } else {
        output_name
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mycel::client::v1::{aggregate_argument, expr, value_expr};

    #[test]
    fn builds_common_query_shapes() {
        let lookup = indexed_node_lookup_query("n", "Note", "title", string_value("A"), "node");
        assert_eq!(lookup.r#match.unwrap().start.unwrap().alias, "n");
        match lookup.r#where.unwrap().expr.unwrap() {
            expr::Expr::PropertyEquals(eq) => assert_eq!(eq.name, "title"),
            other => panic!("unexpected where expr: {other:?}"),
        }
        assert_eq!(lookup.returns[0].output_name, "node");

        let ordered = ordered_node_query("j", "JournalEntry", "date", SortDirection::Desc, 10);
        assert_eq!(ordered.limit, 10);
        match ordered.order_by[0].value.clone().unwrap().expr.unwrap() {
            value_expr::Expr::Prop(prop) => assert_eq!(prop.name, "date"),
            other => panic!("unexpected order expr: {other:?}"),
        }

        let text = text_predicate_query("d", "Document", "body", "memory", "doc");
        match text.r#where.unwrap().expr.unwrap() {
            expr::Expr::Text(t) => assert_eq!(t.query, "memory"),
            other => panic!("unexpected text expr: {other:?}"),
        }

        let path = path_query("p", "a", "Note", "REFERENCES", "b", 1, 3);
        assert_eq!(path.path_alias, "p");
        assert_eq!(
            path.r#match.unwrap().steps[0]
                .depth
                .as_ref()
                .unwrap()
                .max_depth,
            3
        );

        let count = aggregate_count_query("n", "Note", "total");
        assert_eq!(
            count.aggregate_returns[0].function,
            AggregateFunction::Count as i32
        );
        assert!(matches!(
            count.aggregate_returns[0]
                .argument
                .as_ref()
                .unwrap()
                .argument,
            Some(aggregate_argument::Argument::Star(true))
        ));

        let avg =
            aggregate_property_query("n", "Note", "score", AggregateFunction::Avg, "avg_score");
        assert_eq!(
            avg.aggregate_returns[0].function,
            AggregateFunction::Avg as i32
        );
        match avg.aggregate_returns[0]
            .argument
            .as_ref()
            .unwrap()
            .argument
            .as_ref()
            .unwrap()
        {
            aggregate_argument::Argument::Value(v) => match v.expr.as_ref().unwrap() {
                value_expr::Expr::Prop(prop) => assert_eq!(prop.name, "score"),
                other => panic!("unexpected aggregate value expr: {other:?}"),
            },
            other => panic!("unexpected aggregate arg: {other:?}"),
        }
    }

    #[test]
    fn builds_typed_query_parameters_limits_and_values() {
        let text = query_text_parameter("private query");
        assert!(matches!(
            text.value,
            Some(query_parameter_value::Value::ScalarOrStructured(Value {
                kind: Some(value::Kind::StringValue(ref value)),
            })) if value == "private query"
        ));
        let vector = query_vector_parameter("embedding-type-1", &[1.25, -2.5]).unwrap();
        let query_parameter_value::Value::TypedVector(vector) = vector.value.unwrap() else {
            panic!("expected typed vector")
        };
        assert_eq!(vector.embedding_type_id, "embedding-type-1");
        assert_eq!(
            f32::from_le_bytes(vector.vector_float32_le[..4].try_into().unwrap()),
            1.25
        );
        assert!(query_vector_parameter("embedding-type-1", &[f32::NAN]).is_err());

        let limits = QueryResourceLimitOptions {
            maximum_candidates_examined: Some(25),
            maximum_parallel_workers: Some(2),
            maximum_execution_time: Some(Duration::from_secs(5)),
            ..Default::default()
        }
        .into_proto()
        .unwrap();
        assert_eq!(limits.maximum_candidates_examined, Some(25));
        assert_eq!(limits.maximum_parallel_workers, Some(2));
        assert_eq!(limits.maximum_execution_time.unwrap().seconds, 5);
        assert!(QueryResourceLimitOptions {
            maximum_candidates_examined: Some(0),
            ..Default::default()
        }
        .into_proto()
        .is_err());

        let score = QueryValue {
            value: Some(query_value::Value::Score(
                mycel::client::v1::QueryScoreValue { value: 0.75 },
            )),
        };
        assert_eq!(query_value_score(&score), Some(0.75));
    }
}
