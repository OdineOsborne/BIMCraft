//! A door's or a window's splayed hole (Italian *strombatura*, *sguincio*): its jambs, head and sill turned out toward the room
//! by an angle each, from a straight reveal by the face away from the room. The wall's cut follows it in plan, in 3D, in a section,
//! in its quantities and in IFC.

use serde_json::{Value, json};

use crate::engine::Session;
use crate::geom::P2;
use crate::model::Id;
use crate::render::{self, PAPER, POCHE};
use crate::view3d::{P3, Scene};

fn run(s: &mut Session, id: &str, p: Value) -> Value {
    s.execute(id, &p).unwrap_or_else(|e| panic!("{id} {p}: {e}"))
}

fn element(s: &mut Session, id: Id) -> Value {
    let all = run(s, "elements", json!({}));
    all["elements"].as_array().unwrap().iter().find(|e| e["id"] == id).cloned().unwrap()
}

/// A wall 6 m along x, 200 thick on its centre line (its exterior north, +y; the room south), with the project's window
/// 1200 x 1500 at a sill of 900 in its middle, from x = 2400 to 3600, splayed as `splay` says. The session, the wall and the window.
fn splayed(splay: Value) -> (Session, Id, Id) {
    let mut s = Session::new();
    let wall = run(&mut s, "wall", json!({"points": [[0, 0], [6000, 0]], "height": 3000}))["ids"][0].as_u64().unwrap();
    let window = run(&mut s, "window", json!({"wall": wall, "offset": 3000, "splay": splay}))["id"].as_u64().unwrap();
    (s, wall, window)
}

fn pixel(png: &[u8], (x, y): (f32, f32)) -> (u8, u8, u8) {
    let pm = tiny_skia::Pixmap::decode_png(png).unwrap();
    let c = pm.pixel(x as u32, y as u32).unwrap();
    (c.red(), c.green(), c.blue())
}

const CUT: (u8, u8, u8) = (POCHE.0, POCHE.1, POCHE.2);
const OPEN: (u8, u8, u8) = (PAPER.0, PAPER.1, PAPER.2);

/// How much the triangles hold, mm³: each with the origin a tetrahedron, signed by the way it turns.
fn held(tris: &[[P3; 3]]) -> f64 {
    tris.iter()
        .map(|[a, b, c]| a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0]))
        .sum::<f64>()
        / 6.0
}

/// The volume of a hole `w` x `h` through a wall `t` thick, straight for `reveal` and then splayed: its sides moving out `a` per
/// mm in all across, its head and sill `b`.
fn hole_volume(w: f64, h: f64, t: f64, reveal: f64, a: f64, b: f64) -> f64 {
    let l = t - reveal;
    w * h * reveal + w * h * l + (w * b + h * a) * l * l / 2.0 + a * b * l * l * l / 3.0
}

fn tan(deg: f64) -> f64 {
    deg.to_radians().tan()
}

#[test]
fn a_splay_is_made_with_the_window_changed_by_modify_and_kept_in_range() {
    let (mut s, wall, window) = splayed(json!({"left": 30, "right": 25}));
    let e = element(&mut s, window);
    assert_eq!(e["splay"], json!({"left": 30.0, "right": 25.0}), "{e}");
    // `modify` merges into it: the head turned, the jambs kept.
    run(&mut s, "modify", json!({"id": window, "splay": {"head": 15, "reveal": 60}}));
    assert_eq!(element(&mut s, window)["splay"], json!({"left": 30.0, "right": 25.0, "head": 15.0, "reveal": 60.0}));
    // Out of range, or a key it hasn't got, is refused and changes nothing.
    for bad in [json!({"left": 61}), json!({"sill": -5}), json!({"reveal": -1}), json!({"top": 10})] {
        let before = s.model.clone();
        let e = s.execute("modify", &json!({"id": window, "splay": bad})).expect_err(&format!("{bad} should fail"));
        assert!(e.contains("splay") || e.contains("top"), "{bad}: {e}");
        assert_eq!(*s.model, *before, "{bad}");
    }
    let e = s.execute("door", &json!({"wall": wall, "offset": 1000, "splay": {"left": 90}})).unwrap_err();
    assert!(e.contains("left splay") && e.contains("60"), "{e}");
    // Straight again, it leaves nothing in the file.
    run(&mut s, "modify", json!({"id": window, "splay": {"left": 0, "right": 0, "head": 0, "reveal": 0}}));
    assert!(element(&mut s, window).get("splay").is_none());
}

#[test]
fn a_plan_cuts_the_splayed_jamb_wider_toward_the_room_and_leaves_the_other_straight() {
    let plan = |s: &Session| {
        let d = render::plan(&s.model, 100000, 1600, 1200);
        let png = render::png(&d).unwrap();
        move |x: f64, y: f64| pixel(&png, d.view.px(P2(x, y)))
    };
    // Straight, the wall is cut square: beside the jamb it stands on both faces.
    let (s, _, _) = splayed(json!({}));
    let at = plan(&s);
    assert_eq!((at(2350.0, 80.0), at(2350.0, -80.0), at(3000.0, -80.0)), (CUT, CUT, OPEN));
    // The left jamb (west, seen from the room looking north) splayed 30°: by the room's face it opens 180 tan 30 = 104 mm
    // wider, by the exterior face hardly at all; the right jamb stays square.
    let (s, _, _) = splayed(json!({"left": 30}));
    let at = plan(&s);
    assert_eq!(at(2350.0, 80.0), CUT, "by the exterior face, the jamb where it was");
    assert_eq!(at(2350.0, -80.0), OPEN, "by the room's face, opened out");
    assert_eq!(at(2250.0, -80.0), CUT, "but not past the splay");
    assert_eq!((at(3650.0, 80.0), at(3650.0, -80.0)), (CUT, CUT), "the right jamb square");
    // With a reveal of 120 mm from the exterior face, the splay starts 20 mm short of the room's face: 60 mm in, still square.
    let (s, _, _) = splayed(json!({"left": 30, "reveal": 120}));
    assert_eq!(plan(&s)(2350.0, -60.0), CUT);
    // Flipped to face the other way, the room is north: the splay opens there, and its left is east.
    let (mut s, _, window) = splayed(json!({"left": 30}));
    run(&mut s, "modify", json!({"id": window, "flip_facing": true}));
    let at = plan(&s);
    assert_eq!((at(3650.0, 80.0), at(3650.0, -80.0), at(2350.0, -80.0)), (OPEN, CUT, CUT));
}

#[test]
fn the_wall_in_3d_holds_what_the_splayed_hole_leaves_and_so_do_its_quantities() {
    let (mut s, wall, _) = splayed(json!({"left": 30, "right": 30, "head": 20, "sill": 10, "reveal": 50}));
    let scene = Scene::new(&s.model);
    let look = crate::graphics::Look::of_3d(&s.model);
    let tris: Vec<[P3; 3]> = scene.facets(&look).filter(|f| f.owner == wall).map(|f| f.corners).collect();
    let cut = hole_volume(1200.0, 1500.0, 200.0, 50.0, 2.0 * tan(30.0), tan(20.0) + tan(10.0));
    let straight = 1200.0 * 1500.0 * 200.0;
    assert!(cut - straight > 2.0e7, "the splay takes {} mm³ more", cut - straight);
    let net = 6000.0 * 200.0 * 3000.0 - cut;
    assert!((held(&tris) - net).abs() < 1e4, "{} against {net}", held(&tris));
    // Its schedule's net volume, and IFC's NetVolume, take the splay off too.
    let e = element(&mut s, wall);
    assert!((e["net_volume_m3"].as_f64().unwrap() - net / 1e9).abs() < 0.006, "{e}");
    assert_eq!(e["net_area_m2"], json!(18.0 - 1.8), "the side less the window's own size: {e}");
    let ifc = crate::ifc::export(&s.model);
    // One wall: one NetVolume, `IFCQUANTITYVOLUME('NetVolume',$,$,v,$)`.
    let line = ifc.lines().find(|l| l.contains("IFCQUANTITYVOLUME('NetVolume'")).unwrap();
    let v: f64 = line.split(',').nth(3).unwrap().parse().unwrap();
    assert!((v - net / 1e9).abs() < 1e-5, "{line} against {}", net / 1e9);
}

#[test]
fn a_section_across_the_splay_cuts_the_wall_only_away_from_the_room() {
    let (mut s, _, _) = splayed(json!({"left": 30}));
    // Across the wall at x = 2350, 50 mm past the jamb, looking west.
    let section = run(&mut s, "section", json!({"start": [2350, -1500], "end": [2350, 1500]}))["id"].as_u64().unwrap();
    let view = render::section_fit(&s.model, section, 1200, 900);
    let png = render::section_png(&s.model, section, view).unwrap();
    let at = |y: f64, z: f64| pixel(&png, view.px(P2(y + 1500.0, z)));
    assert_eq!(at(80.0, 1600.0), CUT, "by the exterior face, the wall");
    assert_eq!(at(-80.0, 1600.0), OPEN, "by the room's face, the splay");
    assert_eq!(at(-80.0, 600.0), CUT, "under the sill, the wall");
}

/// The STEP entity `#id` of `ifc`, its arguments.
fn entity<'a>(ifc: &'a str, id: &str) -> &'a str {
    let head = format!("{id}=");
    ifc.lines().find_map(|l| l.strip_prefix(&head)).unwrap_or_else(|| panic!("no {id}"))
}

/// The `#n` references in `args`.
fn refs(args: &str) -> Vec<String> {
    args.split('#').skip(1).map(|r| format!("#{}", r.chars().take_while(char::is_ascii_digit).collect::<String>())).collect()
}

#[test]
fn ifc_voids_the_wall_with_the_splayed_solid() {
    let (s, _, _) = splayed(json!({"left": 30, "head": 20, "reveal": 50}));
    let ifc = crate::ifc::export(&s.model);
    let opening = ifc.lines().find(|l| l.contains("=IFCOPENINGELEMENT(")).unwrap();
    // Its shape (after its own id and its placement): one tessellated face set, whose points are the splayed solid's, in the
    // frame at the opening's middle.
    let shape = refs(opening)[2].clone();
    let rep = refs(entity(&ifc, &shape))[0].clone();
    let rep_args = entity(&ifc, &rep);
    assert!(rep_args.contains("'Tessellation'"), "{rep_args}");
    let set = refs(rep_args).last().unwrap().clone();
    let list = refs(entity(&ifc, &set))[0].clone();
    // Its points, after the entity's name.
    let coords = entity(&ifc, &list).split_once('(').map_or("", |(_, rest)| rest);
    let numbers: Vec<f64> = coords
        .split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'E'))
        .filter_map(|t| t.trim_end_matches('.').parse().ok())
        .collect();
    let pts: Vec<[f64; 3]> = numbers.chunks(3).filter(|c| c.len() == 3).map(|c| [c[0], c[1], c[2]]).collect();
    assert_eq!(pts.len(), 12, "three rings of four: {coords}");
    let lo = |k: usize| pts.iter().map(|p| p[k]).fold(f64::INFINITY, f64::min);
    let hi = |k: usize| pts.iter().map(|p| p[k]).fold(f64::NEG_INFINITY, f64::max);
    // The splay starts 50 mm in from the exterior face (y = 50) and runs 10 mm past the room's face (y = -110): 160 mm.
    let near = |a: f64, b: f64| (a - b).abs() < 0.01;
    assert!(near(lo(0), -600.0 - 160.0 * tan(30.0)) && near(hi(0), 600.0), "x {} {}", lo(0), hi(0));
    assert!(near(lo(2), 0.0) && near(hi(2), 1500.0 + 160.0 * tan(20.0)), "z {} {}", lo(2), hi(2));
    assert!(near(lo(1), -110.0) && near(hi(1), 110.0), "y {} {}", lo(1), hi(1));
}
