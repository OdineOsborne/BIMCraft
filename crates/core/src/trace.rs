//! Walls found in the drawing under a plan: the first step of making a model out of a survey drawn in two dimensions,
//! which is otherwise traced over by hand.
//!
//! A draughtsman draws a wall as its two faces, so a wall in a drawing is a pair of lines that run alongside one
//! another, a wall's thickness apart. That is the whole of the rule here: [`read`] takes every straight run of the
//! drawing long enough to be a wall's face, pairs each with the nearest face across it, and gives back the line down
//! the middle of each pair with the thickness it measured. What it finds is a reading, as the phases a layer's name
//! carries are: it says what it found, and the user's word is the last one.
//!
//! Three things keep it from finding walls where there are none. A pair closer together than [`How::thin`] is a line's
//! own thickness or a hatch, and one farther apart than [`How::thick`] is a room. The two faces of a wall keep the
//! same distance apart along the stretch they share, so a pair that splays is a kerb or a roof's pitch, not a wall.
//! And a face's wall is the *nearest* face across it: in a corridor 600 wide between two walls 100 thick, every
//! distance from 100 to 800 is there to be mistaken for a wall, and only the two 100s are walls.
//!
//! Two things more are not walls, and a real survey is full of both. One is a ladder: a stair's treads, a hatch, a
//! fence and a run of joists are parallel lines evenly spaced, and every neighbouring pair of them measures the same
//! thickness. A wall's face has a room on one side of it, so it is the asymmetry that tells them apart: a face with a
//! face across it on *both* sides, the same distance away, is a rung, and so is the first line of a ladder or the
//! last, which has one side only, where the nearest line across it has another twice as far away on that same side.
//! A rung is no face of a wall at all.
//!
//! The other is a mark drawn *inside* a wall. A survey draws a window by carrying the wall's two faces across the
//! opening and drawing the glass down the middle of it, and the glass is nearer to a face than the far face is, so
//! the nearest-face rule takes glass and face for a wall 130 thick and loses the 300 wall it is drawn in. A wall's
//! face has a room on one side of it, so again it is the asymmetry that tells them apart: a face with a face close up
//! on *both* sides, over the whole of it, is inside something ([`INSIDE`]), and it is the pair that has it between
//! them that is the wall. Hatching, a cavity's lining and a duct read the same way, and a wall with a cavity behind
//! it now comes in as one wall as thick as both.
//!
//! Third, and the same thing a step further out, is the line between a wall's two leaves. A survey draws a wall of a
//! hundred of facing on three hundred of wall as three lines, and the middle one has a face 100 away on the one side
//! and 300 on the other, which is too far for [`INSIDE`] and too near for the pair to be a room. The nearest-face
//! rule then takes the facing for the wall and leaves the inside of the wall over, and a line left over is the sign
//! of a wrong reading: the wall is the two outer lines and the one between them is the leaves' own. It is taken as
//! that only where neither of the two has anything beyond it that would make a thinner wall with it — otherwise that
//! is the wall and this line is a face like any other — and where it does not lie halfway between them, which is a
//! ladder's rung. A lining and a cavity's inner leaf read the same way.
//!
//! Pieces of one wall, where the drawing broke a face in two, are joined where they touch, or where what is left
//! between them is too narrow to walk through: that is where the drawing broke the line and not where it left a
//! doorway, and the two halves of one wall drawn on two layers break at different places. A gap that is left is a
//! doorway, and [`Hole`] is what becomes of it: the two pieces are made one wall with an opening in it, which is what
//! a building is — a wall with a door in it, not two walls with a space between them. A survey marks an opening the
//! other way too, carrying the wall's faces across it and drawing the glass down the middle between two lines at the
//! jambs, and that is read as well: a jamb is drawn from the one face of the wall to the other, so it is as long as
//! the wall is thick, and a mark half as long again is the survey's own — which way the door opens, where the sill
//! is. Glass drawn in an opening makes it a window; an opening with nothing in it is a door, because a hole you can
//! walk through is a door. What runs the length of the wall is the wall's own line and no glass, or the pier between
//! two windows would be a window itself. A plan is cut a metre over the floor, so a window's sill is drawn across it
//! on both sides of the wall and a door leaves open the face its floor runs in from: an opening with the one face
//! carried across and the other open is a door, and the line drawn in it is its threshold. And a door whose threshold
//! carries both faces across is found by its jambs and the axis a survey draws across the wall halfway between them. A plan says nothing of heights, so what is built takes the project's own
//! door and window sizes.
//!
//! A wall that stops short of the wall it runs into has a doorway at its end ([`open_ends`]). The piece of wall
//! between a door and the corner is a few centimetres long, which is shorter than anything drawn as a wall's face,
//! so the drawing shows the wall ending at the door — and a building is a wall with a door in it, not a wall that
//! stops in mid-air. An end that holds on to nothing and stands within a doorway's width of the wall it was going
//! to meet is taken to it, and what is left between where it stopped and the face of that wall is the opening.
//! What says the wall carries on is the drawing itself: one of its own two faces drawn across the gap, where the
//! wall between the two faces was too short to be read. Without that nothing is built across a room that nothing
//! was drawn across.
//!
//! All of that is read from the lines drawn near the wall and not from every line of the plan ([`Marks`]): nothing
//! farther from a wall than the widest opening in it has anything to say about the openings in it, and on a plan of
//! a thousand rooms the lines of the other rooms are the whole of the work. Nothing read here reaches far — a wall
//! is two faces no farther apart than [`How::thick`], a corner is a crossing a step from an end — so the drawing is
//! laid out in squares ([`Squares`]) and every question is asked of the lines and the walls near the one asking.
//!
//! Last, an axis, which stops half a wall short of a corner because the faces that made it do, is stretched to the
//! axis it was going to meet — the one the two of them have least to go to meet, and not simply the crossing
//! nearest the end, which a third wall whose axis runs through that end may hold it at while the corner stays
//! open. How far short of a corner an axis may stop and still be taken to it is a gap nobody could walk through
//! ([`NARROWEST`]), because a gap at a corner that no one can pass is no gap but a corner drawn carelessly. And
//! because a corner is two axes both stopping short of it, taking the one to the other moves the mark the next is
//! measured from, so it is done again until nothing moves.
//!
//! A stair's walking line is no face either, though it pairs as one with a wall or a landing's edge half the stair's
//! width away: it ends in an arrowhead, which nothing else in a plan has, and it is taken out of the drawing with a
//! pillar's sides before anything is paired ([`arrows`]).
//!
//! Then what is left is tidied of three things that pair as a wall does and are none ([`tidy`]). A block shorter than
//! it is thick is no wall, because nothing is a wall across itself: a pier drawn as a box, a plinth, the two jambs of
//! an opening taken for a pair of faces. Two walls cannot be in the same place, so where one axis runs inside
//! another the longer of the two is the wall and the shorter is what the drawing draws in it — the frame of a window,
//! drawn across the opening it fills from the outside of the wall to the inside. And a survey draws the building and,
//! around it, the land: the boundary of the plot, the kerb of the road, the lines the surveyor took his levels along.
//! A pair of those measures a wall's thickness like any other pair, and what tells them apart is that the building
//! holds together: a wall meets another wall at a corner or runs into one, and the land's lines hold on to nothing.
//! So a wall that meets none of the others is left out and counted ([`Reading::alone`]), which [`How::alone`] asks
//! for back — unless nothing in the drawing meets anything, when the drawing is of a wall or two rather than of a
//! building and every one of them is taken.

use crate::geom::P2;
use crate::model::{Model, Underlay};

mod arrows;
mod solids;
pub use solids::{PILLAR, Pillar};

/// The widest space between two lines that is inside a wall rather than a room between two walls: a cavity, the
/// glass a window is drawn with, a duct, the gap in hatching. Anything wider is somewhere a person can be, and the
/// two lines are two walls' faces. It is a measure of buildings and not of drawings, so it is not the user's to set.
const INSIDE: f64 = 200.0;

/// The narrowest and widest opening looked for in a wall: a gap narrower than this is where the drawing broke a
/// line, and one wider is where a wall stops. Measures of buildings, like [`INSIDE`], not the user's to set.
pub const NARROWEST: f64 = 500.0;
pub const WIDEST: f64 = 3000.0;

/// The widest gap a wall may stop short of the wall it runs into and still be taken to it: a double door, which is
/// the widest thing a building calls a doorway. Where a wall stops wider of another than that, the one room is open
/// to the next, and an opening is not what that is.
const DOORWAY: f64 = 1200.0;

/// The most faces of a drawing weighed. Every pair of them is, so the work is the square of this: a drawing with more
/// lines as long as a wall than this is refused, rather than taking an afternoon over it.
pub const MAX_FACES: usize = 10_000;

/// What a wall looks like in a drawing, in the project's millimetres and in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct How {
    /// The thinnest wall looked for: a pair of lines closer than this is a line's own thickness, or a hatch.
    pub thin: f64,
    /// The thickest: a pair farther apart than this is a room, not a wall.
    pub thick: f64,
    /// The shortest face, and the shortest stretch two faces must run alongside one another, to make a wall.
    pub shortest: f64,
    /// How many degrees the two faces of one wall may differ in direction by.
    pub skew: f64,
    /// Whether to look for the openings in the walls as well. Without it a doorway leaves two walls with a gap
    /// between them, which is what the drawing shows and not what the building is.
    pub openings: bool,
    /// Whether to take the walls that stand alone too: a line that meets no wall of the building is the land around
    /// it, so they are left out, and a survey of a garden wall or a boundary to be built asks for them back.
    pub alone: bool,
    /// The area to look in, its south-west corner and its north-east, or none for the whole drawing. A survey is
    /// often saved as a whole set of sheets side by side in one file — the plans, the elevations, the sections, the
    /// land around — and an elevation's lines pair as a wall's faces do, so what is traced is said a sheet at a time.
    pub within: Option<(P2, P2)>,
}

impl Default for How {
    /// What a building is drawn with: walls from a 60 mm lining to an 800 mm stone wall, nothing shorter than a
    /// doorway's width, drawn square to a couple of degrees.
    fn default() -> How {
        How { thin: 60.0, thick: 800.0, shortest: 400.0, skew: 2.0, openings: true, alone: false, within: None }
    }
}

impl How {
    /// Itself, where a drawing could be read with it; else what is wrong with it. Numbers come from the user, so one
    /// that is no measure of a wall is refused here rather than finding everything or nothing further down.
    fn checked(&self) -> Result<How, String> {
        let How { thin, thick, shortest, skew, openings: _, alone: _, within } = *self;
        if ![thin, thick, shortest, skew].iter().all(|v| v.is_finite()) {
            return Err("every measure of a wall must be a number".into());
        }
        if thin <= 0.0 || thick < thin {
            return Err(format!("a wall is between `thin` and `thick` mm thick, and {thin} to {thick} is no thickness"));
        }
        if shortest <= 0.0 {
            return Err(format!("`shortest` is how short a wall may be, in mm, and {shortest} is none"));
        }
        if !(0.0..=45.0).contains(&skew) {
            return Err(format!("`skew` is how many degrees out of parallel a wall's faces may be, 0 to 45, not {skew}"));
        }
        if let Some((sw, ne)) = within {
            if ![sw.0, sw.1, ne.0, ne.1].iter().all(|v| v.is_finite()) {
                return Err("the area to look in is two corners, and a corner is two numbers".into());
            }
            if ne.0 <= sw.0 || ne.1 <= sw.1 {
                return Err(format!(
                    "the area to look in is its south-west corner and then its north-east, and {sw:?} to {ne:?} has \
                     no room between them"
                ));
            }
        }
        Ok(*self)
    }

    /// Whether a run of the drawing is in the area asked for: both its ends are, so a line that leaves the area
    /// belongs to what is drawn beside it and never leaves half a wall at the edge.
    fn holds(&self, a: P2, b: P2) -> bool {
        let Some((sw, ne)) = self.within else { return true };
        let inside = |p: P2| p.0 >= sw.0 && p.0 <= ne.0 && p.1 >= sw.1 && p.1 <= ne.1;
        inside(a) && inside(b)
    }

    /// How far out of true the same wall may be drawn and still be itself: a tenth of what is measured, and never
    /// less than a tenth of the thinnest wall looked for.
    fn slack(&self, measured: f64) -> f64 {
        (self.thin / 10.0).max(measured.abs() / 10.0)
    }
}

/// A wall the drawing holds: the line down the middle of it, how thick it measured, and the layers its two faces are
/// drawn on — which is what says the moment of the project's history it belongs to.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub start: P2,
    pub end: P2,
    pub thickness: f64,
    pub layers: [String; 2],
}

impl Found {
    fn length(&self) -> f64 {
        self.start.dist(self.end)
    }

    fn dir(&self) -> P2 {
        (self.end - self.start).unit()
    }
}

/// An opening in a wall the drawing holds: which of the walls found it is in, how far along that wall's axis its
/// middle is, how wide it measured, and whether it is a window — glass drawn in an opening makes it one.
#[derive(Clone, Debug, PartialEq)]
pub struct Hole {
    pub wall: usize,
    pub at: f64,
    pub width: f64,
    pub window: bool,
}

/// What a drawing was read for walls: the walls, the openings in them, how many of its lines were long enough to be a
/// wall's face, and the longest line in it. That last one is what tells a drawing that is not in the units it says it is: a survey whose
/// longest line is 13 mm is a survey drawn in metres, and the answer says so rather than guessing at a scale.
#[derive(Clone, Debug, Default)]
pub struct Reading {
    pub walls: Vec<Found>,
    pub holes: Vec<Hole>,
    pub faces: usize,
    pub longest: f64,
    /// How many of the walls it found met no other wall: the land around the building rather than the building. They
    /// are left out of `walls` unless [`How::alone`] asked for them, and counted here either way.
    pub alone: usize,
    /// Where a wall carries on in another thickness along the same face, the step between the two axes: no wall can
    /// close it, so a room separation line does, or the rooms on either side of the wall run into one another.
    pub steps: Vec<(P2, P2)>,
    /// What stands in the plan and is no wall: a pillar drawn as a closed box standing free, and the mass a wall's faces
    /// turn round where they stop and no opening is drawn — a flue in a room's corner, its stack out of the outer face.
    pub columns: Vec<Pillar>,
}

/// One face of a wall: a straight run of the drawing, long enough to be one.
struct Face {
    /// Which of the drawing's layers it is on.
    layer: usize,
    at: P2,
    dir: P2,
    len: f64,
}

impl Face {
    fn end(&self) -> P2 {
        self.at + self.dir * self.len
    }
}

/// The walls the drawing `u` holds, in the project's millimetres, where it stands and turned as it is. A drawing that
/// is not loaded holds none.
pub fn read(m: &Model, u: &Underlay, how: &How) -> Result<Reading, String> {
    let how = how.checked()?;
    let (faces, names, marks, mark_layers, longest) = faces_of(m, u, &how)?;
    // A pillar drawn as a box is no wall: its sides are taken out of the drawing before anything is paired.
    let (mut columns, mut sides) = solids::pillars(&marks, &how);
    // So is a stair's walking line, which ends in an arrowhead: it is taken out with them.
    for (side, walk) in sides.iter_mut().zip(arrows::walking(&marks, &how)) {
        *side |= walk;
    }
    let side_runs: Vec<(P2, P2)> = marks.iter().zip(&sides).filter(|(_, side)| **side).map(|(run, _)| *run).collect();
    let is_side = |a: P2, b: P2| side_runs.iter().any(|(p, q)| (*p == a && *q == b) || (*p == b && *q == a));
    let faces: Vec<Face> = faces.into_iter().filter(|f| !is_side(f.at, f.end())).collect();
    let (marks, mark_layers): (Vec<(P2, P2)>, Vec<usize>) =
        marks.iter().zip(&mark_layers).zip(&sides).filter(|(_, side)| !**side).map(|((run, layer), _)| (*run, *layer)).unzip();
    let (walls, holes, alone, steps, masses) = pair_up(&faces, &names, &how, &marks, &mark_layers);
    for mass in masses {
        if !columns.iter().any(|c| c.at.dist(mass.at) <= c.width.max(c.depth) / 4.0) {
            columns.push(mass);
        }
    }
    Ok(Reading { walls, holes, faces: faces.len(), longest, alone, steps, columns })
}

/// What a drawing is read into before anything is made of it: the faces, the names of the layers they are on,
/// every run of it however short, the layer each of those is on, and the longest of them.
type Lines = (Vec<Face>, Vec<String>, Vec<(P2, P2)>, Vec<usize>, f64);

/// Every straight run of the drawing long enough to be a wall's face, in the project's millimetres: those faces,
/// the names of the layers they are on, every run of it however short (what marks an opening is drawn with those),
/// and the longest run of all.
fn faces_of(m: &Model, u: &Underlay, how: &How) -> Result<Lines, String> {
    let mut names: Vec<String> = Vec::new();
    let mut faces: Vec<Face> = Vec::new();
    // Every run of the drawing, however short: a wall's faces are the long ones, and what marks an opening in a wall
    // is drawn with the short ones.
    let mut marks: Vec<(P2, P2)> = Vec::new();
    let mut mark_layers: Vec<usize> = Vec::new();
    let mut longest = 0.0f64;
    for (layer, points, closed) in crate::cad_underlay::lines_by_layer(m, u) {
        let at = match names.iter().position(|n| *n == layer) {
            Some(at) => at,
            None => {
                names.push(layer);
                names.len() - 1
            }
        };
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
            let len = a.dist(b);
            if !len.is_finite() || !how.holds(a, b) {
                continue;
            }
            longest = longest.max(len);
            marks.push((a, b));
            mark_layers.push(at);
            if len < how.shortest {
                continue;
            }
            if faces.len() >= MAX_FACES {
                return Err(format!(
                    "this drawing has more than {MAX_FACES} lines as long as a wall: hide the layers that are not \
                     the building's, or look for longer walls with `shortest`"
                ));
            }
            faces.push(Face { layer: at, dir: (b - a).unit(), at: a, len });
        }
    }
    Ok((faces, names, marks, mark_layers, longest))
}

/// How far apart two lines of one flight may stand, in millimetres: no step has a going deeper than this, and
/// lines further apart than it are across a room from one another.
const FLIGHT_APART: f64 = 500.0;

/// How few lines are no flight at all: two lines are the faces of a wall as readily as a pair of steps.
const LEAST_STEPS: usize = 3;

/// A flight of steps a plan draws: a run of lines drawn alike, parallel and evenly apart, which is how a plan
/// draws the risers of a stair — the one thing of a stair a plan draws at the size it is built to. A hatch, a
/// fence, a run of joists and a ladder are all drawn that way too, so what tells a stair from those is the
/// measure of it, which is `cad_stair`'s business and not this one's.
#[derive(Clone, Debug, PartialEq)]
pub struct Flight {
    /// Its steps, each the two ends of the line drawn across the run, from the south end of it to the north, or
    /// from the west to the east where it runs that way. Which end is the foot is not drawn at all, so the order
    /// is the one the drawing can always be read in and never a guess at the climb.
    pub steps: Vec<[P2; 2]>,
    /// How far apart they stand, which is the going of one step.
    pub going: f64,
    /// How long they are drawn, which is how wide the stair is.
    pub width: f64,
    /// Which way the run goes, in degrees counter-clockwise from east, from the first line to the last.
    pub angle: f64,
}

/// The flights of steps the drawing `u` holds, in the project's millimetres and where it stands, the longest
/// first.
///
/// Two lines belong to one flight where they are drawn the same length, the whole of each runs alongside the whole
/// of the other, and they stand no further apart than a step is deep. Those three are what keep the building out
/// of it: the face of a wall beside a stair runs on past the flight and is no line of it, and a line that merely
/// clips another is none either — the same asymmetry [`rungs`] turns on, which this reads the other way round.
/// Of what that gathers, a flight is the longest stretch of them standing evenly apart, so a line drawn across a
/// stair, or the edge of the landing it climbs to, falls off one end instead of making the going a lie.
pub fn flights(m: &Model, u: &Underlay, how: &How) -> Result<Vec<Flight>, String> {
    let how = how.checked()?;
    let (faces, ..) = faces_of(m, u, &how)?;
    let squares = Squares::of(&faces.iter().map(|f| (f.at, f.end())).collect::<Vec<(P2, P2)>>());
    let mut beside: Vec<Vec<usize>> = vec![Vec::new(); faces.len()];
    for i in 0..faces.len() {
        let a = &faces[i];
        for j in squares.near(a.at, a.end(), FLIGHT_APART) {
            let Some(b) = faces.get(j).filter(|_| j > i) else { continue };
            if (a.len - b.len).abs() > a.len.max(b.len) / 10.0 {
                continue;
            }
            let Some((d, run)) = alongside(a, b, &how) else { continue };
            if d == 0.0 || d.abs() > FLIGHT_APART || run < a.len * 0.9 || run < b.len * 0.9 {
                continue;
            }
            beside[i].push(j);
            beside[j].push(i);
        }
    }
    // The lines that hang together, each gathering taken in one sweep out from the first of it.
    let mut seen = vec![false; faces.len()];
    let mut out: Vec<Flight> = Vec::new();
    for i in 0..faces.len() {
        if seen[i] || beside[i].is_empty() {
            continue;
        }
        seen[i] = true;
        let mut group = vec![i];
        let mut at = 0;
        while let Some(held) = group.get(at).copied() {
            for j in beside[held].clone() {
                if !seen[j] {
                    seen[j] = true;
                    group.push(j);
                }
            }
            at += 1;
        }
        if let Some(flight) = evenly(&faces, &group, &how) {
            out.push(flight);
        }
    }
    out.sort_by_key(|f| std::cmp::Reverse(f.steps.len()));
    Ok(out)
}

/// The lines the drawing `u` draws out from each of the points `at`, the end that stands there given first: every
/// line with one end of it no further from the point than `near` and the other end further off.
///
/// A stair that turns on fanned treads draws the risers of them that way — out from the corner on the inside of
/// the turn instead of parallel across the run — which is why [`flights`] passes them over. A door's swing is
/// drawn that way too, and so is every corner of two walls, so what tells a fan from those is where it stands
/// and what it measures against the runs it turns between, which is `cad_stair`'s business and not this one's.
pub fn rays(m: &Model, u: &Underlay, how: &How, at: &[P2], near: f64) -> Result<Vec<Vec<[P2; 2]>>, String> {
    let how = how.checked()?;
    if !(near.is_finite() && near > 0.0) {
        return Err(format!("how near a line stands to count as drawn out from a point is a length, and {near} is none"));
    }
    let (faces, ..) = faces_of(m, u, &how)?;
    let mut out: Vec<Vec<[P2; 2]>> = vec![Vec::new(); at.len()];
    for f in &faces {
        let (a, b) = (f.at, f.end());
        for (p, found) in at.iter().zip(out.iter_mut()) {
            // A line with both ends at the point is shorter than the slack and says nothing about which way it goes.
            match (a.dist(*p) <= near, b.dist(*p) <= near) {
                (true, false) => found.push([a, b]),
                (false, true) => found.push([b, a]),
                _ => {}
            }
        }
    }
    Ok(out)
}

/// How far out of true the risers of a curved run may be drawn and still be read as its risers, as a share of how
/// far out they are drawn, and never less than the thinnest wall looked for.
const CURVE_SLACK: f64 = 0.05;
/// How many degrees off the radius one of them may be drawn.
const CURVE_SKEW: f64 = 5.0;
/// How many arcs are more than a drawing of a building holds.
const MAX_BENDS: usize = 5_000;

/// A curved run of steps a plan draws: an arc, and the risers drawn out along the radius of it.
///
/// A stair with a curved run draws the risers of its steps along the radius instead of parallel across the run,
/// which is why [`flights`] passes them over, and draws the edges of the run as arcs — which is the one thing of
/// a building a plan draws that has to be read as an arc and not as the line through the points along it, because
/// how far out it is drawn is the radius the run is built to. A circle with lines drawn to it is a great many
/// other things as well: a hinge, a bolt circle, the swing of a door. So what tells a curved run of a stair from
/// those is where it stands and what it measures against the runs it turns between, which is `cad_stair`'s
/// business and not this one's.
#[derive(Clone, Debug, PartialEq)]
pub struct Curve {
    /// The centre its risers are drawn about.
    pub at: P2,
    /// How far from that the inside of the run is drawn, and how far the outside: the two arcs of it.
    pub inner: f64,
    pub outer: f64,
    /// Its risers, in the order they stand round the turn, each the end of the line on the inside of the run and
    /// then the end on the outside. Which end of the run is its foot is no more drawn here than in a flight.
    pub steps: Vec<[P2; 2]>,
    /// How far round the first of them stands from the last, in degrees.
    pub sweep: f64,
}

/// The curved runs the drawing `u` holds, in the project's millimetres and where it stands.
///
/// Each is an arc the drawing draws with lines out along its radius: lines drawn from one of the two arcs to the
/// other, each standing as far out as the rest of them do, which is what a run drawn to one width the whole way
/// round means. A line that keeps neither is drawn about the same centre as something else, and then nothing is
/// read there at all rather than something wrong.
pub fn curves(m: &Model, u: &Underlay, how: &How) -> Result<Vec<Curve>, String> {
    let how = how.checked()?;
    // The arcs it draws where it is being read: an arc of no size is none, and one drawn outside the area asked
    // for belongs to what is drawn beside it, as a line does.
    let at = |bend: &crate::cad_underlay::Bend, deg: f64| {
        P2(bend.at.0 + bend.radius * deg.to_radians().cos(), bend.at.1 + bend.radius * deg.to_radians().sin())
    };
    let bends: Vec<crate::cad_underlay::Bend> = crate::cad_underlay::arcs(m, u)
        .into_iter()
        .map(|(_, bend)| bend)
        .filter(|bend| {
            bend.radius.is_finite() && bend.radius > 0.0 && bend.at.is_finite() && how.holds(at(bend, bend.from), at(bend, bend.to))
        })
        .collect();
    if bends.len() > MAX_BENDS {
        return Err(format!(
            "this drawing holds more than {MAX_BENDS} arcs: hide the layers that are not the building's, or say the \
             area to read with `region`"
        ));
    }
    let (faces, ..) = faces_of(m, u, &how)?;
    let mut out: Vec<Curve> = Vec::new();
    for bend in &bends {
        let slack = (bend.radius * CURVE_SLACK).max(how.thin);
        let wide = (slack / bend.radius).to_degrees();
        // The lines drawn out along the radius of it, each with how far round it stands and how far out its two
        // ends are drawn.
        let mut found: Vec<(f64, [P2; 2], f64, f64)> = Vec::new();
        for f in &faces {
            let (a, b) = (f.at, f.end());
            let (ra, rb) = (a.dist(bend.at), b.dist(bend.at));
            let (near, far, rn, rf) = match ra <= rb {
                true => (a, b, ra, rb),
                false => (b, a, rb, ra),
            };
            // Out along the radius: drawn the way the radius runs where its near end stands, and its two ends as
            // far apart in how far out they are drawn as it is long. A chord of the arc keeps neither, and a line
            // drawn beside the radius instead of along it keeps the second and not the first.
            if rn <= slack || (rf - rn - f.len).abs() > slack {
                continue;
            }
            if (far - near).unit().cross((near - bend.at).unit()).abs() > CURVE_SKEW.to_radians().sin() {
                continue;
            }
            // One of its ends is drawn on this arc, and it stands where the arc is drawn.
            if (rn - bend.radius).abs() > slack && (rf - bend.radius).abs() > slack {
                continue;
            }
            let deg = near - bend.at;
            let deg = (deg.1.atan2(deg.0).to_degrees() - bend.from).rem_euclid(360.0);
            match deg <= bend.sweep() + wide {
                true => found.push((deg, [near, far], rn, rf)),
                // Just short of the first of the arc, which is the same riser drawn a hair out of true.
                false if deg >= 360.0 - wide => found.push((deg - 360.0, [near, far], rn, rf)),
                false => {}
            }
        }
        if found.len() < LEAST_STEPS {
            continue;
        }
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        let k = found.len() as f64;
        let (inner, outer) = (found.iter().map(|f| f.2).sum::<f64>() / k, found.iter().map(|f| f.3).sum::<f64>() / k);
        if found.iter().any(|f| (f.2 - inner).abs() > slack || (f.3 - outer).abs() > slack) {
            continue;
        }
        let sweep = match (found.first(), found.last()) {
            (Some(first), Some(last)) => last.0 - first.0,
            _ => continue,
        };
        let curve = Curve { at: bend.at, inner, outer, steps: found.iter().map(|f| f.1).collect(), sweep };
        // A plan draws both arcs of a run, and the risers between them are the same risers read from either.
        let had = |had: &Curve| {
            had.at.dist(curve.at) <= slack && (had.inner - curve.inner).abs() <= slack && had.steps.len() == curve.steps.len()
        };
        if !out.iter().any(had) {
            out.push(curve);
        }
    }
    out.sort_by_key(|c| std::cmp::Reverse(c.steps.len()));
    Ok(out)
}

/// The longest stretch of lines standing evenly apart in `group`, as a flight: in order across the run, with the
/// going they keep, how wide they are drawn and which way the run goes. None where too few of them stand evenly
/// to be a flight at all.
fn evenly(faces: &[Face], group: &[usize], how: &How) -> Option<Flight> {
    let first = faces.get(*group.first()?)?;
    let middle = |f: &Face| f.at + f.dir * (f.len / 2.0);
    // Measured along the run, from its south end, or from its west end where it runs east and west: which way the
    // first of the lines happens to be drawn is no business of the reading's.
    let n = first.dir.perp();
    let across = match n.1 < -1e-9 || (n.1.abs() <= 1e-9 && n.0 < 0.0) {
        true => n * -1.0,
        false => n,
    };
    let mut along: Vec<(f64, usize)> = group.iter().filter_map(|i| Some((across.dot(middle(faces.get(*i)?)), *i))).collect();
    along.sort_by(|a, b| a.0.total_cmp(&b.0));
    // The longest stretch of them whose gaps agree. The last line of one stretch is the first of the next, so a
    // flight with something drawn over it is read as the longer of the two halves and not as neither.
    let mut best: Option<(usize, usize)> = None;
    let mut at = 0;
    while at + 1 < along.len() {
        let gap = along[at + 1].0 - along[at].0;
        let mut to = at + 1;
        while to + 1 < along.len() && ((along[to + 1].0 - along[to].0) - gap).abs() <= how.slack(gap) {
            to += 1;
        }
        if best.is_none_or(|(from, had)| to - at > had - from) {
            best = Some((at, to));
        }
        at = to;
    }
    let (from, to) = best?;
    let kept: Vec<&Face> = along.get(from..=to)?.iter().filter_map(|(_, i)| faces.get(*i)).collect();
    if kept.len() < LEAST_STEPS {
        return None;
    }
    // The going over the whole flight and not one gap of it: a drawing is out by a tenth of a millimetre here and
    // there, and what is built is the step the flight keeps.
    let going = (along.get(to)?.0 - along.get(from)?.0) / (to - from) as f64;
    let climb = middle(kept.last()?) - middle(kept.first()?);
    Some(Flight {
        steps: kept.iter().map(|f| [f.at, f.end()]).collect(),
        going,
        width: kept.iter().map(|f| f.len).sum::<f64>() / kept.len() as f64,
        angle: climb.1.atan2(climb.0).to_degrees(),
    })
}

/// What the two faces of one wall would measure: how far `b` lies to the left of `a`, and the stretch of `a` the two
/// run alongside one another. None where they are no wall: not parallel, too close or too far apart, splaying, or
/// barely passing one another.
fn across(a: &Face, b: &Face, how: &How) -> Option<(f64, f64, f64)> {
    if (a.dir.cross(b.dir)).abs() > how.skew.to_radians().sin() {
        return None;
    }
    let (along, off) = (|p: P2| a.dir.dot(p - a.at), |p: P2| a.dir.perp().dot(p - a.at));
    // The stretch of `a` that `b` runs alongside.
    let (t0, t1) = (along(b.at), along(b.end()));
    let (s0, s1) = (t0.min(t1).max(0.0), t0.max(t1).min(a.len));
    if s1 - s0 < how.shortest {
        return None;
    }
    // How far apart they are at both ends of that stretch: the faces of one wall keep the same distance, so a pair
    // that splays is a kerb or a roof's pitch.
    let (o0, o1) = (off(b.at), off(b.end()));
    let at = |s: f64| match (t1 - t0).abs() < f64::EPSILON {
        true => o0,
        false => o0 + (o1 - o0) * (s - t0) / (t1 - t0),
    };
    let (d0, d1) = (at(s0), at(s1));
    if (d0 - d1).abs() > how.slack(d0.abs().min(d1.abs())) {
        return None;
    }
    let d = (d0 + d1) / 2.0;
    if !(how.thin..=how.thick).contains(&d.abs()) {
        return None;
    }
    Some((d, s0, s1))
}

/// How far `b` lies to the left of `a`, and how far along `a` the two run alongside one another, whatever the
/// distance between them: what [`inside`] needs, where [`across`] would have thrown the pair away for being too
/// close or too far.
fn alongside(a: &Face, b: &Face, how: &How) -> Option<(f64, f64)> {
    if (a.dir.cross(b.dir)).abs() > how.skew.to_radians().sin() {
        return None;
    }
    let (along, off) = (|p: P2| a.dir.dot(p - a.at), |p: P2| a.dir.perp().dot(p - a.at));
    let (t0, t1) = (along(b.at), along(b.end()));
    let (s0, s1) = (t0.min(t1).max(0.0), t0.max(t1).min(a.len));
    if s1 - s0 <= 0.0 || a.len <= 0.0 {
        return None;
    }
    Some(((off(b.at) + off(b.end())) / 2.0, s1 - s0))
}

/// The faces within `reach` across `a`, out of the `near` ones [`Squares`] offers and leaving out those `skip` says
/// to: how far each lies to the left of it, and how far along `a` they run alongside it. Faces at the same distance
/// are one face the drawing broke in two — at an opening, at a corner, where another wall runs into it — so what
/// they run is counted together. A line drawn on top of another is to neither side of it and says nothing. Only
/// what is near enough to be looked at is weighed, or a plan of a thousand rooms would weigh every face against the
/// whole row it stands in.
fn across_from(faces: &[Face], near: &[usize], i: usize, how: &How, skip: &[bool], reach: f64) -> Vec<(f64, f64)> {
    let mut out: Vec<(f64, f64)> = Vec::new();
    for j in near.iter().copied() {
        let Some(b) = faces.get(j) else { continue };
        if j == i || skip.get(j) == Some(&true) {
            continue;
        }
        let Some((d, along)) = alongside(&faces[i], b, how) else { continue };
        if d == 0.0 || d.abs() > reach {
            continue;
        }
        match out.iter_mut().find(|(at, _)| (*at - d).abs() <= how.slack(d)) {
            Some((_, run)) => *run += along,
            None => out.push((d, along)),
        }
    }
    out
}

/// Which faces are no faces of a wall but lines drawn inside one, in two passes.
///
/// First the marks: a face with a face closer than [`INSIDE`] on both sides of it, over the whole of it — a window's
/// glass, hatching, a duct's lining. Then, with the marks out of the way, the line between a wall's two leaves. It
/// lies between two faces no farther apart than a wall is thick, neither of which has anything beyond it to be a
/// wall with, so that taking the near pair for the wall would leave the far face over — and a line over is the sign
/// of a wrong reading. It must not lie halfway between the two, because that is a ladder's rung and not a leaf: the
/// asymmetry again. What counts as being alongside here is a stretch as long as a wall ([`How::shortest`]) and not a
/// share of the face's length, because the inside of a wall stops short of the corners it turns and so is shorter
/// than the line between the leaves, which runs the length of the wall.
fn inside(faces: &[Face], squares: &Squares, how: &How) -> Vec<bool> {
    let nothing = Vec::new();
    let near = |i: usize, reach: f64| squares.near(faces[i].at, faces[i].end(), reach);
    let marks: Vec<bool> = (0..faces.len())
        .map(|i| {
            let across = across_from(faces, &near(i, INSIDE), i, how, &nothing, INSIDE);
            let near = |up: bool| {
                across.iter().filter(|(d, run)| (*d > 0.0) == up && *run >= faces[i].len * 0.9).map(|(d, _)| d.abs()).min_by(f64::total_cmp)
            };
            matches!((near(true), near(false)), (Some(up), Some(down)) if up <= INSIDE && down <= INSIDE)
        })
        .collect();
    (0..faces.len())
        .map(|i| {
            if marks[i] {
                return true;
            }
            let across = across_from(faces, &near(i, how.thick * 2.0), i, how, &marks, how.thick * 2.0);
            // A leaf's faces run the length of it, broken only where it is: three quarters of it at the least. Two
            // short marks drawn a way off (the crosses of two doors side by side, a sill) add up to a stretch as long
            // as a wall, and made this line the inside of a wall they are no face of.
            let along = |d: &f64, run: &f64, up: bool| (*d > 0.0) == up && *run >= how.shortest.max(faces[i].len * 0.75);
            let near = |up: bool| across.iter().filter(|(d, run)| along(d, run, up)).map(|(d, _)| d.abs()).min_by(f64::total_cmp);
            let (Some(up), Some(down)) = (near(true), near(false)) else { return false };
            if up + down > how.thick || (up - down).abs() <= how.slack(up.min(down)) {
                return false;
            }
            // Beyond either of the two, a face that would make a thinner wall with it than this reading does: then
            // that is its wall, by the same rule that takes the nearest face across, nothing is left over, and this
            // line is a face of a wall itself.
            let wall = up + down;
            let beyond = |at: f64, side: f64| {
                across.iter().any(|(d, run)| {
                    let pair = d.abs() - at;
                    *run >= how.shortest && d * side > at && pair <= wall && (how.thin..=how.thick).contains(&pair)
                })
            };
            !beyond(up, 1.0) && !beyond(down, -1.0)
        })
        .collect()
}

/// Which faces are rungs of a ladder and no faces of a wall: a stair's treads, a hatch, a fence, a run of joists.
/// They are parallel lines evenly spaced, so every neighbouring pair of them measures the same thickness — on the
/// survey this was written against, a flight of nine treads 280 apart read as eight walls.
///
/// A rung is told from a face by the asymmetry: a wall's face has a room on one side of it, so a face with a face
/// across it on both sides, as far away as each other, is a rung — and so is the first of a ladder and the last,
/// which have one side only, when the nearest line across them has another twice as far away on the same side.
///
/// Both ask only after the lines that run alongside the whole of this one and have the whole of themselves
/// alongside it, because a ladder's rungs are drawn alike. That is what keeps a wall's face from being read as a
/// rung of a ladder that happens to end under it: on that same survey a stair's treads 1000 long fell 360 under the
/// inner face of a wall 350 thick, whose own outer face lies 350 over it and runs 7600, and reading that face as a
/// rung took the north wall of the house away and left the house with no room in it.
fn rungs(faces: &[Face], squares: &Squares, inside: &[bool], how: &How) -> Vec<bool> {
    // No farther than a wall is thick, as the pairs themselves: what lies farther off than that is across a room,
    // and the walls of a room are as far from one another as each other often enough.
    let reach = how.thick + how.slack(how.thick);
    (0..faces.len())
        .map(|i| {
            if inside[i] {
                return false;
            }
            let a = &faces[i];
            // A line a longer face carries on in line from, a step off its end, is that face, broken where a wall meets
            // it, and no rung: over a stair that starts at a wall, the wall's inner face is the flight's first line, and
            // reading it as a rung took the wall away over the stair and left a hole in the corner above it.
            let in_line = squares.near(a.at, a.end(), NARROWEST).into_iter().any(|k| {
                let Some(b) = faces.get(k) else { return false };
                if k == i || inside.get(k) == Some(&true) || b.len <= a.len || a.dir.cross(b.dir).abs() > how.skew.to_radians().sin() {
                    return false;
                }
                let off = |p: P2| a.dir.perp().dot(p - a.at);
                let (t0, t1) = (a.dir.dot(b.at - a.at), a.dir.dot(b.end() - a.at));
                let gap = (t0.min(t1) - a.len).max(-t0.max(t1));
                off(b.at).abs() <= how.slack(how.thin) && off(b.end()).abs() <= how.slack(how.thin) && (0.0..NARROWEST).contains(&gap)
            });
            if in_line {
                return false;
            }
            let apart: Vec<f64> = squares
                .near(a.at, a.end(), reach)
                .iter()
                .filter(|j| **j != i && inside.get(**j) != Some(&true))
                .filter_map(|j| faces.get(*j))
                .filter_map(|b| alongside(a, b, how).map(|(d, run)| (b, d, run)))
                .filter(|(b, d, run)| *d != 0.0 && d.abs() <= reach && *run >= a.len * 0.9 && *run >= b.len * 0.9)
                .map(|(_, d, _)| d)
                .collect();
            let between = apart.iter().any(|up| *up > 0.0 && apart.iter().any(|down| *down < 0.0 && (up + down).abs() <= how.slack(*up)));
            let goes_on = [1.0, -1.0].iter().any(|side| {
                let on = || apart.iter().filter(|d| **d * side > 0.0).map(|d| d.abs());
                on().min_by(f64::total_cmp).is_some_and(|step| on().any(|at| (at - step * 2.0).abs() <= how.slack(step)))
            });
            between || goes_on
        })
        .collect()
}

/// Every face paired with the nearest face across it, as the walls that makes, tidied, with the openings in them and
/// how many of them stood alone.
fn pair_up(faces: &[Face], names: &[String], how: &How, marks: &[(P2, P2)], mark_layers: &[usize]) -> Reached {
    let squares = Squares::of(&faces.iter().map(|f| (f.at, f.end())).collect::<Vec<(P2, P2)>>());
    let inside = inside(faces, &squares, how);
    let rung = rungs(faces, &squares, &inside, how);
    let mut pairs: Vec<Pair> = Vec::new();
    // The two faces of a wall are no farther apart than a wall is thick, so no face farther off than that from this
    // one is weighed against it at all.
    let reach = how.thick + how.slack(how.thick);
    for (i, a) in faces.iter().enumerate() {
        if inside[i] || rung[i] {
            continue;
        }
        for j in squares.near(a.at, a.end(), reach) {
            let Some(b) = faces.get(j) else { continue };
            if j <= i || inside[j] || rung[j] {
                continue;
            }
            let Some((d, s0, s1)) = across(a, b, how) else { continue };
            pairs.push((i, j, d, s0, s1));
        }
    }
    let farther = farther_pairs(faces, &pairs, how);
    let mut walls: Vec<Found> = Vec::new();
    for (k, (i, j, d, s0, s1)) in pairs.into_iter().enumerate() {
        // A face's wall is the nearest face across it. A farther one is the other side of a room — and the same wall,
        // drawn a little out of true, must not be told from itself, which is what the slack is for.
        if farther[k] {
            continue;
        }
        let t = d.abs();
        let (a, half) = (&faces[i], d / 2.0);
        let mid = |s: f64| a.at + a.dir * s + a.dir.perp() * half;
        walls.push(Found { start: mid(s0), end: mid(s1), thickness: t, layers: [name_of(names, a.layer), name_of(names, faces[j].layer)] });
    }
    // The jambs of a door are shorter than a face, so a partition that is a door from end to end, or the end of a wall
    // past a corner to its door, is drawn with nothing long enough to pair: it comes in as the jambs, which join the
    // wall they carry on or take the door between them in, or stay too short to be anything and go.
    walls.extend(jambs(marks, mark_layers, names, how));
    join(&mut walls, how);
    let marks = Marks::of(marks);
    let mut masses: Vec<Pillar> = Vec::new();
    let mut holes = match how.openings {
        true => open_up(&mut walls, &marks, how, &mut masses),
        false => Vec::new(),
    };
    // A piece shorter than it is thick is no wall, and gone before the ends are looked at, or an end resting against it
    // takes it for the wall it meets: a wall that thickens where a flue stands in the corner left its end on the flue.
    walls.retain(|w| w.length() >= how.shortest && w.length() > w.thickness);
    if how.openings {
        holes.extend(open_ends(&mut walls, &marks, how, &mut masses));
        holes.extend(glazed_openings(&walls, &marks, how));
    }
    meet(&mut walls, how);
    jogs(&mut walls, marks.all, how);
    let alone = tidy(&mut walls, how);
    let steps = close(&mut walls, how);
    let holes = placed(&walls, &holes, how);
    (walls, holes, alone, steps, masses)
}

/// What [`pair_up`] reads: the walls, their openings, how many stood alone, the steps rooms need closing, and the masses
/// the walls' faces turn round.
type Reached = (Vec<Found>, Vec<Hole>, usize, Vec<(P2, P2)>, Vec<Pillar>);

/// The corners [`meet`] leaves open, closed. Two walls whose ends lie within half of their two thicknesses of each other
/// and whose axes do not meet: where they turn a corner, both ends are taken to where the axes cross — a wall 300 thick
/// and one 400 thick meeting at a corner drawn to their outer faces have axes 50 apart there — and where one carries on
/// from the other along the same face in another thickness, the step between the two axes is given back, for a room
/// separation line to close. Rooms are bounded by the axes, so a corner open by 50 mm lets one room into the next.
fn close(walls: &mut [Found], how: &How) -> Vec<(P2, P2)> {
    let square = how.skew.to_radians().sin();
    let reach_of = |a: &Found, b: &Found| (a.thickness + b.thickness) / 2.0;
    let squares = Squares::of(&axes(walls));
    let mut steps: Vec<(P2, P2)> = Vec::new();
    // The corners first, then the steps: a step whose end a corner just closed onto a third wall needs no line.
    for steps_now in [false, true] {
        for i in 0..walls.len() {
            for j in squares.near(walls[i].start, walls[i].end, how.thick + how.slack(how.thick)) {
                if j <= i {
                    continue;
                }
                for (far_i, far_j) in [(false, false), (false, true), (true, false), (true, true)] {
                    let (Some(a), Some(b)) = (walls.get(i), walls.get(j)) else { continue };
                    let (e, q) = (if far_i { a.end } else { a.start }, if far_j { b.end } else { b.start });
                    let reach = reach_of(a, b);
                    let apart = e.dist(q);
                    // Ends that meet already, or an end that stands on the other's axis, are a corner or a T.
                    if apart <= JOINED || apart > reach || away(b, e) <= JOINED || away(a, q) <= JOINED {
                        continue;
                    }
                    let turns = a.dir().cross(b.dir()).abs() > square;
                    if turns == steps_now {
                        continue;
                    }
                    if turns {
                        let Some(x) = crate::geom::line_intersection(a.start, a.end, b.start, b.end) else { continue };
                        if x.dist(e) > reach || x.dist(q) > reach {
                            continue;
                        }
                        for (k, far) in [(i, far_i), (j, far_j)] {
                            if let Some(w) = walls.get_mut(k) {
                                match far {
                                    true => w.end = x,
                                    false => w.start = x,
                                }
                            }
                        }
                        continue;
                    }
                    // Parallel: a step only where the one carries on from the other, end to end, and the two lie across
                    // one another's thickness. Two walls side by side are no step, whatever their ends do.
                    let (along, off) = on(a, q);
                    let (along_far, _) = on(a, if far_j { b.start } else { b.end });
                    let at_end = if far_i { a.length() } else { 0.0 };
                    let carries_on = match far_i {
                        true => along_far > a.length(),
                        false => along_far < 0.0,
                    };
                    let held = |p: P2| walls.iter().enumerate().any(|(k, w)| k != i && k != j && away(w, p) <= JOINED);
                    if (along - at_end).abs() <= how.slack(reach)
                        && carries_on
                        && off.abs() > JOINED
                        && off.abs() <= reach
                        && !held(e)
                        && !held(q)
                    {
                        steps.push((e, q));
                    }
                }
            }
        }
    }
    steps
}

/// How close two ends are taken to meet already, in millimetres.
const JOINED: f64 = 1.0;

/// A wall that steps aside by a thickness or two and carries on, carried round the step. Its two faces turn across to
/// where the wall carries on, a pair of short lines too short to be faces, so the wall comes in as two walls side by
/// side, the one ending where the other begins a little aside, and the room beside it runs out through the gap: on the
/// permesso di costruire this was written against, a partition 100 thick stepping 200 aside left a garage of 25 m²
/// open into the stair and the cavity round the cellar, at 49. Where the drawing draws the step, a line across from
/// the one wall's face to the other's, both are taken to the middle of the step and a wall as thick as they are is
/// built across it.
fn jogs(walls: &mut Vec<Found>, marks: &[(P2, P2)], how: &How) {
    let square = how.skew.to_radians().sin();
    let mut made: Vec<Found> = Vec::new();
    let mut moved = vec![[false; 2]; walls.len()];
    let end_of = |w: &Found, far: bool| if far { w.end } else { w.start };
    for i in 0..walls.len() {
        for j in 0..walls.len() {
            for (far_a, far_b) in [(true, false), (true, true), (false, false), (false, true)] {
                let (Some(a), Some(b)) = (walls.get(i), walls.get(j)) else { continue };
                let t = a.thickness;
                if i == j || (t - b.thickness).abs() > how.slack(t) || a.dir().cross(b.dir()).abs() > square {
                    continue;
                }
                if moved[i][usize::from(far_a)] || moved[j][usize::from(far_b)] {
                    continue;
                }
                // This end of the one, the way out of it, and that end of the other, with its far end.
                let (e, q, b_far) = (end_of(a, far_a), end_of(b, far_b), end_of(b, !far_b));
                let out = if far_a { a.dir() } else { a.dir() * -1.0 };
                let (along, aside) = (out.dot(q - e), out.perp().dot(q - e));
                // The other begins no farther on than twice the wall's thickness and carries on beyond it, aside of it by
                // more than a line's slack and by no more than the thickest wall.
                let slack = how.slack(t);
                if !(0.0..=t * 2.0).contains(&along)
                    || out.dot(b_far - e) <= along + slack
                    || aside.abs() <= slack
                    || aside.abs() > how.thick
                {
                    continue;
                }
                let held = |p: P2| walls.iter().enumerate().any(|(k, w)| k != i && k != j && away(w, p) <= (w.thickness + t) / 2.0);
                if held(e) || held(q) {
                    continue;
                }
                // The step drawn: a line across, from the face of the one to the face of the other on the same side.
                let side = aside.signum();
                let drawn = marks.iter().any(|(p, r)| {
                    let v = *r - *p;
                    if v.length() <= 0.0 || out.dot(v.unit()).abs() > square {
                        return false;
                    }
                    let s = out.dot((*p + *r) * 0.5 - e);
                    let (o0, o1) = (out.perp().dot(*p - e) * side, out.perp().dot(*r - e) * side);
                    let (lo, hi) = (o0.min(o1), o0.max(o1));
                    s >= -slack && s <= along + slack && lo <= t / 2.0 + slack && hi >= aside.abs() - t / 2.0 - slack
                });
                if !drawn {
                    continue;
                }
                let (e2, q2) = (e + out * (along / 2.0), q - out * (along / 2.0));
                made.push(Found { start: e2, end: q2, thickness: t, layers: a.layers.clone() });
                for (k, far, to) in [(i, far_a, e2), (j, far_b, q2)] {
                    if let Some(w) = walls.get_mut(k) {
                        match far {
                            true => w.end = to,
                            false => w.start = to,
                        }
                    }
                    if let Some(ends) = moved.get_mut(k) {
                        ends[usize::from(far)] = true;
                    }
                }
            }
        }
    }
    walls.extend(made);
}

/// Two faces paired across a wall: the one, the other, how far across, and the stretch of the one they run alongside.
type Pair = (usize, usize, f64, f64, f64);

/// Which pairs of faces are the far side of a room and no wall: those with a nearer pair across the same face over the
/// same stretch of it, by more than the slack that keeps one wall drawn out of true from being told from itself. Only
/// where the two overlap, because one long face is often the face of two walls of different thickness in turn — a
/// wall 300 thick for most of its length and 130 at one end, both on the one lower face — and the nearer pair at the
/// one end says nothing of the other.
fn farther_pairs(faces: &[Face], pairs: &[Pair], how: &How) -> Vec<bool> {
    // For each face, the stretch of it each of its pairs covers, and how far across that pair is.
    let mut on_face: Vec<Vec<(usize, f64, f64, f64)>> = vec![Vec::new(); faces.len()];
    for (k, &(i, j, d, s0, s1)) in pairs.iter().enumerate() {
        let (a, Some(b)) = (&faces[i], faces.get(j)) else { continue };
        let t = |s: f64| b.dir.dot(a.at + a.dir * s - b.at);
        let (u0, u1) = (t(s0), t(s1));
        if let Some(row) = on_face.get_mut(i) {
            row.push((k, s0, s1, d.abs()));
        }
        if let Some(row) = on_face.get_mut(j) {
            row.push((k, u0.min(u1), u0.max(u1), d.abs()));
        }
    }
    let mut farther = vec![false; pairs.len()];
    for row in &on_face {
        for &(k, lo, hi, t) in row {
            let covered = row.iter().any(|&(q, qlo, qhi, qt)| {
                let overlap = hi.min(qhi) - lo.max(qlo);
                q != k && qt + how.slack(t) < t && (overlap >= how.shortest || overlap >= (hi - lo) * 0.5)
            });
            if covered && let Some(f) = farther.get_mut(k) {
                *f = true;
            }
        }
    }
    farther
}

/// The shortest jamb read: a door frame's stub against the wall beyond it is a few centimetres long.
const JAMB: f64 = 50.0;

/// The jambs of the doors a drawing draws: two lines a wall's thickness apart, too short to be faces, with the end of
/// the jamb drawn across between them on the door's side — which is what tells a jamb from any two short lines that
/// happen to lie alongside one another. One of the two may be part of a longer line: the face of the wall the jamb
/// carries on, past a corner. Each comes in as a short wall, which [`join`] and [`open_up`] take into the wall it
/// carries on or join to the jamb across the door, and which is dropped if neither does.
fn jambs(marks: &[(P2, P2)], mark_layers: &[usize], names: &[String], how: &How) -> Vec<Found> {
    let squares = Squares::of(marks);
    let square = how.skew.to_radians().sin();
    let mut out: Vec<Found> = Vec::new();
    for (i, &(a, b)) in marks.iter().enumerate() {
        let len = a.dist(b);
        if !(JAMB..how.shortest).contains(&len) {
            continue;
        }
        let dir = (b - a).unit();
        let (along, off) = (|p: P2| dir.dot(p - a), |p: P2| dir.perp().dot(p - a));
        // The nearest line alongside the whole of it, a wall's thickness across.
        let mut best: Option<(f64, usize)> = None;
        for j in squares.near(a, b, how.thick + how.slack(how.thick)) {
            let Some(&(p, q)) = marks.get(j) else { continue };
            if j == i || (q - p).length() <= 0.0 || dir.cross((q - p).unit()).abs() > square {
                continue;
            }
            let (o0, o1) = (off(p), off(q));
            if (o0 - o1).abs() > how.slack(o0.abs().min(o1.abs())) {
                continue;
            }
            let d = (o0 + o1) / 2.0;
            let (t0, t1) = (along(p).min(along(q)), along(p).max(along(q)));
            if !(how.thin..=how.thick).contains(&d.abs()) || t0 > how.slack(d) || t1 < len - how.slack(d) {
                continue;
            }
            if best.is_none_or(|(near, _)| d.abs() < near.abs()) {
                best = Some((d, j));
            }
        }
        let Some((d, j)) = best else { continue };
        // The jamb's end drawn across, from the one line to the other, at one end of it.
        let closed = |end: P2| {
            let other = end + dir.perp() * d;
            let near = squares.near(end, other, how.slack(d));
            near.iter().filter_map(|k| marks.get(*k)).any(|&(p, q)| {
                let slack = how.slack(d);
                (p.dist(end) <= slack && q.dist(other) <= slack) || (q.dist(end) <= slack && p.dist(other) <= slack)
            })
        };
        // Closed on the door's side and standing on a wall at the other: at both corners of the end that is not closed
        // the drawing goes on — a face of the wall the jamb stands on running across it, or the face of the wall the
        // jamb carries on running on past it. A pier drawn as a box is closed at both ends, and a door's own marks (its
        // leaf, the cross at its middle) stand on nothing.
        let goes_on = |end: P2, out: P2| {
            let slack = how.slack(d);
            let corners = [end, end + dir.perp() * d];
            corners.iter().all(|&c| {
                squares.near(c, c, slack).iter().filter_map(|k| marks.get(*k)).any(|&(p, q)| {
                    let v = q - p;
                    if v.length() <= 0.0 || crate::geom::dist_to_segment(c, p, q) > slack {
                        return false;
                    }
                    let across = dir.cross(v.unit()).abs() >= 1.0 - square;
                    let past = dir.cross(v.unit()).abs() <= square && (out.dot(p - c) > slack || out.dot(q - c) > slack);
                    across || past
                })
            })
        };
        let stands = match (closed(a), closed(b)) {
            (true, false) => goes_on(b, dir),
            (false, true) => goes_on(a, dir * -1.0),
            _ => false,
        };
        if !stands {
            continue;
        }
        let half = dir.perp() * (d / 2.0);
        let layer = |k: usize| name_of(names, mark_layers.get(k).copied().unwrap_or(usize::MAX));
        out.push(Found { start: a + half, end: b + half, thickness: d.abs(), layers: [layer(i), layer(j)] });
    }
    out
}

/// What a survey draws that pairs as a wall does and is no wall of the building, taken out of the walls found: a
/// block shorter than it is thick, a wall drawn over a longer one, and a line that meets no wall at all. Gives back
/// how many stood alone, which is what the user is told, because that one is theirs to ask back for.
fn tidy(walls: &mut Vec<Found>, how: &How) -> usize {
    // Nothing is a wall across itself: a pier drawn as a box, a plinth, the two jambs of an opening read as a pair
    // of faces. The thickness is what the pair measured, so it is the length that has to answer for itself.
    walls.retain(|w| w.length() > w.thickness);
    // Neither of the two things asked here reaches farther than a wall is thick: one wall stands in another only
    // where their axes are within a thickness of each other, and one holds on to another only where an end of
    // either is within half of the two thicknesses of it. So each wall is weighed against the walls near it.
    let reach = how.thick + how.slack(how.thick);
    // Two walls cannot be in the same place. The longer is the wall; the shorter is what the drawing draws in it.
    let squares = Squares::of(&axes(walls));
    let mut over = vec![false; walls.len()];
    for i in 0..walls.len() {
        for j in squares.near(walls[i].start, walls[i].end, reach) {
            if j <= i || over[i] || over[j] || !same_place(&walls[i], &walls[j], how) {
                continue;
            }
            over[if walls[i].length() <= walls[j].length() { i } else { j }] = true;
        }
    }
    *walls = kept(walls, &over.iter().map(|over| !over).collect::<Vec<bool>>());
    // A wall of a building meets another wall. A line that meets none of them is the land around the building —
    // unless nothing in the drawing meets anything, when the drawing is of a wall or two and not of a building.
    let squares = Squares::of(&axes(walls));
    let met: Vec<bool> = (0..walls.len())
        .map(|i| {
            let near = squares.near(walls[i].start, walls[i].end, reach);
            near.iter().any(|j| *j != i && walls.get(*j).is_some_and(|w| joined(&walls[i], w)))
        })
        .collect();
    let alone = met.iter().filter(|met| !**met).count();
    if met.iter().any(|met| *met) && !how.alone {
        *walls = kept(walls, &met);
    }
    alone
}

/// The axes of these walls as lines, to lay them out in [`Squares`] with.
fn axes(walls: &[Found]) -> Vec<(P2, P2)> {
    walls.iter().map(|w| (w.start, w.end)).collect()
}

/// The walls their place in `keep` says to keep.
fn kept(walls: &[Found], keep: &[bool]) -> Vec<Found> {
    walls.iter().zip(keep).filter(|(_, keep)| **keep).map(|(wall, _)| wall.clone()).collect()
}

/// Whether these two walls meet: an end of either within half of the two thicknesses of the other's own stretch,
/// which is where [`meet`] has already taken the axes that cross. A corner, a T, or one running into another.
fn joined(a: &Found, b: &Found) -> bool {
    // Within half of each of their thicknesses of one another, as the true distance and not a box about the wall,
    // or two lines that pass a corner wide of each other hold one another up.
    let reach = (a.thickness + b.thickness) / 2.0;
    [a.start, a.end].iter().any(|p| away(b, *p) <= reach) || [b.start, b.end].iter().any(|p| away(a, *p) <= reach)
}

/// How far `p` lies from a wall: its distance to the stretch of the wall's axis, not to the line through it.
fn away(w: &Found, p: P2) -> f64 {
    let (along, off) = on(w, p);
    off.hypot((-along).max(along - w.length()).max(0.0))
}

/// Whether one of these walls is drawn in the place of the other: alongside it over most of the shorter of them, with
/// the one axis inside the other's thickness, so that the two would stand in one another.
fn same_place(a: &Found, b: &Found, how: &How) -> bool {
    if a.dir().cross(b.dir()).abs() > how.skew.to_radians().sin() {
        return false;
    }
    let ((s0, o0), (s1, o1)) = (on(a, b.start), on(a, b.end));
    let (lo, hi) = (s0.min(s1).max(0.0), s0.max(s1).min(a.length()));
    if hi - lo < a.length().min(b.length()) * 0.8 {
        return false;
    }
    let apart = ((o0 + o1) / 2.0).abs();
    [a, b].iter().any(|w| apart <= w.thickness / 2.0 + how.slack(w.thickness))
}

/// How far along a wall's axis a point lies, and how far off it.
fn on(wall: &Found, p: P2) -> (f64, f64) {
    let d = wall.dir();
    (d.dot(p - wall.start), d.perp().dot(p - wall.start))
}

/// A line of the drawing as the wall sees it: how far it lies off the axis at each end, and the stretch of the axis
/// it runs along. None where it is not drawn alongside the wall at all.
fn axiswise(wall: &Found, p: P2, q: P2, how: &How) -> Option<(f64, f64, f64, f64)> {
    if wall.dir().cross((q - p).unit()).abs() > how.skew.to_radians().sin() {
        return None;
    }
    let ((t0, o0), (t1, o1)) = (on(wall, p), on(wall, q));
    Some((o0, o1, t0.min(t1), t0.max(t1)))
}

/// Whether the drawing draws glass in the stretch `a..b` of `wall`: a line alongside the wall, inside its thickness
/// and not on a face of it, over most of that stretch. A window is drawn with its glass and a doorway is drawn empty,
/// which is the whole of what tells the two apart in a plan.
///
/// A line drawn the length of the wall at that distance off its axis is the wall's own and not glass: the line
/// between a wall's two leaves lies inside its thickness from end to end, broken only at the openings, so without
/// this every pier between two windows is read as a window itself.
fn glazed(wall: &Found, marks: &[(P2, P2)], a: f64, b: f64, how: &How) -> bool {
    let room = wall.thickness / 2.0 - how.slack(wall.thickness);
    marks.iter().any(|(p, q)| {
        let Some((o0, o1, lo, hi)) = axiswise(wall, *p, *q, how) else { return false };
        if o0.abs() > room || o1.abs() > room || hi.min(b) - lo.max(a) < (b - a) * 0.8 {
            return false;
        }
        runs_along(wall, marks, (o0 + o1) / 2.0, how) <= wall.length() / 2.0
    })
}

/// How much of the wall the drawing draws a line along, `off` from its axis: every stretch at that distance, counted
/// once however many times it is drawn.
fn runs_along(wall: &Found, marks: &[(P2, P2)], off: f64, how: &How) -> f64 {
    let mut spans: Vec<(f64, f64)> = marks
        .iter()
        .filter_map(|(r, s)| {
            let (f0, f1, from, to) = axiswise(wall, *r, *s, how)?;
            let at = (f0 + f1) / 2.0;
            ((at - off).abs() <= how.slack(wall.thickness)).then(|| (from.max(0.0), to.min(wall.length())))
        })
        .filter(|(from, to)| to > from)
        .collect();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (mut run, mut far) = (0.0, f64::NEG_INFINITY);
    for (from, to) in spans {
        run += (to - from.max(far)).max(0.0);
        far = far.max(to);
    }
    run
}

/// Whether the drawing carries one of the wall's faces across the stretch `from..to` of its axis, which may lie
/// beyond the wall's own ends: the face of a wall is drawn past the door at the end of it, though the piece of wall
/// left there is too short to be read as a face of its own.
fn face_across(wall: &Found, marks: &[(P2, P2)], from: f64, to: f64, how: &How) -> bool {
    faces_across(wall, marks, from, to, how) > 0
}

/// How many of the wall's two faces the drawing carries across the stretch `from..to` of its axis.
fn faces_across(wall: &Found, marks: &[(P2, P2)], from: f64, to: f64, how: &How) -> usize {
    let half = wall.thickness / 2.0;
    let slack = how.slack(wall.thickness);
    [half, -half]
        .iter()
        .filter(|face| {
            let mut spans: Vec<(f64, f64)> = marks
                .iter()
                .filter_map(|(p, q)| {
                    let (o0, o1, lo, hi) = axiswise(wall, *p, *q, how)?;
                    (((o0 + o1) / 2.0 - **face).abs() <= slack).then(|| (lo.max(from), hi.min(to)))
                })
                .filter(|(lo, hi)| hi > lo)
                .collect();
            spans.sort_by(|a, b| a.0.total_cmp(&b.0));
            let (mut drawn, mut far) = (0.0, f64::NEG_INFINITY);
            for (lo, hi) in spans {
                drawn += (hi - lo.max(far)).max(0.0);
                far = far.max(hi);
            }
            drawn >= (to - from) * 0.8
        })
        .count()
}

/// Whether the opening in the stretch `a..b` of `wall` is a window. A plan is cut a metre or so over the floor, so
/// under a window the wall goes on below the cut and the plan draws its sill across the opening on both sides of the
/// wall; through a door nothing stands, and the face on the side the floor runs in from is not drawn across. So an
/// opening with the one face of the wall carried across it and the other left open is a door, whatever is drawn in
/// it — the line there is its threshold or its frame, not glass. Otherwise glass drawn in it makes it a window.
fn window(wall: &Found, marks: &[(P2, P2)], a: f64, b: f64, how: &How) -> bool {
    faces_across(wall, marks, a, b, how) != 1 && glazed(wall, marks, a, b, how)
}

/// Whether the drawing marks the middle of the stretch `a..b` of `wall` as an opening's: a line drawn across the wall
/// there, through both its faces and longer than the wall is thick, as a survey draws an opening's axis to measure it
/// from. A jamb is as long as the wall is thick and runs from face to face; the axis runs out past them.
fn axis_marked(wall: &Found, marks: &[(P2, P2)], a: f64, b: f64, how: &How) -> bool {
    let (t, square) = (wall.thickness, how.skew.to_radians().sin());
    let (mid, slack) = ((a + b) / 2.0, how.slack(t).max(t * 0.25));
    marks.iter().any(|(p, q)| {
        let v = *q - *p;
        if v.length() < t * 1.3 || v.unit().cross(wall.dir().perp()).abs() > square {
            return false;
        }
        let ((t0, o0), (t1, o1)) = (on(wall, *p), on(wall, *q));
        let (lo, hi) = (o0.min(o1), o0.max(o1));
        ((t0 + t1) / 2.0 - mid).abs() <= slack && lo <= -t / 2.0 + slack && hi >= t / 2.0 - slack
    })
}

/// How many squares a side a drawing is laid out in, and the most squares a line may lie in before it is one every
/// other line sees. Measures of nothing in a building: what they buy is the time, and any number of that order buys
/// it.
const SQUARES: f64 = 128.0;
const SPREAD: i64 = 64;

/// A drawing laid out in squares, so that a line of it is weighed against the lines drawn near it and not against
/// every line of the plan. Everything read here is read within a reach — a wall is two faces no farther apart than
/// [`How::thick`], an opening is read from the lines within the widest of them of a wall's axis — and on a plan of a
/// thousand rooms everything past that reach is the whole of the work: the lines of the other rooms.
///
/// A line whose own corner of the drawing is a great part of it — the boundary of the plot, a grid line drawn right
/// across the plan, a long diagonal — is put in no square and seen by every other line. A drawing holds few of
/// those, and keeping them whole costs less than cutting each into the hundred squares it crosses.
struct Squares {
    /// The corner the squares are counted from, and how wide one is.
    corner: P2,
    cell: f64,
    /// Which lines lie in each square, by the square's place in the grid.
    held: std::collections::HashMap<(i32, i32), Vec<usize>>,
    /// The lines in too much of the drawing to be put in squares at all.
    everywhere: Vec<usize>,
}

impl Squares {
    fn of(lines: &[(P2, P2)]) -> Squares {
        let (mut lo, mut hi) = (P2(f64::INFINITY, f64::INFINITY), P2(f64::NEG_INFINITY, f64::NEG_INFINITY));
        for p in lines.iter().flat_map(|(p, q)| [p, q]) {
            lo = P2(lo.0.min(p.0), lo.1.min(p.1));
            hi = P2(hi.0.max(p.0), hi.1.max(p.1));
        }
        let span = (hi.0 - lo.0).max(hi.1 - lo.1);
        let cell = match span.is_finite() && span > 0.0 {
            true => span / SQUARES,
            false => 1.0,
        };
        let corner = match lo.0.is_finite() && lo.1.is_finite() {
            true => lo,
            false => P2(0.0, 0.0),
        };
        let mut grid = Squares { corner, cell, held: std::collections::HashMap::new(), everywhere: Vec::new() };
        for (i, (p, q)) in lines.iter().enumerate() {
            grid.add(i, *p, *q);
        }
        grid
    }

    /// Put the line `i` in the squares it lies in. One put in again, where the wall it is the axis of has grown
    /// since, lies in the squares of both: a line offered where it need not be, and never one withheld.
    fn add(&mut self, i: usize, p: P2, q: P2) {
        let x = self.over(p.0.min(q.0), p.0.max(q.0), self.corner.0);
        let y = self.over(p.1.min(q.1), p.1.max(q.1), self.corner.1);
        if (x.1 - x.0 + 1) as i64 * (y.1 - y.0 + 1) as i64 > SPREAD {
            self.everywhere.push(i);
            return;
        }
        for cx in x.0..=x.1 {
            for cy in y.0..=y.1 {
                self.held.entry((cx, cy)).or_default().push(i);
            }
        }
    }

    /// The squares a stretch `from..to` of the drawing reaches along one way of it, the first and the last, counted
    /// from `corner`. Nothing outside the drawing is asked for: the squares are cut from the drawing's own size, so
    /// on a drawing a few centimetres across one of them is a fraction of a millimetre, and asking for the three
    /// metres around a wall square by square would be asking hundreds of millions of times for the lines of a
    /// drawing that holds four. A coordinate too far out to count lands in the outermost square either way, which
    /// leaves a line in more squares than its own and never in fewer.
    fn over(&self, from: f64, to: f64, corner: f64) -> (i32, i32) {
        let edge = SQUARES as i32;
        let at = |x: f64| (((x - corner) / self.cell).floor() as i32).clamp(0, edge);
        let (lo, hi) = (at(from), at(to));
        (lo.min(hi), lo.max(hi))
    }

    /// Which lines of the drawing come within `reach` of the line from `a` to `b`, by their place in it: those whose
    /// square it reaches, together with those in no square at all. In the order the drawing has them, so that a
    /// reading does not depend on where in a drawing a line stands.
    fn near(&self, a: P2, b: P2, reach: f64) -> Vec<usize> {
        let x = self.over(a.0.min(b.0) - reach, a.0.max(b.0) + reach, self.corner.0);
        let y = self.over(a.1.min(b.1) - reach, a.1.max(b.1) + reach, self.corner.1);
        let mut found = self.everywhere.clone();
        for cx in x.0..=x.1 {
            for cy in y.0..=y.1 {
                if let Some(in_it) = self.held.get(&(cx, cy)) {
                    found.extend(in_it);
                }
            }
        }
        found.sort_unstable();
        found.dedup();
        found
    }
}

/// The lines of a drawing, with the squares they lie in, for the openings: nothing farther from a wall than the
/// widest opening looked for in one has anything to say about the openings in it.
struct Marks<'a> {
    all: &'a [(P2, P2)],
    squares: Squares,
}

impl<'a> Marks<'a> {
    fn of(all: &'a [(P2, P2)]) -> Marks<'a> {
        Marks { all, squares: Squares::of(all) }
    }

    /// The lines a wall's openings can be read from: those drawn within the widest of them of its axis, along it and
    /// beyond its ends.
    fn near(&self, wall: &Found) -> Vec<(P2, P2)> {
        let near = self.squares.near(wall.start, wall.end, WIDEST + wall.thickness);
        near.iter().filter_map(|i| self.all.get(*i).copied()).collect()
    }
}

/// Pieces of one wall with a doorway between them, made one wall with an opening in it. What it found: the middle of
/// each opening, how wide, and whether it is a window.
fn open_up(walls: &mut Vec<Found>, marks: &Marks, how: &How, masses: &mut Vec<Pillar>) -> Vec<(P2, f64, bool)> {
    let mut holes: Vec<(P2, f64, bool)> = Vec::new();
    let mut taken = vec![false; walls.len()];
    // The piece beyond a wall's end is no farther off than the widest opening, so each wall is weighed against the
    // walls near it and not against every wall found. A wall that has taken a piece in is longer than the squares
    // have it, so it is put in them again.
    let mut squares = Squares::of(&axes(walls));
    for i in 0..walls.len() {
        if taken[i] {
            continue;
        }
        // The drawing of a long wall is broken at every door in it, so a wall that has taken in the piece beyond its
        // end reaches on from that piece's end, and is asked again until there is nothing beyond it. Taking a piece
        // in makes no opening for any wall but this one, which is why one pass over them is enough.
        while let Some((j, lo, hi)) = beyond(walls, &taken, i, how, &squares) {
            let a = &walls[i];
            let (gap, dir) = (lo - a.length(), a.dir());
            let (mid, end) = (a.start + dir * (a.length() + gap / 2.0), a.start + dir * hi);
            // Where the faces turn away round a mass and nothing is drawn across, the wall runs on through it, and
            // there is no opening.
            let lines = marks.near(a);
            match solids::solid(a, (a.length(), lo), (a.length(), lo), &lines, how) {
                Some(found) => masses.extend(found),
                None => holes.push((mid, gap, window(a, &lines, a.length(), lo, how))),
            }
            walls[i].end = end;
            squares.add(i, walls[i].start, walls[i].end);
            taken[j] = true;
        }
    }
    *walls = kept(walls, &taken.iter().map(|taken| !taken).collect::<Vec<bool>>());
    holes
}

/// The next piece of the wall `i`, lying beyond the end of it: a wall alongside its axis and as thick as it, with a
/// gap between the two that a person could walk through and nothing else of the same wall standing in that gap.
/// Where along `i`'s axis that piece begins and ends.
fn beyond(walls: &[Found], taken: &[bool], i: usize, how: &How, squares: &Squares) -> Option<(usize, f64, f64)> {
    let (a, square) = (walls.get(i)?, how.skew.to_radians().sin());
    let slack = how.slack(a.thickness);
    // Where a wall lies along `a`'s axis, if it lies along it at all.
    let along = |w: &Found| {
        let ((t0, o0), (t1, o1)) = (on(a, w.start), on(a, w.end));
        (o0.abs() <= slack && o1.abs() <= slack).then(|| (t0.min(t1), t0.max(t1)))
    };
    // The piece and anything standing between the two lie beyond this end of the wall, within the widest opening of
    // it, so it is the end that the squares are asked about and not the whole length of the wall.
    let near = squares.near(a.end, a.end, WIDEST + how.thick);
    for j in near.iter().copied() {
        let Some(b) = walls.get(j) else { continue };
        if j == i || taken[j] || (a.thickness - b.thickness).abs() > slack || a.dir().cross(b.dir()).abs() > square {
            continue;
        }
        let Some((lo, hi)) = along(b) else { continue };
        if !(NARROWEST..=WIDEST).contains(&(lo - a.length())) {
            continue;
        }
        let between = near.iter().copied().any(|k| {
            let Some(w) = walls.get(k) else { return false };
            k != i && k != j && !taken[k] && matches!(along(w), Some((u0, u1)) if u1 > a.length() && u0 < lo)
        });
        if !between {
            return Some((j, lo, hi));
        }
    }
    None
}

/// A doorway at the end of a wall, where the drawing leaves the wall stopping short of the wall it runs into. The
/// piece of wall between a door and the corner is a few centimetres long, which is shorter than anything drawn as a
/// wall's face, so the drawing shows the wall ending at the door; and a building is a wall with a door in it, not a
/// wall that stops in mid-air. So an end that holds on to nothing and stands within an opening's width of the wall
/// it was going to meet is taken to it, and what is left between where it stopped and the face of that wall is the
/// opening. The gap between two pieces of one wall is [`open_up`]'s; this is the gap at a corner. What it found: the
/// middle of each opening, how wide, and whether it is a window.
fn open_ends(walls: &mut [Found], marks: &Marks, how: &How, masses: &mut Vec<Pillar>) -> Vec<(P2, f64, bool)> {
    let was: Vec<Found> = walls.to_vec();
    let square = how.skew.to_radians().sin();
    let mut holes = Vec::new();
    for (i, wall) in walls.iter_mut().enumerate() {
        for far in [false, true] {
            let mine = &was[i];
            let (p, out) = match far {
                true => (mine.end, mine.dir()),
                false => (mine.start, mine.dir() * -1.0),
            };
            // An end that holds on to a wall is a corner already, and no doorway.
            if was.iter().enumerate().any(|(j, other)| j != i && away(other, p) <= (mine.thickness + other.thickness) / 2.0) {
                continue;
            }
            // The nearest wall it was going to meet, a doorway's width away and within that wall's own stretch.
            let mut best: Option<(f64, P2, f64)> = None;
            for (j, other) in was.iter().enumerate() {
                if j == i || mine.dir().cross(other.dir()).abs() <= square {
                    continue;
                }
                let Some(at) = crate::geom::line_intersection(mine.start, mine.end, other.start, other.end) else {
                    continue;
                };
                let gap = out.dot(at - p);
                // Within the other's own stretch, grown by half of each wall, because its axis stops short of its
                // own corners exactly as this one does.
                let reach = (mine.thickness + other.thickness) / 2.0;
                let s = other.dir().dot(at - other.start);
                if !(NARROWEST..=DOORWAY).contains(&gap) || s < -reach || s > other.length() + reach {
                    continue;
                }
                if best.is_none_or(|(near, _, _)| gap < near) {
                    best = Some((gap, at, other.thickness));
                }
            }
            let Some((gap, at, thick)) = best else { continue };
            let width = gap - thick / 2.0;
            if width < how.thin {
                continue;
            }
            let t = on(mine, p).0;
            let (from, to) = match far {
                true => (t, t + width),
                false => (t - width, t),
            };
            // What says the wall carries on is the drawing: a face of it drawn across the gap, where the wall
            // between the two faces was too short to be read. Without that the wall stops where it was drawn, and
            // nothing is built across a room that nothing was drawn across.
            let lines = marks.near(mine);
            if !face_across(mine, &lines, from, to, how) {
                continue;
            }
            // The faces turning away at this end, round a mass, with nothing drawn across: the wall runs on to the
            // wall it meets, with no opening. The far end is where it meets that wall, whose own face turns away there.
            let ends = match far {
                true => (t, t + width / 2.0),
                false => (t - width / 2.0, t),
            };
            match solids::solid(mine, (from, to), ends, &lines, how) {
                Some(found) => masses.extend(found),
                None => holes.push((p + out * (width / 2.0), width, window(mine, &lines, from, to, how))),
            }
            match far {
                true => wall.end = at,
                false => wall.start = at,
            }
        }
    }
    holes
}

/// The openings a drawing marks without breaking the wall: two lines drawn across it at the jambs, with the glass
/// between them, or with the opening's axis drawn across the wall halfway between them, which is how a survey draws a
/// door whose threshold carries both faces across. A pair with neither is not taken, because the space between two
/// windows is a pair too.
fn glazed_openings(walls: &[Found], marks: &Marks, how: &How) -> Vec<(P2, f64, bool)> {
    let mut holes = Vec::new();
    let square = how.skew.to_radians().sin();
    for wall in walls {
        let (t, len) = (wall.thickness, wall.length());
        let lines = marks.near(wall);
        let mut cuts: Vec<f64> = lines
            .iter()
            .filter_map(|(p, q)| {
                let v = *q - *p;
                // A jamb is drawn across the wall, from the one face to the other, so it is as long as the wall is
                // thick. A mark half as long again is the survey's own: which way the door opens, where the sill is.
                if !(t * 0.8..=t * 1.3).contains(&v.length()) || v.unit().cross(wall.dir().perp()).abs() > square {
                    return None;
                }
                let (along, off) = on(wall, *p + v * 0.5);
                (off.abs() <= t / 2.0 && (0.0..=len).contains(&along)).then_some(along)
            })
            .collect();
        cuts.sort_by(f64::total_cmp);
        for (a, b) in cuts.iter().zip(cuts.iter().skip(1)) {
            let width = b - a;
            if !(NARROWEST..=WIDEST).contains(&width) {
                continue;
            }
            // Glass between the two makes a window. With nothing between them, the pair is an opening only where the
            // drawing marks its axis between them, and then a door; otherwise it is the pier between two openings.
            let glass = glazed(wall, &lines, *a, *b, how);
            if glass || axis_marked(wall, &lines, *a, *b, how) {
                holes.push((wall.start + wall.dir() * ((a + b) / 2.0), width, glass));
            }
        }
    }
    holes
}

/// Each opening in the wall it is in, once the walls are tidied: where it falls along that wall's axis. One that no
/// longer fits in a wall is dropped, and one already found another way is not found twice.
fn placed(walls: &[Found], found: &[(P2, f64, bool)], how: &How) -> Vec<Hole> {
    let mut holes: Vec<Hole> = Vec::new();
    for (mid, width, window) in found {
        let mut best: Option<(usize, f64, f64)> = None;
        for (i, w) in walls.iter().enumerate() {
            let (along, off) = on(w, *mid);
            let slack = how.slack(w.thickness);
            if off.abs() > w.thickness / 2.0 + slack {
                continue;
            }
            if along - width / 2.0 < -slack || along + width / 2.0 > w.length() + slack {
                continue;
            }
            if best.is_none_or(|(_, _, d)| off.abs() < d) {
                best = Some((i, along, off.abs()));
            }
        }
        let Some((wall, at, _)) = best else { continue };
        let twice = holes.iter().any(|h| h.wall == wall && (h.at - at).abs() <= (h.width + width) / 4.0);
        if !twice {
            holes.push(Hole { wall, at, width: *width, window: *window });
        }
    }
    holes.sort_by(|a, b| (a.wall, a.at).partial_cmp(&(b.wall, b.at)).unwrap_or(std::cmp::Ordering::Equal));
    holes
}

fn name_of(names: &[String], at: usize) -> String {
    names.get(at).cloned().unwrap_or_default()
}

/// Pieces of one wall become one wall: alongside one another, as thick as each other, and touching. A gap stays a
/// gap, so a doorway is not bricked up.
fn join(walls: &mut Vec<Found>, how: &How) {
    // Two pieces of one wall lie within a line's slack of one another's axis and no farther apart along it than a
    // gap a person could walk through, so each is weighed against the walls near it and not against every wall the
    // drawing holds. A pass joins at most one pair, and the squares are laid out again for the next.
    let reach = NARROWEST + how.thick;
    let mut again = true;
    while again {
        again = false;
        let squares = Squares::of(&axes(walls));
        'pairs: for i in 0..walls.len() {
            for j in squares.near(walls[i].start, walls[i].end, reach) {
                if j <= i {
                    continue;
                }
                let (a, b) = (&walls[i], &walls[j]);
                if (a.thickness - b.thickness).abs() > how.slack(a.thickness) {
                    continue;
                }
                if a.dir().cross(b.dir()).abs() > how.skew.to_radians().sin() {
                    continue;
                }
                let slack = how.slack(a.thickness);
                let off = |p: P2| a.dir().perp().dot(p - a.start);
                if off(b.start).abs() > slack || off(b.end).abs() > slack {
                    continue;
                }
                // Along the one, where the other lies: touching, overlapping, or with a gap too narrow to walk
                // through — where the drawing broke the line rather than left a doorway — is one wall.
                let along = |p: P2| a.dir().dot(p - a.start);
                let (mine, theirs) = ([0.0, a.length()], [along(b.start), along(b.end)]);
                let (t0, t1) = (theirs[0].min(theirs[1]), theirs[0].max(theirs[1]));
                if t0 - mine[1] >= NARROWEST || mine[0] - t1 >= NARROWEST {
                    continue;
                }
                let (lo, hi) = (mine[0].min(t0), mine[1].max(t1));
                let (dir, at) = (a.dir(), a.start);
                let (thickness, layers) = ((a.thickness + b.thickness) / 2.0, a.layers.clone());
                walls[i] = Found { start: at + dir * lo, end: at + dir * hi, thickness, layers };
                walls.remove(j);
                again = true;
                break 'pairs;
            }
        }
    }
}

/// An axis stretched to the one it was going to meet. The faces that made a wall stop short of a corner, by half the
/// wall they run into, and so does the axis between them; an end within the thickness of another wall's axis, which
/// would cross it, is taken to the crossing.
fn meet(walls: &mut [Found], how: &How) {
    // A corner is two axes both stopping short of it, so taking the one to the other moves the mark that the next
    // is measured from: it is done again until nothing moves. The bound is there because nothing here may run away
    // with a drawing, not because a drawing is expected to need it.
    let mut settled = vec![[false; 2]; walls.len()];
    for _ in 0..ROUNDS {
        if !met(walls, how, &mut settled) {
            return;
        }
    }
}

/// The most rounds of [`meet`].
const ROUNDS: usize = 8;

/// One round of [`meet`]: whether any axis moved. An end that has found its crossing is settled and is not weighed
/// again, because stretching an axis leaves the line it runs along where it was, so the crossings do not move; what
/// the next round is for is the ends that found none, which a wall stretched since may now reach.
fn met(walls: &mut [Found], how: &How, settled: &mut [[bool; 2]]) -> bool {
    let was: Vec<Found> = walls.to_vec();
    // The crossing an end is taken to lies within a gap nobody could walk through of that end, and within a wall's
    // thickness of the other wall's own stretch, so no wall farther off than the two of those together can be the
    // corner: each end is weighed against the walls near it. The ends move as the round goes on, so the squares are
    // laid out again for each round, from where the walls stood when it began.
    let look = NARROWEST.max(how.thick / 2.0 + how.slack(how.thick)) + how.thick;
    let squares = Squares::of(&axes(&was));
    let mut moved = false;
    for (i, wall) in walls.iter_mut().enumerate() {
        for end in [false, true] {
            if settled.get(i).is_some_and(|ends| ends[usize::from(end)]) {
                continue;
            }
            let mine = &was[i];
            let p = if end { mine.end } else { mine.start };
            let mut best: Option<(f64, P2)> = None;
            for j in squares.near(p, p, look) {
                let Some(other) = was.get(j) else { continue };
                if j == i || mine.dir().cross(other.dir()).abs() <= how.skew.to_radians().sin() {
                    continue;
                }
                let Some(at) = crate::geom::line_intersection(mine.start, mine.end, other.start, other.end) else {
                    continue;
                };
                // Near this end of mine, and within the other's own stretch, grown by half of each wall. How near
                // is near: the faces that made the wall stop half the wall they run into short of the corner, and
                // where the drawing is looser than that, a gap at a corner that nobody could walk through is no
                // gap but a corner drawn carelessly.
                let reach = (mine.thickness + other.thickness) / 2.0;
                if p.dist(at) > (other.thickness / 2.0 + how.slack(other.thickness)).max(NARROWEST) {
                    continue;
                }
                let s = other.dir().dot(at - other.start);
                if s < -reach || s > other.length() + reach {
                    continue;
                }
                // A corner is where the two of them have least to go to meet, and not simply the crossing nearest
                // this end: a third wall whose axis runs through the end exactly, and which stops short of it, is
                // no corner, and holding the end there leaves the building open.
                let cost = p.dist(at) + (-s).max(s - other.length()).max(0.0);
                if best.is_none_or(|(near, _)| cost < near) {
                    best = Some((cost, at));
                }
            }
            // Stretched, never shortened to nothing: an end taken to a crossing that leaves less than half the
            // wall, or turns it round, is left where it was.
            if let Some((_, at)) = best {
                if let Some(ends) = settled.get_mut(i) {
                    ends[usize::from(end)] = true;
                }
                let (start, end_at) = match end {
                    true => (wall.start, at),
                    false => (at, wall.end),
                };
                if (end_at - start).dot(mine.dir()) >= mine.length() / 2.0 && (wall.start, wall.end) != (start, end_at) {
                    (wall.start, wall.end) = (start, end_at);
                    moved = true;
                }
            }
        }
    }
    moved
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dxf::drawing::{Drawing, Layer, Shape};
    use std::sync::Arc;

    /// A model with one underlay of the lines given, each on the layer it names.
    fn with(lines: &[(&str, [f64; 4])]) -> (Model, Underlay) {
        let mut m = Model::new("Test");
        let mut layers: Vec<Layer> = Vec::new();
        for (name, [x0, y0, x1, y1]) in lines {
            let shape = Shape::Line([P2(*x0, *y0), P2(*x1, *y1)]);
            match layers.iter_mut().find(|l| l.name == *name) {
                Some(l) => l.shapes.push(shape),
                None => layers.push(Layer { name: (*name).into(), shapes: vec![shape] }),
            }
        }
        m.drawings.insert("flat.dxf".into(), Arc::new(Drawing { layers, scale: 1.0, ..Drawing::default() }));
        let u = Underlay { name: "Survey".into(), path: "flat.dxf".into(), scale: 1.0, ..Underlay::default() };
        (m, u)
    }

    /// What those lines were read as, by the default rule.
    fn reading(lines: &[(&str, [f64; 4])]) -> Reading {
        let (m, u) = with(lines);
        read(&m, &u, &How::default()).expect("it reads")
    }

    /// The walls found in those lines, by the default rule.
    fn found(lines: &[(&str, [f64; 4])]) -> Vec<Found> {
        reading(lines).walls
    }

    /// The four sides of a rectangle, as a draughtsman draws them.
    fn rect([x0, y0, x1, y1]: [f64; 4]) -> Vec<(&'static str, [f64; 4])> {
        vec![("A", [x0, y0, x1, y0]), ("A", [x1, y0, x1, y1]), ("A", [x1, y1, x0, y1]), ("A", [x0, y1, x0, y0])]
    }

    /// A room drawn as a survey draws one: four walls `t` thick, from the outside of it.
    fn room([x0, y0, x1, y1]: [f64; 4], t: f64) -> Vec<(&'static str, [f64; 4])> {
        rect([x0, y0, x1, y1]).into_iter().chain(rect([x0 + t, y0 + t, x1 - t, y1 - t])).collect()
    }

    /// One wall 6 m long and 300 thick, its faces broken from `a` to `b`: a doorway, as a drawing leaves one.
    fn doorway(a: f64, b: f64) -> Vec<(&'static str, [f64; 4])> {
        vec![("A", [0.0, 0.0, a, 0.0]), ("A", [b, 0.0, 6000.0, 0.0]), ("A", [0.0, 300.0, a, 300.0]), ("A", [b, 300.0, 6000.0, 300.0])]
    }

    fn wall(start: [f64; 2], end: [f64; 2], thickness: f64) -> Found {
        Found { start: P2(start[0], start[1]), end: P2(end[0], end[1]), thickness, layers: ["A".into(), "A".into()] }
    }

    #[test]
    fn a_corner_whose_axes_miss_by_the_difference_of_two_thicknesses_is_closed() {
        // A north wall 300 thick drawn to the outer face of the wall over the corner, and the east wall under it 400
        // thick: the north wall's axis stops 50 short of the east wall's, where the room under them would leak out.
        let mut walls = vec![
            wall([10648.0, -6924.0], [2108.0, -6924.0], 300.0),
            wall([10648.0, -2694.0], [10648.0, -6924.0], 300.0),
            wall([10698.0, -6924.0], [10698.0, -14670.0], 400.0),
        ];
        let steps = close(&mut walls, &How::default());
        assert!(steps.is_empty(), "{steps:?}");
        assert_eq!(walls[0].start, P2(10698.0, -6924.0), "taken to where the axes cross");
        assert_eq!(walls[1].end, P2(10648.0, -6924.0), "the wall over the corner stands on it as before");
        assert_eq!(walls[2].start, P2(10698.0, -6924.0));
    }

    #[test]
    fn a_wall_carrying_on_in_another_thickness_along_one_face_gives_the_step_between_the_axes() {
        let mut walls = vec![wall([3611.0, -10919.0], [2108.0, -10919.0], 130.0), wall([10058.0, -10835.0], [3611.0, -10835.0], 300.0)];
        let before = walls.clone();
        let steps = close(&mut walls, &How::default());
        assert_eq!(walls, before, "neither moves");
        let [(a, b)] = steps[..] else { panic!("one step: {steps:?}") };
        let ends = [a, b];
        assert!(ends.contains(&P2(3611.0, -10919.0)) && ends.contains(&P2(3611.0, -10835.0)), "{steps:?}");
        // Two walls side by side, their ends level, are no step.
        let mut side = vec![wall([0.0, 0.0], [5000.0, 0.0], 300.0), wall([0.0, 180.0], [5000.0, 180.0], 100.0)];
        assert!(close(&mut side, &How::default()).is_empty());
    }

    #[test]
    fn a_gap_too_narrow_to_walk_through_is_where_the_drawing_broke_the_line_and_no_opening() {
        let r = reading(&doorway(2910.0, 3090.0));
        let [wall] = &r.walls[..] else { panic!("one wall, not {}: {:?}", r.walls.len(), r.walls) };
        assert!((wall.length() - 6000.0).abs() < 1e-6, "{}", wall.length());
        assert!(r.holes.is_empty(), "180 is no doorway: {:?}", r.holes);
        // The two halves of a wall drawn on two layers break at different places, and that is the same thing.
        let staggered = vec![
            ("A", [0.0, 0.0, 2910.0, 0.0]),
            ("B", [3090.0, 0.0, 6000.0, 0.0]),
            ("A", [0.0, 300.0, 3010.0, 300.0]),
            ("B", [3200.0, 300.0, 6000.0, 300.0]),
        ];
        let walls = found(&staggered);
        let [wall] = &walls[..] else { panic!("one wall, not {}: {walls:?}", walls.len()) };
        assert!((wall.length() - 6000.0).abs() < 1e-6, "{}", wall.length());
    }

    #[test]
    fn a_corner_is_where_the_two_walls_have_least_to_go_to_meet() {
        // A wall running east that stops 60 short of the wall it turns into, with a third wall whose axis passes
        // through its end exactly and which stops 200 short of it: the corner is the first, not the third.
        let lines = [
            ("A", [0.0, -150.0, 2000.0, -150.0]),
            ("A", [0.0, 150.0, 2000.0, 150.0]),
            ("A", [1860.0, -3000.0, 1860.0, 0.0]),
            ("A", [2260.0, -3000.0, 2260.0, 0.0]),
            ("A", [1850.0, 200.0, 1850.0, 3000.0]),
            ("A", [2150.0, 200.0, 2150.0, 3000.0]),
        ];
        let walls = found(&lines);
        assert_eq!(walls.len(), 3, "{walls:?}");
        let east = walls.iter().find(|w| w.dir().1.abs() < 0.5).expect("the wall running east");
        let far = east.start.0.max(east.end.0);
        assert!((far - 2060.0).abs() < 1e-6, "it should reach the wall it turns into, not stop at 2000: {far}");
    }

    #[test]
    fn a_wall_that_stops_a_doorway_short_of_the_wall_it_runs_into_is_taken_to_it_with_a_door_in_it() {
        // A room with a partition across it: its one face is drawn to the wall opposite and the other stops 850
        // short of it, because the piece of wall between the door and the corner is too short to draw as a face.
        let mut lines = room([0.0, 0.0, 6000.0, 4000.0], 300.0);
        lines.push(("A", [300.0, 1850.0, 5000.0, 1850.0]));
        lines.push(("A", [300.0, 1950.0, 5700.0, 1950.0]));
        let r = reading(&lines);
        assert_eq!(r.walls.len(), 5, "{:?}", r.walls);
        let part = r.walls.iter().position(|w| (w.thickness - 100.0).abs() < 1.0).expect("the partition");
        let wall = &r.walls[part];
        assert!((wall.length() - 5700.0).abs() < 1e-6, "it should reach the wall opposite: {}", wall.length());
        let [hole] = &r.holes[..] else { panic!("one opening, not {}: {:?}", r.holes.len(), r.holes) };
        assert_eq!(hole.wall, part);
        assert!(!hole.window, "nothing is drawn in it, so it is a door");
        assert!((hole.width - 700.0).abs() < 1e-6, "to the face of the wall it meets: {}", hole.width);
        assert!((hole.at - 5200.0).abs() < 1e-6, "at the end of the wall: {}", hole.at);
        // Asked for walls alone, the drawing is left as it is: the partition stops where it was drawn.
        let (m, u) = with(&lines);
        let bare = read(&m, &u, &How { openings: false, ..How::default() }).expect("it reads");
        let part = bare.walls.iter().find(|w| (w.thickness - 100.0).abs() < 1.0).expect("the partition");
        assert!((part.length() - 4850.0).abs() < 1e-6, "{}", part.length());
        // The wall it runs into stops half a wall short of its own corners, so the crossing may lie a little past
        // the end of it and still be the corner the two make.
        let mut l = room([0.0, 0.0, 6000.0, 4000.0], 300.0);
        l.push(("A", [300.0, 1850.0, 3850.0, 1850.0]));
        l.push(("A", [300.0, 1950.0, 3000.0, 1950.0]));
        l.push(("A", [3850.0, 1950.0, 3850.0, 3700.0]));
        l.push(("A", [3950.0, 1950.0, 3950.0, 3700.0]));
        let r = reading(&l);
        assert_eq!(r.walls.len(), 6, "{:?}", r.walls);
        let [hole] = &r.holes[..] else { panic!("one opening, not {}: {:?}", r.holes.len(), r.holes) };
        assert!((hole.width - 850.0).abs() < 1e-6, "{}", hole.width);
        // And where neither face is carried across, the wall stops in the room, because that is what was drawn.
        let mut stops = room([0.0, 0.0, 6000.0, 4000.0], 300.0);
        stops.push(("A", [300.0, 1850.0, 5000.0, 1850.0]));
        stops.push(("A", [300.0, 1950.0, 5000.0, 1950.0]));
        let r = reading(&stops);
        let part = r.walls.iter().find(|w| (w.thickness - 100.0).abs() < 1.0).expect("the partition");
        assert!((part.length() - 4850.0).abs() < 1e-6, "nothing was drawn across the gap: {}", part.length());
        assert!(r.holes.is_empty(), "{:?}", r.holes);
    }

    #[test]
    fn a_corner_is_closed_though_both_of_its_walls_stop_short_of_it() {
        // A wall running east that stops 240 short of the axis of the wall it turns into, which itself stops short
        // of the corner: taking the one to the other moves the mark, so it is done again until nothing moves.
        let lines = [
            ("A", [0.0, 0.0, 2000.0, 0.0]),
            ("A", [0.0, 300.0, 2000.0, 300.0]),
            ("A", [2180.0, 300.0, 2180.0, 2000.0]),
            ("A", [2300.0, 300.0, 2300.0, 2000.0]),
        ];
        let walls = found(&lines);
        assert_eq!(walls.len(), 2, "{walls:?}");
        let east = walls.iter().find(|w| w.dir().1.abs() < 0.5).expect("the wall running east");
        assert!((east.length() - 2240.0).abs() < 1e-6, "it reaches the axis it turns into: {}", east.length());
        let up = walls.iter().find(|w| w.dir().1.abs() > 0.5).expect("the wall running north");
        let low = up.start.1.min(up.end.1);
        assert!((low - 150.0).abs() < 1e-6, "and it comes down to meet it: {low}");
    }

    #[test]
    fn a_doorway_becomes_one_wall_with_a_door_in_it() {
        let r = reading(&doorway(2550.0, 3450.0));
        let [wall] = &r.walls[..] else { panic!("one wall, not {}: {:?}", r.walls.len(), r.walls) };
        assert!((wall.length() - 6000.0).abs() < 1e-6, "the wall runs past its doorway: {}", wall.length());
        let [hole] = &r.holes[..] else { panic!("one opening, not {}", r.holes.len()) };
        assert!(!hole.window, "nothing is drawn in it, so it is a door");
        assert!((hole.width - 900.0).abs() < 1e-6, "{}", hole.width);
        assert!((hole.at - 3000.0).abs() < 1e-6, "in the middle of the wall: {}", hole.at);
    }

    #[test]
    fn a_wall_broken_twice_is_one_wall_with_a_door_in_it_at_each_break() {
        // Three pieces of one wall, 300 thick, with a doorway between each two: the piece a wall has just taken in
        // is not the end of it, and what lies beyond that piece is its own too.
        let piece = |a: f64, b: f64| vec![("A", [a, 0.0, b, 0.0]), ("A", [a, 300.0, b, 300.0])];
        let lines: Vec<(&str, [f64; 4])> =
            piece(0.0, 2000.0).into_iter().chain(piece(2900.0, 4000.0)).chain(piece(4900.0, 7000.0)).collect();
        let r = reading(&lines);
        let [wall] = &r.walls[..] else { panic!("one wall, not {}: {:?}", r.walls.len(), r.walls) };
        assert!((wall.length() - 7000.0).abs() < 1e-6, "the wall runs past both of them: {}", wall.length());
        let at: Vec<f64> = r.holes.iter().map(|h| h.at).collect();
        assert_eq!(r.holes.len(), 2, "a door at each break: {:?}", r.holes);
        assert!(at.iter().zip([2450.0, 4450.0]).all(|(a, b)| (a - b).abs() < 1e-6), "{at:?}");
    }

    #[test]
    fn the_lines_of_a_drawing_far_from_a_wall_say_nothing_about_the_openings_in_it() {
        // A window in a wall, and then the same drawing with a thousand lines drawn a hundred metres from it: a
        // wall's openings are read from the lines near it, so the rest of a plan neither makes an opening nor
        // unmakes one.
        let mut lines = doorway(2550.0, 3450.0);
        lines.push(("A", [2550.0, 140.0, 3450.0, 140.0]));
        let one = reading(&lines);
        assert!(one.holes.first().is_some_and(|h| h.window), "a window to begin with: {:?}", one.holes);
        let mut crowded = lines.clone();
        for k in 0..1000 {
            let y = 100_000.0 + k as f64 * 10.0;
            crowded.push(("A", [100_000.0, y, 100_300.0, y]));
        }
        let also = reading(&crowded);
        assert_eq!(also.walls, one.walls, "the same walls");
        assert_eq!(also.holes, one.holes, "and the same openings in them");
    }

    #[test]
    fn a_drawing_smaller_than_an_opening_is_read_like_any_other() {
        // The squares the lines are laid out in are cut from the drawing's own size, and a drawing may be smaller
        // than the widest opening looked for in a wall: then the lines near a wall are every line there is, and
        // nothing outside the drawing is asked for.
        let how = How { thin: 0.5, thick: 8.0, shortest: 4.0, ..How::default() };
        let lines = [("A", [0.0, 0.0, 60.0, 0.0]), ("A", [0.0, 2.0, 60.0, 2.0]), ("A", [20.0, 1.0, 40.0, 1.0])];
        let (m, u) = with(&lines);
        let r = read(&m, &u, &how).expect("it reads");
        let [wall] = &r.walls[..] else { panic!("one wall, not {}: {:?}", r.walls.len(), r.walls) };
        assert!((wall.thickness - 2.0).abs() < 1e-9, "{}", wall.thickness);
    }

    #[test]
    fn a_face_is_weighed_against_the_faces_near_it_and_a_plan_is_read_room_by_room() {
        // Two rooms a hundred metres apart are the eight walls of the two of them: a face takes no face across the
        // plan, and nothing of the one room is read from the other.
        let two: Vec<(&str, [f64; 4])> =
            room([0.0, 0.0, 5000.0, 4000.0], 300.0).into_iter().chain(room([100_000.0, 0.0, 105_000.0, 4000.0], 300.0)).collect();
        let walls = found(&two);
        assert_eq!(walls.len(), 8, "four walls each: {walls:?}");
        assert!(walls.iter().all(|w| (w.thickness - 300.0).abs() < 1e-9), "{walls:?}");
    }

    #[test]
    fn a_wall_sees_the_lines_drawn_near_it_and_the_ones_drawn_right_across_the_drawing() {
        let wall = Found { start: P2(0.0, 0.0), end: P2(4000.0, 0.0), thickness: 300.0, layers: Default::default() };
        let glass = (P2(1000.0, 100.0), P2(2000.0, 100.0));
        let away = (P2(0.0, 80_000.0), P2(4000.0, 80_000.0));
        let right_across = (P2(-10_000.0, -10_000.0), P2(90_000.0, 90_000.0));
        let near = Marks::of(&[glass, away, right_across]).near(&wall);
        assert!(near.contains(&glass), "the glass drawn in it: {near:?}");
        assert!(!near.contains(&away), "and not the line eighty metres off: {near:?}");
        assert!(near.contains(&right_across), "a line drawn right across a drawing is every wall's: {near:?}");
    }

    #[test]
    fn glass_drawn_in_an_opening_makes_it_a_window() {
        let mut lines = doorway(2550.0, 3450.0);
        lines.push(("A", [2550.0, 140.0, 3450.0, 140.0]));
        let r = reading(&lines);
        let [hole] = &r.holes[..] else { panic!("one opening, not {}", r.holes.len()) };
        assert!(hole.window, "glass inside it, so it is a window");
        // A line on the wall's face is the face, not glass: the doorway stays a door.
        let mut face = doorway(2550.0, 3450.0);
        face.push(("A", [2550.0, 300.0, 3450.0, 300.0]));
        assert!(!reading(&face).holes[0].window);
    }

    #[test]
    fn a_window_the_wall_runs_past_is_found_by_the_lines_at_its_jambs_and_the_glass_between_them() {
        // The other way a survey draws a window: the faces carry on across the opening, two lines are drawn across
        // the wall at the jambs, and the glass runs between them.
        let mut lines = vec![("A", [0.0, 0.0, 6000.0, 0.0]), ("A", [0.0, 300.0, 6000.0, 300.0])];
        lines.extend([("A", [2600.0, 0.0, 2600.0, 300.0]), ("A", [3400.0, 0.0, 3400.0, 300.0])]);
        lines.extend([("A", [2600.0, 140.0, 3400.0, 140.0]), ("A", [2600.0, 160.0, 3400.0, 160.0])]);
        let r = reading(&lines);
        let [wall] = &r.walls[..] else { panic!("one wall, not {}", r.walls.len()) };
        assert!((wall.length() - 6000.0).abs() < 1e-6);
        let [hole] = &r.holes[..] else { panic!("one opening, not {}: {:?}", r.holes.len(), r.holes) };
        assert!(hole.window && (hole.width - 800.0).abs() < 1e-6 && (hole.at - 3000.0).abs() < 1e-6, "{hole:?}");
        // Without the glass the pair of lines says nothing: the space between two windows is a pair too.
        let bare: Vec<(&str, [f64; 4])> = lines[..4].to_vec();
        assert!(reading(&bare).holes.is_empty());
    }

    #[test]
    fn an_opening_with_one_face_carried_across_it_is_a_door_whatever_is_drawn_in_it() {
        // An outside door as a survey draws it: the inside face open where the floor runs in, the outside face carried
        // across on the threshold, and the threshold's inner edge drawn 50 inside it. That line is inside the wall and
        // alongside it, as glass would be, but under a window the wall goes on below the cut on both sides.
        let mut lines = doorway(2550.0, 3450.0);
        lines.extend([("A", [2550.0, 300.0, 3450.0, 300.0]), ("A", [2550.0, 250.0, 3450.0, 250.0])]);
        lines.extend([("A", [2550.0, 0.0, 2550.0, 300.0]), ("A", [3450.0, 0.0, 3450.0, 300.0])]);
        let r = reading(&lines);
        let [hole] = &r.holes[..] else { panic!("one opening, not {}: {:?}", r.holes.len(), r.holes) };
        assert!(!hole.window && (hole.width - 900.0).abs() < 1e-6, "a door: {hole:?}");
        // With its sill drawn on both sides and the glass between, the same opening is a window.
        let mut sill = lines.clone();
        sill.extend([("A", [2550.0, 0.0, 3450.0, 0.0]), ("A", [2550.0, 150.0, 3450.0, 150.0])]);
        let [hole] = &reading(&sill).holes[..] else { panic!("one opening") };
        assert!(hole.window, "{hole:?}");
    }

    #[test]
    fn a_doorway_the_wall_runs_past_is_found_by_its_jambs_and_the_axis_drawn_between_them() {
        // A door with its threshold drawn on both faces: the faces carry on across it, the jambs are drawn across the
        // wall, and nothing lies between them but the opening's axis, drawn across the wall and out past both faces.
        let mut lines = vec![("A", [0.0, 0.0, 6000.0, 0.0]), ("A", [0.0, 300.0, 6000.0, 300.0])];
        lines.extend([("A", [2500.0, 0.0, 2500.0, 300.0]), ("A", [3500.0, 0.0, 3500.0, 300.0])]);
        let pier = reading(&lines);
        assert!(pier.holes.is_empty(), "two jambs alone are a pier between two openings: {:?}", pier.holes);
        lines.push(("A", [3000.0, -150.0, 3000.0, 450.0]));
        let r = reading(&lines);
        let [wall] = &r.walls[..] else { panic!("one wall, not {}", r.walls.len()) };
        assert!((wall.length() - 6000.0).abs() < 1e-6);
        let [hole] = &r.holes[..] else { panic!("one opening, not {}: {:?}", r.holes.len(), r.holes) };
        assert!(!hole.window && (hole.width - 1000.0).abs() < 1e-6 && (hole.at - 3000.0).abs() < 1e-6, "{hole:?}");
        // An axis drawn off the middle of the pair, or one too short to cross the wall, marks nothing there.
        let mut off = lines.clone();
        off.last_mut().unwrap().1 = [2600.0, -150.0, 2600.0, 450.0];
        assert!(reading(&off).holes.is_empty(), "{:?}", reading(&off).holes);
        let mut short = lines.clone();
        short.last_mut().unwrap().1 = [3000.0, 200.0, 3000.0, 700.0];
        assert!(reading(&short).holes.is_empty(), "{:?}", reading(&short).holes);
    }

    #[test]
    fn a_stairs_walking_line_ends_in_an_arrowhead_and_makes_no_wall_with_the_landing() {
        // The stair of the permesso di costruire this was written against, as it is drawn: a flight 1000 wide between
        // a wall 100 thick and a wall 300 thick, its treads 280 apart, the winders fanning from the corner of the
        // landing, and the walking line up the middle of the flight, turning onto the landing and ending in an
        // arrowhead. Past the flight the walking line has the landing's edge 500 across from it and nothing nearer,
        // and the two were a wall 500 thick across the landing, with a door 500 wide where the line turns off.
        let mut walls: Vec<(&str, [f64; 4])> = vec![
            ("W", [1498.0, 1173.0, 1498.0, 4380.0]),
            ("W", [1498.0, 300.0, 1498.0, 423.0]),
            ("W", [1498.0, 300.0, 0.0, 300.0]),
            ("W", [1498.0, 0.0, 0.0, 0.0]),
            ("W", [1798.0, 1173.0, 1798.0, 4730.0]),
            ("W", [1798.0, 0.0, 1798.0, 423.0]),
            ("W", [0.0, 4730.0, 1798.0, 4730.0]),
            ("W", [0.0, 4380.0, 398.0, 4380.0]),
            ("W", [398.0, 1400.0, 0.0, 1400.0]),
            ("W", [398.0, 1400.0, 398.0, 4380.0]),
            ("W", [498.0, 4380.0, 1498.0, 4380.0]),
            ("W", [498.0, 1300.0, 0.0, 1300.0]),
            ("W", [498.0, 1300.0, 498.0, 4380.0]),
            ("R", [1498.0, 1173.0, 1498.0, 423.0]),
            ("R", [1798.0, 1173.0, 1798.0, 423.0]),
        ];
        // The window in the outer wall beside the landing, and the stair itself.
        walls.extend([
            ("S", [1623.0, 1173.0, 1623.0, 423.0]),
            ("S", [1673.0, 1173.0, 1673.0, 423.0]),
            ("S", [1798.0, 1173.0, 1498.0, 1173.0]),
            ("S", [1798.0, 423.0, 1498.0, 423.0]),
            ("S", [1973.0, 798.0, 1373.0, 798.0]),
        ]);
        for y in (0..10).map(|k| 1580.0 + 280.0 * k as f64) {
            walls.push(("S", [498.0, y, 1498.0, y]));
        }
        walls.extend([
            ("S", [498.0, 1300.0, 1037.0, 300.0]),
            ("S", [498.0, 1300.0, 1498.0, 1300.0]),
            ("S", [498.0, 1300.0, 1498.0, 721.0]),
            ("S", [498.0, 1300.0, 498.0, 300.0]),
            ("S", [998.0, 4380.0, 998.0, 800.0]),
            ("S", [498.0, 800.0, 998.0, 800.0]),
        ]);
        let arrow = [("S", [498.0, 800.0, 697.0, 952.0]), ("S", [498.0, 800.0, 697.0, 648.0])];
        // Cut out of the plan, the walls hold on to less than they do in it, so the lone ones are asked for too.
        let reading = |lines: &[(&str, [f64; 4])]| {
            let (m, u) = with(lines);
            read(&m, &u, &How { alone: true, ..How::default() }).expect("it reads")
        };
        let half = |r: &Reading| r.walls.iter().any(|w| (w.thickness - 500.0).abs() < 1.0);
        let mut drawn = walls.clone();
        drawn.extend(arrow);
        let r = reading(&drawn);
        assert!(!half(&r), "no wall of the walking line: {:?}", r.walls);
        assert!(r.holes.iter().all(|h| h.width > 600.0), "and no door where it turns: {:?}", r.holes);
        // What is taken out is the arrowhead, the arrow and the walking line it is drawn on from, and nothing else.
        let runs =
            |lines: &[(&str, [f64; 4])]| -> Vec<(P2, P2)> { lines.iter().map(|(_, [a, b, c, d])| (P2(*a, *b), P2(*c, *d))).collect() };
        let walk = arrows::walking(&runs(&drawn), &How::default());
        let taken: Vec<[f64; 4]> = drawn.iter().zip(&walk).filter(|(_, w)| **w).map(|(l, _)| l.1).collect();
        assert_eq!(taken.len(), 4, "{taken:?}");
        assert!(taken.contains(&[998.0, 4380.0, 998.0, 800.0]) && taken.contains(&[498.0, 800.0, 998.0, 800.0]));
        // Two lines meeting its end that are not alike are a corner of something, and no arrowhead.
        let mut corner = walls.clone();
        corner.extend([("S", [498.0, 800.0, 697.0, 952.0]), ("S", [498.0, 800.0, 898.0, 500.0])]);
        assert!(!arrows::walking(&runs(&corner), &How::default()).contains(&true));
    }

    #[test]
    fn the_pier_between_two_windows_is_no_window_though_the_wall_draws_a_line_through_it() {
        // A wall 400 thick of two leaves, its faces carried across two windows, with the jambs drawn across it and
        // the glass between them. The line between the leaves lies inside the thickness and runs the whole of the
        // pier between the two windows, so it would be read as glass there and the pier as a third window.
        let mut lines = vec![("A", [0.0, 0.0, 6000.0, 0.0]), ("A", [0.0, 400.0, 6000.0, 400.0])];
        for [from, to] in [[0.0, 1000.0], [2000.0, 3500.0], [4500.0, 6000.0]] {
            lines.push(("A", [from, 100.0, to, 100.0]));
        }
        for at in [1000.0, 2000.0, 3500.0, 4500.0] {
            lines.push(("A", [at, 0.0, at, 400.0]));
        }
        for [from, to] in [[1000.0, 2000.0], [3500.0, 4500.0]] {
            lines.push(("A", [from, 180.0, to, 180.0]));
            lines.push(("A", [from, 220.0, to, 220.0]));
        }
        let r = reading(&lines);
        let [wall] = &r.walls[..] else { panic!("one wall, not {}: {:?}", r.walls.len(), r.walls) };
        assert!((wall.thickness - 400.0).abs() < 1e-9, "{}", wall.thickness);
        let widths: Vec<f64> = r.holes.iter().map(|h| h.width).collect();
        assert_eq!(widths.len(), 2, "two windows and no pier between them: {:?}", r.holes);
        assert!(r.holes.iter().all(|h| h.window && (h.width - 1000.0).abs() < 1e-6), "{:?}", r.holes);
    }

    #[test]
    fn a_gap_too_narrow_or_too_wide_to_walk_through_is_no_opening() {
        // Too narrow to walk through is where the drawing broke the line, so it is one wall and no opening...
        let r = reading(&doorway(2850.0, 3150.0));
        assert_eq!((r.walls.len(), r.holes.len()), (1, 0), "{r:?}");
        // ...and too wide is where a wall stops, so it is two walls and no opening.
        let r = reading(&doorway(1000.0, 5000.0));
        assert_eq!((r.walls.len(), r.holes.len()), (2, 0), "{r:?}");
    }

    #[test]
    fn without_openings_a_doorway_is_left_as_the_drawing_has_it() {
        let (m, u) = with(&doorway(2550.0, 3450.0));
        let r = read(&m, &u, &How { openings: false, ..How::default() }).expect("it reads");
        assert_eq!(r.walls.len(), 2);
        assert!(r.holes.is_empty());
    }

    #[test]
    fn a_pair_of_lines_a_walls_thickness_apart_is_a_wall_down_the_middle_of_them() {
        let walls = found(&[("MURI", [0.0, 0.0, 5000.0, 0.0]), ("MURI", [0.0, 300.0, 5000.0, 300.0])]);
        let [wall] = &walls[..] else { panic!("one wall, not {}", walls.len()) };
        assert!((wall.thickness - 300.0).abs() < 1e-9, "{}", wall.thickness);
        assert_eq!((wall.start.1, wall.end.1), (150.0, 150.0), "down the middle");
        assert_eq!((wall.start.0.min(wall.end.0), wall.start.0.max(wall.end.0)), (0.0, 5000.0));
    }

    #[test]
    fn the_faces_of_a_wall_keep_the_same_distance_apart() {
        // 300 at one end, 900 at the other: a kerb, a ditch, a roof's pitch — no wall.
        assert!(found(&[("A", [0.0, 0.0, 5000.0, 0.0]), ("A", [0.0, 300.0, 5000.0, 900.0])]).is_empty());
        // Out of true by a tenth of itself is the same wall still.
        assert_eq!(found(&[("A", [0.0, 0.0, 5000.0, 0.0]), ("A", [0.0, 300.0, 5000.0, 320.0])]).len(), 1);
    }

    #[test]
    fn a_window_drawn_in_a_wall_leaves_the_wall_whole_and_makes_no_wall_of_its_glass() {
        // A survey draws a window by carrying the wall's faces across its opening, breaking them at the jambs, and
        // drawing the glass down the middle: this is one 300 wall 6 m long with an 800-wide window in it. The glass
        // is 125 from a face and the far face is 300, so the nearest-face rule alone takes the two for a wall 130
        // thick and loses the wall they are drawn in.
        let wall = [
            ("A", [0.0, 0.0, 2600.0, 0.0]),
            ("A", [2600.0, 0.0, 3400.0, 0.0]),
            ("A", [3400.0, 0.0, 6000.0, 0.0]),
            ("A", [0.0, 300.0, 2600.0, 300.0]),
            ("A", [2600.0, 300.0, 3400.0, 300.0]),
            ("A", [3400.0, 300.0, 6000.0, 300.0]),
        ];
        let glass = [("A", [2600.0, 125.0, 3400.0, 125.0]), ("A", [2600.0, 175.0, 3400.0, 175.0])];
        let lines: Vec<(&str, [f64; 4])> = wall.into_iter().chain(glass).collect();
        let walls = found(&lines);
        let [one] = &walls[..] else { panic!("one wall, not {}: {walls:?}", walls.len()) };
        assert!((one.thickness - 300.0).abs() < 1e-9, "{}", one.thickness);
        assert!((one.length() - 6000.0).abs() < 1e-6, "{}", one.length());
    }

    #[test]
    fn a_space_wider_than_a_mark_inside_a_wall_is_two_walls_with_a_room_between_them() {
        // What leaves a window's glass out must not swallow a room: a corridor 600 wide between two walls 100 thick
        // is two walls, and so is a gap of 250, wider than anything drawn inside a wall.
        let two = |gap: f64| {
            found(&[
                ("A", [0.0, 0.0, 5000.0, 0.0]),
                ("A", [0.0, 100.0, 5000.0, 100.0]),
                ("A", [0.0, 100.0 + gap, 5000.0, 100.0 + gap]),
                ("A", [0.0, 200.0 + gap, 5000.0, 200.0 + gap]),
            ])
        };
        assert_eq!(two(600.0).len(), 2, "a corridor");
        assert_eq!(two(250.0).len(), 2, "a gap too wide to be inside a wall");
        // What it costs: a gap narrower than that is read as one wall as thick as all of it.
        let [one] = &two(150.0)[..] else { panic!("one wall") };
        assert!((one.thickness - 350.0).abs() < 1e-9, "{}", one.thickness);
    }

    #[test]
    fn a_wall_the_drawing_broke_in_two_is_one_wall_and_a_doorway_is_a_door_in_it() {
        let touching = found(&[("A", [0.0, 0.0, 6000.0, 0.0]), ("A", [0.0, 300.0, 2500.0, 300.0]), ("A", [2500.0, 300.0, 6000.0, 300.0])]);
        let [one] = &touching[..] else { panic!("one wall, not {}", touching.len()) };
        assert!((one.length() - 6000.0).abs() < 1e-6, "{}", one.length());
        // A gap where both faces stop is a doorway, and a doorway is a door in a wall, not two walls.
        let r = reading(&doorway(2500.0, 3400.0));
        assert_eq!((r.walls.len(), r.holes.len()), (1, 1), "{r:?}");
        assert!((r.holes[0].width - 900.0).abs() < 1e-6, "{}", r.holes[0].width);
        // Asked for walls alone, the drawing is left as it is and the gap stays a gap.
        let (m, u) = with(&doorway(2500.0, 3400.0));
        let bare = read(&m, &u, &How { openings: false, ..How::default() }).expect("it reads");
        assert_eq!(bare.walls.len(), 2, "the doorway is not bricked up");
    }

    #[test]
    fn an_axis_is_stretched_to_the_one_it_was_going_to_meet() {
        // Two walls 300 thick in an L: the faces of each stop 300 short of the other, so the axes would miss by 150.
        let walls = found(&[
            ("A", [0.0, 0.0, 6000.0, 0.0]),
            ("A", [300.0, 300.0, 6000.0, 300.0]),
            ("A", [0.0, 0.0, 0.0, 5000.0]),
            ("A", [300.0, 300.0, 300.0, 5000.0]),
        ]);
        assert_eq!(walls.len(), 2, "{walls:?}");
        let corner = P2(150.0, 150.0);
        for wall in &walls {
            assert!(wall.start.dist(corner).min(wall.end.dist(corner)) < 1e-6, "{wall:?} reaches the corner");
        }
    }

    /// The flights of steps those lines hold, by the default rule.
    fn flown(lines: &[(&str, [f64; 4])]) -> Vec<Flight> {
        let (m, u) = with(lines);
        flights(&m, &u, &How::default()).expect("it reads")
    }

    #[test]
    fn a_flight_is_the_lines_drawn_alike_and_evenly_apart_and_never_the_wall_that_runs_past_them() {
        // The same survey again: ten treads 280 apart and 1000 wide, under the north wall of the house, which runs
        // 7600 and whose own two faces stand 350 apart.
        let mut lines: Vec<(&str, [f64; 4])> = vec![
            ("MURI", [0.0, 3272.0, 7600.0, 3272.0]),
            ("MURI", [350.0, 2922.0, 6200.0, 2922.0]),
            ("MURI", [6300.0, 2922.0, 7300.0, 2922.0]),
        ];
        for n in 0..10 {
            let y = 2842.0 - 280.0 * n as f64;
            lines.push(("SCALA", [6300.0, y, 7300.0, y]));
        }
        let flights = flown(&lines);
        let [flight] = &flights[..] else { panic!("one flight, not {}: {flights:?}", flights.len()) };
        // The wall's faces run 7600 and 5850 where the steps run 1000, so neither is drawn alike with them; the
        // short piece of the inner face over the stair is 1000 long and does lie alongside them, and it is read as
        // the step it looks like, which costs nothing: the going is what it is either way.
        assert!((flight.going - 280.0).abs() < 1e-6, "{flight:?}");
        assert!((flight.width - 1000.0).abs() < 1e-6, "{flight:?}");
        assert!((flight.angle - 90.0).abs() < 1e-6, "the run climbs north or south, and north is how it is read: {flight:?}");
        // And the walls are still walls: reading the flight takes nothing away from them.
        assert_eq!(found(&lines).len(), 1, "{:?}", found(&lines));
    }

    #[test]
    fn two_lines_are_no_flight_and_a_stray_line_over_one_does_not_make_the_going_a_lie() {
        // Two lines are the faces of a wall as readily as a pair of steps, so they are no flight.
        assert!(flown(&[("SCALA", [0.0, 0.0, 1000.0, 0.0]), ("SCALA", [0.0, 280.0, 1000.0, 280.0])]).is_empty());
        // Six steps 280 apart with a seventh line drawn 100 over the fourth: the longest evenly spaced stretch is
        // what is read, and the stray line is no step of it.
        let mut lines: Vec<(&str, [f64; 4])> = Vec::new();
        for n in 0..6 {
            lines.push(("SCALA", [0.0, 280.0 * n as f64, 1000.0, 280.0 * n as f64]));
        }
        lines.push(("SCALA", [0.0, 940.0, 1000.0, 940.0]));
        // 0, 280, 560 and 840 stand evenly; 940, 1120 and 1400 do not, so the four under the stray line are the
        // flight and the going is the one they keep.
        let flights = flown(&lines);
        let [flight] = &flights[..] else { panic!("one flight, not {}: {flights:?}", flights.len()) };
        assert_eq!(flight.steps.len(), 4, "the four under the stray one: {flight:?}");
        assert!((flight.going - 280.0).abs() < 1e-6, "{flight:?}");
    }

    #[test]
    fn a_ladder_is_no_wall_however_much_each_pair_of_its_rungs_looks_like_one() {
        // A flight of five treads 280 apart, 1200 wide: four pairs, every one of them a wall's thickness apart.
        let mut lines: Vec<(&str, [f64; 4])> = Vec::new();
        for n in 0..5 {
            let y = 1000.0 + 280.0 * n as f64;
            lines.push(("SCALA", [0.0, y, 1200.0, y]));
        }
        assert!(found(&lines).is_empty(), "{:?}", found(&lines));
        // Four lines are a ladder as much as five, and the first and the last of them are rungs as much as the
        // ones between: a flight of three treads is no three walls.
        assert!(found(&lines[..4]).is_empty(), "{:?}", found(&lines[..4]));
        // And the wall beside it is a wall still.
        lines.push(("MURI", [3000.0, 0.0, 3000.0, 5000.0]));
        lines.push(("MURI", [3300.0, 0.0, 3300.0, 5000.0]));
        let walls = found(&lines);
        let [wall] = &walls[..] else { panic!("one wall, not {}", walls.len()) };
        assert!((wall.thickness - 300.0).abs() < 1e-9);
    }

    #[test]
    fn a_wall_is_no_rung_however_close_a_stair_is_drawn_against_it() {
        // The survey this was written against draws a flight of ten treads 280 apart against the north wall of the
        // house. The wall is 350 thick, the stair's top tread is 80 under its inner face, and the next one down is
        // 360 under it — as far below that face as the wall's own outer face lies above it.
        let mut lines: Vec<(&str, [f64; 4])> = vec![
            ("MURI", [0.0, 3272.0, 7600.0, 3272.0]),
            ("MURI", [350.0, 2922.0, 6200.0, 2922.0]),
            ("MURI", [6300.0, 2922.0, 7300.0, 2922.0]),
        ];
        for n in 0..10 {
            let y = 2842.0 - 280.0 * n as f64;
            lines.push(("SCALA", [6300.0, y, 7300.0, y]));
        }
        let walls = found(&lines);
        let [wall] = &walls[..] else { panic!("one wall, not {}: {walls:?}", walls.len()) };
        assert!((wall.thickness - 350.0).abs() < 1e-9, "{wall:?}");
        assert!((wall.length() - 6950.0).abs() < 1e-9, "the wall runs past the stair: {wall:?}");
    }

    #[test]
    fn an_axis_is_never_stretched_away_to_nothing() {
        // A stub of wall in a corner of three: every end of it has a crossing to be taken to, and it must still be a
        // wall afterwards.
        let walls = found(&[
            ("A", [0.0, 0.0, 6000.0, 0.0]),
            ("A", [300.0, 300.0, 6000.0, 300.0]),
            ("A", [0.0, 0.0, 0.0, 5000.0]),
            ("A", [300.0, 300.0, 300.0, 5000.0]),
            ("A", [0.0, 5000.0, 6000.0, 5000.0]),
            ("A", [300.0, 4700.0, 6000.0, 4700.0]),
        ]);
        for wall in &walls {
            assert!(wall.length() > 1.0, "{wall:?} is no wall at all");
        }
    }

    #[test]
    fn a_wall_of_two_leaves_is_one_wall_as_thick_as_both_of_them() {
        // Three lines: the outside of the wall, the line between its leaves, and the inside of it.
        let three = |a: f64, b: f64| found(&[("A", [0.0, 0.0, 6000.0, 0.0]), ("A", [0.0, a, 6000.0, a]), ("A", [0.0, b, 6000.0, b])]);
        // A hundred of facing on three hundred of wall, which is how the survey this was written against draws
        // every wall of its outside: one wall 400 thick, and the line between the leaves is the face of neither.
        let walls = three(100.0, 400.0);
        let [wall] = &walls[..] else { panic!("one wall, not {}: {walls:?}", walls.len()) };
        assert!((wall.thickness - 400.0).abs() < 1e-9, "{}", wall.thickness);
        assert!((wall.start.1 - 200.0).abs() < 1e-9, "down the middle of both: {}", wall.start.1);
        // The same the other way about: a wall 300 thick with a 50 lining against it is one wall 350 thick.
        let walls = three(300.0, 350.0);
        let [wall] = &walls[..] else { panic!("one wall, not {}: {walls:?}", walls.len()) };
        assert!((wall.thickness - 350.0).abs() < 1e-9, "{}", wall.thickness);
        // Evenly spaced, the three are a ladder and no wall of two leaves: it is the asymmetry that tells them
        // apart, here as with a stair's treads.
        assert!(three(280.0, 560.0).is_empty(), "{:?}", three(280.0, 560.0));
        // And a duct between two walls is two walls: the far face has a face of its own beyond it, so taking the
        // near pair leaves nothing over and there is nothing to put right.
        let duct = found(&[
            ("A", [0.0, 0.0, 6000.0, 0.0]),
            ("A", [0.0, 100.0, 6000.0, 100.0]),
            ("A", [0.0, 400.0, 6000.0, 400.0]),
            ("A", [0.0, 500.0, 6000.0, 500.0]),
        ]);
        assert_eq!(duct.len(), 2, "{duct:?}");
        assert!(duct.iter().all(|w| (w.thickness - 100.0).abs() < 1e-9), "{duct:?}");
    }

    #[test]
    fn a_line_that_meets_no_wall_is_the_land_round_the_building_and_no_wall_of_it() {
        // A survey draws the building and, around it, the land: the boundary of the plot, the kerb of the road, the
        // lines the surveyor took his levels along. Drawn as a pair they measure a wall's thickness like any other
        // pair, and what tells them from the building is that the building holds together and they hold on to
        // nothing.
        let mut lines = room([0.0, 0.0, 8000.0, 6000.0], 300.0);
        lines.extend([("CONFINE", [-9000.0, -5000.0, 14000.0, -5000.0]), ("CONFINE", [-9000.0, -4800.0, 14000.0, -4800.0])]);
        let r = reading(&lines);
        assert_eq!(r.walls.len(), 4, "the room's four walls and not the boundary: {:?}", r.walls);
        assert_eq!(r.alone, 1, "and it says one line stood alone");
        // Asked for them, it gives them: what it finds is a reading, and the user's word is the last one.
        let (m, u) = with(&lines);
        let all = read(&m, &u, &How { alone: true, ..How::default() }).expect("it reads");
        assert_eq!((all.walls.len(), all.alone), (5, 1), "{:?}", all.walls);
    }

    #[test]
    fn a_drawing_of_a_wall_on_its_own_is_that_wall() {
        // Nothing in it meets anything, so it is a drawing of a wall and not of a building, and the wall is taken.
        let one = found(&[("A", [0.0, 0.0, 5000.0, 0.0]), ("A", [0.0, 300.0, 5000.0, 300.0])]);
        assert_eq!(one.len(), 1, "{one:?}");
        // Two that keep apart are two walls still: a corridor is not a building that one of them is outside of.
        let two = found(&[
            ("A", [0.0, 0.0, 5000.0, 0.0]),
            ("A", [0.0, 300.0, 5000.0, 300.0]),
            ("A", [0.0, 2000.0, 5000.0, 2000.0]),
            ("A", [0.0, 2300.0, 5000.0, 2300.0]),
        ]);
        assert_eq!(two.len(), 2, "{two:?}");
    }

    #[test]
    fn a_block_shorter_than_it_is_thick_is_no_wall() {
        // Two lines 500 long and 700 apart: as far apart as a stone wall is thick and shorter than that, which is a
        // pier drawn as a box, a plinth, or the two jambs of an opening read as a pair of faces. Nothing is a wall
        // across itself.
        assert!(found(&[("A", [0.0, 0.0, 500.0, 0.0]), ("A", [0.0, 700.0, 500.0, 700.0])]).is_empty());
        // The same two lines turned the other way about are a wall: 700 long and 500 thick.
        let walls = found(&[("A", [0.0, 0.0, 700.0, 0.0]), ("A", [0.0, 500.0, 700.0, 500.0])]);
        let [wall] = &walls[..] else { panic!("one wall, not {}: {walls:?}", walls.len()) };
        assert!((wall.thickness - 500.0).abs() < 1e-9, "{}", wall.thickness);
        assert!((wall.length() - 700.0).abs() < 1e-6, "{}", wall.length());
    }

    #[test]
    fn two_walls_in_the_same_place_are_one_wall_and_the_longer_of_them_is_it() {
        // A survey draws a window's frame across the opening it fills, from the outside of the wall to the inside:
        // the frame's two lines are 400 apart where the wall is 100 thick, and the wall's own inner face stops at
        // the jambs, so the frame has nothing nearer and reads as a wall 400 thick lying over a wall 100 thick.
        let wall = [("A", [0.0, 0.0, 6000.0, 0.0]), ("A", [0.0, 100.0, 2600.0, 100.0]), ("A", [3400.0, 100.0, 6000.0, 100.0])];
        let frame = [("F", [2600.0, 0.0, 3400.0, 0.0]), ("F", [2600.0, 400.0, 3400.0, 400.0])];
        let lines: Vec<(&str, [f64; 4])> = wall.into_iter().chain(frame).collect();
        let r = reading(&lines);
        let [one] = &r.walls[..] else { panic!("one wall, not {}: {:?}", r.walls.len(), r.walls) };
        assert!((one.thickness - 100.0).abs() < 1e-9, "the wall, not the frame over it: {}", one.thickness);
        assert!((one.length() - 6000.0).abs() < 1e-6, "{}", one.length());
        let [hole] = &r.holes[..] else { panic!("the opening the frame fills, not {}", r.holes.len()) };
        assert!((hole.width - 800.0).abs() < 1e-6, "{}", hole.width);
    }

    #[test]
    fn a_drawing_that_holds_a_whole_set_of_sheets_is_traced_one_sheet_at_a_time() {
        // What a set of sheets in one file is: the same plan drawn twice, a hundred metres apart.
        let here = room([0.0, 0.0, 5000.0, 4000.0], 300.0);
        let there: Vec<(&str, [f64; 4])> = room([100_000.0, 0.0, 105_000.0, 4000.0], 300.0).into_iter().collect();
        let lines: Vec<(&str, [f64; 4])> = here.into_iter().chain(there).collect();
        assert_eq!(found(&lines).len(), 8, "both of them, with nothing said about where to look");
        let (m, u) = with(&lines);
        let how = How { within: Some((P2(-1000.0, -1000.0), P2(6000.0, 5000.0))), ..How::default() };
        let walls = read(&m, &u, &how).expect("it reads").walls;
        assert_eq!(walls.len(), 4, "the sheet asked for and no other: {walls:?}");
        assert!(walls.iter().all(|w| w.start.0 < 6000.0 && w.end.0 < 6000.0), "{walls:?}");
    }

    #[test]
    fn a_line_that_leaves_the_area_is_no_line_of_what_is_in_it() {
        // The pair of lines the surveyor took his levels along runs through the plan and out the other side. Within
        // the area they are a wall four metres long, and they are not the building's.
        let mut lines = room([0.0, 0.0, 5000.0, 4000.0], 300.0);
        lines.push(("T", [-50_000.0, 1000.0, 50_000.0, 1000.0]));
        lines.push(("T", [-50_000.0, 1300.0, 50_000.0, 1300.0]));
        let (m, u) = with(&lines);
        let how = How { within: Some((P2(-1000.0, -1000.0), P2(6000.0, 5000.0))), ..How::default() };
        let r = read(&m, &u, &how).expect("it reads");
        assert_eq!(r.walls.len(), 4, "{:?}", r.walls);
        assert!(r.longest <= 5000.0, "the longest line is the longest of what was read: {}", r.longest);
    }

    #[test]
    fn an_area_with_no_room_in_it_is_refused() {
        let (m, u) = with(&[("A", [0.0, 0.0, 5000.0, 0.0])]);
        for within in [(P2(6000.0, 0.0), P2(0.0, 4000.0)), (P2(0.0, 0.0), P2(0.0, 4000.0)), (P2(f64::NAN, 0.0), P2(6000.0, 4000.0))] {
            let how = How { within: Some(within), ..How::default() };
            assert!(read(&m, &u, &how).is_err(), "{within:?}");
        }
    }

    #[test]
    fn no_measure_of_a_wall_that_could_find_nothing_or_everything_is_taken() {
        let (m, u) = with(&[("A", [0.0, 0.0, 5000.0, 0.0])]);
        for how in [
            How { thin: 0.0, ..How::default() },
            How { thin: 800.0, thick: 60.0, ..How::default() },
            How { shortest: -1.0, ..How::default() },
            How { skew: 90.0, ..How::default() },
            How { thick: f64::NAN, ..How::default() },
        ] {
            assert!(read(&m, &u, &how).is_err(), "{how:?}");
        }
    }
}
