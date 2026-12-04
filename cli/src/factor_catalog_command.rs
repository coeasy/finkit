use finkit::factors::builtin::{factor_library, LIBRARY_NAMES};
use serde_json::{json, Value};
use std::collections::BTreeSet;

/// Print the versioned inventory of research APIs callable from the CLI.
pub(super) fn run() -> Result<(), String> {
    let mut libraries = Vec::with_capacity(LIBRARY_NAMES.len());
    for &name in LIBRARY_NAMES {
        let library = factor_library(name).map_err(|error| error.to_string())?;
        let entries = library
            .names()
            .map(|entry_name| {
                let metadata = library
                    .describe(entry_name)
                    .expect("every public factor name has metadata");
                json!({
                    "name": metadata.name,
                    "input_fields": metadata.dependencies,
                    "requires_panel": metadata.requires_panel,
                })
            })
            .collect::<Vec<_>>();
        let input_fields = entries
            .iter()
            .filter_map(|entry| entry.get("input_fields").and_then(Value::as_array))
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect::<BTreeSet<_>>();
        let rights_status = match name {
            "worldquant101" | "gtja_alpha191" => "redistribution_unconfirmed",
            _ => "source_specific_review",
        };
        libraries.push(json!({
            "id": format!("factor_library/{name}"),
            "name": name,
            "availability": "callable",
            "api": "factor-panel --library <name> --factor <factor>",
            "batch_api": "factor-panel --library <name> --all",
            "factor_count": entries.len(),
            "input_fields": input_fields,
            "entries": entries,
            "rights_status": rights_status,
        }));
    }

    let alpha158_names = finkit::factors::builtin::alpha158::EXPRESSIONS
        .iter()
        .map(|(name, _)| *name)
        .collect::<Vec<_>>();
    let alpha360_names = finkit::features::alpha360_names();
    let feature_sets = vec![
        json!({
            "id": "feature_set/alpha158",
            "name": "alpha158",
            "availability": "callable",
            "api": "features alpha158",
            "column_count": alpha158_names.len(),
            "columns": alpha158_names,
            "input_fields": ["open", "high", "low", "close", "vwap", "volume"],
            "output_axis": "time_by_feature",
            "source": "https://github.com/microsoft/qlib",
        }),
        json!({
            "id": "feature_set/alpha360",
            "name": "alpha360",
            "availability": "callable",
            "api": "features alpha360",
            "column_count": alpha360_names.len(),
            "columns": alpha360_names,
            "input_fields": ["open", "high", "low", "close", "vwap", "volume"],
            "output_axis": "time_by_feature",
            "source": "https://github.com/microsoft/qlib",
        }),
    ];

    let factor_models = finkit::factor_models::factor_model_specs()
        .iter()
        .map(|model| {
            json!({
                "id": model.id,
                "name": model.name,
                "factor_columns": model.factors,
                "source": model.source,
                "dependent_returns_are_excess": model.dependent_returns_are_excess,
                "availability": "callable_with_factor_returns",
            })
        })
        .collect::<Vec<_>>();

    let payload = json!({
        "schema_version": 1,
        "scope": "CLI-callable research APIs; dataset readers are listed by Python factor_catalog()",
        "axis_contracts": {
            "feature_set": "time_by_feature",
            "factor_library_panel": "time_by_symbol",
            "factor_model": "aligned_return_observations_by_factor_columns",
        },
        "json_panel_contract": "factor.panel.v1",
        "factor_libraries": libraries,
        "feature_sets": feature_sets,
        "factor_models": factor_models,
        "research_boundary": "Computes features, factor values, and return exposures; does not claim paper portfolio returns or backtest results.",
    });
    let output = serde_json::to_string_pretty(&payload).map_err(|error| error.to_string())?;
    println!("{output}");
    Ok(())
}
