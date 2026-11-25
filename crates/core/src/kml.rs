//! Google Earth's KML (OGC 07-147r2, KML 2.2), to place the building on the map by hand where its drawing has no north: the ground
//! floor's plan written as a `GroundOverlay` (a picture of it, with a `LatLonBox` round it turned by `rotation`) and its
//! footprint as a polygon, where the project's place says (`kml_export`); moved and turned onto the real house in Google Earth
//! Pro and saved, the file read back for the place and the angle to true north (`kml_import`). Nothing reaches the network: the
//! file goes through the user's hands. Area: [views and graphics](../../../docs/areas/views-and-graphics.md#sun-and-shadows).
//!
//! The map is taken flat round the place (a sphere's radius, [`EARTH`]): for a building, metres off at most over kilometres.

use crate::geom::P2;
use crate::model::{Id, Model};

/// The earth's mean radius, mm (IUGG's).
pub const EARTH: f64 = 6_371_008_800.0;
/// The side of the plan's picture, px.
pub const SIDE: u32 = 2048;
/// How far the box read back may differ in size from the plan's before it is taken for scaled, a fraction.
pub const SIZE_SLACK: f64 = 0.03;
/// The most bytes of KML a file is read to.
pub const MAX_KML: usize = 16 << 20;

/// What a `GroundOverlay`'s box says: its edges (degrees) and its turn about its middle, degrees counter-clockwise.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LatLonBox {
    pub north: f64,
    pub south: f64,
    pub east: f64,
    pub west: f64,
    pub rotation: f64,
}

impl LatLonBox {
    fn centre(&self) -> (f64, f64) {
        ((self.north + self.south) / 2.0, (self.east + self.west) / 2.0)
    }

    /// How tall and wide it is on the ground, mm.
    fn size(&self) -> (f64, f64) {
        let (lat, _) = self.centre();
        let k = EARTH * std::f64::consts::PI / 180.0;
        ((self.north - self.south) * k, (self.east - self.west) * k * lat.to_radians().cos())
    }
}

/// The level whose plan is the ground floor's: the one nearest elevation 0.
pub fn ground_level(m: &Model) -> Option<Id> {
    m.levels().into_iter().min_by(|a, b| a.1.elevation.abs().total_cmp(&b.1.elevation.abs())).map(|(id, _)| id)
}

/// How the plan of `level` lies: its picture's middle (model mm), its width and height (mm), and how far its picture is
/// turned from project north (degrees counter-clockwise, as a plan turned to true north is).
fn framing(m: &Model, level: Id) -> (crate::render::Drawing, P2, f64, f64, f64) {
    let d = crate::render::plan(m, level, SIDE, SIDE);
    let v = d.view;
    let k = 1.0 / v.scale.max(1e-12);
    (d, P2(v.cx, v.cy), f64::from(v.width) * k, f64::from(v.height) * k, v.angle)
}

/// Point `p` of the project (mm, project axes) on the map, the project's origin at `origin` (latitude, longitude) and true north
/// `north` degrees clockwise from project north: east and north of the origin, turned, over the sphere.
pub fn to_map(p: P2, origin: (f64, f64), north: f64) -> (f64, f64) {
    let (s, c) = north.to_radians().sin_cos();
    let (e, n) = (p.0 * c - p.1 * s, p.0 * s + p.1 * c);
    let k = 180.0 / (std::f64::consts::PI * EARTH);
    (origin.0 + n * k, origin.1 + e * k / origin.0.to_radians().cos().max(1e-9))
}

/// The project's origin, where point `p` stands at `at` (latitude, longitude): [`to_map`] undone.
fn origin_of(p: P2, at: (f64, f64), north: f64) -> (f64, f64) {
    let (s, c) = north.to_radians().sin_cos();
    let (e, n) = (p.0 * c - p.1 * s, p.0 * s + p.1 * c);
    let k = 180.0 / (std::f64::consts::PI * EARTH);
    let lat = at.0 - n * k;
    (lat, at.1 - e * k / lat.to_radians().cos().max(1e-9))
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// What `kml_export` writes: the KML, and the plan's picture its overlay names (`image`), transparent where the plan is paper.
pub struct Written {
    pub kml: String,
    pub png: Vec<u8>,
    pub level: Id,
    pub box_: LatLonBox,
}

/// The ground floor's plan (or `level`'s) and its footprint as KML, the project's origin at `origin` (latitude, longitude),
/// its picture named `image` beside it.
pub fn write(m: &Model, level: Option<Id>, origin: (f64, f64), image: &str) -> Result<Written, String> {
    let level = level.or_else(|| ground_level(m)).ok_or("the project has no level to draw")?;
    let north = crate::sun::true_north(m);
    let (drawing, mid, w, h, turned) = framing(m, level);
    let centre = to_map(mid, origin, north);
    let k = 180.0 / (std::f64::consts::PI * EARTH);
    let (dlat, dlon) = (h / 2.0 * k, w / 2.0 * k / centre.0.to_radians().cos().max(1e-9));
    // KML turns the picture counter-clockwise; ours stands with project north up, turned as its plan is.
    let rotation = (north - turned + 180.0).rem_euclid(360.0) - 180.0;
    let box_ = LatLonBox { north: centre.0 + dlat, south: centre.0 - dlat, east: centre.1 + dlon, west: centre.1 - dlon, rotation };
    let png = crate::render::png_clear(&drawing)?;
    // The footprint: the outline of the level's walls along their centre lines, or the plan's extent.
    let outline = crate::commands::floor_outline(m, level).map(|(o, _)| o).unwrap_or_else(|| {
        let (a, b) = (mid - P2(w / 2.0, h / 2.0), mid + P2(w / 2.0, h / 2.0));
        vec![a, P2(b.0, a.1), b, P2(a.0, b.1)]
    });
    let ring: Vec<String> = outline
        .iter()
        .chain(outline.first())
        .map(|p| {
            let (lat, lon) = to_map(*p, origin, north);
            format!("{lon:.8},{lat:.8},0")
        })
        .collect();
    let name = escape(&m.name);
    let level_name = escape(&crate::commands::level_title(m, level));
    let kml = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<kml xmlns="http://www.opengis.net/kml/2.2">
<Document>
<name>{name}</name>
<description>Move and turn the plan onto the building, keeping its size, then save it as KML or KMZ and read it back in BIMCraft (kml_import).</description>
<GroundOverlay>
<name>{name}: {level_name}</name>
<color>c0ffffff</color>
<Icon><href>{image}</href></Icon>
<LatLonBox>
<north>{:.9}</north>
<south>{:.9}</south>
<east>{:.9}</east>
<west>{:.9}</west>
<rotation>{:.6}</rotation>
</LatLonBox>
</GroundOverlay>
<Placemark>
<name>{name}: footprint</name>
<Style><LineStyle><color>ff0000ff</color><width>2</width></LineStyle><PolyStyle><fill>0</fill></PolyStyle></Style>
<Polygon><tessellate>1</tessellate><outerBoundaryIs><LinearRing><coordinates>{}</coordinates></LinearRing></outerBoundaryIs></Polygon>
</Placemark>
</Document>
</kml>
"#,
        box_.north,
        box_.south,
        box_.east,
        box_.west,
        box_.rotation,
        ring.join(" "),
        image = escape(image),
    );
    Ok(Written { kml, png, level, box_ })
}

/// The text inside `<tag>…</tag>` in `xml`, from `from` on, with where it ends; namespaces' prefixes passed over.
fn inside<'a>(xml: &'a str, tag: &str, from: usize) -> Option<(&'a str, usize)> {
    let mut at = from;
    loop {
        let start = at + xml.get(at..)?.find('<')?;
        let rest = xml.get(start + 1..)?;
        let name_end = rest.find(|c: char| c == '>' || c == '/' || c.is_whitespace())?;
        let name = &rest[..name_end];
        let local = name.rsplit(':').next().unwrap_or(name);
        let head_end = start + 1 + rest.find('>')?;
        if local == tag && !xml.get(start..head_end)?.ends_with('/') {
            let close_from = head_end + 1;
            let body = xml.get(close_from..)?;
            // The first closing tag of that local name.
            let mut k = 0;
            loop {
                let c = k + body.get(k..)?.find("</")?;
                let close = body.get(c + 2..)?;
                let close_name = &close[..close.find('>')?];
                if close_name.rsplit(':').next() == Some(tag) {
                    return Some((&body[..c], close_from + c + 3 + close_name.len()));
                }
                k = c + 2;
            }
        }
        at = head_end + 1;
    }
}

/// The KML of what Google Earth saved: KML itself, or KMZ (a zip holding it, `doc.kml` or the first `.kml`).
pub fn text_of(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() > MAX_KML * 4 {
        return Err(format!("the file is {} MB, more than a KML of one building comes to", bytes.len() >> 20));
    }
    if bytes.starts_with(b"PK") {
        let listed =
            crate::xlsx::zip_listed(bytes, &|n| n.to_ascii_lowercase().ends_with(".kml")).ok_or("it is no KMZ: its zip is broken")?;
        let entry = listed
            .iter()
            .find(|e| e.0.eq_ignore_ascii_case("doc.kml"))
            .or_else(|| listed.first())
            .ok_or("it is a zip with no KML in it")?;
        let body = crate::xlsx::zip_inflate(bytes, entry, MAX_KML as u64)
            .map_err(|e| e.unwrap_or_else(|| "it is no KMZ: its zip is broken".to_string()))?;
        if body.len() > MAX_KML {
            return Err(format!("its KML comes to more than {} MB", MAX_KML >> 20));
        }
        return Ok(String::from_utf8_lossy(&body).into_owned());
    }
    if bytes.len() > MAX_KML {
        return Err(format!("its KML comes to more than {} MB", MAX_KML >> 20));
    }
    Ok(String::from_utf8_lossy(bytes).into_owned())
}

/// The first `GroundOverlay`'s box in `kml`.
pub fn read_box(kml: &str) -> Result<LatLonBox, String> {
    let (overlay, _) = inside(kml, "GroundOverlay", 0).ok_or("it has no ground overlay: save the plan's overlay from Google Earth")?;
    let (b, _) = inside(overlay, "LatLonBox", 0).ok_or("its ground overlay has no LatLonBox")?;
    let num = |tag: &str| -> Result<f64, String> {
        let (t, _) = inside(b, tag, 0).ok_or_else(|| format!("its LatLonBox has no <{tag}>"))?;
        t.trim()
            .parse::<f64>()
            .ok()
            .filter(|x| x.is_finite())
            .ok_or_else(|| format!("its LatLonBox's <{tag}> is `{}`, no number", t.trim()))
    };
    let rotation = match inside(b, "rotation", 0) {
        Some(_) => num("rotation")?,
        None => 0.0,
    };
    let box_ = LatLonBox { north: num("north")?, south: num("south")?, east: num("east")?, west: num("west")?, rotation };
    let ok = (-90.0..=90.0).contains(&box_.north)
        && (-90.0..=90.0).contains(&box_.south)
        && box_.north > box_.south
        && (-180.0..=180.0).contains(&box_.east)
        && (-180.0..=180.0).contains(&box_.west)
        && box_.east > box_.west
        && (-360.0..=360.0).contains(&box_.rotation);
    if !ok {
        return Err(format!("its LatLonBox is no box on the map: {box_:?}"));
    }
    Ok(box_)
}

/// Where the overlay of `level`'s plan (the ground floor's by default) read back from `kml` puts the project: its origin's
/// latitude and longitude, and true north's angle (degrees clockwise from project north, 0 to 360). Refused where the box's size
/// is not the plan's within [`SIZE_SLACK`], as when it was scaled in Google Earth, or the plan has changed since.
pub fn place_of(m: &Model, level: Option<Id>, kml: &str) -> Result<((f64, f64), f64), String> {
    let level = level.or_else(|| ground_level(m)).ok_or("the project has no level to draw")?;
    let b = read_box(kml)?;
    let (_, mid, w, h, turned) = framing(m, level);
    let (bh, bw) = b.size();
    let off = |a: f64, b: f64| (a - b).abs() / b.max(1.0);
    if off(bw, w) > SIZE_SLACK || off(bh, h) > SIZE_SLACK {
        return Err(format!(
            "the overlay is {:.1} x {:.1} m and the plan {:.1} x {:.1} m: it was scaled in Google Earth (only move and turn it), or the \
             plan has changed since it was written; write it again with kml_export",
            bw / 1000.0,
            bh / 1000.0,
            w / 1000.0,
            h / 1000.0
        ));
    }
    let north = (b.rotation + turned).rem_euclid(360.0);
    Ok((origin_of(mid, b.centre(), north), north))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_point_goes_to_the_map_and_back() {
        for north in [0.0, 30.0, -45.0, 170.0] {
            let origin = (44.40651, 8.93386);
            let p = P2(12_000.0, -7_500.0);
            let on_map = to_map(p, origin, north);
            let back = origin_of(p, on_map, north);
            assert!((back.0 - origin.0).abs() < 1e-9 && (back.1 - origin.1).abs() < 1e-9, "{north}: {back:?}");
        }
        // 1 km north is a ninth of a hundredth of a degree; 1 km east at 60° N twice as many degrees of longitude.
        let up = to_map(P2(0.0, 1e6), (60.0, 0.0), 0.0);
        let east = to_map(P2(1e6, 0.0), (60.0, 0.0), 0.0);
        assert!((up.0 - 60.0 - 0.008993).abs() < 1e-5 && ((east.1 - 0.0) - 2.0 * 0.008993).abs() < 1e-4, "{up:?} {east:?}");
        // True north 90° east of project north: the project's north is the map's west.
        let west = to_map(P2(0.0, 1e6), (0.0, 0.0), 90.0);
        assert!(west.1 < -0.0089 && west.0.abs() < 1e-9, "{west:?}");
    }

    #[test]
    fn garbled_kml_never_panics_and_says_what_is_wrong() {
        let inputs: Vec<Vec<u8>> = vec![
            b"".to_vec(),
            b"<".to_vec(),
            b"<kml><GroundOverlay><LatLonBox><north>1</north>".to_vec(),
            b"<GroundOverlay><LatLonBox><north>x</north><south>0</south><east>1</east><west>0</west></LatLonBox></GroundOverlay>".to_vec(),
            b"<GroundOverlay><LatLonBox><north>0</north><south>1</south><east>1</east><west>0</west></LatLonBox></GroundOverlay>".to_vec(),
            b"<GroundOverlay/><LatLonBox/>".to_vec(),
            b"<a:GroundOverlay><a:LatLonBox><a:north>NaN</a:north></a:LatLonBox></a:GroundOverlay>".to_vec(),
            b"PK\x03\x04garbage".to_vec(),
            b"PK\x05\x06\0\0\0\0\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\0\0".to_vec(),
            vec![0xFF; 1000],
            "<GroundOverlay><LatLonBox><north>é</north></LatLonBox></GroundOverlay>".as_bytes().to_vec(),
            b"<</</<</></>>>".to_vec(),
        ];
        for bytes in inputs {
            let r = text_of(&bytes).and_then(|t| read_box(&t));
            assert!(r.is_err(), "{:?}", String::from_utf8_lossy(&bytes));
        }
        let ok = "<kml><Document><GroundOverlay><kml:LatLonBox><north>45.1</north><south>45.0</south><east>9.1</east><west>9.0</west>\
                  <rotation>-12.5</rotation></kml:LatLonBox></GroundOverlay></Document></kml>";
        assert_eq!(read_box(ok), Ok(LatLonBox { north: 45.1, south: 45.0, east: 9.1, west: 9.0, rotation: -12.5 }));
    }
}
