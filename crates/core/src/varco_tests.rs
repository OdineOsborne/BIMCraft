//! A door type that is an opening and nothing else (Italian *varco*, Revit's wall opening): the hole through the wall with no
//! leaf, no swing and no frame. A plan draws its jambs and, dashed, its head over the cut; the 3D view leaves the hole open; IFC
//! writes the opening that voids the wall and no door to fill it.

use serde_json::{Value, json};

use crate::engine::Session;
use crate::geom::P2;
use crate::model::Id;
use crate::render::{self, PAPER};
use crate::view3d::Scene;

fn run(s: &mut Session, id: &str, p: Value) -> Value {
    s.execute(id, &p).unwrap_or_else(|e| panic!("{id} {p}: {e}"))
}

fn element(s: &mut Session, id: Id) -> Value {
    let all = run(s, "elements", json!({}));
    all["elements"].as_array().unwrap().iter().find(|e| e["id"] == id).cloned().unwrap()
}

/// A wall 6 m along x, 3 m high, with a door 1200 wide in its middle, from x = 2400 to 3600, of a type that opens as
/// `operation` says. The session, the wall and the door.
fn door_of(operation: &str) -> (Session, Id, Id) {
    let mut s = Session::new();
    let wall = run(&mut s, "wall", json!({"points": [[0, 0], [6000, 0]], "height": 3000}))["ids"][0].as_u64().unwrap();
    run(&mut s, "type", json!({"category": "door", "name": "D 1200", "width": 1200, "height": 2400, "operation": operation}));
    let door = run(&mut s, "door", json!({"wall": wall, "offset": 3000, "type": "D 1200"}))["id"].as_u64().unwrap();
    (s, wall, door)
}

/// How many pixels of a plan of `s` inside the rectangle from `a` to `b` (plan mm) are not paper.
fn inked(s: &Session, a: P2, b: P2) -> usize {
    let d = render::plan(&s.model, 100000, 1600, 1200);
    let pm = tiny_skia::Pixmap::decode_png(&render::png(&d).unwrap()).unwrap();
    let (p, q) = (d.view.px(a), d.view.px(b));
    let (x0, x1) = (p.0.min(q.0) as u32, p.0.max(q.0) as u32);
    let (y0, y1) = (p.1.min(q.1) as u32, p.1.max(q.1) as u32);
    let mut n = 0;
    for x in x0..=x1 {
        for y in y0..=y1 {
            let c = pm.pixel(x, y).unwrap();
            if (c.red(), c.green(), c.blue()) != (PAPER.0, PAPER.1, PAPER.2) {
                n += 1;
            }
        }
    }
    n
}

#[test]
fn an_opening_is_a_door_type_with_no_leaf_and_a_window_cannot_be_one() {
    let (mut s, _, door) = door_of("opening");
    let e = element(&mut s, door);
    assert_eq!(e["operation"], json!("opening"), "{e}");
    // A window that is no more than a hole is a door's opening: it is refused, saying so.
    let err =
        s.execute("type", &json!({"category": "window", "name": "W", "width": 1000, "height": 1000, "operation": "opening"})).unwrap_err();
    assert!(err.contains("opening") && err.contains("door"), "{err}");
}

#[test]
fn a_plan_draws_an_opening_without_a_swing_and_with_its_head_dashed_across_the_wall() {
    // In front of the wall, where a swing door's leaf and arc are drawn (it swings to the wall's exterior, +y).
    let swept = (P2(2450.0, 250.0), P2(3550.0, 1200.0));
    // Within the wall's thickness, between its jambs: the head over the cut.
    let head = (P2(2550.0, -110.0), P2(3450.0, 110.0));
    let (swing, _, _) = door_of("swing");
    assert!(inked(&swing, swept.0, swept.1) > 0, "a door swings");
    assert_eq!(inked(&swing, head.0, head.1), 0, "a door's hole is clear in plan");
    let (opening, _, _) = door_of("opening");
    assert_eq!(inked(&opening, swept.0, swept.1), 0, "an opening has no leaf to swing");
    assert!(inked(&opening, head.0, head.1) > 0, "an opening's head is drawn over it");
}

#[test]
fn the_3d_view_leaves_an_opening_open_and_ifc_fills_it_with_no_door() {
    let (swing, _, door) = door_of("swing");
    let (opening, _, hole) = door_of("opening");
    let look = |s: &Session| crate::graphics::Look::of_3d(&s.model);
    let owned = |s: &Session, id: Id| Scene::new(&s.model).facets(&look(s)).filter(|f| f.owner == id).count();
    assert!(owned(&swing, door) > 0, "a door has its leaf");
    assert_eq!(owned(&opening, hole), 0, "an opening has nothing in it");
    // IFC: the hole through the wall either way, and a door only where there is one.
    let with = crate::ifc::export(&swing.model);
    let without = crate::ifc::export(&opening.model);
    assert!(with.contains("IFCDOOR(") && with.contains("IFCRELFILLSELEMENT("));
    assert!(without.contains("IFCOPENINGELEMENT(") && without.contains("IFCRELVOIDSELEMENT("), "the wall is still cut");
    assert!(!without.contains("IFCDOOR(") && !without.contains("IFCRELFILLSELEMENT("), "and nothing fills it");
}
