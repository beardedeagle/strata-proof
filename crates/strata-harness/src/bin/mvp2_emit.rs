#![forbid(unsafe_code)]

use std::env;
use std::path::PathBuf;

use strata_harness::{artifact_output_dir, evaluate_mvp_2, write_output_file};

fn main() {
    let output_dir = env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| artifact_output_dir("mvp-2"));

    let (run_result, observability, schema) = evaluate_mvp_2();

    write_output_file(
        output_dir.join("feature-declaration.json"),
        run_result.feature_declaration.informational_json(),
    );
    write_output_file(
        output_dir.join("run-result.json"),
        run_result.informational_json(),
    );
    write_output_file(output_dir.join("observability.jsonl"), observability);
    write_output_file(output_dir.join("observability.schema.json"), schema);
}
