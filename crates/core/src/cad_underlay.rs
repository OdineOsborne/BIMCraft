//! CAD drawings under a plan, as Revit's Link CAD: a survey or a consultant's drawing shown under the model, to be
//! traced over and snapped to, never edited. The file is read by [`crate::dxf`] and held in `Model::drawings`, keyed by
//! its path; the project's file holds the path alone, as a linked model's does, so a drawing of any size costs a
//! project nothing.
//!
//! What a view draws, and what a point snaps to, is [`lines`]: the drawing's shapes where the underlay stands, turned
//! by its angle, in this project's millimetres. An arc becomes the line through the points along it, as a plan draws
//! every curve.

use crate::geom::P2;
use crate::model::{Model, Underlay};

/// The lines the underlay draws, in this project's millimetres: each a run of points and whether it closes. An underlay
/// whose drawing is not loaded draws nothing, as a link that is not loaded shows nothing.
pub fn lines(m: &Model, u: &Underlay) -> Vec<(Vec<P2>, bool)> {
    lines_by_layer(m, u).into_iter().map(|(_, points, closed)| (points, closed)).collect()
}

/// The same, each line with the layer it is drawn on: what a view needs to draw a layer as its phase says.
pub fn lines_by_layer(m: &Model, u: &Underlay) -> Vec<(String, Vec<P2>, bool)> {
    let Some(drawing) = m.drawings.get(&u.path) else { return Vec::new() };
    let (sin, cos) = u.angle.to_radians().sin_cos();
    // The drawing was read in its own units; `scale` is what it was read with, so its points are millimetres already.
    let place = |p: P2| P2(u.at.0 + p.0 * cos - p.1 * sin, u.at.1 + p.0 * sin + p.1 * cos);
    let mut out: Vec<(String, Vec<P2>, bool)> = Vec::new();
    for layer in drawing.layers.iter().filter(|l| !u.hidden.iter().any(|h| h == &l.name)) {
        for shape in &layer.shapes {
            match shape {
                crate::dxf::drawing::Shape::Line(line) => out.push((layer.name.clone(), line.iter().map(|p| place(*p)).collect(), false)),
                crate::dxf::drawing::Shape::Path { points, closed } => {
                    out.push((layer.name.clone(), points.iter().map(|p| place(*p)).collect(), *closed))
                }
                crate::dxf::drawing::Shape::Arc { at, radius, from, to } => {
                    out.push((
                        layer.name.clone(),
                        crate::geom::along_arc(*at, *radius, *from, *to).into_iter().map(place).collect(),
                        false,
                    ));
                }
                // A point a survey measured is a place and no line: it is drawn ([`marks`]), and the ground is read
                // off the points with what the drawing writes beside them ([`survey`]).
                crate::dxf::drawing::Shape::Point { .. } => {}
                // A word is what the drawing says and no line of the building: it is drawn ([`words`]) and never
                // traced over or snapped to, or a survey's lettering would come in as walls.
                crate::dxf::drawing::Shape::Words { .. } => {}
                // Nor is a measurement: the two lines it takes its figure out along are a pair of parallel lines a
                // wall's thickness apart, which is the very thing a trace looks for. It is drawn ([`measures`]).
                crate::dxf::drawing::Shape::Measure { .. } => {}
                // Nor is a hatch: its boundary runs along the faces of the wall it fills, and traced it would draw
                // every one of them twice. It is drawn ([`fills`]).
                crate::dxf::drawing::Shape::Fill { .. } => {}
            }
        }
    }
    out
}

/// A bend of a circle a drawing draws: where its centre stands in the project, how far out it is drawn, and the
/// angles it runs between, counter-clockwise from the first to the second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bend {
    pub at: P2,
    pub radius: f64,
    pub from: f64,
    pub to: f64,
}

impl Bend {
    /// How far round it goes from `from`, in degrees: a whole circle where it closes on itself.
    pub fn sweep(&self) -> f64 {
        let turn = self.to - self.from;
        if turn <= 0.0 { turn + 360.0 } else { turn }
    }

    /// Whether it is drawn at `deg`, give or take `slack` degrees at either end of it.
    pub fn holds(&self, deg: f64, slack: f64) -> bool {
        let at = (deg - self.from).rem_euclid(360.0);
        at <= self.sweep() + slack || at >= 360.0 - slack
    }
}

/// The bends the underlay draws, each with the layer it is drawn on, in the project's millimetres and where it
/// stands: the arcs as the drawing holds them, which [`lines`] gives as the line through the points along them.
///
/// A curved run of a stair is the one thing of a building a plan draws that has to be read as an arc and not as
/// that line: how far out it is drawn is the radius the run is built to, and the centre it is drawn about is the
/// centre the treads turn about. So it is read from the drawing itself.
pub fn arcs(m: &Model, u: &Underlay) -> Vec<(String, Bend)> {
    let Some(drawing) = m.drawings.get(&u.path) else { return Vec::new() };
    let (sin, cos) = u.angle.to_radians().sin_cos();
    let place = |p: P2| P2(u.at.0 + p.0 * cos - p.1 * sin, u.at.1 + p.0 * sin + p.1 * cos);
    let mut out: Vec<(String, Bend)> = Vec::new();
    for layer in drawing.layers.iter().filter(|l| !u.hidden.iter().any(|h| h == &l.name)) {
        for shape in &layer.shapes {
            let crate::dxf::drawing::Shape::Arc { at, radius, from, to } = shape else { continue };
            // Turned with the drawing: an arc placed turned is drawn between the angles that far round.
            out.push((layer.name.clone(), Bend { at: place(*at), radius: *radius, from: from + u.angle, to: to + u.angle }));
        }
    }
    out
}

/// The words the underlay writes, each with the layer it is written on, as the strokes our own lettering draws them
/// with, in this project's millimetres. They are drawn and nothing else: [`lines`] leaves them out.
pub fn words(m: &Model, u: &Underlay) -> Vec<(String, Vec<P2>)> {
    let Some(drawing) = m.drawings.get(&u.path) else { return Vec::new() };
    let (sin, cos) = u.angle.to_radians().sin_cos();
    let place = |p: P2| P2(u.at.0 + p.0 * cos - p.1 * sin, u.at.1 + p.0 * sin + p.1 * cos);
    let mut out: Vec<(String, Vec<P2>)> = Vec::new();
    for layer in drawing.layers.iter().filter(|l| !u.hidden.iter().any(|h| h == &l.name)) {
        for shape in &layer.shapes {
            let crate::dxf::drawing::Shape::Words { at, text, height, angle } = shape else { continue };
            // Our lettering is drawn with y down, from the left of the line it stands on; a drawing has y up.
            let (s, c) = angle.to_radians().sin_cos();
            let turn = |x: f64, y: f64| place(P2(at.0 + x * c - y * s, at.1 + x * s + y * c));
            for stroke in crate::font::strokes(text, 0.0, 0.0, *height as f32) {
                out.push((layer.name.clone(), stroke.into_iter().map(|(x, y)| turn(f64::from(x), f64::from(-y))).collect()));
            }
        }
    }
    out
}

/// A compass rose the drawing draws: where its letter stands in the project, and which way its north points there,
/// degrees clockwise from the project's north (the sheet's up, once the drawing is placed), as a location's angle to
/// true north is measured. `lettering` says the letter was written along the arrow, so the way is the letter's own
/// turn; otherwise it is the way from the middle of the rose to the tip of it nearest the letter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rose {
    pub at: P2,
    pub north: f64,
    pub lettering: bool,
}

/// How far round its letter a rose is looked for, in the letter's own heights: a rose is drawn a few times the size of
/// the N it is marked with, so the same rule holds whatever size the drawing is drawn at.
const ROSE_REACH: f64 = 8.0;

/// How far the letter's turn and the drawn arrow may differ and still be the same way: past it, the letter was written
/// level whatever way the rose was turned, and the arrow is what says north.
const ROSE_AGREE: f64 = 20.0;

/// Whether a word is the mark of north on a rose.
fn says_north(text: &str) -> bool {
    matches!(text.trim().to_uppercase().as_str(), "N" | "NORD" | "NORTH" | "NORTE" | "NORDEN")
}

/// The compass roses the drawing draws ([`Rose`]): each letter N (or NORD) with lines round it within
/// [`ROSE_REACH`] of its height. Its lines are the ones on its own layer, or any where its layer draws none near it
/// (a rose drawn as a block keeps its pieces' layers). A letter with nothing drawn round it is a word and no rose.
pub fn roses(m: &Model, u: &Underlay) -> Vec<Rose> {
    use crate::dxf::drawing::Shape;
    let Some(drawing) = m.drawings.get(&u.path) else { return Vec::new() };
    let (sin, cos) = u.angle.to_radians().sin_cos();
    let place = |p: P2| P2(u.at.0 + p.0 * cos - p.1 * sin, u.at.1 + p.0 * sin + p.1 * cos);
    let shown = |name: &str| name != UNPLOTTED && !u.hidden.iter().any(|h| h == name);
    // Each layer's ends of lines, in the drawing's own units: what a rose is drawn with.
    let ends: Vec<(&str, Vec<P2>)> = drawing
        .layers
        .iter()
        .filter(|l| shown(&l.name))
        .map(|l| {
            let mut pts = Vec::new();
            for shape in &l.shapes {
                match shape {
                    Shape::Line([a, b]) => pts.extend([*a, *b]),
                    Shape::Path { points, .. } => pts.extend(points.iter().copied()),
                    _ => {}
                }
            }
            (l.name.as_str(), pts)
        })
        .collect();
    // Clockwise from up, of a way given counter-clockwise from east.
    let clockwise = |ccw_from_east: f64| (90.0 - ccw_from_east).rem_euclid(360.0);
    let mut out = Vec::new();
    for layer in drawing.layers.iter().filter(|l| shown(&l.name)) {
        for shape in &layer.shapes {
            let Shape::Words { at, text, height, angle } = shape else { continue };
            if *height <= 0.0 || !says_north(text) {
                continue;
            }
            // The middle of the letter: its point is the left of the line it stands on.
            let (s, c) = angle.to_radians().sin_cos();
            let wide = 0.35 * height * text.trim().chars().count() as f64;
            let middle = P2(at.0 + wide * c - 0.5 * height * s, at.1 + wide * s + 0.5 * height * c);
            let reach = ROSE_REACH * height;
            let near = |pts: &[P2]| pts.iter().copied().filter(|p| p.dist(middle) <= reach).collect::<Vec<P2>>();
            let own = ends.iter().find(|(n, _)| *n == layer.name).map(|(_, pts)| near(pts)).unwrap_or_default();
            let pts = if own.len() >= 2 { own } else { ends.iter().flat_map(|(_, pts)| near(pts)).collect() };
            if pts.len() < 2 {
                continue;
            }
            let centre =
                P2(pts.iter().map(|p| p.0).sum::<f64>() / pts.len() as f64, pts.iter().map(|p| p.1).sum::<f64>() / pts.len() as f64);
            let Some(tip) = pts.iter().copied().min_by(|a, b| a.dist(middle).total_cmp(&b.dist(middle))) else { continue };
            if tip.dist(centre) < 1e-9 {
                continue;
            }
            let drawn = clockwise((tip.1 - centre.1).atan2(tip.0 - centre.0).to_degrees() + u.angle);
            let written = clockwise(angle + 90.0 + u.angle);
            let apart = (drawn - written + 180.0).rem_euclid(360.0) - 180.0;
            let lettering = apart.abs() <= ROSE_AGREE;
            out.push(Rose { at: place(middle), north: if lettering { written } else { drawn }, lettering });
        }
    }
    out
}

/// The points a survey measured, each with the layer it is drawn on and where it stands in the project: a plan draws
/// a small cross at each of them. What height each stands at is not in the point; the drawing writes it beside it,
/// which is what [`survey`] reads.
pub fn marks(m: &Model, u: &Underlay) -> Vec<(String, P2)> {
    let Some(drawing) = m.drawings.get(&u.path) else { return Vec::new() };
    let (sin, cos) = u.angle.to_radians().sin_cos();
    let place = |p: P2| P2(u.at.0 + p.0 * cos - p.1 * sin, u.at.1 + p.0 * sin + p.1 * cos);
    let mut out: Vec<(String, P2)> = Vec::new();
    for layer in drawing.layers.iter().filter(|l| !u.hidden.iter().any(|h| h == &l.name)) {
        for shape in &layer.shapes {
            if let crate::dxf::drawing::Shape::Point { at } = shape {
                out.push((layer.name.clone(), place(*at)));
            }
        }
    }
    out
}

/// What the drawing writes inside `region` that is the name of what is drawn there: of the words written in it, the
/// one written largest, and the lowest where two are written as large. A survey captions each sheet under it, in
/// lettering taller than the names of the rooms inside the plan, so that caption is what the part is called; a part
/// the survey captions nothing has no name of its own to take.
pub fn caption(m: &Model, u: &Underlay, region: [P2; 2]) -> Option<String> {
    let drawing = m.drawings.get(&u.path)?;
    let (sin, cos) = u.angle.to_radians().sin_cos();
    let place = |p: P2| P2(u.at.0 + p.0 * cos - p.1 * sin, u.at.1 + p.0 * sin + p.1 * cos);
    let [sw, ne] = region;
    let mut best: Option<(f64, f64, String)> = None;
    for layer in drawing.layers.iter().filter(|l| !u.hidden.iter().any(|h| h == &l.name)) {
        for shape in &layer.shapes {
            let crate::dxf::drawing::Shape::Words { at, text, height, .. } = shape else { continue };
            let said = text.trim();
            let at = place(*at);
            if said.is_empty() || at.0 < sw.0 || at.0 > ne.0 || at.1 < sw.1 || at.1 > ne.1 {
                continue;
            }
            let better = match &best {
                None => true,
                Some((tall, y, _)) => *height > *tall + 1e-9 || ((*height - *tall).abs() <= 1e-9 && at.1 < *y),
            };
            if better {
                best = Some((*height, at.1, said.to_string()));
            }
        }
    }
    best.map(|(_, _, said)| said)
}

/// What a part captioned `caption` is, by the word a survey captions it with: `PIANTA` a plan, `PROSPETTO` an
/// elevation, `SEZIONE` a section, `PARTICOLARE` or `DETTAGLIO` a construction detail, `PLANIMETRIA` the site plan,
/// and their English words. The site plan is looked for first, because a survey captions it `PLANIMETRIA GENERALE -
/// PIANTA COPERTURA` as often as not, and a detail before a section, which a detail is often drawn of. None where the
/// caption says none of them.
pub fn kind_from_caption(caption: &str) -> Option<crate::model::PartKind> {
    use crate::model::PartKind;
    let words = caption_words(caption);
    let has = |any: &[&str]| words.iter().any(|w| any.contains(&w.as_str()));
    let site = has(&["PLANIMETRIA", "INQUADRAMENTO"]) || caption.to_uppercase().contains("SITE PLAN");
    [
        (site, PartKind::Site),
        (has(&["PARTICOLARE", "PARTICOLARI", "DETTAGLIO", "DETTAGLI", "STRATIGRAFIA", "DETAIL", "DETAILS"]), PartKind::Detail),
        (has(&["SEZIONE", "SEZIONI", "SECTION", "SECTIONS"]), PartKind::Section),
        (has(&["PROSPETTO", "PROSPETTI", "ELEVATION", "ELEVATIONS"]), PartKind::Elevation),
        (has(&["PIANTA", "PIANTE", "PLAN", "PLANS"]), PartKind::Plan),
    ]
    .into_iter()
    .find_map(|(said, kind)| said.then_some(kind))
}

/// The level a plan captioned `caption` is the plan of: the one whose name's own words (`terra` of `Piano terra`, not
/// the `piano` every level's name has) the caption says, whole words and not inside others (`SEMINTERRATO` holds
/// `TERRA` and is no ground floor). Where two say as many of their words, or none says any, it is not said.
pub fn level_from_caption(m: &Model, caption: &str) -> Option<crate::model::Id> {
    const EVERY_LEVEL: [&str; 7] = ["PIANO", "LIVELLO", "LEVEL", "FLOOR", "STOREY", "STORY", "QUOTA"];
    let said = caption_words(caption);
    let mut best: Option<(usize, crate::model::Id)> = None;
    let mut tied = false;
    for (id, level) in m.levels() {
        let own: Vec<String> = caption_words(&level.name).into_iter().filter(|w| !EVERY_LEVEL.contains(&w.as_str())).collect();
        if own.is_empty() || !own.iter().all(|w| said.contains(w)) {
            continue;
        }
        match best {
            Some((n, _)) if n > own.len() => {}
            Some((n, _)) if n == own.len() => tied = true,
            _ => (best, tied) = (Some((own.len(), id)), false),
        }
    }
    best.filter(|_| !tied).map(|(_, id)| id)
}

/// The words of a caption, upper case, split wherever it is not a letter or a digit.
fn caption_words(caption: &str) -> Vec<String> {
    caption.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_uppercase).collect()
}

/// A height an elevation writes on itself: what it says, in metres above whatever it is measured from, and where in
/// the project the drawing writes it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub says: f64,
    pub at: P2,
    /// Where its triangle points: the point of the line it measures, which is the height it says. `None` where no
    /// triangle is drawn at it, and then it is read where it is written.
    pub on: Option<P2>,
    /// How far out it is from where the others put it, in millimetres: 0 where they all agree.
    pub out: f64,
}

impl Mark {
    /// The y in the project that stands at the height the mark says: where its triangle points, or else where it is
    /// written.
    pub fn y(&self) -> f64 {
        self.on.unwrap_or(self.at).1
    }
}

/// What an elevation says about how high things are: the heights written on it, and the one number that turns the
/// drawing into the project's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Heights {
    pub marks: Vec<Mark>,
    /// Millimetres to add to a point's y in the project to get the height it stands at, as the drawing writes
    /// heights: `height_mm = y + datum`. None where the drawing writes fewer than one height.
    pub datum: Option<f64>,
    /// The worst a mark is out of what the rest say, in millimetres.
    pub worst: f64,
}

/// How far out of true a height written by hand may be and still be believed: a mark is written to the centimetre
/// and its text is placed by eye against the line it measures, so a couple of centimetres is nothing and a tenth of
/// a metre is another storey's mark read as this one's.
pub const HEIGHTS_AGREE: f64 = 50.0;

/// What a word says as a height, or none: a height is written in metres with its decimals \u{2014} `69.80`, `+3.20`,
/// `70,10` \u{2014} so a word with no decimal point is a door's number or a room's and no height at all.
fn height_said(text: &str) -> Option<f64> {
    let said = text.trim().replace(',', ".");
    let (whole, fraction) = said.split_once('.')?;
    let digits = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
    let whole = whole.strip_prefix(['+', '-']).unwrap_or(whole);
    if !digits(whole) || !digits(fraction) || fraction.len() > 3 {
        return None;
    }
    said.parse().ok()
}

/// One point a survey measured: where it stands in the project, the height the drawing writes beside it in
/// millimetres as the drawing writes them, and how far from the point that height is written.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measured {
    pub at: P2,
    pub height: f64,
    pub away: f64,
}

/// What a survey measured inside a region: the points it wrote a height beside, and what was left over at each end
/// of the pairing — points with no height written near them, and heights written near no point.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Survey {
    pub spots: Vec<Measured>,
    pub without: usize,
    pub spare: usize,
}

/// How far from a point a height may be written and still be that point's, counted in the height of the lettering it
/// is written in: a surveyor writes the quota beside the mark, a line or two of text away, and one written further
/// off than this belongs to another mark. Counting it in the lettering is what makes it the same rule whatever the
/// drawing is drawn at.
pub const QUOTA_REACH: f64 = 8.0;

/// The layer AutoCAD never plots, and so neither does this: it holds the points a dimension is defined by, which are
/// no part of the drawing and are not points a survey measured.
const UNPLOTTED: &str = "DEFPOINTS";

/// What a survey measured inside `region`: each point it marks, with the height written nearest it.
///
/// A plan of the land is drawn the surveyor's way: a marker where the instrument read, and the height written beside
/// it in metres. Neither says anything about the other, so the two are paired by nothing but how close they stand —
/// closest pair first, each point taking one height and each height going to one point, and none of them reaching
/// further than [`QUOTA_REACH`] times the lettering it is written in. What is left at either end is counted and said,
/// because a point with no height is a point this reading cannot place, and a height with no point is a figure that
/// was written for something else.
pub fn survey(m: &Model, u: &Underlay, region: [P2; 2]) -> Survey {
    let Some(drawing) = m.drawings.get(&u.path) else { return Survey::default() };
    let (sin, cos) = u.angle.to_radians().sin_cos();
    let place = |p: P2| P2(u.at.0 + p.0 * cos - p.1 * sin, u.at.1 + p.0 * sin + p.1 * cos);
    let [sw, ne] = region;
    let within = |p: P2| p.0 >= sw.0 && p.0 <= ne.0 && p.1 >= sw.1 && p.1 <= ne.1;
    let mut points: Vec<P2> = Vec::new();
    // Each height written in the region: where it is written, what it says in millimetres, and how far it may
    // reach, which is the lettering it is written in.
    let mut written: Vec<(P2, f64, f64)> = Vec::new();
    for layer in drawing.layers.iter().filter(|l| l.name != UNPLOTTED && !u.hidden.iter().any(|h| h == &l.name)) {
        for shape in &layer.shapes {
            match shape {
                crate::dxf::drawing::Shape::Point { at } if within(place(*at)) => points.push(place(*at)),
                crate::dxf::drawing::Shape::Words { at, text, height, .. } if *height > 0.0 && within(place(*at)) => {
                    if let Some(says) = height_said(text) {
                        written.push((place(*at), says * 1000.0, height * QUOTA_REACH));
                    }
                }
                _ => {}
            }
        }
    }
    // Every pair that could be, closest first: a point and a height are each other's once neither is taken.
    let mut pairs: Vec<(f64, usize, usize)> = Vec::new();
    for (i, p) in points.iter().enumerate() {
        for (k, (at, _, reach)) in written.iter().enumerate() {
            let away = p.dist(*at);
            if away <= *reach {
                pairs.push((away, i, k));
            }
        }
    }
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut spots: Vec<Option<Measured>> = vec![None; points.len()];
    let mut taken = vec![false; written.len()];
    for (away, i, k) in pairs {
        if spots.get(i).is_some_and(Option::is_none) && !taken[k] {
            spots[i] = Some(Measured { at: points[i], height: written[k].1, away });
            taken[k] = true;
        }
    }
    let without = spots.iter().filter(|s| s.is_none()).count();
    Survey { spots: spots.into_iter().flatten().collect(), without, spare: taken.iter().filter(|t| !**t).count() }
}

/// The heights the drawing writes inside `region`, held against one another. An elevation marks the heights it is
/// drawn to in metres against the lines it measures, so every mark in it should put the datum in the same place; one
/// that does not is a mark read as something it is not, or a drawing not drawn to its own heights, and the answer
/// says which mark and by how much rather than averaging the trouble away.
pub fn heights(m: &Model, u: &Underlay, region: [P2; 2]) -> Heights {
    let Some(drawing) = m.drawings.get(&u.path) else { return Heights::default() };
    let (sin, cos) = u.angle.to_radians().sin_cos();
    let place = |p: P2| P2(u.at.0 + p.0 * cos - p.1 * sin, u.at.1 + p.0 * sin + p.1 * cos);
    let [sw, ne] = region;
    let within = |p: P2| p.0 >= sw.0 && p.0 <= ne.0 && p.1 >= sw.1 && p.1 <= ne.1;
    let mut marks: Vec<Mark> = Vec::new();
    // Each height written, with how wide and how tall it is written, for finding its triangle; nothing for a figure
    // that is turned, which marks no level line.
    let mut sizes: Vec<Option<(f64, f64)>> = Vec::new();
    // The straight pieces drawn in the region, a triangle's sides among them.
    let mut pieces: Vec<[P2; 2]> = Vec::new();
    for layer in drawing.layers.iter().filter(|l| !u.hidden.iter().any(|h| h == &l.name)) {
        for shape in &layer.shapes {
            match shape {
                crate::dxf::drawing::Shape::Words { at, text, height, angle } => {
                    let at = place(*at);
                    if !within(at) {
                        continue;
                    }
                    if let Some(says) = height_said(text) {
                        marks.push(Mark { says, at, on: None, out: 0.0 });
                        let turned = (angle + u.angle).rem_euclid(360.0);
                        let level = turned.min(360.0 - turned) < 1.0;
                        let wide = f64::from(crate::font::width(text, *height as f32));
                        sizes.push((level && height.is_finite() && *height > 0.0).then_some((wide, *height)));
                    }
                }
                crate::dxf::drawing::Shape::Line([a, b]) => {
                    let (a, b) = (place(*a), place(*b));
                    if within(a) && within(b) {
                        pieces.push([a, b]);
                    }
                }
                crate::dxf::drawing::Shape::Path { points, closed } => {
                    let placed: Vec<P2> = points.iter().map(|p| place(*p)).collect();
                    let mut sides: Vec<[P2; 2]> = placed.windows(2).map(|w| [w[0], w[1]]).collect();
                    if let (true, Some(last), Some(first)) = (*closed, placed.last(), placed.first()) {
                        sides.push([*last, *first]);
                    }
                    pieces.extend(sides.into_iter().filter(|[a, b]| within(*a) && within(*b)));
                }
                _ => {}
            }
        }
    }
    for (mark, size) in marks.iter_mut().zip(&sizes) {
        if let Some((wide, tall)) = size {
            mark.on = pointed_at(&pieces, mark.at, *wide, *tall);
        }
    }
    marks.sort_by(|a, b| a.says.total_cmp(&b.says));
    // Each mark puts the datum somewhere; where they agree it is theirs, and the middle one of them is taken rather
    // than the average, which one mark read wrong would drag off on its own.
    let mut datums: Vec<f64> = marks.iter().map(|mark| mark.says * 1000.0 - mark.y()).collect();
    datums.sort_by(f64::total_cmp);
    let datum = datums.get(datums.len() / 2).copied();
    let mut worst = 0.0f64;
    if let Some(datum) = datum {
        for mark in &mut marks {
            mark.out = (mark.says * 1000.0 - mark.y() - datum).abs();
            worst = worst.max(mark.out);
        }
    }
    Heights { marks, datum, worst }
}

/// How far round a height's figure its triangle is looked for, in the lettering the figure is written in. A survey
/// draws the triangle under the figure (or over it, upside down) with its point on the line it measures: on the
/// permesso di costruire that point is 1.5 times the lettering under the figure's foot.
const TRIANGLE_REACH: f64 = 3.0;

/// Where the triangle drawn at a height written at `at`, `wide` across and `tall` high, points: the corner where two
/// sloping sides meet whose other ends stand level with each other, one on either side of it, which is how a level
/// mark is drawn, the right way up or upside down. The nearest such corner to the figure, within [`TRIANGLE_REACH`]
/// times its lettering; none where nothing like it is drawn there.
fn pointed_at(pieces: &[[P2; 2]], at: P2, wide: f64, tall: f64) -> Option<P2> {
    let reach = tall * TRIANGLE_REACH;
    let (left, right, low, high) = (at.0 - reach, at.0 + wide + reach, at.1 - reach, at.1 + tall + reach);
    let near = |p: P2| p.0 >= left && p.0 <= right && p.1 >= low && p.1 <= high;
    // Two ends are one corner within a fiftieth of the lettering, which is the rounding of the file.
    let same = tall / 50.0;
    let sloping: Vec<[P2; 2]> =
        pieces.iter().filter(|[a, b]| near(*a) && near(*b) && (a.1 - b.1).abs() > same && (a.0 - b.0).abs() > same).copied().collect();
    let middle = P2(at.0 + wide / 2.0, at.1 + tall / 2.0);
    let mut best: Option<(f64, P2)> = None;
    for (i, one) in sloping.iter().enumerate() {
        for other in sloping.iter().skip(i + 1) {
            for (k, j) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
                let (tip, there) = (one[k], other[j]);
                if tip.dist(there) > same {
                    continue;
                }
                let (a, b) = (one[1 - k], other[1 - j]);
                // The other two ends level with each other and on either side of the point.
                if (a.1 - b.1).abs() > same || (a.0 - tip.0) * (b.0 - tip.0) >= 0.0 {
                    continue;
                }
                let away = middle.dist(tip);
                if best.is_none_or(|(d, _)| away < d) {
                    best = Some((away, tip));
                }
            }
        }
    }
    best.map(|(_, tip)| tip)
}

/// A height a drawing draws a line across at: in a section, a floor, a ceiling, the ground; in an elevation, the
/// eaves and the top of a plinth. What makes one is how much is drawn at it, which is why `span` is reported and
/// not thrown away — a floor runs the width of the building and a window sill runs the width of a window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Course {
    /// Where it is in the project, in millimetres.
    pub y: f64,
    /// What height that is, as the drawing writes heights, where its marks said: `y + datum`, in millimetres.
    pub height: Option<f64>,
    /// How much line is drawn at it, in millimetres, taking every piece together.
    pub span: f64,
    /// How far it reaches, left and right, in the project's millimetres: where the pieces drawn at it begin and end.
    pub from: f64,
    pub to: f64,
}

impl Course {
    /// How wide it is drawn, from where it begins to where it ends.
    pub fn width(&self) -> f64 {
        self.to - self.from
    }

    /// The middle of that.
    pub fn middle(&self) -> f64 {
        (self.from + self.to) / 2.0
    }
}

/// How far from level a line may be drawn and still be one: a drawing's floors are drawn flat, and a millimetre over
/// a run is the rounding of the file and nothing else.
const COURSE_FLAT: f64 = 1.0;

/// How near two lines must be to be drawn at the same height: a floor drawn in two pieces is one height, and two
/// floors are never a centimetre apart.
const COURSE_SAME: f64 = 10.0;

/// The shortest line that is a height of its own and not a tick, a hatch's stroke or a symbol's edge.
const COURSE_SHORTEST: f64 = 500.0;

/// The heights the drawing draws across inside `region`, the most drawn first and at most `most` of them, each with
/// what height it is where `datum` says. A section says the heights it is drawn to twice over: in the marks it
/// writes, which [`heights`] reads, and in the lines it draws, which are the floors themselves and are marked only
/// where the draughtsman thought to.
pub fn courses(m: &Model, u: &Underlay, region: [P2; 2], datum: Option<f64>, most: usize) -> Vec<Course> {
    let mut found = gathered(flat(m, u, region, COURSE_SHORTEST), datum);
    // The most drawn first, so that what is kept of them is the floors and not the sills; and then in order of
    // height again, as a drawing is read from the ground up.
    found.sort_by(|a, b| b.span.total_cmp(&a.span));
    found.truncate(most);
    found.sort_by(|a, b| a.y.total_cmp(&b.y));
    found
}

/// The shortest piece of a line that is drawn at all: shorter than this and it is the rounding of the file.
const DRAWN_SHORTEST: f64 = 1.0;

/// How far apart two pieces of one line may be drawn and still be one line: a drawing breaks a line where something
/// crosses it, and a mullion, a down-pipe and a shutter's hinge are no wider than this.
const DRAWN_GAP: f64 = 100.0;

/// Every line the drawing draws level inside `region`, the lowest first, each as the one stretch it covers: the
/// pieces drawn at one height that touch, or all but touch, are one line, and two pieces of that height with the
/// width of a window between them are two. That is what tells an opening's sill from the facade's own lines, which
/// is the whole use of it: the floor, the eaves and a string course run the width of the building, and a sill runs
/// the width of its opening. Unlike [`courses`], which gathers a height's pieces wherever in the region they are
/// drawn, because a floor drawn across two wings is one floor.
pub fn drawn_lines(m: &Model, u: &Underlay, region: [P2; 2], datum: Option<f64>) -> Vec<Course> {
    let mut by_height: std::collections::BTreeMap<i64, Vec<(f64, f64, f64)>> = std::collections::BTreeMap::new();
    for (y, left, right) in flat(m, u, region, DRAWN_SHORTEST) {
        by_height.entry((y / COURSE_SAME).round() as i64).or_default().push((y, left, right));
    }
    let mut out: Vec<Course> = Vec::new();
    for pieces in by_height.values_mut() {
        pieces.sort_by(|a, b| a.1.total_cmp(&b.1));
        let mut held: Option<Course> = None;
        for (y, left, right) in pieces.iter() {
            match &mut held {
                // Still the same line where this piece begins before the last one ended, or hard after it.
                Some(line) if *left <= line.to + DRAWN_GAP => {
                    // What this piece adds to the line, which for a piece drawn over it again is nothing.
                    line.span += (right - left.max(line.to)).max(0.0);
                    line.to = line.to.max(*right);
                }
                _ => {
                    out.extend(held.take());
                    held = Some(Course { y: *y, height: datum.map(|d| y + d), span: right - left, from: *left, to: *right });
                }
            }
        }
        out.extend(held);
    }
    out.sort_by(|a, b| a.y.total_cmp(&b.y));
    out
}

/// How far a line's width may differ from the opening's and still be that opening's: a tenth of it, and never less
/// than [`DRAWN_LEAST`]. The elevation draws the frame a little wider than the hole the plan draws and the opening
/// itself a little narrower, and farther out than that is another opening of the facade — a dormer above the eaves,
/// a door beside a window.
const DRAWN_WIDE: f64 = 0.1;
const DRAWN_LEAST: f64 = 100.0;

/// The lines of `lines` that are the opening the plan puts between `from` and `to` of this part's own x, the lowest
/// first: its sill is the first of them and its head the last. An opening is matched by its width and by where it
/// stands, within `slack` of where the plan puts it, because the two points an elevation stands by are picked off
/// the drawing by eye and a facade's openings are drawn where the facade is, not where the picking was; `slack` is
/// no wider than the gap to the next opening, or the next opening is what is read. `between` is the two heights the
/// opening stands between, where they are known: an elevation draws every storey of the facade, and a dormer's
/// window is no window of the ground floor's plan.
pub fn opening(lines: &[Course], from: f64, to: f64, slack: f64, between: Option<(f64, f64)>) -> Vec<Course> {
    let (x0, x1) = (from.min(to), from.max(to));
    let (wide, mid) = (x1 - x0, (x0 + x1) / 2.0);
    if !wide.is_finite() || wide <= 0.0 || !slack.is_finite() || slack < 0.0 {
        return Vec::new();
    }
    let out = (wide * DRAWN_WIDE).max(DRAWN_LEAST);
    lines
        .iter()
        .filter(|line| (line.width() - wide).abs() <= out && (line.middle() - mid).abs() <= slack)
        .filter(|line| match (between, line.height) {
            (Some((low, high)), Some(height)) => height >= low && height <= high,
            (Some(_), None) => false,
            (None, _) => true,
        })
        .copied()
        .collect()
}

/// A line a drawing draws at a slope: in an elevation, the rake of a gable and the hip of a roof; lower down, a
/// ramp, a stair or the fall of the ground. What makes one a roof's is how steeply it rises and where its foot
/// stands, so both ends are reported and neither is thrown away.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slant {
    /// Its lower end, where it is in the project, in millimetres.
    pub foot: P2,
    /// And its upper end.
    pub head: P2,
    /// How steeply it rises, in degrees up from level: from 0 to 90, whichever way it leans.
    pub rise: f64,
    /// Which way it leans: true where it rises toward the drawing's own east.
    pub east: bool,
    /// How far it runs across, from its foot to its head, in millimetres.
    pub run: f64,
    /// What heights its two ends stand at, as the drawing writes heights: `y + datum`.
    pub low: Option<f64>,
    pub high: Option<f64>,
}

/// The shortest a slope may run across and be a line of the building: shorter than this and it is a hatch's
/// stroke, an arrowhead, the corner of a symbol or the kink in a line drawn by hand.
const SLANT_SHORTEST: f64 = 500.0;

/// How near two pieces must be drawn to be pieces of one slope: the same lean to within half a degree, and the
/// line the two of them lie on passing within 20 mm of the same place.
const SLANT_SAME_RISE: f64 = 0.5;
const SLANT_SAME_LINE: f64 = 20.0;

/// Every line the drawing draws at a slope inside `region`, the lowest foot first: the pieces that lie along one
/// line are one slope, as a rake broken where a down-pipe crosses it is one rake, and two parallel slopes stay
/// two. A roof says its pitch here and nowhere else: a plan draws it flat and the heights an elevation writes are
/// written against its level lines, while the rake of a gable and the hip of a hipped end are drawn at the angle
/// they really rise at.
pub fn slopes(m: &Model, u: &Underlay, region: [P2; 2], datum: Option<f64>) -> Vec<Slant> {
    let [sw, ne] = region;
    let inside = |p: P2| p.0 >= sw.0 && p.0 <= ne.0 && p.1 >= sw.1 && p.1 <= ne.1;
    let mut by_line: std::collections::BTreeMap<(i64, i64), Vec<(P2, P2)>> = std::collections::BTreeMap::new();
    for (_, points, closed) in lines_by_layer(m, u) {
        let close = match (closed, points.len() > 2, points.first(), points.last()) {
            (true, true, Some(a), Some(b)) => Some((*b, *a)),
            _ => None,
        };
        let runs = points
            .windows(2)
            .filter_map(|w| match w {
                [a, b] => Some((*a, *b)),
                _ => None,
            })
            .chain(close);
        for (a, b) in runs {
            let (foot, head) = if a.1 <= b.1 { (a, b) } else { (b, a) };
            let (run, rise) = ((head.0 - foot.0).abs(), head.1 - foot.1);
            if !inside(a) || !inside(b) || !run.is_finite() || !rise.is_finite() {
                continue;
            }
            // Drawn level it is a course and not a slope, and drawn shorter than this it is no line of the
            // building at all.
            if rise <= COURSE_FLAT || run < SLANT_SHORTEST {
                continue;
            }
            // Which way it leans is part of what makes it one line, so that the two rakes of a gable, drawn at
            // the one angle, stay the two they are.
            let lean = rise.atan2(head.0 - foot.0).to_degrees();
            // And how far from the region's corner the line the piece lies on passes, so that the pieces of one
            // line gather and two slopes drawn parallel do not.
            let d = foot - sw;
            let away = ((head.0 - foot.0) * d.1 - rise * d.0) / rise.hypot(run);
            let key = ((lean / SLANT_SAME_RISE).round() as i64, (away / SLANT_SAME_LINE).round() as i64);
            by_line.entry(key).or_default().push((foot, head));
        }
    }
    let mut out: Vec<Slant> = by_line
        .values()
        .filter_map(|pieces| {
            let foot = pieces.iter().map(|(foot, _)| *foot).reduce(|a, b| if b.1 < a.1 { b } else { a })?;
            let head = pieces.iter().map(|(_, head)| *head).reduce(|a, b| if b.1 > a.1 { b } else { a })?;
            let (run, rise) = ((head.0 - foot.0).abs(), head.1 - foot.1);
            (run >= SLANT_SHORTEST && rise > COURSE_FLAT).then_some(Slant {
                foot,
                head,
                rise: rise.atan2(run).to_degrees(),
                east: head.0 > foot.0,
                run,
                low: datum.map(|d| foot.1 + d),
                high: datum.map(|d| head.1 + d),
            })
        })
        .collect();
    out.sort_by(|a, b| a.foot.1.total_cmp(&b.foot.1).then(a.foot.0.total_cmp(&b.foot.0)));
    out
}

/// Every level run the drawing draws inside `region` that is at least `shortest` long: how high it is, and where it
/// begins and ends. The pieces themselves, as they are drawn; what is made of them is [`courses`], the heights of
/// the building, and [`drawn_lines`], the lines themselves.
fn flat(m: &Model, u: &Underlay, region: [P2; 2], shortest: f64) -> Vec<(f64, f64, f64)> {
    let [sw, ne] = region;
    let inside = |p: P2| p.0 >= sw.0 && p.0 <= ne.0 && p.1 >= sw.1 && p.1 <= ne.1;
    let mut out: Vec<(f64, f64, f64)> = Vec::new();
    for (_, points, closed) in lines_by_layer(m, u) {
        let close = match (closed, points.len() > 2, points.first(), points.last()) {
            (true, true, Some(a), Some(b)) => Some((*b, *a)),
            _ => None,
        };
        let runs = points
            .windows(2)
            .filter_map(|w| match w {
                [a, b] => Some((*a, *b)),
                _ => None,
            })
            .chain(close);
        for (a, b) in runs {
            let len = (b.0 - a.0).abs();
            if !inside(a) || !inside(b) || (a.1 - b.1).abs() > COURSE_FLAT || len < shortest || !len.is_finite() {
                continue;
            }
            out.push(((a.1 + b.1) / 2.0, a.0.min(b.0), a.0.max(b.0)));
        }
    }
    out
}

/// The runs gathered by the height they are drawn at, the lowest first: a floor drawn in two pieces is one height,
/// and two floors are never a centimetre apart.
fn gathered(runs: Vec<(f64, f64, f64)>, datum: Option<f64>) -> Vec<Course> {
    let mut at: std::collections::BTreeMap<i64, (f64, f64, f64, f64)> = std::collections::BTreeMap::new();
    for (y, left, right) in runs {
        let key = (y / COURSE_SAME).round() as i64;
        let held = at.entry(key).or_insert((y, 0.0, left, right));
        held.1 += right - left;
        held.2 = held.2.min(left);
        held.3 = held.3.max(right);
    }
    let mut found: Vec<Course> =
        at.values().map(|(y, span, from, to)| Course { y: *y, height: datum.map(|d| y + d), span: *span, from: *from, to: *to }).collect();
    found.sort_by(|a, b| a.y.total_cmp(&b.y));
    found
}

/// The measurements the underlay writes, each with the layer it is written on, as the strokes they are drawn with, in
/// this project's millimetres: the two lines that take the measurement out from the points it was taken between, the
/// line it is written along, a tick at each end of that line, and the figure itself in our own lettering.
///
/// A survey's dimensions are drawn in our own style, as its words are drawn in our own lettering: what is read of a
/// dimension is what it measures and what it says, and the picture a CAD drew it as is the CAD's. Where the drawing
/// does not say how tall the figure is written, the lines of the measurement are drawn and the figure is not. They are
/// drawn and nothing else: [`lines`] leaves them out.
pub fn measures(m: &Model, u: &Underlay) -> Vec<(String, Vec<P2>)> {
    let Some(drawing) = m.drawings.get(&u.path) else { return Vec::new() };
    let (sin, cos) = u.angle.to_radians().sin_cos();
    let place = |p: P2| P2(u.at.0 + p.0 * cos - p.1 * sin, u.at.1 + p.0 * sin + p.1 * cos);
    let mut out: Vec<(String, Vec<P2>)> = Vec::new();
    for layer in drawing.layers.iter().filter(|l| !u.hidden.iter().any(|h| h == &l.name)) {
        for shape in &layer.shapes {
            let crate::dxf::drawing::Shape::Measure { from, to, line, text, height } = shape else { continue };
            let height = *height;
            let mut stroke = |points: [P2; 2]| out.push((layer.name.clone(), points.into_iter().map(place).collect()));
            stroke([*from, line[0]]);
            stroke([*to, line[1]]);
            stroke([line[0], line[1]]);
            let (dx, dy) = (line[1].0 - line[0].0, line[1].1 - line[0].1);
            let len = dx.hypot(dy);
            if len <= 0.0 || height <= 0.0 {
                continue;
            }
            let along = P2(dx / len, dy / len);
            // Which side of the line the figure is written on: the side away from the points it was measured between.
            let off = P2(line[0].0 - from.0, line[0].1 - from.1);
            let gap = off.0.hypot(off.1);
            let side = match gap > 0.0 {
                true => P2(off.0 / gap, off.1 / gap),
                false => P2(-along.1, along.0),
            };
            // A tick where the measurement ends, slanted across the line as a drawing of a building slants one.
            let tick = height / 4.0;
            let slant = P2((along.0 + side.0) * tick, (along.1 + side.1) * tick);
            for p in [line[0], line[1]] {
                stroke([P2(p.0 - slant.0, p.1 - slant.1), P2(p.0 + slant.0, p.1 + slant.1)]);
            }
            if text.is_empty() {
                continue;
            }
            // The figure reads the right way up whichever way the line runs, and stands a quarter of its own height
            // clear of it, which puts the middle of it three quarters out: where a CAD writes it.
            let read = match along.0 > 0.0 || (along.0 == 0.0 && along.1 > 0.0) {
                true => along,
                false => P2(-along.0, -along.1),
            };
            let up = P2(-read.1, read.0);
            let wide = f64::from(crate::font::width(text, height as f32));
            let mid = P2((line[0].0 + line[1].0) / 2.0, (line[0].1 + line[1].1) / 2.0);
            let base = P2(
                mid.0 + side.0 * height * 0.75 - read.0 * wide / 2.0 - up.0 * height / 2.0,
                mid.1 + side.1 * height * 0.75 - read.1 * wide / 2.0 - up.1 * height / 2.0,
            );
            // Our lettering is drawn with y down, from the left of the line it stands on; a drawing has y up.
            for drawn in crate::font::strokes(text, 0.0, 0.0, height as f32) {
                let points: Vec<P2> = drawn
                    .into_iter()
                    .map(|(x, y)| {
                        let (x, y) = (f64::from(x), f64::from(y));
                        place(P2(base.0 + read.0 * x - up.0 * y, base.1 + read.1 * x - up.1 * y))
                    })
                    .collect();
                out.push((layer.name.clone(), points));
            }
        }
    }
    out
}

/// The areas the underlay fills, each with the layer it is filled on, the ring it fills, whether it is filled solid
/// and the families of lines its pattern is drawn with, in this project's millimetres. One for every area a hatch
/// fills, so a hatch that fills two stands twice. They are drawn and nothing else: [`lines`] leaves them out.
pub fn fills(m: &Model, u: &Underlay) -> Vec<(String, Vec<P2>, bool, Vec<crate::dxf::Ruling>)> {
    let Some(drawing) = m.drawings.get(&u.path) else { return Vec::new() };
    let (sin, cos) = u.angle.to_radians().sin_cos();
    let place = |p: P2| P2(u.at.0 + p.0 * cos - p.1 * sin, u.at.1 + p.0 * sin + p.1 * cos);
    let mut out = Vec::new();
    for layer in drawing.layers.iter().filter(|l| !u.hidden.iter().any(|h| h == &l.name)) {
        for shape in &layer.shapes {
            let crate::dxf::drawing::Shape::Fill { solid, rings, rulings, .. } = shape else { continue };
            // The underlay is turned as a whole, so the pattern turns with it.
            let turned: Vec<crate::dxf::Ruling> =
                rulings.iter().map(|r| crate::dxf::Ruling { angle: r.angle + u.angle, ..r.clone() }).collect();
            for ring in rings {
                out.push((layer.name.clone(), ring.iter().map(|p| place(*p)).collect(), *solid, turned.clone()));
            }
        }
    }
    out
}

/// What the underlay says, and where: the middle of each word, how tall it is, and what it reads, in this project's
/// millimetres. The middle of a word and not its start, because that is the point of it that stands in the room it
/// names: a long name written across a small room begins outside it.
pub fn said(m: &Model, u: &Underlay) -> Vec<(P2, f64, String)> {
    let Some(drawing) = m.drawings.get(&u.path) else { return Vec::new() };
    let (sin, cos) = u.angle.to_radians().sin_cos();
    let place = |p: P2| P2(u.at.0 + p.0 * cos - p.1 * sin, u.at.1 + p.0 * sin + p.1 * cos);
    let mut out: Vec<(P2, f64, String)> = Vec::new();
    for layer in drawing.layers.iter().filter(|l| !u.hidden.iter().any(|h| h == &l.name)) {
        for shape in &layer.shapes {
            let crate::dxf::drawing::Shape::Words { at, text, height, angle } = shape else { continue };
            let (s, c) = angle.to_radians().sin_cos();
            let (x, y) = (f64::from(crate::font::width(text, *height as f32)) / 2.0, height / 2.0);
            out.push((place(P2(at.0 + x * c - y * s, at.1 + x * s + y * c)), *height, text.clone()));
        }
    }
    out
}

/// The words a survey writes a measure with and nothing else: an area's unit (`mq`, `m²`, `sqm`, `ft²`), a height's
/// (`h`), and the few words that say which area it is (`sup. utile`, `superficie netta`). A figure written with no word
/// but these says what a room measures, not what it is called.
const MEASURE_WORDS: [&str; 16] =
    ["mq", "m", "sq", "sqm", "ft", "sf", "h", "hm", "sup", "superficie", "area", "utile", "netta", "lorda", "su", "sn"];

/// Whether what a survey writes inside a room can be its name. A number alone is a door's size, a room's number or a
/// height (`105`, `2.70`), and a number written with nothing but a unit is what the room measures (`mq. 11.66`,
/// `20,68 M2`): a survey writes those in the room beside its name, often nearer the middle and in the same lettering,
/// so they are passed over. A word of its own, with or without a number (`Camera 2`, `Bagno`, `K`), is a name.
pub fn names_a_room(text: &str) -> bool {
    let lower = text.to_lowercase();
    let words: Vec<&str> = lower.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).collect();
    if words.is_empty() {
        return false;
    }
    let figure = lower.chars().any(|c| c.is_ascii_digit());
    !(figure && words.iter().all(|w| MEASURE_WORDS.contains(w)))
}

/// What a layer's own name says it is of the project's history. A survey says it in words (`Stato di fatto`,
/// `Demolizioni`, `Progetto`) and, in Italy, in colours — a drawing is read with yellow for what comes down and red for
/// what goes up, and the layers are often named after them. A name that says nothing is `None`, and a layer that says
/// nothing stands in every phase, as the drawing does.
///
/// A long word is looked for inside a name, because `demolizioni` and `da demolire` are the same word to a reader; a
/// short one has to be the whole of a word in it, because `red` lies inside `arredi` and `new` inside `newel`, and a
/// layer of furniture is not a layer of new work.
pub fn says(layer: &str) -> Option<crate::phasing::Status> {
    let name = layer.trim().to_lowercase();
    let words: Vec<&str> = name.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let said = |word: &str| match word.chars().count() >= 6 {
        true => name.contains(word),
        false => words.contains(&word),
    };
    // `Demolished` is looked for first: `stato di fatto da demolire` is a demolition, and so is `existing to be
    // demolished`.
    const WORDS: [(crate::phasing::Status, &[&str]); 3] = [
        (crate::phasing::Status::Demolished, &["demoli", "rimozion", "giallo", "yellow", "demolish", "demolition", "remove", "strip"]),
        (crate::phasing::Status::New, &["progetto", "nuovo", "nuove", "costruire", "rosso", "red", "new", "proposed", "proposal"]),
        (crate::phasing::Status::Existing, &["stato di fatto", "esistente", "rilievo", "existing", "survey", "built"]),
    ];
    WORDS.iter().find(|(_, words)| words.iter().any(|w| said(w))).map(|(status, _)| *status)
}

/// The phases a status stands for in `m`: what a layer of it is built in, and what it is taken down in. The project's
/// first phase is what is there already and its last is what is being built, which is what a survey's two layers mean.
pub fn phases_of(m: &Model, status: crate::phasing::Status) -> (Option<String>, Option<String>) {
    let first = m.phases.first().cloned();
    let last = m.phases.last().cloned();
    match status {
        crate::phasing::Status::Existing => (first, None),
        crate::phasing::Status::Demolished => (first, last),
        crate::phasing::Status::New => (last, None),
        crate::phasing::Status::Temporary => (last.clone(), last),
    }
}

/// What every layer of the drawing `u` reads is, where its name says: the phases to give it, ready for the user to
/// change. A drawing that is not loaded says nothing.
pub fn read_phases(m: &Model, u: &Underlay) -> Vec<crate::model::LayerPhase> {
    let Some(drawing) = m.drawings.get(&u.path) else { return Vec::new() };
    drawing
        .layers
        .iter()
        .filter_map(|l| {
            let (created, demolished) = phases_of(m, says(&l.name)?);
            Some(crate::model::LayerPhase { layer: l.name.clone(), created, demolished })
        })
        .collect()
}

/// What the layers a wall's two faces are drawn on make of the wall: the phases they agree on. A wall is not in two
/// moments of a project's history, so layers that disagree give nothing and are reported; a layer that says nothing
/// leaves the other to speak, and two that say nothing leave the wall in the project's first phase, as anything
/// unsaid is.
#[allow(clippy::type_complexity)]
pub fn phase_across<'a>(
    u: &'a Underlay,
    a: &str,
    b: &str,
) -> Result<Option<&'a crate::model::LayerPhase>, (&'a crate::model::LayerPhase, &'a crate::model::LayerPhase)> {
    let of = |name: &str| u.phases.iter().find(|l| l.layer == name);
    match (of(a), of(b)) {
        (Some(x), Some(y)) if x.created == y.created && x.demolished == y.demolished => Ok(Some(x)),
        (Some(x), Some(y)) => Err((x, y)),
        (Some(x), None) | (None, Some(x)) => Ok(Some(x)),
        (None, None) => Ok(None),
    }
}

/// What layer `layer` of `u` is in the phase at `at` in the project's order; none when it isn't there: built after it,
/// or taken down before it. A layer the underlay says nothing about is there in every phase.
pub fn status(m: &Model, u: &Underlay, layer: &str, at: usize) -> Option<crate::phasing::Status> {
    let Some(l) = u.phases.iter().find(|l| l.layer == layer) else { return Some(crate::phasing::Status::Existing) };
    let created = l.created.as_deref().and_then(|n| crate::phasing::index(m, n)).unwrap_or(0);
    let demolished = l.demolished.as_deref().and_then(|n| crate::phasing::index(m, n));
    if created > at {
        return None;
    }
    match demolished {
        Some(d) if d < at => None,
        Some(d) if d == at => Some(if created == at { crate::phasing::Status::Temporary } else { crate::phasing::Status::Demolished }),
        _ => Some(if created == at { crate::phasing::Status::New } else { crate::phasing::Status::Existing }),
    }
}

/// The box an underlay's lines lie in, mm: what a view needs to fit one. None where it draws nothing.
pub fn extent(m: &Model, u: &Underlay) -> Option<[P2; 2]> {
    let mut found: Option<[P2; 2]> = None;
    for p in lines(m, u).iter().flat_map(|(points, _)| points.clone()) {
        found = Some(match found {
            None => [p, p],
            Some([lo, hi]) => [P2(lo.0.min(p.0), lo.1.min(p.1)), P2(hi.0.max(p.0), hi.1.max(p.1))],
        });
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dxf::drawing::{Drawing, Layer, Shape};
    use std::sync::Arc;

    /// A model with one underlay, of one shape, where `at` and turned `angle`.
    fn with(shape: Shape, at: P2, angle: f64) -> (Model, Underlay) {
        let mut m = Model::new("Test");
        let drawing = Drawing { layers: vec![Layer { name: "MURI".into(), shapes: vec![shape] }], scale: 1.0, ..Drawing::default() };
        m.drawings.insert("flat.dxf".into(), Arc::new(drawing));
        let u = Underlay { name: "Survey".into(), path: "flat.dxf".into(), at, angle, scale: 1.0, ..Underlay::default() };
        (m, u)
    }

    #[test]
    fn a_drawing_stands_where_the_underlay_does_and_turns_with_it() {
        let line = Shape::Line([P2(0.0, 0.0), P2(1000.0, 0.0)]);
        let (m, u) = with(line.clone(), P2(500.0, 200.0), 0.0);
        assert_eq!(lines(&m, &u), vec![(vec![P2(500.0, 200.0), P2(1500.0, 200.0)], false)]);
        // A quarter turn takes the line north; the underlay's own point stays where it is.
        let (m, u) = with(line, P2(0.0, 0.0), 90.0);
        let [(points, _)] = &lines(&m, &u)[..] else { panic!() };
        assert_eq!(points[0], P2(0.0, 0.0));
        assert!((points[1].0).abs() < 1e-9 && (points[1].1 - 1000.0).abs() < 1e-9, "{:?}", points[1]);
    }

    #[test]
    fn an_arc_becomes_the_line_through_the_points_along_it() {
        let (m, u) = with(Shape::Arc { at: P2(0.0, 0.0), radius: 1000.0, from: 0.0, to: 90.0 }, P2(0.0, 0.0), 0.0);
        let [(points, closed)] = &lines(&m, &u)[..] else { panic!() };
        assert!(!closed && points.len() == 19, "{} points for a quarter at 5°", points.len());
        assert!((points[0].0 - 1000.0).abs() < 1e-9 && (points[18].1 - 1000.0).abs() < 1e-9, "{:?}", points);
        // Every point is on the circle.
        assert!(points.iter().all(|p| (p.0.hypot(p.1) - 1000.0).abs() < 1e-9));
    }

    #[test]
    fn a_hidden_layer_draws_nothing_and_a_drawing_that_is_not_loaded_draws_nothing_either() {
        let (m, mut u) = with(Shape::Line([P2(0.0, 0.0), P2(1.0, 0.0)]), P2(0.0, 0.0), 0.0);
        u.hidden = vec!["MURI".into()];
        assert!(lines(&m, &u).is_empty());
        u.hidden.clear();
        u.path = "elsewhere.dxf".into();
        assert!(lines(&m, &u).is_empty(), "a file that was never read draws nothing");
    }

    #[test]
    fn a_circle_closes_on_itself() {
        let (m, u) = with(Shape::Arc { at: P2(0.0, 0.0), radius: 500.0, from: 0.0, to: 360.0 }, P2(0.0, 0.0), 0.0);
        let [(points, _)] = &lines(&m, &u)[..] else { panic!() };
        assert_eq!(points.len(), 73, "a circle at 5°");
        assert!((points[0].0 - points[72].0).abs() < 1e-9 && (points[0].1 - points[72].1).abs() < 1e-9);
        assert_eq!(extent(&m, &u).map(|[lo, hi]| (lo.0.round(), hi.0.round())), Some((-500.0, 500.0)));
    }
}
