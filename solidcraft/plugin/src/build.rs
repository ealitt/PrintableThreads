//! Native, parameter-driven SolidCraft construction.
//!
//! Everything is an ordinary timeline feature driven by `PTn_*` user parameters, so
//! Modify › Change Parameters reshapes a thread without running the plugin again: a sketch of
//! the printable section, a Coil swept from it, a circular pattern for the starts, and
//! booleans. The same section shapes as the Fusion add-in are used.

use crate::error::{Error, Host, Result};
use crate::spec::{Knob, Section, Spec, Style};
use serde_json::{Value, json};

/// Which mating member a section belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Member {
    Male,
    Female,
}

/// A section's sketch placement: `origin` on the thread axis at the thread's start, `x_dir`
/// radial and `y_dir` along the axis. Sketch coordinates are then (radius, axial position).
#[derive(Clone, Debug)]
pub struct Frame {
    pub origin: [Value; 3],
    pub radial: [f64; 3],
    pub axis: [f64; 3],
}

impl Frame {
    pub fn world_z() -> Frame {
        Frame {
            origin: [json!(0), json!(0), json!(0)],
            radial: [1.0, 0.0, 0.0],
            axis: [0.0, 0.0, 1.0],
        }
    }
    fn plane(&self) -> Value {
        json!({"origin": self.origin, "x_dir": self.radial, "y_dir": self.axis})
    }
    pub fn axis_ref(&self) -> Value {
        json!({"origin": self.origin, "dir": self.axis})
    }
    fn is_world_z(&self) -> bool {
        self.axis == [0.0, 0.0, 1.0] && self.origin.iter().all(|v| v.as_f64() == Some(0.0))
    }
}

/// A thread section: Coil's own circle, or a sketched profile.
pub enum Profile {
    Circle { size: String },
    Sketch(String),
}

pub struct Builder<'h, H: Host> {
    pub host: &'h mut H,
    pub spec: Spec,
    pub prefix: String,
    pub features: Vec<String>,
    pub params: Vec<String>,
}

/// The user parameter prefix for a new operation: one past the highest `PTn_` in use.
pub fn next_prefix<H: Host>(host: &mut H, taken: &[String]) -> Result<String> {
    let reply = host.run("parameters.list", json!({"filter": "user"}))?;
    let mut n = 0u32;
    let mut consider = |name: &str| {
        if let Some(rest) = name.strip_prefix("PT")
            && let Some((digits, _)) = rest.split_once('_')
            && let Ok(v) = digits.parse::<u32>()
        {
            n = n.max(v);
        }
    };
    for p in reply["parameters"].as_array().into_iter().flatten() {
        if let Some(name) = p["name"].as_str() {
            consider(name);
        }
    }
    for t in taken {
        consider(&format!("{t}_"));
    }
    Ok(format!("PT{}", n + 1))
}

impl<'h, H: Host> Builder<'h, H> {
    pub fn new(host: &'h mut H, spec: Spec, prefix: String) -> Self {
        Builder {
            host,
            spec,
            prefix,
            features: vec![],
            params: vec![],
        }
    }

    /// `PT1_pitch` for `pitch`.
    pub fn p(&self, key: &str) -> String {
        format!("{}_{}", self.prefix, key)
    }

    fn name(&self, label: &str) -> String {
        format!("{} {}", self.prefix, label)
    }

    pub fn param(
        &mut self,
        key: &str,
        expression: impl ToString,
        unit: &str,
        comment: &str,
    ) -> Result<String> {
        let name = self.p(key);
        self.host.run(
            "parameters.change",
            json!({"name": name, "expression": expression.to_string(), "unit": unit,
                   "comment": format!("Printable Threads: {comment}")}),
        )?;
        self.params.push(name.clone());
        Ok(name)
    }

    fn feature(&mut self, command: &str, mut args: Value, label: &str) -> Result<Value> {
        let mut name = self.name(label);
        let mut n = 1;
        while self.features.contains(&name) {
            n += 1;
            name = format!("{} {n}", self.name(label));
        }
        args["name"] = json!(name);
        let reply = self.host.run(command, args)?;
        if let Some(w) = reply["warning"].as_str() {
            self.host.log(&format!("{name}: {w}"));
        }
        self.features
            .push(reply["name"].as_str().unwrap_or(&name).to_string());
        Ok(reply)
    }

    /// The parameters every thread needs. Lengths are written with units so the design's own
    /// unit setting never reinterprets them.
    pub fn thread_params(&mut self, diameter_comment: &str) -> Result<()> {
        let s = self.spec.clone();
        self.param("diameter", mm(s.diameter), "mm", diameter_comment)?;
        self.param(
            "pitch",
            mm(s.pitch),
            "mm",
            "distance between neighbouring ridges",
        )?;
        let size_comment = match s.section {
            Section::Circular => "circular section diameter",
            Section::Trapezoid => "trapezoid section height",
        };
        self.param("size", mm(s.size), "mm", size_comment)?;
        self.param("length", mm(s.length), "mm", "threaded length")?;
        // A one-start thread has no starts parameter or pattern: the pattern costs a full
        // boolean even at one copy. Multi-start threads can change their count live (1-4).
        if s.starts > 1 {
            self.param("starts", s.starts, "", "number of starts (1-4)")?;
        }
        self.param(
            "tolerance",
            mm(s.tolerance),
            "mm",
            "print clearance per side",
        )?;
        let (pitch, size) = (self.p("pitch"), self.p("size"));
        if s.starts > 1 {
            self.param(
                "lead",
                format!("{pitch} * {}", self.p("starts")),
                "mm",
                "pitch x starts",
            )?;
        } else {
            self.param("lead", pitch.clone(), "mm", "advance per turn (one start)")?;
        }
        match s.section {
            Section::Circular => {
                self.param(
                    "height",
                    format!("{size} / 2"),
                    "mm",
                    "radial section height",
                )?;
                self.param("width", size.clone(), "mm", "axial section width")?;
            }
            Section::Trapezoid => {
                self.param("height", size.clone(), "mm", "radial section height")?;
                self.param(
                    "width",
                    format!("1.5 * {size}"),
                    "mm",
                    "axial width at the root",
                )?;
                self.param(
                    "crest",
                    format!("0.5 * {size}"),
                    "mm",
                    "axial width at the crest",
                )?;
                self.param(
                    "corner",
                    format!("0.15 * {size}"),
                    "mm",
                    "crest corner radius",
                )?;
            }
        }
        if s.effective_chamfer() > 0.0 {
            self.param(
                "chamfer",
                format!(
                    "min({}; min({size} / 10; ({pitch} - {}) / 4))",
                    mm(s.chamfer),
                    self.p("width")
                ),
                "mm",
                "45° bevel where a groove meets the surface (capped to fit the section)",
            )?;
        }
        // Long coils are slow to sweep (time grows faster than the turns), so the helix is
        // swept a few leads at a time and the segment repeated along the axis.
        self.param("segment", format!("4 * {}", self.p("lead")), "mm", "helix swept per segment")?;
        // Whole leads past each end keep phase zero at the start; it is recomputed from the
        // section so a larger section still ends flush.
        let mut corner = if s.section == Section::Trapezoid {
            format!(" + {}", self.p("corner"))
        } else {
            String::new()
        };
        if s.effective_chamfer() > 0.0 {
            corner.push_str(&format!(" + {} + 0.1 mm", self.p("chamfer")));
        }
        self.param(
            "overshoot",
            format!(
                "max(1; ceil(({} / 2{corner} + {} + 0.1 mm) / {}))",
                self.p("width"),
                self.p("tolerance"),
                self.p("lead")
            ),
            "",
            "whole leads swept past each end",
        )?;
        let major = match s.style {
            Style::Groove => self.p("diameter"),
            Style::Rib => format!("{} + 2 * {}", self.p("diameter"), self.p("height")),
        };
        self.param("major", major, "mm", "screw outside diameter")?;
        Ok(())
    }

    /// The printable section. A circle is Coil's own circular section (no sketch, so nothing
    /// is left showing in the viewport); a trapezoid is drawn in a new sketch.
    fn section(&mut self, frame: &Frame, member: Member, label: &str) -> Result<Profile> {
        let s = self.spec.clone();
        let (d, t, h, w) = (
            self.p("diameter"),
            self.p("tolerance"),
            self.p("height"),
            self.p("width"),
        );
        let r = format!("{d} / 2");
        let y0 = format!("-{} * {}", self.p("overshoot"), self.p("lead"));
        // Which way the material runs: an outward rib or groove from the root, or inward.
        // Male rib: outward from D/2. Male groove: inward from D/2.
        // Female groove (rib style): the male rib grown by the tolerance on every side.
        // Female rib (groove style): the male groove shrunk by the tolerance on every side.
        let grows = match (member, s.style) {
            (Member::Male, _) => 0,
            (Member::Female, Style::Rib) => 1,
            (Member::Female, Style::Groove) => -1,
        };
        // A groove cut into a land leaves sharp edges; with a chamfer the section's mouth is
        // bevelled at 45°, so the sweep cuts the chamfer itself (a chamfer feature along a long
        // helix takes minutes).
        let bevel = s.effective_chamfer() > 0.0
            && matches!((member, s.style), (Member::Male, Style::Groove) | (Member::Female, Style::Rib));
        if bevel {
            return self.bevelled_section(frame, grows, label);
        }
        if s.section == Section::Circular {
            let size = match grows {
                0 => self.p("size"),
                1 => format!("{} + 2 * {t}", self.p("size")),
                _ => format!("{} - 2 * {t}", self.p("size")),
            };
            return Ok(Profile::Circle { size });
        }
        let name = self.name(label);
        self.host.run(
            "sketch.create",
            json!({"plane": frame.plane(), "name": name}),
        )?;
        self.features.push(name.clone());
        {
            {
                let c = self.p("crest");
                let outward = s.style == Style::Rib;
                // Radial base (embedded 0.08 mm in the parent material) and tip.
                let (base, tip) = match (outward, grows) {
                    (true, 0) => (format!("{r} - 0.08 mm"), format!("{r} + {h}")),
                    (false, 0) => (format!("{r} + 0.08 mm"), format!("{r} - {h}")),
                    (true, _) => (format!("{r} + {t} - 0.08 mm"), format!("{r} + {t} + {h}")),
                    (false, _) => (format!("{r} + {t} + 0.08 mm"), format!("{r} - {h} + {t}")),
                };
                let delta = match grows {
                    0 => String::new(),
                    1 => format!(" + {t}"),
                    _ => format!(" - {t}"),
                };
                let hb = format!("({w} / 2{delta})");
                let hc = format!("({c} / 2{delta})");
                let pts = json!([
                    [base, format!("{y0} - {hb}")],
                    [tip, format!("{y0} - {hc}")],
                    [tip, format!("{y0} + {hc}")],
                    [base, format!("{y0} + {hb}")]
                ]);
                let reply = self
                    .host
                    .run("sketch.line", json!({"points": pts, "closed": true}))?;
                let curves: Vec<String> = reply["created"]["curves"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|c| c.as_str().map(String::from))
                    .collect();
                if curves.len() != 4 {
                    return Err(Error::command(
                        "sketch.line",
                        "the section did not make four lines",
                    ));
                }
                let corner = if grows < 0 {
                    format!("min({}; 0.4 * ({c} - 2 * {t}))", self.p("corner"))
                } else {
                    self.p("corner")
                };
                if s.size * 0.15 > 1e-3 {
                    self.host.run(
                        "sketch.fillet",
                        json!({"points": [format!("{}.end", curves[0]), format!("{}.end", curves[1])], "radius": corner}),
                    )?;
                }
            }
        }
        let solved = self.host.run("sketch.finish", json!({}))?;
        if solved["profiles"].as_u64() == Some(0) {
            return Err(Error::command(
                "sketch.finish",
                "the thread section is not a closed profile",
            ));
        }
        Ok(Profile::Sketch(name))
    }

    /// A groove section with 45° bevelled mouths: a male groove into the shaft (σ = -1, the
    /// surface at D/2) or a nut groove into the bore wall (σ = +1, the surface at D/2 + T).
    /// Sketch x is radial, y axial; every coordinate is an expression of the parameters.
    fn bevelled_section(&mut self, frame: &Frame, grows: i32, label: &str) -> Result<Profile> {
        let s = self.spec.clone();
        let (d, t, h, w, c) = (
            self.p("diameter"),
            self.p("tolerance"),
            self.p("height"),
            self.p("width"),
            self.p("chamfer"),
        );
        let y0 = format!("(-{} * {})", self.p("overshoot"), self.p("lead"));
        let female = grows > 0;
        // Surface radius, direction into the material, and the mouth and outer radii.
        let surface = if female { format!("({d} / 2 + {t})") } else { format!("({d} / 2)") };
        let (sg, back) = if female { ("+", "-") } else { ("-", "+") };
        let mouth = format!("({surface} {sg} {c})");
        let outer = format!("({surface} {back} 0.1 mm)");
        let name = self.name(label);
        self.host.run("sketch.create", json!({"plane": frame.plane(), "name": name}))?;
        self.features.push(name.clone());
        match s.section {
            Section::Circular => {
                // Circle of radius a centred on D/2; z where it crosses the mouth radius.
                let a = if female { format!("({} / 2 + {t})", self.p("size")) } else { format!("({} / 2)", self.p("size")) };
                let k = if female { format!("({t} + {c})") } else { c.clone() };
                let dz = format!("sqrt({a} ^ 2 - {k} ^ 2)");
                let deep = format!("({d} / 2 {sg} {a})");
                let p1 = json!([mouth, format!("{y0} - {dz}")]);
                let p2 = json!([mouth, format!("{y0} + {dz}")]);
                self.host.run(
                    "sketch.arc.three_point",
                    json!({"start": p1, "end": p2, "through": [deep, y0]}),
                )?;
                let reach = format!("{dz} + {c} + 0.1 mm");
                self.host.run(
                    "sketch.line",
                    json!({"points": [p2, [outer, format!("{y0} + {reach}")], [outer, format!("{y0} - ({reach})")], p1]}),
                )?;
            }
            Section::Trapezoid => {
                let cr = self.p("crest");
                let (hb, hc, tip) = if female {
                    (format!("({w} / 2 + {t})"), format!("({cr} / 2 + {t})"), format!("({surface} + {h})"))
                } else {
                    (format!("({w} / 2)"), format!("({cr} / 2)"), format!("({surface} - {h})"))
                };
                // The flank's half width where it crosses the mouth radius.
                let z1 = format!("({hc} + ({hb} - {hc}) * ({h} - {c}) / ({h} + 0.08 mm))");
                let reach = format!("{z1} + {c} + 0.1 mm");
                let pts = json!([
                    [outer, format!("{y0} - ({reach})")],
                    [mouth, format!("{y0} - {z1}")],
                    [tip, format!("{y0} - {hc}")],
                    [tip, format!("{y0} + {hc}")],
                    [mouth, format!("{y0} + {z1}")],
                    [outer, format!("{y0} + {reach}")]
                ]);
                let reply = self.host.run("sketch.line", json!({"points": pts, "closed": true}))?;
                let curves: Vec<String> = reply["created"]["curves"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|c| c.as_str().map(String::from))
                    .collect();
                if curves.len() != 6 {
                    return Err(Error::command("sketch.line", "the section did not make six lines"));
                }
                if s.size * 0.15 > 1e-3 {
                    self.host.run(
                        "sketch.fillet",
                        json!({"points": [format!("{}.end", curves[1]), format!("{}.end", curves[2])], "radius": self.p("corner")}),
                    )?;
                }
            }
        }
        let solved = self.host.run("sketch.finish", json!({}))?;
        if solved["profiles"].as_u64() == Some(0) {
            return Err(Error::command("sketch.finish", "the bevelled thread section is not a closed profile"));
        }
        Ok(Profile::Sketch(name))
    }

    /// Whether a thread of `length_mm` is swept in segments: past 12 turns one long sweep gets
    /// slow, below it the extra pattern costs more than it saves.
    fn segmented(&self, length_mm: f64) -> bool {
        let s = &self.spec;
        (length_mm + 2.0 * s.overshoot() as f64 * s.lead()) / s.lead() > 12.0
    }

    /// The swept length: the thread plus whole leads past each end.
    fn swept(&self, length: &str) -> String {
        format!("({length} + 2 * {} * {})", self.p("overshoot"), self.p("lead"))
    }

    /// Sweep a section along one segment of the thread helix (`height`, an expression).
    /// Returns the coil's reply.
    fn coil(
        &mut self,
        frame: &Frame,
        profile: &Profile,
        height: &str,
        operation: &str,
        targets: &[String],
        label: &str,
    ) -> Result<Value> {
        let mut args = json!({
            "pitch": self.p("lead"),
            "height": height,
            "operation": operation,
            "clockwise": self.spec.left_hand,
        });
        match profile {
            Profile::Sketch(name) => args["sketch"] = json!(name),
            Profile::Circle { size } => {
                // Centred on the diameter and started `overshoot` leads before the thread,
                // like the sketched section, so both kinds start at the same phase.
                let y0 = format!("-{} * {}", self.p("overshoot"), self.p("lead"));
                let base: Vec<Value> = (0..3)
                    .map(|i| match frame.origin[i].as_f64() {
                        Some(o) if frame.axis[i] == 0.0 => json!(o),
                        Some(o) => json!(format!(
                            "{} mm + {} * ({y0})",
                            crate::build::trim(o),
                            crate::build::trim(frame.axis[i])
                        )),
                        None => json!(format!(
                            "{} + {} * ({y0})",
                            frame.origin[i],
                            crate::build::trim(frame.axis[i])
                        )),
                    })
                    .collect();
                args["diameter"] = json!(self.p("diameter"));
                args["section"] = json!("circular");
                args["section_position"] = json!("center");
                args["section_size"] = json!(size);
                args["base"] = json!(base);
                args["axis"] = if frame.is_world_z() {
                    json!("Z")
                } else {
                    json!(frame.axis)
                };
            }
        }
        if !frame.is_world_z() && matches!(profile, Profile::Sketch(_)) {
            args["axis"] = frame.axis_ref();
        }
        if !targets.is_empty() {
            args["targets"] = json!(targets);
        }
        if operation == "new_body" {
            args["body_name"] = json!(self.name("thread"));
        }
        self.feature("solid.coil", args, label)
    }

    /// One parametric thread on a body: coil, then the other starts as a pattern of that coil
    /// feature, so `PTn_starts` changes them live. A joined rib is trimmed flush to [0, length].
    fn thread_on(
        &mut self,
        body: &str,
        member: Member,
        length: &str,
        length_mm: f64,
        trim_diameter: &str,
        label: &str,
    ) -> Result<()> {
        let frame = Frame::world_z();
        let joins = (member == Member::Male) == (self.spec.style == Style::Rib);
        let profile = self.section(&frame, member, &format!("{label} section"))?;
        let op = if joins { "join" } else { "cut" };
        let (total, seg) = (self.swept(length), self.p("segment"));
        let long = self.segmented(length_mm);
        let height = if long { format!("min({seg}; {total})") } else { total.clone() };
        self.coil(&frame, &profile, &height, op, &[body.to_string()], &format!("{label} coil"))?;
        let coil = self.features.last().cloned().unwrap();
        let mut seeds = vec![coil.clone()];
        if long {
            // The other segments, as a pattern whose count follows the length parameters.
            self.feature(
                "solid.pattern.rectangular",
                json!({"features": [coil], "dir1": [0, 0, 1], "count1": format!("ceil({total} / {seg})"), "spacing1": seg}),
                &format!("{label} segments"),
            )?;
            seeds.push(self.features.last().cloned().unwrap());
        }
        if self.spec.starts > 1 {
            self.feature(
                "solid.pattern.circular",
                json!({"features": seeds, "axis": "Z", "count": self.p("starts")}),
                &format!("{label} starts"),
            )?;
        }
        if joins {
            let env = self.name("trim envelope");
            self.feature(
                "solid.cylinder",
                json!({"diameter": trim_diameter, "height": length, "body_name": env}),
                &format!("{label} flush envelope"),
            )?;
            self.feature(
                "solid.combine",
                json!({"target": body, "tools": [env], "operation": "intersect"}),
                &format!("{label} trim flush"),
            )?;
        }
        Ok(())
    }

    pub fn create_params(&mut self) -> Result<()> {
        let s = self.spec.clone();
        let diameter_comment = match (s.section, s.style) {
            (Section::Circular, _) => "coil diameter: the section circle's centre",
            (Section::Trapezoid, Style::Rib) => "screw root diameter",
            (Section::Trapezoid, Style::Groove) => "screw outside diameter",
        };
        self.thread_params(diameter_comment)?;
        self.param("x", mm(s.x), "mm", "X position")?;
        self.param("y", mm(s.y), "mm", "Y position")?;
        if s.makes_female() {
            self.param(
                "nut_diameter",
                mm(s.nut_diameter),
                "mm",
                "nut outside diameter",
            )?;
            self.param("engagement", mm(s.engagement), "mm", "nut thread length")?;
            if s.blind {
                self.param("floor", mm(s.floor), "mm", "cap floor thickness")?;
            }
        }
        if s.makes_screw() {
            self.param("entry", mm(s.entry), "mm", "screw entry taper length")?;
            if s.knob != Knob::None {
                let major = self.p("major");
                let kd = if s.knob_diameter > 0.0 {
                    mm(s.knob_diameter)
                } else {
                    format!("max({major} + 2 mm; 1.6 * {major})")
                };
                let kh = if s.knob_height > 0.0 {
                    mm(s.knob_height)
                } else {
                    format!("max(2 mm; min(12 mm; 0.3 * {major}))")
                };
                self.param("knob_diameter", kd, "mm", "knob diameter")?;
                self.param("knob_height", kh, "mm", "knob thickness")?;
            }
        }
        if s.makes_screw() && s.makes_female() {
            let screw_width = if s.knob != Knob::None {
                format!("max({}; {})", self.p("knob_diameter"), self.p("major"))
            } else {
                self.p("major")
            };
            self.param(
                "nut_x",
                format!(
                    "{} + ({screw_width} + {}) / 2 + 5 mm",
                    self.p("x"),
                    self.p("nut_diameter")
                ),
                "mm",
                "nut X position beside the screw",
            )?;
        }
        Ok(())
    }

    /// The screw, standing on its knob (or its end) on the XY plane, axis +Z.
    pub fn screw(&mut self) -> Result<String> {
        let s = self.spec.clone();
        let body = self.name("Screw");
        let reply = self.feature(
            "solid.cylinder",
            json!({"diameter": self.p("diameter"), "height": self.p("length"), "body_name": body}),
            "screw core",
        )?;
        let body = first_created(&reply).unwrap_or(body);
        let trim = format!("{} + 2 * {} + 4 mm", self.p("diameter"), self.p("height"));
        self.thread_on(
            &body,
            Member::Male,
            &self.p("length"),
            s.length,
            &trim,
            "screw thread",
        )?;
        if s.entry > 0.0 {
            self.entry_taper(&body)?;
        }
        if s.knob != Knob::None {
            self.knob(&body)?;
        }
        let lift = if s.knob != Knob::None {
            json!(self.p("knob_height"))
        } else {
            json!(0)
        };
        self.feature(
            "solid.move",
            json!({"bodies": [body], "translate": [self.p("x"), self.p("y"), lift]}),
            "screw placement",
        )?;
        Ok(body)
    }

    /// A revolved cone that eases the screw's tip; nut threads stay full depth.
    fn entry_taper(&mut self, body: &str) -> Result<()> {
        let (major, d, l, e) = (
            self.p("major"),
            self.p("diameter"),
            self.p("length"),
            self.p("entry"),
        );
        let name = self.name("entry taper section");
        self.host.run(
            "sketch.create",
            json!({"plane": Frame::world_z().plane(), "name": name}),
        )?;
        self.features.push(name.clone());
        // The cone runs from just outside the crest, `entry` below the tip, to 0.1 mm inside
        // the diameter at the tip (as the Fusion add-in). It is drawn half as far again past the
        // tip so no corner of the cutter lies on the screw's end face.
        let a = [format!("{major} / 2 + 0.01 mm"), format!("{l} - {e}")];
        let b = [
            format!("{d} / 2 - 0.1 mm - 0.5 * ({major} / 2 + 0.11 mm - {d} / 2)"),
            format!("{l} + 0.5 * {e}"),
        ];
        let f = [format!("{major} / 2 + 1 mm"), format!("{l} + 0.5 * {e}")];
        let g = [format!("{major} / 2 + 1 mm"), format!("{l} - {e}")];
        self.host.run(
            "sketch.line",
            json!({"points": [a, b, f, g], "closed": true}),
        )?;
        self.host.run("sketch.finish", json!({}))?;
        self.feature(
            "solid.revolve",
            json!({"sketch": name, "axis": "y", "operation": "cut", "targets": [body]}),
            "entry taper",
        )?;
        Ok(())
    }

    /// A lobed or plain grip below z = 0, overlapping the shaft by 0.08 mm.
    fn knob(&mut self, body: &str) -> Result<()> {
        let s = self.spec.clone();
        let (kd, kh) = (self.p("knob_diameter"), self.p("knob_height"));
        let name = self.name("knob section");
        self.host.run(
            "sketch.create",
            json!({"plane": {"origin": [0, 0, format!("-{kh}")], "x_dir": [1, 0, 0], "y_dir": [0, 1, 0]}, "name": name}),
        )?;
        self.features.push(name.clone());
        if s.knob == Knob::Lobed {
            self.host.run(
                "sketch.circle.center",
                json!({"center": [0, 0], "diameter": format!("0.76 * {kd}")}),
            )?;
            for i in 0..s.lobes {
                let a = std::f64::consts::TAU * i as f64 / s.lobes as f64;
                let (c, sn) = (clean(a.cos()), clean(a.sin()));
                self.host.run(
                    "sketch.circle.center",
                    json!({"center": [format!("{c} * 0.375 * {kd}"), format!("{sn} * 0.375 * {kd}")],
                           "diameter": format!("0.25 * {kd}")}),
                )?;
            }
        } else {
            self.host.run(
                "sketch.circle.center",
                json!({"center": [0, 0], "diameter": kd}),
            )?;
        }
        self.host.run("sketch.finish", json!({}))?;
        self.feature(
            "solid.extrude",
            json!({"sketch": name, "profiles": "all", "distance": format!("{kh} + 0.08 mm"),
                   "operation": "join", "targets": [body]}),
            "knob",
        )?;
        Ok(())
    }

    /// The nut or blind cap, standing on its flat face.
    pub fn female(&mut self) -> Result<String> {
        let s = self.spec.clone();
        let label = if s.blind { "Cap" } else { "Nut" };
        // The thread is made in an open blank; a cap's floor is joined below it afterwards,
        // overlapping 0.05 mm so no face of the floor lies on the rib or groove ends.
        let (e, f) = (self.p("engagement"), self.p("floor"));
        let body = self.name(label);
        let reply = self.feature(
            "solid.cylinder",
            json!({"diameter": self.p("nut_diameter"), "height": e, "body_name": body}),
            &format!("{} blank", label.to_lowercase()),
        )?;
        let body = first_created(&reply).unwrap_or(body);
        let (bore_base, bore_height) = (json!([0, 0, "-1 mm"]), format!("{e} + 2 mm"));
        self.feature(
            "solid.cylinder",
            json!({"diameter": format!("{} + 2 * {}", self.p("diameter"), self.p("tolerance")),
                   "height": bore_height, "base": bore_base, "operation": "cut", "targets": [body]}),
            "nut bore",
        )?;
        let trim = format!("{} + 2 mm", self.p("nut_diameter"));
        self.thread_on(&body, Member::Female, &e, s.engagement, &trim, "nut thread")?;
        if s.blind {
            self.feature(
                "solid.cylinder",
                json!({"diameter": self.p("nut_diameter"), "height": format!("{f} + 0.05 mm"),
                       "base": [0, 0, format!("-{f}")], "operation": "join", "targets": [body]}),
                "cap floor",
            )?;
        }
        let x = if s.makes_screw() {
            self.p("nut_x")
        } else {
            self.p("x")
        };
        let lift = if s.blind {
            json!(self.p("floor"))
        } else {
            json!(0)
        };
        self.feature(
            "solid.move",
            json!({"bodies": [body], "translate": [x, self.p("y"), lift]}),
            "nut placement",
        )?;
        Ok(body)
    }

    // ----- Apply -----

    /// Thread one coaxial set of faces. `frame` starts at the thread's start, `internal` faces
    /// are bores. Returns the bodies changed.
    pub fn apply(
        &mut self,
        frame: &Frame,
        internal: bool,
        faces: &[(String, [f64; 3])],
        bodies: &[String],
    ) -> Result<()> {
        let s = self.spec.clone();
        let member = if internal {
            Member::Female
        } else {
            Member::Male
        };
        if internal && s.tolerance > 0.0 {
            for (body, point) in faces {
                self.feature(
                    "solid.offset_face",
                    json!({"faces": [point], "body": body, "distance": format!("-{}", self.p("tolerance"))}),
                    "bore clearance",
                )?;
            }
        }
        let profile = self.section(frame, member, "thread section")?;
        let (total, seg) = (self.swept(&self.p("length")), self.p("segment"));
        let long = self.segmented(s.length);
        let reply = self.coil(
            frame,
            &profile,
            &if long { format!("min({seg}; {total})") } else { total.clone() },
            "new_body",
            &[],
            "thread coil",
        )?;
        let mut ribs: Vec<String> = created(&reply);
        if ribs.len() != 1 {
            return Err(Error::command(
                "solid.coil",
                "the thread coil did not make one body",
            ));
        }
        // The tool is swept a few leads at a time and repeated along the axis, then the starts
        // and segments are welded into one body, trimmed once and combined once.
        let segments = ((s.length + 2.0 * s.overshoot() as f64 * s.lead()) / (4.0 * s.lead())).ceil() as u32;
        if long && segments > 1 {
            let reply = self.feature(
                "solid.pattern.rectangular",
                json!({"bodies": [ribs[0]], "dir1": frame.axis, "count1": segments, "spacing1": seg}),
                "thread segments",
            )?;
            ribs.extend(created(&reply));
        }
        if s.starts > 1 {
            let reply = self.feature(
                "solid.pattern.circular",
                json!({"bodies": ribs, "axis": frame.axis_ref(), "count": self.p("starts")}),
                "thread starts",
            )?;
            ribs.extend(created(&reply));
        }
        if ribs.len() > 1 {
            self.feature(
                "solid.combine",
                json!({"target": ribs[0], "tools": ribs[1..], "operation": "join", "touching": "one_body"}),
                "weld thread segments",
            )?;
            ribs.truncate(1);
        }
        let env = self.name("trim envelope");
        self.feature(
            "solid.cylinder",
            json!({"diameter": format!("{} + 2 * {} + 2 * {} + 4 mm", self.p("diameter"), self.p("height"), self.p("tolerance")),
                   "height": self.p("length"), "base": frame.origin, "axis": frame.axis, "body_name": env}),
            "flush envelope",
        )?;
        for rib in &ribs {
            self.feature(
                "solid.combine",
                json!({"target": rib, "tools": [env], "operation": "intersect", "keep_tools": true}),
                "trim flush",
            )?;
        }
        self.feature("solid.remove", json!({"bodies": [env]}), "remove envelope")?;
        let joins = (member == Member::Male) == (s.style == Style::Rib);
        for (i, body) in bodies.iter().enumerate() {
            let last = i + 1 == bodies.len();
            self.feature(
                "solid.combine",
                json!({"target": body, "tools": ribs, "operation": if joins { "join" } else { "cut" }, "keep_tools": !last}),
                if joins { "join thread" } else { "cut thread" },
            )?;
        }
        Ok(())
    }

    /// Group this operation's features in one timeline folder; returns its id.
    pub fn group(&mut self, title: &str) -> Result<Value> {
        let reply = self.host.run(
            "timeline.group",
            json!({"name": format!("{} {title}", self.prefix), "features": self.features}),
        )?;
        Ok(reply
            .get("group")
            .cloned()
            .or_else(|| reply.get("id").cloned())
            .unwrap_or(Value::Null))
    }
}

pub fn mm(v: f64) -> String {
    format!("{} mm", trim(v))
}

pub fn trim(v: f64) -> String {
    let s = format!("{:.9}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.into() }
}

fn clean(v: f64) -> String {
    trim(if v.abs() < 1e-12 { 0.0 } else { v })
}

fn created(reply: &Value) -> Vec<String> {
    reply["created_bodies"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|b| b.as_str().map(String::from))
        .collect()
}

fn first_created(reply: &Value) -> Option<String> {
    created(reply).into_iter().next()
}
