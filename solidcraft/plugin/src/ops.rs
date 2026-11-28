//! The plugin's entries: Create, Apply and Edit, and the recipes they keep in the design.

use crate::build::{Builder, Frame, mm, next_prefix};
use crate::error::{Error, Host, Result};
use crate::faces::{self, add, scale};
use crate::spec::{Spec, Style};
use serde_json::{Map, Value, json};

/// The plugin's data in the design: `{"operations": {"PT1": {entry, params, bodies, group,
/// parameters, features}}}`.
fn operations<H: Host>(host: &mut H) -> Result<Map<String, Value>> {
    let reply = host.run("storage.get", json!({}))?;
    Ok(reply["document"]["operations"]
        .as_object()
        .cloned()
        .unwrap_or_default())
}

fn without_replace(params: &Value) -> Value {
    let mut p = params.clone();
    if let Some(m) = p.as_object_mut() {
        m.remove("replace");
    }
    p
}

/// Remove an earlier operation's features and parameters so it can be rebuilt under its
/// own prefix. The caller's whole run is one undo step, so a failure restores it.
fn remove_operation<H: Host>(host: &mut H, prefix: &str) -> Result<Value> {
    let ops = operations(host)?;
    let op = ops.get(prefix).cloned().ok_or_else(|| {
        Error::invalid(
            "replace",
            &format!("{prefix} is not a Printable Threads operation in this design."),
        )
    })?;
    if !op["group"].is_null() {
        host.run("timeline.delete", json!({"groups": [op["group"]]}))?;
    } else if let Some(features) = op["features"].as_array().filter(|f| !f.is_empty()) {
        host.run("timeline.delete", json!({"features": features}))?;
    }
    for name in op["parameters"].as_array().into_iter().flatten().rev() {
        host.run("parameters.change", json!({"delete": name}))?;
    }
    Ok(op)
}

fn record<H: Host>(
    host: &mut H,
    b: &str,
    entry: &str,
    params: &Value,
    bodies: &[String],
    group: Value,
    parameters: &[String],
    features: &[String],
    kind: &str,
) -> Result<()> {
    let op = json!({
        "entry": entry, "params": without_replace(params), "bodies": bodies, "group": group,
        "parameters": parameters, "features": features, "kind": kind,
        "plugin_version": env!("CARGO_PKG_VERSION"),
    });
    host.run("storage.patch", json!({"patch": {"operations": {b: op}}}))?;
    Ok(())
}

fn check_closed<H: Host>(host: &mut H, bodies: &[String]) -> Result<()> {
    let reply = host.run("inspect.measure", json!({"bodies": bodies}))?;
    for b in reply["bodies"].as_array().into_iter().flatten() {
        if b["closed"] == json!(false) || b["volume_mm3"].as_f64().is_some_and(|v| v <= 0.0) {
            return Err(Error::Unsupported(format!(
                "{} did not come out as one closed solid. Reduce Section size or tolerance.",
                b["name"].as_str().unwrap_or("A body")
            )));
        }
    }
    Ok(())
}

/// Create a screw, a nut or cap, or a matched pair.
pub fn create<H: Host>(host: &mut H, params: &Value) -> Result<Value> {
    let spec = Spec::from_params(params)?;
    spec.validate()?;
    let prefix = match params["replace"].as_str() {
        Some(p) => {
            remove_operation(host, p)?;
            p.to_string()
        }
        None => {
            let taken: Vec<String> = operations(host)?.keys().cloned().collect();
            next_prefix(host, &taken)?
        }
    };
    host.progress(0.1, "Parameters");
    let mut b = Builder::new(host, spec.clone(), prefix.clone());
    b.create_params()?;
    let mut bodies = vec![];
    if spec.makes_screw() {
        b.host.progress(0.3, "Screw");
        bodies.push(b.screw()?);
    }
    if spec.makes_female() {
        b.host.progress(0.65, "Nut");
        bodies.push(b.female()?);
    }
    let group = b.group("Printable Thread")?;
    let (features, parameters) = (b.features.clone(), b.params.clone());
    check_closed(host, &bodies)?;
    record(
        host,
        &prefix,
        "create",
        params,
        &bodies,
        group,
        &parameters,
        &features,
        "create",
    )?;
    let _ = host.run("view.fit", json!({}));
    Ok(
        json!({"prefix": prefix, "bodies": bodies, "parameters": parameters,
              "major_diameter": spec.major(), "lead": spec.lead()}),
    )
}

/// Thread selected cylindrical faces: shafts get the screw thread, bores the nut thread.
pub fn apply<H: Host>(host: &mut H, params: &Value) -> Result<Value> {
    let replacing = params["replace"].as_str().map(String::from);
    let prefix = match &replacing {
        Some(p) => {
            remove_operation(host, p)?;
            p.clone()
        }
        None => {
            let taken: Vec<String> = operations(host)?.keys().cloned().collect();
            next_prefix(host, &taken)?
        }
    };
    let picks = faces::picks(&params["faces"], "faces")?;
    let tolerance = params["tolerance"].as_f64().unwrap_or(0.2);
    // A stored pick may sit on a bore that an earlier clearance offset grew.
    let slack = if replacing.is_some() {
        tolerance.abs() + 0.05
    } else {
        1e-3
    };
    let cyls = faces::analyse(host, &picks, slack)?;
    let common = faces::common(&cyls)?;

    let mut given = params.as_object().cloned().unwrap_or_default();
    given.insert("diameter".into(), json!(2.0 * common.radius));
    given.insert(
        "output".into(),
        json!(if common.internal { "female" } else { "screw" }),
    );
    given.insert("preset".into(), json!("custom"));
    given.remove("faces");
    let available = common.t1 - common.t0;
    let offset = params["offset"].as_f64().unwrap_or(0.0);
    if offset < 0.0 || offset >= available {
        return Err(Error::invalid(
            "offset",
            &format!(
                "Start offset must be less than the face length ({:.3} mm).",
                available
            ),
        ));
    }
    let wanted = params["length"].as_f64().unwrap_or(0.0);
    let length = if wanted > 0.0 {
        wanted
    } else {
        available - offset
    };
    if length > available - offset + 1e-6 {
        return Err(Error::invalid(
            "length",
            &format!(
                "Thread length exceeds the selected face ({:.3} mm after the offset).",
                available - offset
            ),
        ));
    }
    given.insert("length".into(), json!(length));
    let spec = Spec::from_params(&Value::Object(given))?;
    if spec.diameter < 3.0 {
        return Err(Error::invalid(
            "faces",
            "The selected cylinder is too small to thread.",
        ));
    }
    spec.validate_thread(common.internal)?;

    let reverse = params["reverse"].as_bool().unwrap_or(false);
    let (axis, start) = if reverse {
        (
            scale(common.axis, -1.0),
            add(common.origin, scale(common.axis, common.t1 - offset)),
        )
    } else {
        (
            common.axis,
            add(common.origin, scale(common.axis, common.t0 + offset)),
        )
    };
    let frame = Frame {
        origin: [json!(start[0]), json!(start[1]), json!(start[2])],
        radial: faces::perpendicular(axis),
        axis,
    };
    let mut bodies: Vec<String> = vec![];
    for c in &cyls {
        if !bodies.contains(&c.body) {
            bodies.push(c.body.clone());
        }
    }
    let faces_list: Vec<(String, [f64; 3])> =
        cyls.iter().map(|c| (c.body.clone(), c.point)).collect();

    let mut b = Builder::new(host, spec.clone(), prefix.clone());
    let what = if common.internal {
        "bore diameter (from the selected face)"
    } else {
        "shaft diameter (from the selected face)"
    };
    b.thread_params(what)?;
    b.apply(&frame, common.internal, &faces_list, &bodies)?;
    let title = if common.internal {
        "Printable Thread (bore)"
    } else {
        "Printable Thread (shaft)"
    };
    let group = b.group(title)?;
    let (features, parameters) = (b.features.clone(), b.params.clone());
    check_closed(host, &bodies)?;
    record(
        host,
        &prefix,
        "apply",
        params,
        &bodies,
        group,
        &parameters,
        &features,
        if common.internal { "bore" } else { "shaft" },
    )?;
    Ok(json!({
        "prefix": prefix, "bodies": bodies, "parameters": parameters,
        "kind": if common.internal { "bore" } else { "shaft" },
        "diameter": 2.0 * common.radius, "length": length,
        "mates_with": mate_hint(&spec, common.internal),
    }))
}

fn mate_hint(spec: &Spec, internal: bool) -> String {
    let style = match spec.style {
        Style::Groove => "groove",
        Style::Rib => "rib",
    };
    if internal {
        format!(
            "a {} shaft threaded with the same pitch, section and style ({style})",
            mm(spec.diameter)
        )
    } else {
        format!(
            "a {} bore threaded with the same pitch, section and style ({style})",
            mm(spec.diameter)
        )
    }
}

/// Reopen the form that made a selected body, filled with its recipe.
pub fn edit<H: Host>(host: &mut H, params: &Value) -> Result<Value> {
    // A double-click in the panel's table sends the row's id: the operation's prefix.
    if let Some(row) = params["row"].as_str() {
        let ops = operations(host)?;
        let op = ops
            .get(row)
            .cloned()
            .ok_or_else(|| Error::invalid("row", &format!("{row} is no longer in this design. Refresh the panel.")))?;
        return reopen(host, row, &op);
    }
    let pick = params["thread"]
        .as_array()
        .and_then(|a| a.first())
        .cloned()
        .unwrap_or(Value::Null);
    let body = pick["body"]
        .as_str()
        .or_else(|| pick["name"].as_str())
        .or_else(|| pick.as_str())
        .map(String::from);
    let body =
        body.ok_or_else(|| Error::invalid("thread", "Select a body made by Printable Threads."))?;
    let ops = operations(host)?;
    let found = ops.iter().rev().find(|(_, op)| {
        op["bodies"]
            .as_array()
            .is_some_and(|b| b.iter().any(|n| n.as_str() == Some(&body)))
    });
    let (prefix, op) = found.ok_or_else(|| {
        Error::invalid(
            "thread",
            &format!("{body} was not made by Printable Threads in this design."),
        )
    })?;
    let (prefix, op) = (prefix.clone(), op.clone());
    reopen(host, &prefix, &op)
}

/// Open the form that made `op`, filled with its recipe, to replace it in place.
fn reopen<H: Host>(host: &mut H, prefix: &str, op: &Value) -> Result<Value> {
    let entry = op["entry"].as_str().unwrap_or("create").to_string();
    let mut form = op["params"].clone();
    form["replace"] = json!(prefix);
    if entry == "apply" {
        // Threading split the picked face, so the stored pick no longer names a face. Point it
        // at the current face of the same cylinder; the rebuild finds the original from there.
        let slack = form["tolerance"].as_f64().unwrap_or(0.2).abs() + 0.05;
        if let Some(stored) = form["faces"].as_array().cloned() {
            let mut fresh = vec![];
            for pick in stored {
                fresh.push(faces::refresh_pick(host, &pick, slack)?.unwrap_or(pick));
            }
            form["faces"] = json!(fresh);
        }
    }
    host.open_form(&entry, form)?;
    Ok(json!({"prefix": prefix, "entry": entry, "opened": true}))
}

/// Read-only: the recipes in this design, for agents and scripts.
pub fn list<H: Host>(host: &mut H) -> Result<Value> {
    // Also fills and opens the docked panel, where the host has one.
    crate::panel::refresh(host, true)?;
    let ops = operations(host)?;
    let rows: Vec<Value> = ops
        .iter()
        .map(|(prefix, op)| json!({"prefix": prefix, "entry": op["entry"], "bodies": op["bodies"], "params": op["params"]}))
        .collect();
    Ok(json!({"operations": rows}))
}

pub fn execute<H: Host>(host: &mut H, entry: &str, params: &str) -> Result<Value> {
    let params: Value = if params.trim().is_empty() {
        json!({})
    } else {
        serde_json::from_str(params).map_err(|e| Error::invalid("params", &e.to_string()))?
    };
    match entry {
        "create" => create(host, &params),
        "apply" => apply(host, &params),
        "edit" => edit(host, &params),
        "list" => list(host),
        _ => Err(Error::invalid("entry", &format!("no entry `{entry}`"))),
    }
}
