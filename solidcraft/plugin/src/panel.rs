//! The docked "Printable Threads" panel (`ui@0.1`, SolidCraft 0.50+): a table of the threads
//! in the design with their live parameter values. Double-clicking a row reopens its form.
//!
//! It docks on the left, below the Browser (or on the right), never at the bottom where the
//! History bar is. SolidCraft opens a plugin panel as soon as the plugin sends it data, so only
//! Thread List (and its Refresh button) fill it: the panel stays closed until asked for.
//!
//! One definition feeds both the manifest's `runtime.ui` and the component's
//! `ui-provider.describe`, which must agree.

use crate::error::{Host, Result};
use serde_json::{Value, json};

pub const PANEL: &str = "threads";
pub const TITLE: &str = "Printable Threads";
pub const BIND: &str = "/threads";

/// (key, label, unit)
pub const COLUMNS: &[(&str, &str, Option<&str>)] = &[
    ("name", "Thread", None),
    ("part", "Part", None),
    ("diameter", "Dia.", Some("length")),
    ("pitch", "Pitch", Some("length")),
    ("size", "Size", Some("length")),
    ("tolerance", "Tol.", Some("length")),
];

/// (label, entry)
pub const TOOLBAR: &[(&str, &str)] = &[("Refresh", "list")];

pub const HELP: &str = "Double-click a thread to edit it. Refresh after changes.";

/// The entry a row's edit (double-click) runs.
pub const ON_EDIT: &str = "edit";

/// `runtime.ui` for plugin.json.
pub fn declarations() -> Value {
    let columns: Vec<Value> = COLUMNS.iter().map(|(k, l, u)| json!({"key": k, "label": l, "unit": u})).collect();
    let toolbar: Vec<Value> = TOOLBAR.iter().map(|(l, e)| json!({"label": l, "icon": null, "entry": e})).collect();
    json!({
        "ui_version": 1,
        "panels": [{
            "id": PANEL, "title": TITLE, "zones": ["left", "right"],
            "layout": {"root": 0, "nodes": [
                {"widget": {"group": [1, 2, 3]}},
                {"widget": {"toolbar": toolbar}},
                {"widget": {"table": {"bind": BIND, "row_id": "id", "columns": columns,
                                      "select": "single", "on_select": null, "on_edit": ON_EDIT}}},
                {"widget": {"text": HELP}}
            ]}
        }],
        "workspaces": []
    })
}

/// One table cell.
#[derive(Clone, Debug, PartialEq)]
pub enum Cell {
    Text(String),
    Number(f64),
    Integer(i64),
}

pub type Row = Vec<(&'static str, Cell)>;

fn part(op: &Value) -> String {
    let p = &op["params"];
    if op["entry"] == "apply" {
        return match op["kind"].as_str() {
            Some("bore") => "Bore (nut thread)".into(),
            Some("shaft") => "Shaft (screw thread)".into(),
            _ => "Applied".into(),
        };
    }
    let female = if p["blind"].as_bool().unwrap_or(false) { "cap" } else { "nut" };
    match p["output"].as_str().unwrap_or("pair") {
        "screw" => "Screw".into(),
        "female" | "nut" => format!("{}{}", female[..1].to_uppercase(), &female[1..]),
        _ => format!("Screw + {female}"),
    }
}

/// The table's rows: every recipe in the design, with the current values of its parameters,
/// so edits made in Change Parameters show here too.
pub fn rows<H: Host>(host: &mut H) -> Result<Vec<Row>> {
    let doc = host.run("storage.get", json!({}))?;
    let ops = doc["document"]["operations"].as_object().cloned().unwrap_or_default();
    if ops.is_empty() {
        return Ok(vec![]);
    }
    let params = host.run("parameters.list", json!({"filter": "user"}))?;
    let value = |name: String| -> Option<f64> {
        params["parameters"].as_array()?.iter().find(|p| p["name"] == name.as_str())?["value"].as_f64()
    };
    let mut keys: Vec<&String> = ops.keys().collect();
    keys.sort_by_key(|k| k.trim_start_matches("PT").parse::<u32>().unwrap_or(u32::MAX));
    let mut out = vec![];
    for prefix in keys {
        let op = &ops[prefix];
        let p = |k: &str| value(format!("{prefix}_{k}"));
        let section = match op["params"]["section"].as_str().unwrap_or("circular") {
            "trapezoid" => "Trapezoid",
            _ => "Circular",
        };
        let bodies: Vec<&str> = op["bodies"].as_array().into_iter().flatten().filter_map(|b| b.as_str()).collect();
        let mut row: Row = vec![
            ("id", Cell::Text(prefix.clone())),
            ("name", Cell::Text(prefix.clone())),
            ("part", Cell::Text(part(op))),
            ("section", Cell::Text(section.into())),
            ("starts", Cell::Integer(p("starts").unwrap_or(1.0).round() as i64)),
            ("bodies", Cell::Text(bodies.join(", "))),
        ];
        for key in ["diameter", "pitch", "size", "tolerance"] {
            if let Some(v) = p(key) {
                row.push((key, Cell::Number(v)));
            }
        }
        out.push(row);
    }
    Ok(out)
}

/// Rebuild the panel's table from the design; `show` also opens the panel.
pub fn refresh<H: Host>(host: &mut H, show: bool) -> Result<usize> {
    let rows = rows(host)?;
    let n = rows.len();
    host.panel(&rows, show);
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declarations_name_real_entries() {
        let d = declarations();
        let entries = ["create", "apply", "edit", "list"];
        let table = &d["panels"][0]["layout"]["nodes"][2]["widget"]["table"];
        assert!(entries.contains(&table["on_edit"].as_str().unwrap()));
        for b in d["panels"][0]["layout"]["nodes"][1]["widget"]["toolbar"].as_array().unwrap() {
            assert!(entries.contains(&b["entry"].as_str().unwrap()));
        }
    }

    #[test]
    fn part_names() {
        assert_eq!(part(&json!({"entry": "create", "params": {}})), "Screw + nut");
        assert_eq!(part(&json!({"entry": "create", "params": {"output": "female", "blind": true}})), "Cap");
        assert_eq!(part(&json!({"entry": "apply", "kind": "bore"})), "Bore (nut thread)");
    }
}
