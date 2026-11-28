//! Generates `plugin.json`, so the presets' dialog defaults come from the same table the
//! plugin validates against.

use crate::spec::{PRESETS, Spec};
use serde_json::{Map, Value, json};

pub const ID: &str = "printable-threads";
pub const COMMANDS: &[&str] = &[
    "parameters.list",
    "parameters.change",
    "sketch.create",
    "sketch.circle.center",
    "sketch.line",
    "sketch.arc.three_point",
    "sketch.fillet",
    "sketch.finish",
    "solid.coil",
    "solid.pattern.circular",
    "solid.pattern.rectangular",
    "solid.cylinder",
    "solid.combine",
    "solid.revolve",
    "solid.extrude",
    "solid.move",
    "solid.offset_face",
    "solid.remove",
    "timeline.group",
    "timeline.delete",
    "inspect.measure",
    "model.faces",
    "model.edges",
    "view.pick",
    "view.fit",
    "storage.get",
    "storage.patch",
];

fn num(title: &str, default: f64, min: f64, max: f64, description: &str) -> Value {
    json!({"type": "number", "title": title, "default": default, "minimum": min, "maximum": max,
           "unit": "mm", "description": description})
}

fn choice(title: &str, default: &str, options: &[(&str, &str, &str)], description: &str) -> Value {
    let one_of: Vec<Value> = options
        .iter()
        .map(|(c, t, d)| json!({"const": c, "title": t, "description": d}))
        .collect();
    json!({"type": "string", "title": title, "default": default, "oneOf": one_of, "description": description})
}

fn section(mut v: Value, heading: &str) -> Value {
    v["x-solidcraft-section"] = json!(heading);
    v
}

fn when(mut v: Value, cond: Value) -> Value {
    v["x-solidcraft-visible-when"] = cond;
    v
}

/// The fields every thread shares, Create's and Apply's.
fn thread_fields(props: &mut Map<String, Value>, apply: bool) {
    let d = Spec::default();
    props.insert(
        "style".into(),
        choice(
            "Thread style",
            "groove",
            &[
                ("groove", "Grooved screw, ribbed nut", "Cut a groove into the screw and join an inward rib to the nut. Shafts keep their outside diameter."),
                ("rib", "Ribbed screw, grooved nut", "Join a rib onto the screw and cut a groove into the nut. Shafts grow by the section."),
            ],
            "Which member carries the raised rib. Thread mating parts with the same style.",
        ),
    );
    props.insert(
        "section".into(),
        choice(
            "Section",
            "circular",
            &[
                ("circular", "Circular, on center", "A round section centred on the diameter, like Coil with Section On Center"),
                ("trapezoid", "Rounded trapezoid", "A flat-crested section with rounded crest corners; Section size is its radial height"),
            ],
            "The printable section shape",
        ),
    );
    if !apply {
        props.insert(
            "diameter".into(),
            num("Diameter", d.diameter, 4.0, 150.0, "Circular: the section circle's centre diameter. Trapezoid: the screw's root (rib) or outside (groove) diameter."),
        );
    }
    props.insert(
        "pitch".into(),
        num(
            "Pitch",
            d.pitch,
            0.8,
            12.0,
            "Axial distance between neighbouring ridges. Lead = pitch x starts.",
        ),
    );
    props.insert(
        "size".into(),
        num(
            "Section size",
            d.size,
            0.25,
            8.0,
            "Circle diameter, or trapezoid radial height",
        ),
    );
    props.insert(
        "length".into(),
        num(
            if apply {
                "Length (0 = whole face)"
            } else {
                "Screw length"
            },
            if apply { 0.0 } else { d.length },
            0.0,
            200.0,
            "Threaded length along the axis",
        ),
    );
    props.insert(
        "starts".into(),
        json!({"type": "integer", "title": "Starts", "default": 1, "minimum": 1, "maximum": 4,
               "description": "Intertwined helices; more starts advance faster per turn"}),
    );
    props.insert("left_hand".into(), json!({"type": "boolean", "title": "Left-hand", "default": false, "description": "Tighten counter-clockwise"}));
    props.insert(
        "tolerance".into(),
        json!({"type": "number", "title": "Print tolerance", "default": d.tolerance, "minimum": 0, "maximum": 1, "unit": "mm",
               "description": "Clearance per side on the nut or bore: 0.2 mm widens the bore by 0.4 mm. The screw stays nominal."}),
    );
    props.insert(
        "chamfer".into(),
        json!({"type": "number", "title": "Edge chamfer", "default": d.chamfer, "minimum": 0, "maximum": 1, "unit": "mm",
               "description": "45° bevel where a groove meets the surface, so the edges print cleanly; capped at a tenth of the section size. 0 for none."}),
    );
}

fn preset_defaults(props: &mut Map<String, Value>) {
    for p in PRESETS {
        for (field, value) in p.values {
            if let Some(prop) = props.get_mut(*field) {
                let rules = prop
                    .as_object_mut()
                    .unwrap()
                    .entry("x-solidcraft-defaults")
                    .or_insert_with(|| json!([]));
                rules
                    .as_array_mut()
                    .unwrap()
                    .push(json!({"when": {"field": "preset", "eq": p.id}, "value": value.json()}));
            }
        }
    }
    // A preset-controlled field takes its starting value from the preset's rule alone. A plain
    // `default` would be filled into tool and script calls that omit the field, overriding the
    // preset ({"preset": "small"} would build the 12 mm default).
    for prop in props.values_mut() {
        if let Some(obj) = prop.as_object_mut()
            && obj.contains_key("x-solidcraft-defaults")
        {
            obj.remove("default");
        }
    }
}

fn create_schema() -> Value {
    let d = Spec::default();
    let mut props = Map::new();
    let presets: Vec<(&str, &str, &str)> = PRESETS
        .iter()
        .map(|p| (p.id, p.title, p.description))
        .collect();
    props.insert(
        "preset".into(),
        section(
            choice(
                "Preset",
                "medium",
                &presets,
                "Starting sizes; change any value afterwards",
            ),
            "Thread",
        ),
    );
    props.insert(
        "output".into(),
        choice(
            "Make",
            "pair",
            &[
                ("pair", "Screw and nut", "A matched pair, side by side"),
                ("screw", "Screw only", "The male part"),
                ("female", "Nut or cap only", "The female part"),
            ],
            "What to create",
        ),
    );
    thread_fields(&mut props, false);
    let female = json!({"field": "output", "in": ["pair", "female"]});
    let screw = json!({"field": "output", "in": ["pair", "screw"]});
    props.insert(
        "nut_diameter".into(),
        when(
            section(
                num(
                    "Nut outside diameter",
                    d.nut_diameter,
                    6.0,
                    250.0,
                    "Increase for a thicker wall",
                ),
                "Nut or cap",
            ),
            female.clone(),
        ),
    );
    props.insert(
        "engagement".into(),
        when(
            num(
                "Nut thread length",
                d.engagement,
                0.5,
                200.0,
                "Independent of the screw length",
            ),
            female.clone(),
        ),
    );
    props.insert(
        "blind".into(),
        when(json!({"type": "boolean", "title": "Closed cap", "default": false, "description": "Close one end: a cap or lid instead of a through nut"}), female.clone()),
    );
    props.insert(
        "floor".into(),
        when(
            num(
                "Cap floor",
                d.floor,
                1.0,
                50.0,
                "Thickness of the closed end",
            ),
            json!({"all": [female, {"field": "blind", "eq": true}]}),
        ),
    );
    props.insert(
        "knob".into(),
        when(
            section(
                choice(
                    "Head",
                    "lobed",
                    &[
                        ("lobed", "Lobed knob", "A hand grip with rounded lobes"),
                        ("cylinder", "Round knob", "A plain cylinder"),
                        ("none", "None", "A plain threaded rod"),
                    ],
                    "Grip on the screw",
                ),
                "Screw",
            ),
            screw.clone(),
        ),
    );
    let knob = json!({"all": [screw.clone(), {"field": "knob", "in": ["lobed", "cylinder"]}]});
    props.insert(
        "knob_diameter".into(),
        when(
            num(
                "Knob diameter (0 = automatic)",
                0.0,
                0.0,
                300.0,
                "Automatic follows the thread: max(outside + 2 mm, 1.6 x outside)",
            ),
            knob.clone(),
        ),
    );
    props.insert(
        "knob_height".into(),
        when(
            num(
                "Knob height (0 = automatic)",
                0.0,
                0.0,
                30.0,
                "Automatic follows the thread: 0.3 x outside, 2–12 mm",
            ),
            knob.clone(),
        ),
    );
    props.insert(
        "lobes".into(),
        when(
            json!({"type": "integer", "title": "Lobes", "default": d.lobes, "minimum": 3, "maximum": 12}),
            json!({"all": [screw.clone(), {"field": "knob", "eq": "lobed"}]}),
        ),
    );
    props.insert(
        "entry".into(),
        when(
            num(
                "Entry taper",
                d.entry,
                0.0,
                20.0,
                "Eases the screw's tip; 0 for none",
            ),
            screw,
        ),
    );
    props.insert(
        "x".into(),
        section(
            num(
                "X",
                0.0,
                -10000.0,
                10000.0,
                "Position of the screw (or the female part alone)",
            ),
            "Placement",
        ),
    );
    props.insert(
        "y".into(),
        num("Y", 0.0, -10000.0, 10000.0, "Position along Y"),
    );
    preset_defaults(&mut props);
    json!({
        "type": "object",
        "x-solidcraft-field-order": "declared",
        "x-solidcraft-sections": "collapsible",
        "x-solidcraft-icon": "icons/create.svg",
        "title": "Create Printable Thread",
        "description": "A knob screw, a matching nut or cap, or both, with printable rounded threads",
        "properties": props,
        "additionalProperties": true,
    })
}

fn apply_schema() -> Value {
    let mut props = Map::new();
    props.insert(
        "faces".into(),
        section(
            json!({"type": "array", "title": "Faces", "minItems": 1, "items": {"type": "object"},
                   "description": "Shafts get the screw thread, bores the nut thread. Several coaxial faces share one helix.",
                   "x-solidcraft-selection": {"version": 1, "accept": ["face"]}}),
            "Thread",
        ),
    );
    thread_fields(&mut props, true);
    props.insert(
        "offset".into(),
        section(
            num(
                "Start offset",
                0.0,
                0.0,
                200.0,
                "Distance from the face's end to the thread's start",
            ),
            "Placement",
        ),
    );
    props.insert(
        "reverse".into(),
        json!({"type": "boolean", "title": "Start from the other end", "default": false, "description": "Flips where the thread starts without changing its hand"}),
    );
    json!({
        "type": "object",
        "required": ["faces"],
        "x-solidcraft-field-order": "declared",
        "x-solidcraft-sections": "collapsible",
        "x-solidcraft-icon": "icons/apply.svg",
        "title": "Apply Printable Thread",
        "description": "Thread existing cylindrical faces: a shaft as a screw, a bore as a nut",
        "properties": props,
        "additionalProperties": true,
    })
}

fn edit_schema() -> Value {
    json!({
        "type": "object",
        // Not required: a double-click in the panel calls edit with the row instead of a pick.
        "additionalProperties": true,
        "x-solidcraft-icon": "icons/edit.svg",
        "title": "Edit Printable Thread",
        "description": "Reopen the form that made a body, filled with its values",
        "properties": {
            "thread": {"type": "array", "title": "Threaded body", "minItems": 1, "maxItems": 1, "items": {"type": "object"},
                       "x-solidcraft-selection": {"version": 1, "accept": ["body", "face"]}}
        }
    })
}

/// `panel`: include the docked panel (needs SolidCraft 0.50, `ui@0.1`).
pub fn manifest(panel: bool) -> Value {
    let mut m = json!({
        "id": ID,
        "name": "Printable Threads",
        "version": env!("CARGO_PKG_VERSION"),
        "description": "Printable rounded threads: knob screws, matching nuts and caps, and threads on existing shafts and bores, all driven by parameters.",
        "capabilities": if panel { json!(["commands@0.2", "storage@0.1", "forms@0.1", "ui@0.1"]) } else { json!(["commands@0.2", "storage@0.1", "forms@0.1"]) },
        "runtime": {
            "module": "printable-threads.wasm",
            "data_format": 1,
            "commands": COMMANDS,
            "entries": [
                {"name": "create", "effect": "edit", "input_schema": create_schema(), "slots": [{"kind": "ribbon", "name": "Create Thread"}]},
                {"name": "apply", "effect": "edit", "input_schema": apply_schema(), "slots": [{"kind": "ribbon", "name": "Apply Thread"}]},
                {"name": "edit", "effect": "read", "input_schema": edit_schema(), "slots": [{"kind": "ribbon", "name": "Edit Thread"}]},
                {"name": "list", "effect": "read", "input_schema": {"type": "object", "title": "List Printable Threads",
                  "description": "The thread recipes kept in this design; opens the Printable Threads panel", "properties": {},
                  "additionalProperties": true},
                  "slots": [{"kind": "ribbon", "name": "Thread List"}]}
            ],
            "limits": {"fuel": 4000000000u64, "memory_mib": 64, "deadline_ms": 30000}
        }
    });
    if panel {
        m["runtime"]["ui"] = crate::panel::declarations();
    }
    m
}
