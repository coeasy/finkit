use assert_cmd::Command;
use serde_json::Value;

#[test]
fn factor_catalog_cli_lists_callable_libraries_without_formula_bodies() {
    let output = Command::cargo_bin("finkit-cli")
        .expect("finkit binary")
        .arg("factor-catalog")
        .output()
        .expect("run factor catalog CLI");
    assert!(
        output.status.success(),
        "factor catalog failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let catalog: Value = serde_json::from_slice(&output.stdout).expect("valid catalog JSON");
    assert_eq!(catalog["schema_version"], 1);
    assert_eq!(catalog["json_panel_contract"], "factor.panel.v1");

    let libraries = catalog["factor_libraries"]
        .as_array()
        .expect("factor libraries");
    let gtja = libraries
        .iter()
        .find(|entry| entry["name"] == "gtja_alpha191")
        .expect("GTJA Alpha191 is discoverable");
    assert_eq!(gtja["factor_count"], 191);
    assert_eq!(gtja["rights_status"], "redistribution_unconfirmed");
    assert_eq!(gtja["batch_api"], "factor-panel --library <name> --all");
    assert_eq!(gtja["entries"][0]["name"], "Alpha1");
    assert!(gtja["entries"][0].get("input_fields").is_some());
    assert!(gtja["entries"][0].get("requires_panel").is_some());
    assert!(gtja["entries"][0].get("expression").is_none());

    let features = catalog["feature_sets"].as_array().expect("feature sets");
    let alpha360 = features
        .iter()
        .find(|entry| entry["name"] == "alpha360")
        .expect("Alpha360 is discoverable");
    assert_eq!(alpha360["column_count"], 360);
    assert_eq!(alpha360["output_axis"], "time_by_feature");
    assert!(catalog["factor_models"]
        .as_array()
        .expect("factor models")
        .iter()
        .any(|entry| entry["id"] == "hou_xue_zhang_q5"));
}
