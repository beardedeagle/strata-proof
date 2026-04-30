#![forbid(unsafe_code)]

use strata_harness::{full_target_expected_outputs, repo_root, write_output_file};

fn main() {
    let root = repo_root();
    for (relative, contents) in full_target_expected_outputs() {
        write_output_file(root.join(relative), contents);
    }
}
