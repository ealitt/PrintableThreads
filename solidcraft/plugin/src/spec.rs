//! Thread recipes, presets and validation. Every length is millimetres.
//!
//! This mirrors the Fusion add-in's `model/spec.py`: the same circular On Center section,
//! the same balanced rounded trapezoid (base 1.5 h, crest 0.5 h, corner 0.15 h), the same
//! cut-screw / joined-nut and joined-screw / cut-nut pairings and the same printable limits.

use crate::error::{Error, Result};
use serde_json::{Map, Value, json};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Circular,
    Trapezoid,
}

/// Which member carries the raised rib.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    /// Groove cut into the screw, rib joined inside the nut (the Fusion default).
    Groove,
    /// Rib joined onto the screw, groove cut into the nut.
    Rib,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Output {
    Pair,
    Screw,
    Female,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Knob {
    Lobed,
    Cylinder,
    None,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Spec {
    pub preset: String,
    pub output: Output,
    pub style: Style,
    pub section: Section,
    /// Coil diameter: the circle centre (circular) or base cylinder (trapezoid).
    pub diameter: f64,
    pub pitch: f64,
    /// Circle diameter (circular) or radial height (trapezoid).
    pub size: f64,
    pub length: f64,
    pub starts: u32,
    pub left_hand: bool,
    /// Clearance per side, normal to the mating faces.
    pub tolerance: f64,
    pub nut_diameter: f64,
    pub engagement: f64,
    pub blind: bool,
    pub floor: f64,
    pub knob: Knob,
    /// 0 means automatic, linked to the thread size.
    pub knob_diameter: f64,
    pub knob_height: f64,
    pub lobes: u32,
    pub entry: f64,
    /// 45° bevel where a groove meets the surface (screw lands, nut bore), mm; 0 for none.
    /// Capped in the design at min(size / 10, (pitch - width) / 4), as the Fusion add-in.
    pub chamfer: f64,
    pub x: f64,
    pub y: f64,
}

pub struct Preset {
    pub id: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    /// (field, value) pairs that differ from or restate the base defaults.
    pub values: &'static [(&'static str, PresetValue)],
}

#[derive(Clone, Copy)]
pub enum PresetValue {
    Num(f64),
    Text(&'static str),
    Flag(bool),
}

impl PresetValue {
    pub fn json(self) -> Value {
        match self {
            PresetValue::Num(v) => json!(v),
            PresetValue::Text(v) => json!(v),
            PresetValue::Flag(v) => json!(v),
        }
    }
}

use PresetValue::{Flag, Num, Text};

/// Printable sizes. Every preset passes `validate` with its own values and the default 0.2 mm
/// tolerance (see the tests).
pub const PRESETS: &[Preset] = &[
    Preset {
        id: "medium",
        title: "Knob screw 12 mm (default)",
        description: "12 mm coil, 3 mm pitch, 2 mm round section, six-lobe knob and 22 mm nut",
        values: &[
            ("diameter", Num(12.0)),
            ("pitch", Num(3.0)),
            ("size", Num(2.0)),
            ("length", Num(18.0)),
            ("nut_diameter", Num(22.0)),
            ("engagement", Num(9.0)),
            ("blind", Flag(false)),
            ("knob", Text("lobed")),
            ("output", Text("pair")),
        ],
    },
    Preset {
        id: "small",
        title: "Knob screw 8 mm",
        description: "8 mm coil, 2 mm pitch, 1.2 mm section and 15 mm nut",
        values: &[
            ("diameter", Num(8.0)),
            ("pitch", Num(2.0)),
            ("size", Num(1.2)),
            ("length", Num(12.0)),
            ("nut_diameter", Num(15.0)),
            ("engagement", Num(6.0)),
            ("blind", Flag(false)),
            ("knob", Text("lobed")),
            ("output", Text("pair")),
        ],
    },
    Preset {
        id: "large",
        title: "Knob screw 20 mm",
        description: "20 mm coil, 4 mm pitch, 2.5 mm section and 32 mm nut",
        values: &[
            ("diameter", Num(20.0)),
            ("pitch", Num(4.0)),
            ("size", Num(2.5)),
            ("length", Num(30.0)),
            ("nut_diameter", Num(32.0)),
            ("engagement", Num(15.0)),
            ("blind", Flag(false)),
            ("knob", Text("lobed")),
            ("output", Text("pair")),
        ],
    },
    Preset {
        id: "xl",
        title: "Knob screw 30 mm",
        description: "30 mm coil, 5 mm pitch, 3 mm section and 44 mm nut",
        values: &[
            ("diameter", Num(30.0)),
            ("pitch", Num(5.0)),
            ("size", Num(3.0)),
            ("length", Num(40.0)),
            ("nut_diameter", Num(44.0)),
            ("engagement", Num(20.0)),
            ("blind", Flag(false)),
            ("knob", Text("lobed")),
            ("output", Text("pair")),
        ],
    },
    Preset {
        id: "container-40",
        title: "Container and lid 40 mm",
        description: "A 40 mm neck with a blind screw-on lid, 5 mm pitch, no knob",
        values: &[
            ("diameter", Num(40.0)),
            ("pitch", Num(5.0)),
            ("size", Num(2.5)),
            ("length", Num(12.0)),
            ("nut_diameter", Num(48.0)),
            ("engagement", Num(10.0)),
            ("blind", Flag(true)),
            ("knob", Text("none")),
            ("output", Text("pair")),
        ],
    },
    Preset {
        id: "container-70",
        title: "Container and lid 70 mm",
        description: "A 70 mm neck with a blind screw-on lid, 6 mm pitch, no knob",
        values: &[
            ("diameter", Num(70.0)),
            ("pitch", Num(6.0)),
            ("size", Num(3.0)),
            ("length", Num(14.0)),
            ("nut_diameter", Num(80.0)),
            ("engagement", Num(12.0)),
            ("blind", Flag(true)),
            ("knob", Text("none")),
            ("output", Text("pair")),
        ],
    },
    Preset {
        id: "custom",
        title: "Custom",
        description: "Keep the values as entered",
        values: &[],
    },
];

impl Default for Spec {
    fn default() -> Self {
        Spec {
            preset: "medium".into(),
            output: Output::Pair,
            style: Style::Groove,
            section: Section::Circular,
            diameter: 12.0,
            pitch: 3.0,
            size: 2.0,
            length: 18.0,
            starts: 1,
            left_hand: false,
            tolerance: 0.2,
            nut_diameter: 22.0,
            engagement: 9.0,
            blind: false,
            floor: 2.0,
            knob: Knob::Lobed,
            knob_diameter: 0.0,
            knob_height: 0.0,
            lobes: 6,
            entry: 0.6,
            chamfer: 0.2,
            x: 0.0,
            y: 0.0,
        }
    }
}

fn num(map: &Map<String, Value>, key: &str, default: f64) -> Result<f64> {
    match map.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => v
            .as_f64()
            .filter(|v| v.is_finite())
            .ok_or_else(|| Error::invalid(key, "must be a finite number")),
    }
}

fn int(map: &Map<String, Value>, key: &str, default: u32) -> Result<u32> {
    match map.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => {
            let f = v
                .as_f64()
                .ok_or_else(|| Error::invalid(key, "must be a whole number"))?;
            if f.fract() != 0.0 || !(0.0..=1000.0).contains(&f) {
                return Err(Error::invalid(key, "must be a whole number"));
            }
            Ok(f as u32)
        }
    }
}

fn flag(map: &Map<String, Value>, key: &str, default: bool) -> Result<bool> {
    match map.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(Value::Bool(b)) => Ok(*b),
        Some(_) => Err(Error::invalid(key, "must be true or false")),
    }
}

fn text<'a>(map: &'a Map<String, Value>, key: &str, default: &'a str) -> Result<&'a str> {
    match map.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(Value::String(s)) => Ok(s.as_str()),
        Some(_) => Err(Error::invalid(key, "must be text")),
    }
}

pub fn preset(id: &str) -> Option<&'static Preset> {
    PRESETS.iter().find(|p| p.id == id)
}

impl Spec {
    /// Read form or tool parameters. Omitted fields come from the chosen preset, then the
    /// defaults, so `{"preset": "small"}` alone is a complete request.
    pub fn from_params(params: &Value) -> Result<Spec> {
        let given = params.as_object().cloned().unwrap_or_default();
        let preset_id = text(&given, "preset", "medium")?.to_string();
        let chosen =
            preset(&preset_id).ok_or_else(|| Error::invalid("preset", "unknown preset"))?;
        let mut map = Map::new();
        for (k, v) in chosen.values {
            map.insert((*k).into(), v.json());
        }
        for (k, v) in given {
            map.insert(k, v);
        }
        let d = Spec::default();
        let spec = Spec {
            preset: preset_id,
            output: match text(&map, "output", "pair")? {
                "pair" => Output::Pair,
                "screw" => Output::Screw,
                "female" | "nut" => Output::Female,
                _ => return Err(Error::invalid("output", "choose pair, screw or female")),
            },
            style: match text(&map, "style", "groove")? {
                "groove" => Style::Groove,
                "rib" => Style::Rib,
                _ => return Err(Error::invalid("style", "choose groove or rib")),
            },
            section: match text(&map, "section", "circular")? {
                "circular" => Section::Circular,
                "trapezoid" => Section::Trapezoid,
                _ => return Err(Error::invalid("section", "choose circular or trapezoid")),
            },
            diameter: num(&map, "diameter", d.diameter)?,
            pitch: num(&map, "pitch", d.pitch)?,
            size: num(&map, "size", d.size)?,
            length: num(&map, "length", d.length)?,
            starts: int(&map, "starts", d.starts)?,
            left_hand: flag(&map, "left_hand", d.left_hand)?,
            tolerance: num(&map, "tolerance", d.tolerance)?,
            nut_diameter: num(&map, "nut_diameter", d.nut_diameter)?,
            engagement: num(&map, "engagement", d.engagement)?,
            blind: flag(&map, "blind", d.blind)?,
            floor: num(&map, "floor", d.floor)?,
            knob: match text(&map, "knob", "lobed")? {
                "lobed" => Knob::Lobed,
                "cylinder" => Knob::Cylinder,
                "none" => Knob::None,
                _ => return Err(Error::invalid("knob", "choose lobed, cylinder or none")),
            },
            knob_diameter: num(&map, "knob_diameter", d.knob_diameter)?,
            knob_height: num(&map, "knob_height", d.knob_height)?,
            lobes: int(&map, "lobes", d.lobes)?,
            entry: num(&map, "entry", d.entry)?,
            chamfer: num(&map, "chamfer", d.chamfer)?,
            x: num(&map, "x", d.x)?,
            y: num(&map, "y", d.y)?,
        };
        Ok(spec)
    }

    pub fn lead(&self) -> f64 {
        self.pitch * self.starts as f64
    }
    /// Radial height of the section.
    pub fn height(&self) -> f64 {
        match self.section {
            Section::Circular => self.size / 2.0,
            Section::Trapezoid => self.size,
        }
    }
    /// Axial width at the root.
    pub fn width(&self) -> f64 {
        match self.section {
            Section::Circular => self.size,
            Section::Trapezoid => 1.5 * self.size,
        }
    }
    pub fn crest(&self) -> f64 {
        match self.section {
            Section::Circular => self.size,
            Section::Trapezoid => 0.5 * self.size,
        }
    }
    pub fn corner(&self) -> f64 {
        match self.section {
            Section::Circular => 0.0,
            Section::Trapezoid => 0.15 * self.size,
        }
    }
    /// Outside diameter of the screw.
    pub fn major(&self) -> f64 {
        match self.style {
            Style::Groove => self.diameter,
            Style::Rib => self.diameter + 2.0 * self.height(),
        }
    }
    pub fn auto_knob(&self) -> (f64, f64) {
        let m = self.major();
        ((m + 2.0).max(1.6 * m), 2.0f64.max(12.0f64.min(0.3 * m)))
    }
    pub fn knob_dims(&self) -> (f64, f64) {
        let (d, h) = self.auto_knob();
        (
            if self.knob_diameter > 0.0 {
                self.knob_diameter
            } else {
                d
            },
            if self.knob_height > 0.0 {
                self.knob_height
            } else {
                h
            },
        )
    }
    pub fn makes_screw(&self) -> bool {
        self.output != Output::Female
    }
    pub fn makes_female(&self) -> bool {
        self.output != Output::Screw
    }

    /// The thread rules shared by Create and Apply.
    pub fn validate_thread(&self, female: bool) -> Result<()> {
        let t = self.tolerance;
        if !(1..=4).contains(&self.starts) {
            return Err(Error::invalid("starts", "Starts must be 1 to 4."));
        }
        if !(0.8..=12.0).contains(&self.pitch) {
            return Err(Error::invalid("pitch", "Pitch must be 0.8–12 mm."));
        }
        let (lo, hi) = match self.section {
            Section::Circular => (0.5, 8.0),
            Section::Trapezoid => (0.25, 4.0),
        };
        if !(lo..=hi).contains(&self.size) {
            return Err(Error::invalid(
                "size",
                &format!("Section size must be {lo}–{hi} mm."),
            ));
        }
        if !(0.0..=1.0).contains(&t) {
            return Err(Error::invalid(
                "tolerance",
                "Tolerance must be 0–1 mm per side.",
            ));
        }
        if !(0.0..=1.0).contains(&self.chamfer) {
            return Err(Error::invalid("chamfer", "Edge chamfer must be 0–1 mm."));
        }
        if self.height() >= self.diameter / 2.0 - 0.5 {
            return Err(Error::invalid(
                "size",
                &format!(
                    "Section size ({} mm) reaches the axis of the {} mm cylinder.",
                    self.size, self.diameter
                ),
            ));
        }
        if self.width() >= self.pitch - 0.1 {
            return Err(Error::invalid(
                "size",
                "Section size is too large for this pitch. Reduce Section size or increase Pitch.",
            ));
        }
        if self.length / self.lead() > 60.0 {
            return Err(Error::invalid(
                "length",
                "Limit each start to 60 turns; increase pitch or reduce length.",
            ));
        }
        if female {
            match self.style {
                // The nut groove is the rib grown by the tolerance on every side.
                Style::Rib => {
                    if self.width() + 2.0 * t >= self.pitch - 0.1 {
                        return Err(Error::invalid(
                            "size",
                            "Section size plus twice the tolerance must leave at least 0.1 mm between turns. Increase pitch or reduce section size or tolerance.",
                        ));
                    }
                }
                // The nut rib is the groove shrunk by the tolerance and must still reach the wall.
                Style::Groove => {
                    if self.height() <= 2.0 * t + 0.05 {
                        return Err(Error::invalid(
                            "size",
                            "Section size must exceed four times the tolerance so the nut rib stays joined to the bore wall.",
                        ));
                    }
                    if self.section == Section::Trapezoid && self.crest() - 2.0 * t < 0.05 {
                        return Err(Error::invalid(
                            "size",
                            "The nut rib's crest would vanish: increase Section size or reduce tolerance.",
                        ));
                    }
                }
            }
        }
        Ok(())
    }

    pub fn validate(&self) -> Result<()> {
        if !(4.0..=150.0).contains(&self.diameter) {
            return Err(Error::invalid("diameter", "Diameter must be 4–150 mm."));
        }
        self.validate_thread(self.makes_female())?;
        if !(0.5..=200.0).contains(&self.length) {
            return Err(Error::invalid("length", "Length must be 0.5–200 mm."));
        }
        if self.makes_female() {
            if !(0.5..=200.0).contains(&self.engagement) {
                return Err(Error::invalid(
                    "engagement",
                    "Engagement must be 0.5–200 mm.",
                ));
            }
            if self.engagement / self.lead() > 60.0 {
                return Err(Error::invalid(
                    "engagement",
                    "Limit each start to 60 turns.",
                ));
            }
            let outer = match self.style {
                Style::Groove => self.diameter / 2.0 + self.tolerance,
                Style::Rib => self.diameter / 2.0 + self.height() + self.tolerance,
            };
            if self.nut_diameter / 2.0 - outer < 1.0 {
                return Err(Error::invalid(
                    "nut_diameter",
                    "The nut wall must remain at least 1 mm thick outside the thread.",
                ));
            }
            if self.blind && !(1.0..=50.0).contains(&self.floor) {
                return Err(Error::invalid("floor", "Cap floor must be 1–50 mm."));
            }
        }
        if self.makes_screw() {
            if self.knob != Knob::None {
                let (kd, kh) = self.knob_dims();
                if kd < self.major() + 2.0 {
                    return Err(Error::invalid(
                        "knob_diameter",
                        "The knob must exceed the screw's outside diameter by 2 mm.",
                    ));
                }
                if !(0.8..=30.0).contains(&kh) {
                    return Err(Error::invalid(
                        "knob_height",
                        "Knob height must be 0.8–30 mm.",
                    ));
                }
                if !(3..=12).contains(&self.lobes) {
                    return Err(Error::invalid("lobes", "Lobes must be 3 to 12."));
                }
            }
            if self.entry < 0.0 || self.entry >= self.length / 2.0 {
                return Err(Error::invalid(
                    "entry",
                    "Entry taper must be less than half the screw length.",
                ));
            }
        }
        Ok(())
    }

    /// The overshoot, in whole leads, that keeps a flush end at phase zero.
    /// The bevel actually cut: the requested one capped so it never eats a whole land.
    pub fn effective_chamfer(&self) -> f64 {
        self.chamfer.min(self.size / 10.0).min((self.pitch - self.width()) / 4.0).max(0.0)
    }

    pub fn overshoot(&self) -> u32 {
        // Matches the PTn_overshoot expression in build.rs.
        let bevel = if self.effective_chamfer() > 0.0 { self.chamfer.min(self.effective_chamfer()) + 0.1 } else { 0.0 };
        let extra = self.width() / 2.0 + self.corner() + bevel + self.tolerance + 0.1;
        ((extra / self.lead()).ceil() as u32).max(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_validate() {
        Spec::from_params(&json!({})).unwrap().validate().unwrap();
    }

    #[test]
    fn every_preset_validates_in_both_styles() {
        for p in PRESETS {
            for style in ["groove", "rib"] {
                let s = Spec::from_params(&json!({"preset": p.id, "style": style})).unwrap();
                s.validate()
                    .unwrap_or_else(|e| panic!("{} {style}: {e:?}", p.id));
            }
        }
    }

    #[test]
    fn trapezoid_validates_on_medium_pitch() {
        for style in ["groove", "rib"] {
            let s =
                Spec::from_params(&json!({"section": "trapezoid", "size": 1.0, "style": style}))
                    .unwrap();
            s.validate().unwrap_or_else(|e| panic!("{style}: {e:?}"));
        }
    }

    #[test]
    fn preset_values_are_overridden_by_given_values() {
        let s = Spec::from_params(&json!({"preset": "small", "length": 20})).unwrap();
        assert_eq!(s.diameter, 8.0);
        assert_eq!(s.length, 20.0);
    }

    #[test]
    fn groove_nut_rib_needs_four_tolerances() {
        let s = Spec::from_params(&json!({"size": 0.8, "tolerance": 0.2})).unwrap();
        assert!(s.validate().is_err());
    }

    #[test]
    fn auto_knob_matches_fusion() {
        let (d, h) = Spec::default().auto_knob();
        assert!((d - 19.2).abs() < 1e-9 && (h - 3.6).abs() < 1e-9);
    }
}
