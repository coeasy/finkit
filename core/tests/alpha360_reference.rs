//! Fixed matrix reference for the pinned Qlib Alpha360 expression contract.

use finkit::features::{alpha360, alpha360_names};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Deserialize)]
struct Contract {
    reference: Reference,
    rows: usize,
    columns: usize,
    market: BTreeMap<String, Vec<f64>>,
    expected: Vec<Vec<Option<f64>>>,
}

#[derive(Deserialize)]
struct Reference {
    project: String,
    commit: String,
    file: String,
}

fn contract() -> Contract {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("tests")
        .join("golden")
        .join("alpha360")
        .join("reference_v1.json");
    let raw = std::fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("read {}: {err}", path.display()));
    serde_json::from_str(&raw).expect("parse the pinned Alpha360 reference contract")
}

#[test]
fn every_cell_matches_the_pinned_qlib_expression_reference() {
    let contract = contract();
    assert_eq!(contract.reference.project, "Microsoft Qlib");
    assert_eq!(
        contract.reference.commit,
        "54355232463878d2eebb91fe0ee5fa7fa1f5976c"
    );
    assert_eq!(contract.reference.file, "qlib/contrib/data/loader.py");
    assert_eq!(contract.expected.len(), contract.rows);
    assert!(contract
        .expected
        .iter()
        .all(|row| row.len() == contract.columns));

    let matrix = alpha360(
        &contract.market["open"],
        &contract.market["high"],
        &contract.market["low"],
        &contract.market["close"],
        &contract.market["vwap"],
        &contract.market["volume"],
    )
    .expect("Alpha360 matrix builds");

    assert_eq!(matrix.rows(), contract.rows);
    assert_eq!(matrix.cols(), contract.columns);
    assert_eq!(
        matrix.column_names(),
        alpha360_names()
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>()
    );
    for (column, name) in matrix.column_names().iter().enumerate() {
        let actual = matrix.column(column);
        for (row, expected) in contract.expected.iter().enumerate() {
            match expected[column] {
                Some(reference) => {
                    let value = actual[row];
                    assert!(
                        value.is_finite(),
                        "{name} row {row}: expected {reference}, got {value}"
                    );
                    let tolerance = 2e-15 * reference.abs().max(1.0);
                    assert!(
                        (value - reference).abs() <= tolerance,
                        "{name} row {row}: expected {reference:.17e}, got {value:.17e}"
                    );
                }
                None => assert!(actual[row].is_nan(), "{name} row {row}: expected NaN"),
            }
        }
    }
}
