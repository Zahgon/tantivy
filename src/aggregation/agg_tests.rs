use serde_json::Value;
use crate::aggregation::agg_req::{Aggregation, Aggregations};
use crate::aggregation::agg_result::AggregationResults;
use crate::aggregation::collector::AggregationCollector;
use crate::aggregation::intermediate_agg_result::IntermediateAggregationResults;
use crate::aggregation::tests::{
    get_test_index_2_segments, get_test_index_from_values_and_terms,
};
use crate::aggregation::DistributedAggregationCollector;
use crate::docset::COLLECT_BLOCK_BUFFER_LEN;
use crate::query::{AllQuery, TermQuery};
use crate::schema::{IndexRecordOption, Schema, FAST};
use crate::{Index, IndexWriter, Term};
#[test]
fn test_terms_as_subagg_parent_more_vs_child_more() -> crate::Result<()> {
    let index = get_test_index_2_segments(false)?;
    let agg_parent_more: Aggregations = serde_json::from_value(
            json!(
                { "parent_range" : { "range" : { "field" : "score", "ranges" : [{ "to" :
                3.0 }, { "from" : 3.0, "to" : 7.0 }, { "from" : 7.0, "to" : 20.0 }, {
                "from" : 20.0 }] }, "aggs" : { "child_terms" : { "terms" : { "field" :
                "text", "order" : { "_key" : "asc" } } } } } }
            ),
        )
        .unwrap();
    let res = crate::aggregation::tests::exec_request(agg_parent_more, &index)?;
    assert_eq!(
        res["parent_range"] ["buckets"], json!([{ "key" : "*-3", "doc_count" : 1, "to" :
        3.0, "child_terms" : { "buckets" : [{ "doc_count" : 1, "key" : "cool" }],
        "sum_other_doc_count" : 0 } }, { "key" : "3-7", "doc_count" : 3, "from" : 3.0,
        "to" : 7.0, "child_terms" : { "buckets" : [{ "doc_count" : 2, "key" : "cool" }, {
        "doc_count" : 1, "key" : "nohit" }], "sum_other_doc_count" : 0 } }, { "key" :
        "7-20", "doc_count" : 3, "from" : 7.0, "to" : 20.0, "child_terms" : { "buckets" :
        [{ "doc_count" : 3, "key" : "cool" }], "sum_other_doc_count" : 0 } }, { "key" :
        "20-*", "doc_count" : 2, "from" : 20.0, "child_terms" : { "buckets" : [{
        "doc_count" : 1, "key" : "cool" }, { "doc_count" : 1, "key" : "nohit" }],
        "sum_other_doc_count" : 0 } }])
    );
    let agg_child_more: Aggregations = serde_json::from_value(
            json!(
                { "parent_hist" : { "histogram" : { "field" : "score", "interval" : 100.0
                }, "aggs" : { "child_terms" : { "terms" : { "field" : "text", "order" : {
                "_key" : "asc" } } } } } }
            ),
        )
        .unwrap();
    let res = crate::aggregation::tests::exec_request(agg_child_more, &index)?;
    assert_eq!(
        res["parent_hist"], json!({ "buckets" : [{ "key" : 0.0, "doc_count" : 9,
        "child_terms" : { "buckets" : [{ "doc_count" : 7, "key" : "cool" }, { "doc_count"
        : 2, "key" : "nohit" }], "sum_other_doc_count" : 0 } }] })
    );
    Ok(())
}
#[test]
fn test_range_as_subagg_parent_more_vs_child_more() -> crate::Result<()> {
    let index = get_test_index_2_segments(false)?;
    let agg_parent_more: Aggregations = serde_json::from_value(
            json!(
                { "parent_range" : { "range" : { "field" : "score", "ranges" : [{ "to" :
                3.0 }, { "from" : 3.0, "to" : 7.0 }, { "from" : 7.0, "to" : 11.0 }, {
                "from" : 11.0, "to" : 20.0 }, { "from" : 20.0 }] }, "aggs" : {
                "child_range" : { "range" : { "field" : "score", "ranges" : [{ "to" : 3.0
                }, { "from" : 3.0, "to" : 20.0 }] } } } } }
            ),
        )
        .unwrap();
    let res = crate::aggregation::tests::exec_request(agg_parent_more, &index)?;
    assert_eq!(
        res["parent_range"] ["buckets"], json!([{ "key" : "*-3", "doc_count" : 1, "to" :
        3.0, "child_range" : { "buckets" : [{ "key" : "*-3", "doc_count" : 1, "to" : 3.0
        }, { "key" : "3-20", "doc_count" : 0, "from" : 3.0, "to" : 20.0 }, { "key" :
        "20-*", "doc_count" : 0, "from" : 20.0 }] } }, { "key" : "3-7", "doc_count" : 3,
        "from" : 3.0, "to" : 7.0, "child_range" : { "buckets" : [{ "key" : "*-3",
        "doc_count" : 0, "to" : 3.0 }, { "key" : "3-20", "doc_count" : 3, "from" : 3.0,
        "to" : 20.0 }, { "key" : "20-*", "doc_count" : 0, "from" : 20.0 }] } }, { "key" :
        "7-11", "doc_count" : 1, "from" : 7.0, "to" : 11.0, "child_range" : { "buckets" :
        [{ "key" : "*-3", "doc_count" : 0, "to" : 3.0 }, { "key" : "3-20", "doc_count" :
        1, "from" : 3.0, "to" : 20.0 }, { "key" : "20-*", "doc_count" : 0, "from" : 20.0
        }] } }, { "key" : "11-20", "doc_count" : 2, "from" : 11.0, "to" : 20.0,
        "child_range" : { "buckets" : [{ "key" : "*-3", "doc_count" : 0, "to" : 3.0 }, {
        "key" : "3-20", "doc_count" : 2, "from" : 3.0, "to" : 20.0 }, { "key" : "20-*",
        "doc_count" : 0, "from" : 20.0 }] } }, { "key" : "20-*", "doc_count" : 2, "from"
        : 20.0, "child_range" : { "buckets" : [{ "key" : "*-3", "doc_count" : 0, "to" :
        3.0 }, { "key" : "3-20", "doc_count" : 0, "from" : 3.0, "to" : 20.0 }, { "key" :
        "20-*", "doc_count" : 2, "from" : 20.0 }] } }])
    );
    let agg_child_more: Aggregations = serde_json::from_value(
            json!(
                { "parent_terms" : { "terms" : { "field" : "text" }, "aggs" : {
                "child_range" : { "range" : { "field" : "score", "ranges" : [{ "to" : 3.0
                }, { "from" : 3.0, "to" : 7.0 }, { "from" : 7.0, "to" : 20.0 }] } } } } }
            ),
        )
        .unwrap();
    let res = crate::aggregation::tests::exec_request(agg_child_more, &index)?;
    assert_eq!(
        res["parent_terms"], json!({ "buckets" : [{ "key" : "cool", "doc_count" : 7,
        "child_range" : { "buckets" : [{ "key" : "*-3", "doc_count" : 1, "to" : 3.0 }, {
        "key" : "3-7", "doc_count" : 2, "from" : 3.0, "to" : 7.0 }, { "key" : "7-20",
        "doc_count" : 3, "from" : 7.0, "to" : 20.0 }, { "key" : "20-*", "doc_count" : 1,
        "from" : 20.0 }] } }, { "key" : "nohit", "doc_count" : 2, "child_range" : {
        "buckets" : [{ "key" : "*-3", "doc_count" : 0, "to" : 3.0 }, { "key" : "3-7",
        "doc_count" : 1, "from" : 3.0, "to" : 7.0 }, { "key" : "7-20", "doc_count" : 0,
        "from" : 7.0, "to" : 20.0 }, { "key" : "20-*", "doc_count" : 1, "from" : 20.0 }]
        } }], "doc_count_error_upper_bound" : 0, "sum_other_doc_count" : 0 })
    );
    Ok(())
}
#[test]
fn test_histogram_as_subagg_parent_more_vs_child_more() -> crate::Result<()> {
    let index = get_test_index_2_segments(false)?;
    let agg_parent_more: Aggregations = serde_json::from_value(
            json!(
                { "parent_range" : { "range" : { "field" : "score", "ranges" : [{ "to" :
                3.0 }, { "from" : 3.0, "to" : 7.0 }, { "from" : 7.0, "to" : 11.0 }, {
                "from" : 11.0, "to" : 20.0 }, { "from" : 20.0 }] }, "aggs" : {
                "child_hist" : { "histogram" : { "field" : "score", "interval" : 100.0 }
                } } } }
            ),
        )
        .unwrap();
    let res = crate::aggregation::tests::exec_request(agg_parent_more, &index)?;
    assert_eq!(
        res["parent_range"] ["buckets"], json!([{ "key" : "*-3", "doc_count" : 1, "to" :
        3.0, "child_hist" : { "buckets" : [{ "key" : 0.0, "doc_count" : 1 }] } }, { "key"
        : "3-7", "doc_count" : 3, "from" : 3.0, "to" : 7.0, "child_hist" : { "buckets" :
        [{ "key" : 0.0, "doc_count" : 3 }] } }, { "key" : "7-11", "doc_count" : 1, "from"
        : 7.0, "to" : 11.0, "child_hist" : { "buckets" : [{ "key" : 0.0, "doc_count" : 1
        }] } }, { "key" : "11-20", "doc_count" : 2, "from" : 11.0, "to" : 20.0,
        "child_hist" : { "buckets" : [{ "key" : 0.0, "doc_count" : 2 }] } }, { "key" :
        "20-*", "doc_count" : 2, "from" : 20.0, "child_hist" : { "buckets" : [{ "key" :
        0.0, "doc_count" : 2 }] } }])
    );
    let agg_child_more: Aggregations = serde_json::from_value(
            json!(
                { "parent_terms" : { "terms" : { "field" : "text" }, "aggs" : {
                "child_hist" : { "histogram" : { "field" : "score", "interval" : 10.0 } }
                } } }
            ),
        )
        .unwrap();
    let res = crate::aggregation::tests::exec_request(agg_child_more, &index)?;
    assert_eq!(
        res["parent_terms"], json!({ "buckets" : [{ "key" : "cool", "doc_count" : 7,
        "child_hist" : { "buckets" : [{ "key" : 0.0, "doc_count" : 4 }, { "key" : 10.0,
        "doc_count" : 2 }, { "key" : 20.0, "doc_count" : 0 }, { "key" : 30.0, "doc_count"
        : 0 }, { "key" : 40.0, "doc_count" : 1 }] } }, { "key" : "nohit", "doc_count" :
        2, "child_hist" : { "buckets" : [{ "key" : 0.0, "doc_count" : 1 }, { "key" :
        10.0, "doc_count" : 0 }, { "key" : 20.0, "doc_count" : 0 }, { "key" : 30.0,
        "doc_count" : 0 }, { "key" : 40.0, "doc_count" : 1 }] } }],
        "doc_count_error_upper_bound" : 0, "sum_other_doc_count" : 0 })
    );
    Ok(())
}
#[test]
fn test_date_histogram_as_subagg_parent_more_vs_child_more() -> crate::Result<()> {
    let index = get_test_index_2_segments(false)?;
    let agg_parent_more: Aggregations = serde_json::from_value(
            json!(
                { "parent_range" : { "range" : { "field" : "score", "ranges" : [{ "to" :
                3.0 }, { "from" : 3.0, "to" : 7.0 }, { "from" : 7.0, "to" : 11.0 }, {
                "from" : 11.0, "to" : 20.0 }, { "from" : 20.0 }] }, "aggs" : {
                "child_date_hist" : { "date_histogram" : { "field" : "date",
                "fixed_interval" : "30d" } } } } }
            ),
        )
        .unwrap();
    let res = crate::aggregation::tests::exec_request(agg_parent_more, &index)?;
    let buckets = res["parent_range"]["buckets"].as_array().unwrap();
    for bucket in buckets {
        let parent_count = bucket["doc_count"].as_u64().unwrap();
        let child_buckets = bucket["child_date_hist"]["buckets"].as_array().unwrap();
        assert_eq!(child_buckets.len(), 1);
        assert_eq!(child_buckets[0] ["doc_count"], parent_count);
    }
    let agg_child_more: Aggregations = serde_json::from_value(
            json!(
                { "parent_terms" : { "terms" : { "field" : "text" }, "aggs" : {
                "child_date_hist" : { "date_histogram" : { "field" : "date",
                "fixed_interval" : "1d" } } } } }
            ),
        )
        .unwrap();
    let res = crate::aggregation::tests::exec_request(agg_child_more, &index)?;
    let buckets = res["parent_terms"]["buckets"].as_array().unwrap();
    assert_eq!(buckets[0] ["key"], "cool");
    let cool_buckets = buckets[0]["child_date_hist"]["buckets"].as_array().unwrap();
    assert_eq!(cool_buckets.len(), 3);
    assert_eq!(cool_buckets[0] ["doc_count"], 1);
    assert_eq!(cool_buckets[1] ["doc_count"], 4);
    assert_eq!(cool_buckets[2] ["doc_count"], 2);
    assert_eq!(buckets[1] ["key"], "nohit");
    let nohit_buckets = buckets[1]["child_date_hist"]["buckets"].as_array().unwrap();
    assert_eq!(nohit_buckets.len(), 2);
    assert_eq!(nohit_buckets[0] ["doc_count"], 1);
    assert_eq!(nohit_buckets[1] ["doc_count"], 1);
    Ok(())
}
fn get_avg_req(field_name: &str) -> Aggregation {
    panic!("STUB: not implemented");
}
fn get_collector(agg_req: Aggregations) -> AggregationCollector {
    panic!("STUB: not implemented");
}
fn test_aggregation_flushing(
    merge_segments: bool,
    use_distributed_collector: bool,
) -> crate::Result<()> {
    panic!("STUB: not implemented");
}
#[test]
fn test_aggregation_flushing_variants() {
    test_aggregation_flushing(false, false).unwrap();
    test_aggregation_flushing(false, true).unwrap();
    test_aggregation_flushing(true, false).unwrap();
    test_aggregation_flushing(true, true).unwrap();
}
#[test]
fn test_aggregation_level1_simple() -> crate::Result<()> {
    let index = get_test_index_2_segments(true)?;
    let reader = index.reader()?;
    let text_field = reader.searcher().schema().get_field("text").unwrap();
    let term_query = TermQuery::new(
        Term::from_field_text(text_field, "cool"),
        IndexRecordOption::Basic,
    );
    let range_agg = |field_name: &str| -> Aggregation {
        serde_json::from_value(
                json!(
                    { "range" : { "field" : field_name, "ranges" : [{ "from" : 3.0f64,
                    "to" : 7.0f64 }, { "from" : 7.0f64, "to" : 20.0f64 }] } }
                ),
            )
            .unwrap()
    };
    let agg_req_1: Aggregations = vec![
        ("average".to_string(), get_avg_req("score")), ("range".to_string(),
        range_agg("score")),
    ]
        .into_iter()
        .collect();
    let collector = get_collector(agg_req_1);
    let searcher = reader.searcher();
    let agg_res: AggregationResults = searcher.search(&term_query, &collector).unwrap();
    let res: Value = serde_json::from_str(&serde_json::to_string(&agg_res)?)?;
    assert_eq!(res["average"] ["value"], 12.142857142857142);
    assert_eq!(
        res["range"] ["buckets"], json!([{ "key" : "*-3", "doc_count" : 1, "to" : 3.0 },
        { "key" : "3-7", "doc_count" : 2, "from" : 3.0, "to" : 7.0 }, { "key" : "7-20",
        "doc_count" : 3, "from" : 7.0, "to" : 20.0 }, { "key" : "20-*", "doc_count" : 1,
        "from" : 20.0 }])
    );
    Ok(())
}
#[test]
fn test_aggregation_level1() -> crate::Result<()> {
    let index = get_test_index_2_segments(true)?;
    let reader = index.reader()?;
    let text_field = reader.searcher().schema().get_field("text").unwrap();
    let term_query = TermQuery::new(
        Term::from_field_text(text_field, "cool"),
        IndexRecordOption::Basic,
    );
    let range_agg = |field_name: &str| -> Aggregation {
        serde_json::from_value(
                json!(
                    { "range" : { "field" : field_name, "ranges" : [{ "from" : 3.0f64,
                    "to" : 7.0f64 }, { "from" : 7.0f64, "to" : 20.0f64 }] } }
                ),
            )
            .unwrap()
    };
    let agg_req_1: Aggregations = vec![
        ("average_i64".to_string(), get_avg_req("score_i64")), ("average_f64"
        .to_string(), get_avg_req("score_f64")), ("average".to_string(),
        get_avg_req("score")), ("range".to_string(), range_agg("score")), ("rangef64"
        .to_string(), range_agg("score_f64")), ("rangei64".to_string(),
        range_agg("score_i64")),
    ]
        .into_iter()
        .collect();
    let collector = get_collector(agg_req_1);
    let searcher = reader.searcher();
    let agg_res: AggregationResults = searcher.search(&term_query, &collector).unwrap();
    let res: Value = serde_json::from_str(&serde_json::to_string(&agg_res)?)?;
    assert_eq!(res["average"] ["value"], 12.142857142857142);
    assert_eq!(res["average_f64"] ["value"], 12.214285714285714);
    assert_eq!(res["average_i64"] ["value"], 12.142857142857142);
    assert_eq!(
        res["range"] ["buckets"], json!([{ "key" : "*-3", "doc_count" : 1, "to" : 3.0 },
        { "key" : "3-7", "doc_count" : 2, "from" : 3.0, "to" : 7.0 }, { "key" : "7-20",
        "doc_count" : 3, "from" : 7.0, "to" : 20.0 }, { "key" : "20-*", "doc_count" : 1,
        "from" : 20.0 }])
    );
    Ok(())
}
fn test_aggregation_level2(
    merge_segments: bool,
    use_distributed_collector: bool,
) -> crate::Result<()> {
    panic!("STUB: not implemented");
}
#[test]
fn test_aggregation_level2_multi_segments() -> crate::Result<()> {
    test_aggregation_level2(false, false)
}
#[test]
fn test_aggregation_level2_single_segment() -> crate::Result<()> {
    test_aggregation_level2(true, false)
}
#[test]
fn test_aggregation_level2_multi_segments_distributed_collector() -> crate::Result<()> {
    test_aggregation_level2(false, true)
}
#[test]
fn test_aggregation_level2_single_segment_distributed_collector() -> crate::Result<()> {
    test_aggregation_level2(true, true)
}
#[test]
fn test_aggregation_invalid_requests() -> crate::Result<()> {
    let index = get_test_index_2_segments(false)?;
    let reader = index.reader()?;
    let avg_on_field = |field_name: &str| {
        let agg_req_1: Aggregations = serde_json::from_value(
                json!({ "average" : { "avg" : { "field" : field_name, }, } }),
            )
            .unwrap();
        let collector = get_collector(agg_req_1);
        let searcher = reader.searcher();
        searcher.search(&AllQuery, &collector)
    };
    let agg_res = avg_on_field("dummy_text").unwrap_err();
    assert_eq!(
        format!("{agg_res:?}"),
        r#"InvalidArgument("Field \"dummy_text\" is not configured as fast field")"#
    );
    let agg_req_1: Result<Aggregations, serde_json::Error> = serde_json::from_value(
        json!({ "average" : { "avg" : { "fieldd" : "a", }, } }),
    );
    assert_eq!(agg_req_1.is_err(), true);
    assert_eq!(agg_req_1.unwrap_err().to_string(), "missing field `field`");
    let agg_req_1: Result<Aggregations, serde_json::Error> = serde_json::from_value(
        json!({ "average" : { "doesnotmatchanyagg" : { "field" : "a", }, } }),
    );
    assert_eq!(agg_req_1.is_err(), true);
    assert!(
        agg_req_1.unwrap_err().to_string()
        .contains("unknown variant `doesnotmatchanyagg`, expected one of")
    );
    Ok(())
}
#[test]
fn test_aggregation_on_json_object() {
    let mut schema_builder = Schema::builder();
    let json = schema_builder.add_json_field("json", FAST);
    let schema = schema_builder.build();
    let index = Index::create_in_ram(schema);
    let mut index_writer: IndexWriter = index.writer_for_tests().unwrap();
    index_writer.add_document(doc!(json => json!({ "color" : "red" }))).unwrap();
    index_writer.add_document(doc!(json => json!({ "color" : "red" }))).unwrap();
    index_writer.add_document(doc!(json => json!({ "color" : "blue" }))).unwrap();
    index_writer.commit().unwrap();
    let reader = index.reader().unwrap();
    let searcher = reader.searcher();
    let agg: Aggregations = serde_json::from_value(
            json!({ "jsonagg" : { "terms" : { "field" : "json.color", } } }),
        )
        .unwrap();
    let aggregation_collector = get_collector(agg);
    let aggregation_results = searcher
        .search(&AllQuery, &aggregation_collector)
        .unwrap();
    let aggregation_res_json = serde_json::to_value(aggregation_results).unwrap();
    assert_eq!(
        & aggregation_res_json, & serde_json::json!({ "jsonagg" : { "buckets" : [{
        "doc_count" : 2, "key" : "red" }, { "doc_count" : 1, "key" : "blue" },],
        "doc_count_error_upper_bound" : 0, "sum_other_doc_count" : 0 } })
    );
}
#[test]
fn test_aggregation_on_nested_json_object() {
    let mut schema_builder = Schema::builder();
    let json = schema_builder.add_json_field("json.blub", FAST);
    let schema = schema_builder.build();
    let index = Index::create_in_ram(schema);
    let mut index_writer: IndexWriter = index.writer_for_tests().unwrap();
    index_writer
        .add_document(
            doc!(json => json!({ "color.dot" : "red", "color" : { "nested" : "red" } })),
        )
        .unwrap();
    index_writer
        .add_document(
            doc!(
                json => json!({ "color.dot" : "blue", "color" : { "nested" : "blue" } })
            ),
        )
        .unwrap();
    index_writer
        .add_document(
            doc!(
                json => json!({ "color.dot" : "blue", "color" : { "nested" : "blue" } })
            ),
        )
        .unwrap();
    index_writer.commit().unwrap();
    let reader = index.reader().unwrap();
    let searcher = reader.searcher();
    let agg: Aggregations = serde_json::from_value(
            json!(
                { "jsonagg1" : { "terms" : { "field" : "json\\.blub.color\\.dot", } },
                "jsonagg2" : { "terms" : { "field" : "json\\.blub.color.nested", } } }
            ),
        )
        .unwrap();
    let aggregation_collector = get_collector(agg);
    let aggregation_results = searcher
        .search(&AllQuery, &aggregation_collector)
        .unwrap();
    let aggregation_res_json = serde_json::to_value(aggregation_results).unwrap();
    assert_eq!(
        & aggregation_res_json, & serde_json::json!({ "jsonagg1" : { "buckets" : [{
        "doc_count" : 2, "key" : "blue" }, { "doc_count" : 1, "key" : "red" }],
        "doc_count_error_upper_bound" : 0, "sum_other_doc_count" : 0 }, "jsonagg2" : {
        "buckets" : [{ "doc_count" : 2, "key" : "blue" }, { "doc_count" : 1, "key" :
        "red" }], "doc_count_error_upper_bound" : 0, "sum_other_doc_count" : 0 } })
    );
}
#[test]
fn test_aggregation_on_json_object_empty_columns() {
    let mut schema_builder = Schema::builder();
    let json = schema_builder.add_json_field("json", FAST);
    let schema = schema_builder.build();
    let index = Index::create_in_ram(schema);
    let mut index_writer: IndexWriter = index.writer_for_tests().unwrap();
    index_writer.add_document(doc!(json => json!({ "price" : 10.0 }))).unwrap();
    index_writer.commit().unwrap();
    index_writer.add_document(doc!(json => json!({ "color" : "blue" }))).unwrap();
    index_writer.commit().unwrap();
    index_writer
        .add_document(doc!(json => json!({ "color" : "red", "price" : 10.0 })))
        .unwrap();
    index_writer
        .add_document(doc!(json => json!({ "color" : "red", "price" : 10.0 })))
        .unwrap();
    index_writer
        .add_document(doc!(json => json!({ "color" : "green", "price" : 20.0 })))
        .unwrap();
    index_writer
        .add_document(doc!(json => json!({ "color" : "green", "price" : 20.0 })))
        .unwrap();
    index_writer
        .add_document(doc!(json => json!({ "color" : "green", "price" : 20.0 })))
        .unwrap();
    index_writer.commit().unwrap();
    let reader = index.reader().unwrap();
    let searcher = reader.searcher();
    let agg: Aggregations = serde_json::from_value(
            json!({ "jsonagg" : { "terms" : { "field" : "json.color", } } }),
        )
        .unwrap();
    let aggregation_collector = get_collector(agg);
    let aggregation_results = searcher
        .search(&AllQuery, &aggregation_collector)
        .unwrap();
    let aggregation_res_json = serde_json::to_value(aggregation_results).unwrap();
    assert_eq!(
        & aggregation_res_json, & serde_json::json!({ "jsonagg" : { "buckets" : [{
        "doc_count" : 3, "key" : "green" }, { "doc_count" : 2, "key" : "red" }, {
        "doc_count" : 1, "key" : "blue" }], "doc_count_error_upper_bound" : 0,
        "sum_other_doc_count" : 0 } })
    );
    let agg_req_str = r#"
    {
      "jsonagg": {
        "aggs": {
          "min_price": { "min": { "field": "json.price" } }
        },
        "terms": {
          "field": "json.color",
          "order": { "min_price": "desc" }
        }
      }
    } "#;
    let agg: Aggregations = serde_json::from_str(agg_req_str).unwrap();
    let aggregation_collector = get_collector(agg);
    let aggregation_results = searcher
        .search(&AllQuery, &aggregation_collector)
        .unwrap();
    let aggregation_res_json = serde_json::to_value(aggregation_results).unwrap();
    assert_eq!(
        & aggregation_res_json, & serde_json::json!({ "jsonagg" : { "buckets" : [{ "key"
        : "green", "doc_count" : 3, "min_price" : { "value" : 20.0 } }, { "key" : "red",
        "doc_count" : 2, "min_price" : { "value" : 10.0 } }, { "key" : "blue",
        "doc_count" : 1, "min_price" : { "value" : null } }], "sum_other_doc_count" : 0 }
        })
    );
}
#[test]
fn test_aggregation_on_json_object_mixed_types() {
    let mut schema_builder = Schema::builder();
    let json = schema_builder.add_json_field("json", FAST);
    let schema = schema_builder.build();
    let index = Index::create_in_ram(schema);
    let mut index_writer: IndexWriter = index.writer_for_tests().unwrap();
    index_writer
        .add_document(doc!(json => json!({ "mixed_type" : 10.0, "mixed_price" : 10.0 })))
        .unwrap();
    index_writer.commit().unwrap();
    index_writer
        .add_document(
            doc!(json => json!({ "mixed_type" : "blue", "mixed_price" : 5.0 })),
        )
        .unwrap();
    index_writer
        .add_document(
            doc!(json => json!({ "mixed_type" : "blue", "mixed_price" : 5.0 })),
        )
        .unwrap();
    index_writer
        .add_document(
            doc!(json => json!({ "mixed_type" : "blue", "mixed_price" : 5.0 })),
        )
        .unwrap();
    index_writer.commit().unwrap();
    index_writer
        .add_document(
            doc!(json => json!({ "mixed_type" : true, "mixed_price" : "no_price" })),
        )
        .unwrap();
    index_writer.commit().unwrap();
    index_writer
        .add_document(doc!(json => json!({ "mixed_type" : "red", "mixed_price" : 1.0 })))
        .unwrap();
    index_writer
        .add_document(doc!(json => json!({ "mixed_type" : "red", "mixed_price" : 1.0 })))
        .unwrap();
    index_writer
        .add_document(
            doc!(json => json!({ "mixed_type" : - 20.5, "mixed_price" : - 20.5 })),
        )
        .unwrap();
    index_writer
        .add_document(
            doc!(json => json!({ "mixed_type" : true, "mixed_price" : "no_price" })),
        )
        .unwrap();
    index_writer.commit().unwrap();
    let agg_req_str = r#"
    {
        "termagg": {
            "terms": {
                "field": "json.mixed_type",
                "order": { "min_price": "desc" }
            },
            "aggs": {
                "min_price": { "min": { "field": "json.mixed_price" } }
            }
        },
        "rangeagg": {
            "range": {
                "field": "json.mixed_type",
                "ranges": [
                    { "to": 3.0 },
                    { "from": 19.0, "to": 20.0 },
                    { "from": 20.0 }
                ]
            },
            "aggs": {
                "average_in_range": { "avg": { "field": "json.mixed_type" } }
            }
        }
    } "#;
    let agg: Aggregations = serde_json::from_str(agg_req_str).unwrap();
    let aggregation_collector = get_collector(agg);
    let reader = index.reader().unwrap();
    let searcher = reader.searcher();
    let aggregation_results = searcher
        .search(&AllQuery, &aggregation_collector)
        .unwrap();
    let aggregation_res_json = serde_json::to_value(aggregation_results).unwrap();
    use pretty_assertions::assert_eq;
    assert_eq!(
        & aggregation_res_json, & serde_json::json!({ "rangeagg" : { "buckets" : [{
        "average_in_range" : { "value" : - 20.5 }, "doc_count" : 1, "key" : "*-3", "to" :
        3.0 }, { "average_in_range" : { "value" : 10.0 }, "doc_count" : 1, "from" : 3.0,
        "key" : "3-19", "to" : 19.0 }, { "average_in_range" : { "value" : null },
        "doc_count" : 0, "from" : 19.0, "key" : "19-20", "to" : 20.0 }, {
        "average_in_range" : { "value" : null }, "doc_count" : 0, "from" : 20.0, "key" :
        "20-*" }] }, "termagg" : { "buckets" : [{ "doc_count" : 1, "key" : 10,
        "min_price" : { "value" : 10.0 } }, { "doc_count" : 3, "key" : "blue",
        "min_price" : { "value" : 5.0 } }, { "doc_count" : 2, "key" : "red", "min_price"
        : { "value" : 1.0 } }, { "doc_count" : 1, "key" : - 20.5, "min_price" : { "value"
        : - 20.5 } }, { "doc_count" : 2, "key" : 1, "key_as_string" : "true", "min_price"
        : { "value" : null } },], "sum_other_doc_count" : 0 } })
    );
}
#[test]
fn test_aggregation_on_json_object_mixed_numerical_segments() {
    let mut schema_builder = Schema::builder();
    let json = schema_builder.add_json_field("json", FAST);
    let schema = schema_builder.build();
    let index = Index::create_in_ram(schema);
    let mut index_writer: IndexWriter = index.writer_for_tests().unwrap();
    index_writer.add_document(doc!(json => json!({ "mixed_price" : 10.5 }))).unwrap();
    index_writer.add_document(doc!(json => json!({ "mixed_price" : 10 }))).unwrap();
    index_writer.commit().unwrap();
    index_writer.add_document(doc!(json => json!({ "mixed_price" : 10 }))).unwrap();
    index_writer.commit().unwrap();
    index_writer.commit().unwrap();
    let agg_req_str = r#"
    {
        "termagg": {
            "terms": {
                "field": "json.mixed_price"
            }
        }
    } "#;
    let agg: Aggregations = serde_json::from_str(agg_req_str).unwrap();
    let aggregation_collector = get_collector(agg);
    let reader = index.reader().unwrap();
    let searcher = reader.searcher();
    let aggregation_results = searcher
        .search(&AllQuery, &aggregation_collector)
        .unwrap();
    let aggregation_res_json = serde_json::to_value(aggregation_results).unwrap();
    use pretty_assertions::assert_eq;
    assert_eq!(
        & aggregation_res_json, & serde_json::json!({ "termagg" : { "buckets" : [{
        "doc_count" : 2, "key" : 10 }, { "doc_count" : 1, "key" : 10.5 },],
        "doc_count_error_upper_bound" : 0, "sum_other_doc_count" : 0 } })
    );
}
#[test]
fn test_aggregation_field_validation_helper() {
    let index = get_test_index_2_segments(false).unwrap();
    let reader = index.reader().unwrap();
    let searcher = reader.searcher();
    let segment_reader = searcher.segment_reader(0);
    let agg_req: Aggregations = serde_json::from_str(
            r#"{
        "avg_test": {
            "avg": { "field": "nonexistent_field" }
        }
    }"#,
        )
        .unwrap();
    let result = crate::aggregation::agg_req::validate_aggregation_fields_exist(
        &agg_req,
        segment_reader,
    );
    assert!(result.is_err());
    match result {
        Err(crate::TantivyError::FieldNotFound(field_name)) => {
            assert_eq!(field_name, "nonexistent_field");
        }
        _ => panic!("Expected FieldNotFound error, got: {:?}", result),
    }
    let agg_req: Aggregations = serde_json::from_str(
            r#"{
        "avg_test": {
            "avg": { "field": "score" }
        }
    }"#,
        )
        .unwrap();
    let result = crate::aggregation::agg_req::validate_aggregation_fields_exist(
        &agg_req,
        segment_reader,
    );
    assert!(result.is_ok());
}
