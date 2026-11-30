//! True north read off the compass roses a drawing draws (`cad_north`): the letter N with the rose's lines round it, its
//! north the way the letter is turned, or the way the arrow points where the letter is written level.

use serde_json::{Value, json};

use crate::engine::Session;
use crate::geom::P2;

fn run(s: &mut Session, id: &str, p: Value) -> Result<Value, String> {
    s.execute(id, &p)
}

/// How tall the letter is, and how far the rose reaches from its middle, mm.
const LETTER: f64 = 500.0;
const ARM: f64 = 1500.0;

/// A rose whose middle is at `c`, its north `north` degrees clockwise from up, as DXF text: a star of lines, and the
/// letter N past its tip, turned with it, or written level when `level`.
fn rose(c: P2, north: f64, level: bool) -> String {
    let t = (90.0 - north).to_radians();
    let (d, side) = (P2(t.cos(), t.sin()), P2(-t.sin(), t.cos()));
    let at = |along: f64, across: f64| P2(c.0 + d.0 * along + side.0 * across, c.1 + d.1 * along + side.1 * across);
    let (tip, tail, left, right) = (at(ARM, 0.0), at(-ARM, 0.0), at(0.0, 0.4 * ARM), at(0.0, -0.4 * ARM));
    let mut out = String::new();
    for (a, b) in [(tip, tail), (left, right), (tip, left), (tip, right)] {
        out.push_str(&format!("0\nLINE\n8\nNORD\n10\n{}\n20\n{}\n11\n{}\n21\n{}\n", a.0, a.1, b.0, b.1));
    }
    // The letter's middle just past the tip; its point is the left of the line it stands on.
    let middle = at(ARM + 0.8 * LETTER, 0.0);
    let turn = if level { 0.0 } else { (90.0 - north) - 90.0 };
    let (s, co) = turn.to_radians().sin_cos();
    let wide = 0.35 * LETTER;
    let p = P2(middle.0 - (wide * co - 0.5 * LETTER * s), middle.1 - (wide * s + 0.5 * LETTER * co));
    out.push_str(&format!("0\nTEXT\n8\nNORD\n10\n{}\n20\n{}\n40\n{LETTER}\n1\nN\n50\n{turn}\n", p.0, p.1));
    out
}

/// A DXF of `body` (entities as DXF text) and a wall's box beside it, in a folder of this call's own, linked: the session.
fn linked(body: &str) -> Session {
    static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("bimcraft-north-rose-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("pianta.dxf");
    let mut text = String::from("0\nSECTION\n2\nENTITIES\n");
    for [x0, y0, x1, y1] in
        [[0.0, 0.0, 10_000.0, 0.0], [10_000.0, 0.0, 10_000.0, 6000.0], [10_000.0, 6000.0, 0.0, 6000.0], [0.0, 6000.0, 0.0, 0.0]]
    {
        text.push_str(&format!("0\nLINE\n8\nMURI\n10\n{x0}\n20\n{y0}\n11\n{x1}\n21\n{y1}\n"));
    }
    text.push_str(body);
    text.push_str("0\nENDSEC\n0\nEOF\n");
    std::fs::write(&path, text).unwrap();
    let mut s = Session::new();
    run(&mut s, "cad_underlay", json!({"path": path.to_string_lossy()})).expect("it comes in");
    s
}

fn angle(v: &Value) -> f64 {
    v["angle"].as_f64().expect("an angle")
}

#[test]
fn a_rose_turned_with_its_letter_gives_true_north_and_apply_sets_it() {
    let mut s = linked(&rose(P2(20_000.0, 3000.0), 58.2, false));
    let read = run(&mut s, "cad_north", json!({})).expect("it reads");
    assert!((angle(&read) - 58.2).abs() < 0.01, "{read}");
    assert_eq!(read["roses"][0]["lettering"], json!(true), "{read}");
    assert_eq!(crate::sun::true_north(&s.model), 0.0, "only read, nothing set");
    run(&mut s, "cad_north", json!({"apply": true})).expect("it sets it");
    assert!((crate::sun::true_north(&s.model) - 58.2).abs() < 0.01);
    // One undo step takes it back.
    run(&mut s, "undo", json!({})).unwrap();
    assert_eq!(crate::sun::true_north(&s.model), 0.0);
}

#[test]
fn a_rose_whose_letter_is_written_level_is_read_from_its_arrow() {
    let mut s = linked(&rose(P2(20_000.0, 3000.0), 301.8, true));
    let read = run(&mut s, "cad_north", json!({})).expect("it reads");
    assert!((angle(&read) - 301.8).abs() < 0.01, "{read}");
    assert_eq!(read["roses"][0]["lettering"], json!(false), "{read}");
}

#[test]
fn roses_that_disagree_are_not_applied_until_a_part_says_which() {
    let mut body = rose(P2(20_000.0, 3000.0), 58.2, false);
    body.push_str(&rose(P2(-20_000.0, 3000.0), 30.0, false));
    let mut s = linked(&body);
    let read = run(&mut s, "cad_north", json!({})).expect("it reads");
    assert_eq!(read["roses"].as_array().map(Vec::len), Some(2));
    let e = run(&mut s, "cad_north", json!({"apply": true})).expect_err("58° and 30° are not one north");
    assert!(e.contains("disagree"), "{e}");
    let parts = json!([
        {"name": "PIANTA", "kind": "plan", "region": [[-2000, -2000], [25_000, 8000]]},
        {"name": "PROSPETTO", "kind": "elevation", "region": [[-25_000, -2000], [-3000, 8000]]},
    ]);
    run(&mut s, "cad_parts", json!({"parts": parts})).expect("it takes them");
    // The elevation's rose is left out, so the plan's alone says north.
    let read = run(&mut s, "cad_north", json!({"apply": true})).expect("it sets it");
    assert_eq!(read["left_out"], json!(1), "{read}");
    assert!((crate::sun::true_north(&s.model) - 58.2).abs() < 0.01);
}

#[test]
fn a_letter_n_with_nothing_drawn_round_it_is_no_rose() {
    let word = format!("0\nTEXT\n8\nTESTI\n10\n30000\n20\n30000\n40\n{LETTER}\n1\nN\n");
    let mut s = linked(&word);
    let read = run(&mut s, "cad_north", json!({})).expect("it reads");
    assert_eq!(read["roses"], json!([]), "{read}");
    let e = run(&mut s, "cad_north", json!({"apply": true})).expect_err("no rose to read");
    assert!(e.contains("no compass rose"), "{e}");
}
