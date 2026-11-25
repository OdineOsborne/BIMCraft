//! A photovoltaic study: how much sun each roof face takes over a year (`solar_exposure`), and solar panels laid on a face to it
//! (`solar_panels`), counted, sized and their yearly energy reckoned. Area: [structure and MEP](../../../docs/areas/structure-and-mep.md#photovoltaics).
//!
//! The sky is a clear one, so what it gives is an upper bound, unless monthly irradiation from PVGIS (the European Commission's
//! Joint Research Centre's tool, a file the user downloads by hand: nothing here reaches the network) scales it to the
//! place's real weather month by month. Clear sky (all as PVEducation's *Air Mass* and *Diffuse Radiation* pages give them):
//! the beam normal irradiance by Meinel and Meinel's air-mass model, `DNI = 1353 · 0.7^(AM^0.678)` W/m² (*Applied Solar
//! Energy*, 1976), the air mass by Kasten and Young's formula (*Applied Optics* 28, 1989), the diffuse share on a horizontal
//! surface a tenth of it; on a tilted one the diffuse is isotropic (Liu and Jordan), `DHI · (1 + cos β) / 2`, and the ground
//! reflects `albedo · GHI · (1 − cos β) / 2`. The sun's position is `sun.rs`'s, hour by hour on Klein's twelve average days of
//! the months (S. A. Klein, *Solar Energy* 19, 1977), each standing for its month. Shadows are the model's own: for each
//! hour, the scene's opaque solids rasterized from the sun (`Scene::sun_map_sized`), a cell in shadow where something stands
//! nearer the sun.

use serde_json::{Value, json};

use crate::geom::{self, P2};
use crate::model::{Element, Id, Model};
use crate::sun::{Day, Moment};
use crate::view3d::{P3, Scene};

/// Klein's average day of each month, its day of the month.
pub const KLEIN_DAYS: [u32; 12] = [17, 16, 16, 15, 15, 11, 17, 16, 15, 15, 14, 10];
/// The most cells a study samples, all faces together.
pub const MAX_CELLS: usize = 100_000;
/// The side of each hour's shadow map, texels.
pub const MAP_SIDE: u32 = 1024;
/// A face this tilted or less is flat: its panels stand in rows, tilted.
pub const FLAT: f64 = 3.0;

fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: P3, b: P3) -> P3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn unit(a: P3) -> P3 {
    let l = dot(a, a).sqrt().max(1e-12);
    [a[0] / l, a[1] / l, a[2] / l]
}
fn add(a: P3, b: P3) -> P3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn mul(a: P3, k: f64) -> P3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

/// A roof's face: one of its pieces' top, a plane polygon.
#[derive(Clone, Debug)]
pub struct Face {
    pub roof: Id,
    pub index: usize,
    /// Its outline, counter-clockwise seen from above, on its plane.
    pub ring: Vec<P3>,
    /// Its normal, up.
    pub normal: P3,
    /// Across it level (unit, along its eaves) and up it (unit, square to that), its plane's axes; and the outline in them.
    pub across: P3,
    pub up: P3,
    pub flat_ring: Vec<P2>,
}

impl Face {
    /// Degrees from level.
    pub fn tilt(&self) -> f64 {
        self.normal[2].clamp(-1.0, 1.0).acos().to_degrees()
    }

    /// Which way it faces, degrees from true north clockwise (true north `north` degrees clockwise of project north); a flat face
    /// faces up, and says south.
    pub fn azimuth(&self, north: f64) -> f64 {
        if self.tilt() < 0.5 {
            return 180.0;
        }
        (self.normal[0].atan2(self.normal[1]).to_degrees() - north).rem_euclid(360.0)
    }

    /// Its area, mm² on its plane.
    pub fn area(&self) -> f64 {
        geom::area(&self.flat_ring).abs()
    }

    /// The point at `(u, v)` of its plane.
    pub fn point(&self, q: P2) -> P3 {
        add(self.ring[0], add(mul(self.across, q.0), mul(self.up, q.1)))
    }

    /// Point `p`, on or near its plane, in its axes.
    pub fn uv(&self, p: P3) -> P2 {
        let d = sub(p, self.ring[0]);
        P2(dot(d, self.across), dot(d, self.up))
    }
}

/// Roof `id`'s faces: each piece's top.
pub fn faces_of(m: &Model, id: Id) -> Vec<Face> {
    let Some(Element::Roof(r)) = m.elements.get(id) else { return Vec::new() };
    let mut out = Vec::new();
    for (index, (ring, _, top)) in m.roof_prisms(r).into_iter().enumerate() {
        let mut ring = ring;
        if geom::area(&ring) < 0.0 {
            ring.reverse();
        }
        if ring.len() < 3 {
            continue;
        }
        let lifted = top.lift(&ring);
        let normal = unit([-top.g.0, -top.g.1, 1.0]);
        let level = cross([0.0, 0.0, 1.0], normal);
        let across = if dot(level, level) < 1e-12 { [1.0, 0.0, 0.0] } else { unit(level) };
        let up = cross(normal, across);
        let mut face = Face { roof: id, index, ring: lifted, normal, across, up, flat_ring: Vec::new() };
        face.flat_ring = face.ring.iter().map(|p| face.uv(*p)).collect();
        out.push(face);
    }
    out
}

/// The project's roofs' faces, or those of `roofs`.
pub fn faces(m: &Model, roofs: Option<&[Id]>) -> Vec<Face> {
    let ids: Vec<Id> = match roofs {
        Some(r) => r.to_vec(),
        None => m.elements.iter().filter(|(_, e)| matches!(e, Element::Roof(_))).map(|(id, _)| *id).collect(),
    };
    ids.into_iter().flat_map(|id| faces_of(m, id)).collect()
}

/// The clear sky's beam normal, diffuse horizontal and global horizontal irradiance (W/m²) with the sun `altitude` degrees up.
pub fn clear_sky(altitude: f64) -> (f64, f64, f64) {
    if altitude <= 0.0 {
        return (0.0, 0.0, 0.0);
    }
    let zenith = 90.0 - altitude;
    let am = 1.0 / (zenith.to_radians().cos() + 0.50572 * (96.07995 - zenith).powf(-1.6364));
    let dni = 1353.0 * 0.7f64.powf(am.powf(0.678));
    let dhi = 0.1 * dni;
    (dni, dhi, dni * zenith.to_radians().cos() + dhi)
}

/// Irradiance on a surface of unit normal `n` (W/m²) with the sun `toward` (unit) `altitude` degrees up, `lit` by it or not,
/// and the ground's `albedo`.
pub fn on_surface(n: P3, toward: P3, altitude: f64, lit: bool, albedo: f64) -> f64 {
    let (dni, dhi, ghi) = clear_sky(altitude);
    let cos_beta = n[2].clamp(-1.0, 1.0);
    let beam = if lit { dni * dot(n, toward).max(0.0) } else { 0.0 };
    beam + dhi * (1.0 + cos_beta) / 2.0 + albedo * ghi * (1.0 - cos_beta) / 2.0
}

/// One hour of the study: its month (0 to 11), the way to the sun and how high it stands.
#[derive(Clone, Copy, Debug)]
struct Hour {
    month: usize,
    toward: P3,
    altitude: f64,
}

/// The hours the sun is up on Klein's days of `year`, at half past each hour on the place's clock.
fn hours(m: &Model, year: i32) -> Vec<Hour> {
    let mut out = Vec::new();
    for (month, day) in KLEIN_DAYS.iter().enumerate() {
        let day = Day { year, month: month as u32 + 1, day: *day };
        for h in 0..24 {
            let at = Moment { day, minutes: h * 60 + 30 };
            let (Some(p), Some(toward)) = (crate::sun::position_at(m, at), crate::sun::toward_at(m, at)) else { continue };
            if p.altitude > 0.0 {
                out.push(Hour { month, toward, altitude: p.altitude });
            }
        }
    }
    out
}

fn days_in_month(year: i32, month: usize) -> f64 {
    let first = Day { year, month: month as u32 + 1, day: 1 }.number();
    let next = if month == 11 { Day { year: year + 1, month: 1, day: 1 } } else { Day { year, month: month as u32 + 2, day: 1 } }.number();
    (next - first) as f64
}

/// Monthly global horizontal irradiation, kWh/m², read from what PVGIS's Monthly radiation tool writes (its CSV or text, a
/// column headed `H(h)_m`, a row each year and month, averaged over the years), or twelve numbers one to a line.
pub fn read_pvgis(text: &str) -> Result<[f64; 12], String> {
    let split = |l: &str| l.split(['\t', ',', ';']).map(str::trim).filter(|t| !t.is_empty()).map(String::from).collect::<Vec<_>>();
    let lines: Vec<&str> = text.lines().take(100_000).collect();
    let header = lines.iter().position(|l| l.contains("H(h)_m"));
    let mut sums = [0.0; 12];
    let mut counts = [0usize; 12];
    match header {
        Some(h) => {
            let names = split(lines[h]);
            let col = names.iter().position(|n| n == "H(h)_m").ok_or("its H(h)_m heading is not a column of its own")?;
            let month_col = names.iter().position(|n| n.eq_ignore_ascii_case("month")).ok_or("it has no month column beside H(h)_m")?;
            for line in &lines[h + 1..] {
                let cells = split(line);
                let (Some(month), Some(value)) = (cells.get(month_col), cells.get(col)) else { continue };
                let (Ok(month), Ok(value)) = (month.parse::<usize>(), value.parse::<f64>()) else { continue };
                if (1..=12).contains(&month) && value.is_finite() && (0.0..=400.0).contains(&value) {
                    sums[month - 1] += value;
                    counts[month - 1] += 1;
                }
            }
        }
        None => {
            let numbers: Vec<f64> = lines.iter().filter_map(|l| l.trim().parse::<f64>().ok()).collect();
            if numbers.len() != 12 {
                return Err("it is no PVGIS monthly radiation file (no H(h)_m column) nor twelve monthly values".into());
            }
            for (k, v) in numbers.into_iter().enumerate() {
                sums[k] = v;
                counts[k] = 1;
            }
        }
    }
    let mut out = [0.0; 12];
    for k in 0..12 {
        if counts[k] == 0 {
            return Err(format!("it has no irradiation for month {}", k + 1));
        }
        out[k] = sums[k] / counts[k] as f64;
        if !(out[k].is_finite() && (0.0..=400.0).contains(&out[k])) {
            return Err(format!("its irradiation for month {} is {} kWh/m², not a month's", k + 1, out[k]));
        }
    }
    Ok(out)
}

/// A cell of a face: where its middle is, and the sun it takes, kWh/m² a year.
#[derive(Clone, Copy, Debug)]
pub struct Cell {
    pub at: P3,
    pub uv: P2,
    pub kwh: f64,
}

/// What a face takes: its cells, its mean, each month's mean.
#[derive(Clone, Debug)]
pub struct Exposure {
    pub face: Face,
    pub cells: Vec<Cell>,
    pub monthly: [f64; 12],
    pub mean: f64,
}

/// A whole study.
#[derive(Clone, Debug)]
pub struct Study {
    pub faces: Vec<Exposure>,
    /// The best a plane takes there, unshaded: its tilt, its azimuth (true) and kWh/m² a year.
    pub best: (f64, f64, f64),
    /// Each month's factor from the clear sky to PVGIS's, where it was given.
    pub scale: Option<[f64; 12]>,
    pub latitude: f64,
}

/// The year a study reckons its days in: its Sun Settings' date's.
fn year_of(m: &Model) -> i32 {
    Day::parse(&m.sun.date).map_or(2026, |d| d.year)
}

/// How much a plane of normal `n`, unshaded, takes each month (kWh/m²).
fn unshaded(hours: &[Hour], n: P3, albedo: f64, year: i32) -> [f64; 12] {
    let mut out = [0.0; 12];
    for h in hours {
        out[h.month] += on_surface(n, h.toward, h.altitude, true, albedo) / 1000.0 * days_in_month(year, h.month);
    }
    out
}

/// The normal, in project axes, of a plane `tilt` degrees from level facing true azimuth `azimuth`.
pub fn normal_of(tilt: f64, azimuth: f64, north: f64) -> P3 {
    let (b, a) = (tilt.to_radians(), (azimuth + north).to_radians());
    [b.sin() * a.sin(), b.sin() * a.cos(), b.cos()]
}

/// How much sun each of `points` takes a year (kWh/m²), each a point and the unit normal of the surface there, shaded by the
/// model, scaled to `pvgis` where given: as [`study`] reckons its cells.
pub fn exposure_at(m: &Model, points: &[(P3, P3)], albedo: f64, pvgis: Option<[f64; 12]>) -> Result<Vec<f64>, String> {
    crate::sun::place(m).ok_or("the project has no place for the sun: give `sun_settings` a latitude and longitude")?;
    let year = year_of(m);
    let hours = hours(m, year);
    let scene = Scene::new(m);
    let look = crate::graphics::Look::default();
    let mut monthly = vec![[0.0; 12]; points.len()];
    for h in &hours {
        let map = scene.sun_map_sized(&look, h.toward, MAP_SIDE);
        let days = days_in_month(year, h.month);
        for (k, (at, n)) in points.iter().enumerate() {
            let lit = map.as_ref().is_none_or(|map| map.lit(add(*at, mul(*n, 30.0))));
            monthly[k][h.month] += on_surface(*n, h.toward, h.altitude, lit, albedo) / 1000.0 * days;
        }
    }
    let clear = unshaded(&hours, [0.0, 0.0, 1.0], albedo, year);
    let factor = |k: usize| pvgis.map_or(1.0, |p| if clear[k] > 0.0 { p[k] / clear[k] } else { 0.0 });
    Ok(monthly.iter().map(|mo| (0..12).map(|k| mo[k] * factor(k)).sum()).collect())
}

/// The study of `faces` sampled every `cell` mm, the ground's `albedo`, scaled to `pvgis` where given.
pub fn study(m: &Model, faces: Vec<Face>, cell: f64, albedo: f64, pvgis: Option<[f64; 12]>) -> Result<Study, String> {
    let (latitude, _) = crate::sun::place(m).ok_or("the project has no place for the sun: give `sun_settings` a latitude and longitude")?;
    let year = year_of(m);
    let hours = hours(m, year);
    let north = crate::sun::true_north(m);
    // The cells of each face.
    let mut cells: Vec<Vec<Cell>> = Vec::new();
    let mut total = 0;
    for f in &faces {
        let (mut lo, mut hi) = (P2(f64::INFINITY, f64::INFINITY), P2(f64::NEG_INFINITY, f64::NEG_INFINITY));
        for q in &f.flat_ring {
            (lo, hi) = (P2(lo.0.min(q.0), lo.1.min(q.1)), P2(hi.0.max(q.0), hi.1.max(q.1)));
        }
        let mut own = Vec::new();
        let (nu, nv) = (((hi.0 - lo.0) / cell).ceil() as usize, ((hi.1 - lo.1) / cell).ceil() as usize);
        if nu.saturating_mul(nv) > MAX_CELLS {
            return Err(format!("a roof face would be {} cells, past the {MAX_CELLS} a study takes: give a larger `cell`", nu * nv));
        }
        for i in 0..nu {
            for j in 0..nv {
                let q = P2(lo.0 + (i as f64 + 0.5) * cell, lo.1 + (j as f64 + 0.5) * cell);
                if geom::contains(&f.flat_ring, q) {
                    own.push(Cell { at: f.point(q), uv: q, kwh: 0.0 });
                }
            }
        }
        total += own.len();
        if total > MAX_CELLS {
            return Err(format!("the roofs would be more than {MAX_CELLS} cells: give a larger `cell`"));
        }
        cells.push(own);
    }
    // Each hour, from the sun: what it reaches.
    let scene = Scene::new(m);
    let look = crate::graphics::Look::default();
    let mut monthly: Vec<Vec<[f64; 12]>> = cells.iter().map(|c| vec![[0.0; 12]; c.len()]).collect();
    for h in &hours {
        let map = scene.sun_map_sized(&look, h.toward, MAP_SIDE);
        let days = days_in_month(year, h.month);
        for (k, f) in faces.iter().enumerate() {
            for (c, cell) in cells[k].iter().enumerate() {
                // Lifted off its own surface a little, so the roof doesn't shadow itself.
                let lit = map.as_ref().is_none_or(|map| map.lit(add(cell.at, mul(f.normal, 30.0))));
                monthly[k][c][h.month] += on_surface(f.normal, h.toward, h.altitude, lit, albedo) / 1000.0 * days;
            }
        }
    }
    // PVGIS's months over the clear sky's on the level.
    let scale = pvgis.map(|p| {
        let clear = unshaded(&hours, [0.0, 0.0, 1.0], albedo, year);
        std::array::from_fn(|k| if clear[k] > 0.0 { p[k] / clear[k] } else { 0.0 })
    });
    let factor = |k: usize| scale.map_or(1.0, |s: [f64; 12]| s[k]);
    let mut out = Vec::new();
    for ((face, mut cells), months) in faces.into_iter().zip(cells).zip(monthly) {
        let mut sum = [0.0; 12];
        for (cell, mo) in cells.iter_mut().zip(&months) {
            cell.kwh = (0..12).map(|k| mo[k] * factor(k)).sum();
            for k in 0..12 {
                sum[k] += mo[k] * factor(k);
            }
        }
        let n = cells.len().max(1) as f64;
        let monthly: [f64; 12] = std::array::from_fn(|k| sum[k] / n);
        let mean = monthly.iter().sum();
        out.push(Exposure { face, cells, monthly, mean });
    }
    // The best plane: facing the equator, every 5° of tilt.
    let azimuth = if latitude >= 0.0 { 180.0 } else { 0.0 };
    let best = (0..=18)
        .map(|k| {
            let tilt = f64::from(k) * 5.0;
            let months = unshaded(&hours, normal_of(tilt, azimuth, north), albedo, year);
            (tilt, azimuth, (0..12).map(|k| months[k] * factor(k)).sum::<f64>())
        })
        .max_by(|a, b| a.2.total_cmp(&b.2))
        .unwrap_or((0.0, azimuth, 0.0));
    Ok(Study { faces: out, best, scale, latitude })
}

fn round(x: f64, k: f64) -> f64 {
    (x * k).round() / k
}

/// A study as `solar_exposure` replies with it.
pub fn json_of(m: &Model, s: &Study, with_cells: bool) -> Value {
    let north = crate::sun::true_north(m);
    let faces: Vec<Value> = s
        .faces
        .iter()
        .map(|e| {
            let mut v = json!({
                "roof": e.face.roof, "face": e.face.index, "tilt": round(e.face.tilt(), 10.0), "azimuth": round(e.face.azimuth(north), 10.0),
                "area_m2": round(e.face.area() / 1e6, 100.0), "kwh_m2_year": round(e.mean, 10.0),
                "share_of_best": if s.best.2 > 0.0 { round(e.mean / s.best.2, 1000.0) } else { 0.0 },
                "monthly_kwh_m2": e.monthly.map(|x| round(x, 10.0)),
                "cells": e.cells.len(),
            });
            if with_cells {
                v["grid"] = json!(e.cells.iter().map(|c| json!([round(c.at[0], 1.0), round(c.at[1], 1.0), round(c.at[2], 1.0), round(c.kwh, 10.0)])).collect::<Vec<_>>());
            }
            v
        })
        .collect();
    json!({
        "faces": faces,
        "best": {"tilt": s.best.0, "azimuth": s.best.1, "kwh_m2_year": round(s.best.2, 10.0)},
        "latitude": s.latitude,
        "sky": if s.scale.is_some() { "PVGIS: the clear sky scaled month by month to the irradiation of the file given" } else {
            "clear sky: no PVGIS file was given, so these are the most the place's sun can give (an upper bound), not what its weather will"
        },
    })
}

/// A solar panel's family, by name: a glass slab `Width` by `Length`, `Thickness` thick, centred on its origin, whose type says
/// its nominal power (W, at standard test conditions) and efficiency; work plane-based and tilting with what it is on. IFC writes
/// its components as `IfcSolarDevice`s of type `SOLARPANEL`.
pub fn panel_family(language: crate::language::Language) -> (String, Value) {
    let w = |s: &str| language.word(s).to_string();
    let (width, length, thick) = (w("Width"), w("Length"), w("Thickness"));
    let f = |e: String| Value::String(e);
    let glass = w("Glass");
    (
        w(bimcraft_i18n::msg!("Solar Panel")),
        json!({
            "category": "generic",
            "ifc": {"class": "IFCSOLARDEVICE", "predefined": "SOLARPANEL"},
            "work_plane_based": true,
            "always_vertical": false,
            "parameters": [
                {"name": width, "value": 1134.0},
                {"name": length, "value": 1722.0},
                {"name": thick, "value": 35.0},
                {"name": PEAK, "kind": "number", "value": 430.0},
                {"name": EFFICIENCY, "kind": "number", "value": 0.22},
                {"name": YEARLY, "kind": "number", "instance": true, "value": 0.0}
            ],
            "types": {"430 Wp 1722 x 1134": {}},
            "forms": [{
                "profile": [[f(format!("-({width}) / 2")), f(format!("-({length}) / 2"))], [f(format!("{width} / 2")), f(format!("-({length}) / 2"))],
                            [f(format!("{width} / 2")), f(format!("{length} / 2"))], [f(format!("-({width}) / 2")), f(format!("{length} / 2"))]],
                "from": 0, "to": f(thick.clone()), "material": glass
            }]
        }),
    )
}

/// The panel family's parameters the study reads and writes, by these names whatever the project's language: its peak power (W,
/// at standard test conditions), its efficiency (0 to 1) and, each panel's own, the energy it makes in a year (kWh).
pub const PEAK: &str = "Peak Power";
pub const EFFICIENCY: &str = "Efficiency";
pub const YEARLY: &str = "Yearly Energy";

/// Where panels go on a face: each one's middle on the face (u, v in its axes, or for a flat face in rows), the exposure under it,
/// and for a flat face the row's lower edge and tilt.
#[derive(Clone, Debug)]
pub struct Slot {
    pub centre: P3,
    pub kwh_m2: f64,
}

/// The distance from `q` to the ring's nearest edge.
fn inset(ring: &[P2], q: P2) -> f64 {
    geom::ring_edges(ring)
        .map(|(a, b)| {
            let d = b - a;
            let t = ((q - a).dot(d) / d.dot(d).max(1e-12)).clamp(0.0, 1.0);
            q.dist(a + d * t)
        })
        .fold(f64::INFINITY, f64::min)
}

/// The slots of panels `w` across by `l` up a sloped face, `gap` apart, `margin` from its edges (`ridge` from its top edges),
/// under each the mean of the cells it covers.
pub fn slots_sloped(e: &Exposure, (w, l, gap): (f64, f64, f64), margin: f64, ridge: f64) -> Vec<Slot> {
    let ring = &e.face.flat_ring;
    let top = ring.iter().map(|q| q.1).fold(f64::NEG_INFINITY, f64::max);
    let clear = |q: P2| {
        // Its distance from each edge: the ridge's (an edge along the face's top) asks the more.
        geom::ring_edges(ring).all(|(a, b)| {
            let d = b - a;
            let t = ((q - a).dot(d) / d.dot(d).max(1e-12)).clamp(0.0, 1.0);
            let need = if (a.1 - top).abs() < 1.0 && (b.1 - top).abs() < 1.0 { ridge } else { margin };
            q.dist(a + d * t) >= need - 1e-6
        }) && geom::contains(ring, q)
    };
    let (mut lo, mut hi) = (P2(f64::INFINITY, f64::INFINITY), P2(f64::NEG_INFINITY, f64::NEG_INFINITY));
    for q in ring {
        (lo, hi) = (P2(lo.0.min(q.0), lo.1.min(q.1)), P2(hi.0.max(q.0), hi.1.max(q.1)));
    }
    let mut out = Vec::new();
    let (nu, nv) = (((hi.0 - lo.0) / (w + gap)) as usize, ((hi.1 - lo.1) / (l + gap)) as usize);
    for j in 0..nv.min(500) {
        for i in 0..nu.min(500) {
            let c = P2(lo.0 + margin + w / 2.0 + i as f64 * (w + gap), lo.1 + margin + l / 2.0 + j as f64 * (l + gap));
            let corners = [P2(-w, -l), P2(w, -l), P2(w, l), P2(-w, l)].map(|d| c + d * 0.5);
            if corners.iter().all(|q| clear(*q)) {
                out.push(Slot { centre: e.face.point(c), kwh_m2: under(e, c, w, l) });
            }
        }
    }
    out
}

/// The mean exposure of the cells of `e` inside the rectangle `w` by `l` round `c` (u, v), or the nearest cell's.
fn under(e: &Exposure, c: P2, w: f64, l: f64) -> f64 {
    let inside: Vec<f64> =
        e.cells.iter().filter(|k| (k.uv.0 - c.0).abs() <= w / 2.0 && (k.uv.1 - c.1).abs() <= l / 2.0).map(|k| k.kwh).collect();
    if inside.is_empty() {
        e.cells.iter().min_by(|a, b| a.uv.dist(c).total_cmp(&b.uv.dist(c))).map_or(0.0, |k| k.kwh)
    } else {
        inside.iter().sum::<f64>() / inside.len() as f64
    }
}

/// The gap between rows of panels `l` long tilted `tilt` degrees at latitude `lat` so that at solar noon on the winter solstice
/// one row doesn't shade the next: `l · sin β / tan h`, `h = 90° − |lat| − 23.44°` the sun's height then; and the rows' pitch,
/// `l · cos β` plus it. None where the sun stands no higher than 1° then (past the polar circles).
pub fn row_spacing(l: f64, tilt: f64, lat: f64) -> Option<(f64, f64)> {
    let h = 90.0 - lat.abs() - 23.44;
    if h <= 1.0 {
        return None;
    }
    let b = tilt.to_radians();
    let gap = l * b.sin() / h.to_radians().tan();
    Some((gap, l * b.cos() + gap))
}

/// A flat face's rows: panels `w` wide and `l` long tilted `tilt` facing `facing` (a unit horizontal way, project axes), rows
/// `pitch` apart, `gap` between panels in a row, `margin` from the face's edges. Each slot's middle, and its row's lower edge's
/// ends.
pub fn slots_flat(e: &Exposure, (w, l, gap): (f64, f64, f64), tilt: f64, facing: P2, pitch: f64, margin: f64) -> Vec<(Slot, [P3; 2])> {
    let ring: Vec<P2> = e.face.ring.iter().map(|p| P2(p[0], p[1])).collect();
    let z = e.face.ring.iter().map(|p| p[2]).fold(f64::NEG_INFINITY, f64::max);
    let along = facing.perp();
    let depth = l * tilt.to_radians().cos();
    let (s_lo, s_hi) = ring.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), q| (a.min(q.dot(facing)), b.max(q.dot(facing))));
    let (t_lo, t_hi) = ring.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), q| (a.min(q.dot(along)), b.max(q.dot(along))));
    let mut out = Vec::new();
    if pitch <= 0.0 {
        return out;
    }
    // From the edge it faces back: the first row's front edge `margin` in, at the facing side.
    let mut front = s_hi - margin;
    for _ in 0..500 {
        let back = front - depth;
        if back < s_lo + margin {
            break;
        }
        let mut t = t_lo + margin;
        while t + w <= t_hi - margin + 1e-6 {
            let corners = [(front, t), (front, t + w), (back, t + w), (back, t)].map(|(s, tt)| facing * s + along * tt);
            if corners.iter().all(|q| geom::contains(&ring, *q) && inset(&ring, *q) >= margin - 1e-6) {
                let mid = facing * ((front + back) / 2.0) + along * (t + w / 2.0);
                let rise = l / 2.0 * tilt.to_radians().sin();
                let lower = [facing * front + along * t, facing * front + along * (t + w)].map(|q| [q.0, q.1, z]);
                let near = e.cells.iter().min_by(|a, b| P2(a.at[0], a.at[1]).dist(mid).total_cmp(&P2(b.at[0], b.at[1]).dist(mid)));
                out.push((Slot { centre: [mid.0, mid.1, z + rise], kwh_m2: near.map_or(0.0, |c| c.kwh) }, lower));
            }
            t += w + gap;
        }
        front -= pitch;
    }
    out
}
