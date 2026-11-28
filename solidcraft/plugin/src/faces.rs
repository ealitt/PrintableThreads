//! Selected cylindrical faces: axis, radius, threadable interval and inside/outside.

use crate::error::{Error, Host, Result};
use serde_json::{Value, json};

pub type V3 = [f64; 3];

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn scale(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub fn norm(a: V3) -> f64 {
    dot(a, a).sqrt()
}
pub fn unit(a: V3) -> V3 {
    scale(a, 1.0 / norm(a))
}

fn v3(v: &Value) -> Option<V3> {
    let a = v.as_array()?;
    if a.len() != 3 {
        return None;
    }
    Some([a[0].as_f64()?, a[1].as_f64()?, a[2].as_f64()?])
}

/// A face reference as selection fields deliver it.
#[derive(Clone, Debug)]
pub struct Pick {
    pub body: String,
    pub index: Option<u64>,
    pub point: V3,
}

pub fn picks(value: &Value, field: &str) -> Result<Vec<Pick>> {
    let items = value
        .as_array()
        .ok_or_else(|| Error::invalid(field, "Select one or more cylindrical faces."))?;
    if items.is_empty() {
        return Err(Error::invalid(
            field,
            "Select one or more cylindrical faces.",
        ));
    }
    items
        .iter()
        .map(|item| {
            if item["type"].as_str().is_some_and(|t| t != "face") {
                return Err(Error::invalid(
                    field,
                    "Select cylindrical faces, not edges or bodies.",
                ));
            }
            Ok(Pick {
                body: item["body"]
                    .as_str()
                    .ok_or_else(|| Error::invalid(field, "each face needs its body"))?
                    .to_string(),
                index: item["index"].as_u64(),
                point: v3(&item["point"])
                    .ok_or_else(|| Error::invalid(field, "each face needs a point"))?,
            })
        })
        .collect()
}

/// One selected cylinder, in world coordinates.
#[derive(Clone, Debug)]
pub struct Cylinder {
    pub body: String,
    pub point: V3,
    /// A point on the axis and its unit direction.
    pub origin: V3,
    pub axis: V3,
    pub radius: f64,
    /// The face's interval along `axis` from `origin`.
    pub t0: f64,
    pub t1: f64,
    pub internal: bool,
}

fn faces_of<H: Host>(host: &mut H, body: &str) -> Result<Vec<Value>> {
    let reply = host.run("model.faces", json!({"body": body}))?;
    Ok(reply["faces"]
        .as_array()
        .cloned()
        .or_else(|| reply.as_array().cloned())
        .unwrap_or_default())
}

fn edges_of<H: Host>(host: &mut H, body: &str) -> Result<Vec<Value>> {
    let reply = host.run("model.edges", json!({"body": body}))?;
    Ok(reply["edges"]
        .as_array()
        .cloned()
        .or_else(|| reply.as_array().cloned())
        .unwrap_or_default())
}

fn off_axis(p: V3, origin: V3, axis: V3) -> (f64, f64) {
    let d = sub(p, origin);
    let t = dot(d, axis);
    (t, norm(sub(d, scale(axis, t))))
}

/// The cylindrical face a pick names: by index when the index still names a cylinder through
/// the point, else the cylinder whose surface lies nearest the point (a stored pick after an edit).
fn cylinder_at(faces: &[Value], pick: &Pick, slack: f64) -> Option<(V3, V3, f64)> {
    let mut best: Option<(f64, (V3, V3, f64))> = None;
    for f in faces {
        let c = &f["cylinder"];
        let (Some(o), Some(a), Some(r)) = (v3(&c["origin"]), v3(&c["axis"]), c["radius"].as_f64())
        else {
            continue;
        };
        let a = unit(a);
        let miss = (off_axis(pick.point, o, a).1 - r).abs();
        // A viewport pick lands on the displayed mesh, a little off the exact surface, so
        // the face index decides; the point need only be near.
        if pick.index.is_some() && f["index"].as_u64() == pick.index && miss < 0.05 * r + 0.05 {
            return Some((o, a, r));
        }
        if miss <= slack.max(0.02 * r) && best.as_ref().is_none_or(|(m, _)| miss < *m) {
            best = Some((miss, (o, a, r)));
        }
    }
    best.map(|(_, c)| c)
}

/// A stored face pick moved onto the current face of the same cylinder: the face of that body
/// whose cylinder passes within `slack` of the stored point and shares its axis, with that face's
/// own pick point. `None` when nothing matches.
pub fn refresh_pick<H: Host>(host: &mut H, pick: &Value, slack: f64) -> Result<Option<Value>> {
    let (Some(body), Some(point)) = (pick["body"].as_str(), v3(&pick["point"])) else {
        return Ok(None);
    };
    let faces = faces_of(host, body)?;
    let mut best: Option<(f64, Value)> = None;
    for f in &faces {
        let c = &f["cylinder"];
        let (Some(o), Some(a), Some(r), Some(p)) =
            (v3(&c["origin"]), v3(&c["axis"]), c["radius"].as_f64(), v3(&f["point"]))
        else {
            continue;
        };
        let a = unit(a);
        let miss = (off_axis(point, o, a).1 - r).abs();
        // Closest radius first, then the face nearest the stored point along the axis.
        let along = (off_axis(p, o, a).0 - off_axis(point, o, a).0).abs();
        let score = miss * 1000.0 + along;
        if miss <= slack && best.as_ref().is_none_or(|(s, _)| score < *s) {
            best = Some((score, json!({"type": "face", "body": body, "index": f["index"], "point": p})));
        }
    }
    Ok(best.map(|(_, v)| v))
}

/// Inside or outside, from the face's outward normal where a short ray toward the axis meets
/// it: away from the axis on a shaft, toward it in a bore. (Some hosts report the face from
/// either side, so the normal decides, not which ray hit.)
fn is_internal<H: Host>(host: &mut H, body: &str, point: V3, origin: V3, axis: V3) -> Result<bool> {
    let (t, _) = off_axis(point, origin, axis);
    let radial = unit(sub(point, add(origin, scale(axis, t))));
    let eps = 0.05;
    let reply = host.run(
        "view.pick",
        json!({"rays": [
            {"origin": add(point, scale(radial, eps)), "dir": scale(radial, -1.0)},
            {"origin": add(point, scale(radial, -eps)), "dir": radial}
        ]}),
    )?;
    for hit in reply["hits"].as_array().into_iter().flatten() {
        let near = hit["body"].as_str() == Some(body)
            && hit["depth"].as_f64().is_some_and(|d| d < 3.0 * eps);
        if let (true, Some(n)) = (near, v3(&hit["normal"])) {
            let d = dot(n, radial);
            if d.abs() > 0.5 {
                return Ok(d < 0.0);
            }
        }
    }
    Err(Error::invalid(
        "faces",
        "Could not tell whether the selected face is a shaft or a bore.",
    ))
}

/// The face's extent along the axis: the circular edges on its surface nearest the pick on
/// either side.
fn interval(edges: &[Value], point: V3, origin: V3, axis: V3, radius: f64) -> Option<(f64, f64)> {
    let tp = off_axis(point, origin, axis).0;
    let (mut lo, mut hi) = (f64::NEG_INFINITY, f64::INFINITY);
    for e in edges {
        let (Some(s), Some(m), Some(n)) = (v3(&e["start"]), v3(&e["mid"]), v3(&e["end"])) else {
            continue;
        };
        let on = |p: V3| (off_axis(p, origin, axis).1 - radius).abs() < 1e-3;
        if !(on(s) && on(m) && on(n)) {
            continue;
        }
        let (ts, tm, tn) = (
            off_axis(s, origin, axis).0,
            off_axis(m, origin, axis).0,
            off_axis(n, origin, axis).0,
        );
        // Circles and arcs keep one axial position; seams and helices do not bound the face.
        if (ts - tm).abs() > 1e-4 || (tn - tm).abs() > 1e-4 {
            continue;
        }
        if tm <= tp + 1e-6 {
            lo = lo.max(tm);
        }
        if tm >= tp - 1e-6 {
            hi = hi.min(tm);
        }
    }
    (lo.is_finite() && hi.is_finite() && hi - lo > 1e-3).then_some((lo, hi))
}

/// Resolve every pick. `slack` lets a stored pick find its face again after an earlier
/// clearance offset moved it.
pub fn analyse<H: Host>(host: &mut H, picks: &[Pick], slack: f64) -> Result<Vec<Cylinder>> {
    let mut out = vec![];
    for pick in picks {
        let faces = faces_of(host, &pick.body)?;
        let (origin, axis, radius) = cylinder_at(&faces, pick, slack).ok_or_else(|| {
            Error::invalid(
                "faces",
                "Select cylindrical faces: a shaft or a round bore.",
            )
        })?;
        // Work from the pick projected onto the exact cylinder.
        let point = {
            let (t, _) = off_axis(pick.point, origin, axis);
            let on_axis = add(origin, scale(axis, t));
            add(on_axis, scale(unit(sub(pick.point, on_axis)), radius))
        };
        let edges = edges_of(host, &pick.body)?;
        let (t0, t1) = interval(&edges, point, origin, axis, radius).ok_or_else(|| {
            Error::invalid(
                "faces",
                "Could not find both ends of the selected cylindrical face.",
            )
        })?;
        let internal = is_internal(host, &pick.body, point, origin, axis)?;
        out.push(Cylinder {
            body: pick.body.clone(),
            point,
            origin,
            axis,
            radius,
            t0,
            t1,
            internal,
        });
    }
    Ok(out)
}

/// Coaxial faces of one radius and one kind, as a common frame: origin, axis, interval.
pub struct Common {
    pub origin: V3,
    pub axis: V3,
    pub radius: f64,
    pub t0: f64,
    pub t1: f64,
    pub internal: bool,
}

pub fn common(cyls: &[Cylinder]) -> Result<Common> {
    let first = &cyls[0];
    let (o, a) = (first.origin, first.axis);
    let (mut t0, mut t1) = (first.t0, first.t1);
    for c in &cyls[1..] {
        if norm(cross(c.axis, a)) > 1e-6 || off_axis(c.origin, o, a).1 > 1e-3 {
            return Err(Error::invalid(
                "faces",
                "The selected faces must share one axis.",
            ));
        }
        if (c.radius - first.radius).abs() > 1e-3 {
            return Err(Error::invalid(
                "faces",
                "The selected faces must have the same diameter.",
            ));
        }
        if c.internal != first.internal {
            return Err(Error::invalid(
                "faces",
                "Select either shafts or bores, not both.",
            ));
        }
        // Faces may point either way; measure every interval along the first axis.
        let s = if dot(c.axis, a) < 0.0 { -1.0 } else { 1.0 };
        let shift = dot(sub(c.origin, o), a);
        let (a0, a1) = (shift + s * c.t0, shift + s * c.t1);
        t0 = t0.min(a0.min(a1));
        t1 = t1.max(a0.max(a1));
    }
    Ok(Common {
        origin: o,
        axis: a,
        radius: first.radius,
        t0,
        t1,
        internal: first.internal,
    })
}

/// Any unit vector square to `axis`.
pub fn perpendicular(axis: V3) -> V3 {
    let seed = if axis[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    unit(cross(cross(axis, seed), axis))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interval_brackets_the_pick() {
        let edges = vec![
            json!({"start": [5, 0, 0], "mid": [-5, 0, 0], "end": [5, 0, 0]}),
            json!({"start": [5, 0, 10], "mid": [-5, 0, 10], "end": [5, 0, 10]}),
            json!({"start": [5, 0, 20], "mid": [-5, 0, 20], "end": [5, 0, 20]}),
            json!({"start": [5, 0, 0], "mid": [5, 0, 5], "end": [5, 0, 10]}),
        ];
        let got = interval(&edges, [5.0, 0.0, 13.0], [0.0; 3], [0.0, 0.0, 1.0], 5.0);
        assert_eq!(got, Some((10.0, 20.0)));
    }

    #[test]
    fn perpendicular_is_square() {
        for a in [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], unit([1.0, 2.0, 3.0])] {
            let p = perpendicular(a);
            assert!(dot(p, a).abs() < 1e-12 && (norm(p) - 1.0).abs() < 1e-12);
        }
    }
}

#[cfg(test)]
mod pick_tests {
    use super::*;

    #[test]
    fn a_mesh_pick_off_the_surface_still_finds_its_cylinder() {
        let faces = vec![json!({"index": 6, "cylinder": {"origin": [0, 0, 8], "axis": [0, 0, 1], "radius": 6.0}})];
        // 0.02 mm inside the exact surface, as a tessellated hit can be.
        let pick = Pick { body: "Base".into(), index: Some(6), point: [5.98, 0.0, 20.0] };
        assert!(cylinder_at(&faces, &pick, 1e-3).is_some());
    }
}
