//! Coverage contract and panel smoke test for the experimental GTJA Alpha191 catalog.

use finkit::factors::builtin::{factor_library, gtja_alpha191};
use finkit::factors::panel::FactorPanel;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Deserialize)]
struct FormulaContract {
    count: usize,
    source_count: usize,
    withheld: Vec<String>,
    formulas: BTreeMap<String, String>,
}

fn formulas() -> FormulaContract {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("tests")
        .join("golden")
        .join("gtja_alpha191")
        .join("formulas_v1.json");
    let raw = std::fs::read_to_string(&path)
        .unwrap_or_else(|err| panic!("read {}: {err}", path.display()));
    serde_json::from_str(&raw).expect("parse the GTJA Alpha191 formula contract")
}

#[test]
fn the_formula_contract_covers_every_number_once() {
    let contract = formulas();
    assert_eq!(contract.count, 185);
    assert_eq!(contract.source_count, 191);
    assert_eq!(contract.withheld.len(), 6);
    assert_eq!(contract.formulas.len(), contract.count);
    assert_eq!(gtja_alpha191::FORMULA_COUNT, contract.count);
    assert_eq!(gtja_alpha191::SOURCE_FORMULA_COUNT, contract.source_count);
    assert_eq!(gtja_alpha191::FORMULAS.len(), contract.count);

    let library = factor_library("gtja_alpha191").expect("catalog builds");
    assert_eq!(library.len(), contract.count);
    assert_eq!(library.panel_only_names().count(), contract.count);
    for withheld in &contract.withheld {
        assert!(
            library.describe(withheld).is_none(),
            "{withheld} is withheld"
        );
    }
    for (name, expression) in &contract.formulas {
        let metadata = library
            .describe(name)
            .unwrap_or_else(|| panic!("missing {name}"));
        assert_eq!(metadata.expression, *expression);
        assert!(library.get(name).is_none(), "{name} is panel-only");
    }
}

#[test]
fn every_catalog_formula_runs_on_the_documented_panel_fields() {
    const ROWS: usize = 520;
    const COLS: usize = 8;

    let timestamps: Vec<i64> = (0..ROWS as i64).collect();
    let symbol_names: Vec<String> = (0..COLS).map(|i| format!("S{i:02}")).collect();
    let symbols: Vec<&str> = symbol_names.iter().map(String::as_str).collect();
    let mut open = Vec::with_capacity(ROWS * COLS);
    let mut high = Vec::with_capacity(ROWS * COLS);
    let mut low = Vec::with_capacity(ROWS * COLS);
    let mut close = Vec::with_capacity(ROWS * COLS);
    let mut volume = Vec::with_capacity(ROWS * COLS);
    let mut vwap = Vec::with_capacity(ROWS * COLS);
    let mut index_open = Vec::with_capacity(ROWS * COLS);
    let mut index_close = Vec::with_capacity(ROWS * COLS);
    let mut market = Vec::with_capacity(ROWS * COLS);
    let mut size = Vec::with_capacity(ROWS * COLS);
    let mut value = Vec::with_capacity(ROWS * COLS);

    for time in 0..ROWS {
        for symbol in 0..COLS {
            let time = time as f64;
            let symbol = symbol as f64;
            let phase = time * 0.073 + symbol * 1.17;
            // A deterministic, high-entropy fixture keeps cross-sectional and
            // time-series ranks moving so nested rank/correlation formulas do
            // not become undefined merely because the test data is too smooth.
            let noise = |salt: f64| {
                let value = ((time + 1.0) * (symbol + salt) * 12.9898
                    + (time * 78.233 + symbol * salt * 4.17).sin() * 37.719)
                    .sin()
                    * 43_758.5453;
                value.fract().abs()
            };
            let price_noise = noise(3.0);
            let volume_noise = noise(7.0);
            let c = 100.0 + time * 0.01 + phase.sin() * 2.0 + price_noise * 10.0;
            let o = c * (1.0 + 0.007 * (time * 0.097 + symbol * 2.3).cos());
            let h = o.max(c) * 1.012;
            let l = o.min(c) * 0.988;
            let vol = 5_000.0 + volume_noise * 30_000.0;
            let price = (o + h + l + c) * 0.25;

            open.push(o);
            high.push(h);
            low.push(l);
            close.push(c);
            volume.push(vol);
            vwap.push(price);
            let index = 2_500.0 + time * 0.1 + (time * 0.04).sin() * 10.0;
            index_open.push(index * (1.0 + 0.002 * (time * 0.1).cos()));
            index_close.push(index);
            market.push(0.001 * (phase * 0.7).sin());
            size.push(0.002 * (phase * 1.1).cos());
            value.push(0.0015 * (phase * 0.9).sin());
        }
    }

    let panel = FactorPanel::new(
        &timestamps,
        &symbols,
        &[
            ("open", &open),
            ("high", &high),
            ("low", &low),
            ("close", &close),
            ("volume", &volume),
            ("vwap", &vwap),
            ("index_open", &index_open),
            ("index_close", &index_close),
            ("mkt", &market),
            ("smb", &size),
            ("hml", &value),
        ],
    )
    .expect("construct documented GTJA input panel");

    let results = factor_library("gtja_alpha191")
        .expect("catalog builds")
        .evaluate_all_panel(&panel)
        .expect("all formulas evaluate when their required fields are supplied");
    assert_eq!(results.len(), gtja_alpha191::FORMULA_COUNT);
    let mut all_nan = Vec::new();
    for (name, result) in results {
        assert_eq!(result.timestamps.len(), ROWS, "{name}");
        assert_eq!(result.symbols.len(), COLS, "{name}");
        assert_eq!(result.values.len(), ROWS * COLS, "{name}");
        if !result.values.iter().any(|value| value.is_finite()) {
            all_nan.push(name);
        }
    }
    assert!(all_nan.is_empty(), "formulas were all NaN: {all_nan:?}");
}

#[test]
fn alpha2_matches_the_hand_calculated_time_series_reference() {
    let timestamps = [1, 2, 3, 4];
    let symbols = ["A", "B", "C"];
    let close = [
        10.0, 20.0, 7.0, 11.0, 19.0, 7.5, 9.0, 21.0, 7.0, 11.0, 20.0, 6.5,
    ];
    let high = [
        12.0, 22.0, 9.0, 12.0, 22.0, 9.0, 12.0, 22.0, 9.0, 12.0, 22.0, 9.0,
    ];
    let low = [
        8.0, 18.0, 5.0, 8.0, 18.0, 5.0, 8.0, 18.0, 5.0, 8.0, 18.0, 5.0,
    ];
    let panel = FactorPanel::new(
        &timestamps,
        &symbols,
        &[("close", &close), ("high", &high), ("low", &low)],
    )
    .unwrap();

    let result = factor_library("gtja_alpha191")
        .unwrap()
        .evaluate_panel("Alpha2", &panel)
        .unwrap();

    // Alpha2 = -DELTA(((CLOSE-LOW)-(HIGH-CLOSE))/(HIGH-LOW), 1).
    // Hand-calculated normalized close locations are A=[0,.5,-.5,.5],
    // B=[0,-.5,.5,0], C=[0,.25,0,-.25].
    assert!(result.values[0..3].iter().all(|value| value.is_nan()));
    let expected = [[-0.5, 0.5, -0.25], [1.0, -1.0, 0.25], [-1.0, 0.5, 0.25]];
    for (row, expected_row) in expected.iter().enumerate() {
        for (column, expected_value) in expected_row.iter().enumerate() {
            assert_eq!(result.get(row + 1, column), Some(*expected_value));
        }
    }
}
