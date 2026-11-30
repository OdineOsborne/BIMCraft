//! Reading a DXF: what comes in by layer, the unit it is read in, what is left out, and what is refused.

use crate::dxf::drawing::{Options, Shape, read};
use crate::geom::P2;

/// A DXF of `entities`, with `header` between its `$`-variables: the pairs of a file, a group code to a line.
fn dxf(header: &str, entities: &str) -> Vec<u8> {
    format!("0\nSECTION\n2\nHEADER\n{header}0\nENDSEC\n0\nSECTION\n2\nENTITIES\n{entities}0\nENDSEC\n0\nEOF\n").into_bytes()
}

/// A line from (x1, y1) to (x2, y2) on `layer`.
fn line(layer: &str, x1: f64, y1: f64, x2: f64, y2: f64) -> String {
    format!("0\nLINE\n8\n{layer}\n10\n{x1}\n20\n{y1}\n11\n{x2}\n21\n{y2}\n")
}

fn read_ok(bytes: &[u8]) -> crate::dxf::Drawing {
    read(bytes, &Options::default()).expect("it reads")
}

#[test]
fn a_drawing_comes_in_layer_by_layer_with_what_is_drawn_on_each() {
    let entities = format!(
        "{}{}{}{}",
        line("MURI", 0.0, 0.0, 5000.0, 0.0),
        line("MURI", 5000.0, 0.0, 5000.0, 4000.0),
        // A closed polyline of four points: a room's outline.
        "0\nLWPOLYLINE\n8\nLOCALI\n90\n4\n70\n1\n10\n0\n20\n0\n10\n5000\n20\n0\n10\n5000\n20\n4000\n10\n0\n20\n4000\n",
        "0\nCIRCLE\n8\nARREDI\n10\n1000\n20\n1000\n40\n250\n",
    );
    let d = read_ok(&dxf("", &entities));
    let names: Vec<&str> = d.layers.iter().map(|l| l.name.as_str()).collect();
    assert_eq!(names, ["MURI", "LOCALI", "ARREDI"], "the layers, as they were first drawn on");
    assert_eq!(d.shapes(), 4);
    assert_eq!(d.layers[0].shapes[0], Shape::Line([P2(0.0, 0.0), P2(5000.0, 0.0)]));
    match &d.layers[1].shapes[0] {
        Shape::Path { points, closed } => {
            assert_eq!((points.len(), *closed), (4, true));
            assert_eq!(points[2], P2(5000.0, 4000.0));
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(d.layers[2].shapes[0], Shape::Arc { at: P2(1000.0, 1000.0), radius: 250.0, from: 0.0, to: 360.0 });
    // The box it all lies in: the circle reaches past the walls at the bottom left.
    assert_eq!(d.extent, Some([P2(0.0, 0.0), P2(5000.0, 4000.0)]));
    assert!(d.left_out.is_empty(), "{:?}", d.left_out);
}

#[test]
fn a_polyline_keeps_its_points_which_are_the_vertices_after_it() {
    let entities = "0\nPOLYLINE\n8\nMURI\n70\n1\n\
                    0\nVERTEX\n8\nMURI\n10\n0\n20\n0\n\
                    0\nVERTEX\n8\nMURI\n10\n3000\n20\n0\n\
                    0\nVERTEX\n8\nMURI\n10\n3000\n20\n2000\n\
                    0\nSEQEND\n8\nMURI\n";
    let d = read_ok(&dxf("", entities));
    assert_eq!(d.layers.len(), 1);
    match &d.layers[0].shapes[0] {
        Shape::Path { points, closed } => {
            assert_eq!((points.as_slice(), *closed), ([P2(0.0, 0.0), P2(3000.0, 0.0), P2(3000.0, 2000.0)].as_slice(), true))
        }
        other => panic!("{other:?}"),
    }
    assert!(d.left_out.is_empty(), "a polyline's vertices are its own, not things left out: {:?}", d.left_out);
}

#[test]
fn the_file_says_its_own_unit_and_the_caller_may_say_another() {
    // A drawing in metres: 5 becomes 5000 mm.
    let metres = dxf("9\n$INSUNITS\n70\n6\n", &line("MURI", 0.0, 0.0, 5.0, 0.0));
    let d = read_ok(&metres);
    assert_eq!(d.scale, 1000.0);
    assert_eq!(d.layers[0].shapes[0], Shape::Line([P2(0.0, 0.0), P2(5000.0, 0.0)]));
    // The caller knows better: centimetres.
    let d = read(&metres, &Options { scale: Some(10.0) }).expect("it reads");
    assert_eq!((d.scale, d.layers[0].shapes[0].clone()), (10.0, Shape::Line([P2(0.0, 0.0), P2(50.0, 0.0)])));
    // A file that says nothing is read as millimetres, which a drawing of a building usually is.
    assert_eq!(read_ok(&dxf("", &line("M", 0.0, 0.0, 5000.0, 0.0))).scale, 1.0);
    // A unit of no length is refused.
    assert!(read(&metres, &Options { scale: Some(0.0) }).is_err());
}

#[test]
fn what_it_does_not_read_is_counted_by_its_own_name_the_most_first() {
    let entities = format!(
        "{}0\nTEXT\n8\nTESTI\n1\nSoggiorno\n0\nTEXT\n8\nTESTI\n1\nCucina\n0\nTEXT\n8\nTESTI\n1\nBagno\n0\nINSERT\n8\nBLOCCHI\n0\nSPLINE\n8\nMURI\n",
        line("MURI", 0.0, 0.0, 1000.0, 0.0)
    );
    let d = read_ok(&dxf("", &entities));
    assert_eq!(d.shapes(), 1, "only the line is geometry this reads");
    assert_eq!(d.left_out, ["3 TEXT", "1 INSERT of a block the file doesn't hold", "1 SPLINE"], "the most of a kind first, then by name");
}

#[test]
fn a_polylines_bulge_is_the_arc_it_draws_and_splits_the_polyline_into_its_pieces() {
    // Three points, the first bending to the second: a bulge of 0.5 is a quarter of the angle's tangent, so the
    // arc takes up 4 x atan(0.5), and over a chord of 1000 that puts its centre 375 off the middle of the chord
    // and its radius at 625 — the 3, 4, 5 of it.
    let entities = "0\nLWPOLYLINE\n8\nMURI\n90\n3\n10\n0\n20\n0\n42\n0.5\n10\n1000\n20\n0\n10\n1000\n20\n1000\n";
    let d = read_ok(&dxf("", entities));
    assert_eq!(d.shapes(), 2, "the arc it bends in, and the straight run after it");
    let Shape::Arc { at, radius, from, to } = d.layers[0].shapes[0] else { panic!("{:?}", d.layers[0].shapes[0]) };
    assert!(at.dist(P2(500.0, 375.0)) < 1e-9 && (radius - 625.0).abs() < 1e-9, "{at:?} {radius}");
    // Read as an arc is read counter-clockwise from the first of its angles, so the points along it run from the
    // point it bends from to the point it bends to.
    let along = crate::geom::along_arc(at, radius, from, to);
    assert!(along.first().is_some_and(|p| p.dist(P2(0.0, 0.0)) < 1e-9), "{along:?}");
    assert!(along.last().is_some_and(|p| p.dist(P2(1000.0, 0.0)) < 1e-9), "{along:?}");
    // A bulge is counter-clockwise where it is positive, and the counter-clockwise way round from the first point
    // to the second is the one that bows to the right of the way the polyline runs: here, under the chord, as
    // deep under it as the bulge is of half the chord — 250 of 500.
    assert!(along.iter().all(|p| p.1 < 1e-9), "{along:?}");
    assert!(along.iter().any(|p| (p.1 + 250.0).abs() < 1e-9), "{along:?}");
    match &d.layers[0].shapes[1] {
        Shape::Path { points, closed } => {
            assert_eq!((points.as_slice(), *closed), ([P2(1000.0, 0.0), P2(1000.0, 1000.0)].as_slice(), false))
        }
        other => panic!("{other:?}"),
    }
    assert!(d.left_out.is_empty(), "a bend that is an arc is read and not left out: {:?}", d.left_out);
    // Bent the other way it is the same arc on the other side of the chord, read from the second point round to
    // the first, because an arc is held counter-clockwise whichever way the bulge goes.
    let back = read_ok(&dxf("", &entities.replace("42\n0.5", "42\n-0.5")));
    let Shape::Arc { at, radius, from, to } = back.layers[0].shapes[0] else { panic!("{:?}", back.layers[0].shapes[0]) };
    assert!(at.dist(P2(500.0, -375.0)) < 1e-9 && (radius - 625.0).abs() < 1e-9, "{at:?} {radius}");
    let along = crate::geom::along_arc(at, radius, from, to);
    assert!(along.first().is_some_and(|p| p.dist(P2(1000.0, 0.0)) < 1e-9), "{along:?}");
    assert!(along.iter().all(|p| p.1 > -1e-9), "over the chord: {along:?}");
}

#[test]
fn a_closed_polyline_that_bends_keeps_the_run_back_to_its_first_point() {
    // A closed polyline of three points with the last of them bending back to the first: what is left of it is
    // the two straight sides, as one run through the corner, and the arc that closes it.
    let entities = "0\nLWPOLYLINE\n8\nMURI\n90\n3\n70\n1\n10\n0\n20\n0\n10\n1000\n20\n0\n10\n1000\n20\n1000\n42\n1\n";
    let d = read_ok(&dxf("", entities));
    assert_eq!(d.shapes(), 2);
    match &d.layers[0].shapes[0] {
        Shape::Path { points, .. } => {
            assert_eq!(points.as_slice(), [P2(0.0, 0.0), P2(1000.0, 0.0), P2(1000.0, 1000.0)].as_slice())
        }
        other => panic!("{other:?}"),
    }
    // A bulge of 1 is a half turn, so the arc closing it is the half circle on the line between those two points.
    let Shape::Arc { at, radius, .. } = d.layers[0].shapes[1] else { panic!("{:?}", d.layers[0].shapes[1]) };
    assert!(at.dist(P2(500.0, 500.0)) < 1e-9 && (radius - 500.0 * 2.0_f64.sqrt()).abs() < 1e-9, "{at:?} {radius}");
    assert!(d.left_out.is_empty(), "{:?}", d.left_out);
}

#[test]
fn a_dwg_and_a_binary_dxf_say_what_they_are_and_what_to_do() {
    let dwg = read(b"AC1032\0\0\0\0\0\0", &Options::default()).expect_err("refused");
    assert!(dwg.contains("DWG") && dwg.contains("convert it to DXF"), "{dwg}");
    let binary = read(b"AutoCAD Binary DXF\r\n\x1a\0", &Options::default()).expect_err("refused");
    assert!(binary.contains("binary") && binary.contains("ASCII"), "{binary}");
}

#[test]
fn a_file_that_is_no_drawing_comes_back_empty_rather_than_breaking() {
    for bytes in [
        &b""[..],
        b"hello",
        // Group codes with nothing under them, and a value with no code.
        b"0\n",
        b"10\nnot a number\n20\n\n0\nLINE\n",
        // An entity whose points are nonsense, and one too far from the origin to be a drawing.
        b"0\nSECTION\n2\nENTITIES\n0\nLINE\n8\nM\n10\nNaN\n20\n0\n11\n1\n21\n0\n0\nENDSEC\n",
        b"0\nSECTION\n2\nENTITIES\n0\nLINE\n8\nM\n10\n1e300\n20\n0\n11\n1\n21\n0\n0\nENDSEC\n",
        b"0\nSECTION\n2\nENTITIES\n0\nARC\n8\nM\n10\n0\n20\n0\n40\n-5\n0\nENDSEC\n",
        // A polyline of one point is no path, and a vertex with no polyline open belongs to nothing.
        b"0\nSECTION\n2\nENTITIES\n0\nLWPOLYLINE\n8\nM\n10\n0\n20\n0\n0\nVERTEX\n10\n5\n20\n5\n0\nENDSEC\n",
    ] {
        let d = read(bytes, &Options::default()).expect("it reads, and says what it found");
        assert_eq!(d.shapes(), 0, "{:?} from {:?}", d.layers, String::from_utf8_lossy(bytes));
    }
}

#[test]
fn an_entity_with_no_layer_is_on_layer_zero_as_a_drawing_has_it() {
    let d = read_ok(&dxf("", "0\nLINE\n10\n0\n20\n0\n11\n100\n21\n0\n"));
    assert_eq!(d.layers[0].name, "0");
}

#[test]
fn a_polyline_of_more_points_than_one_holds_is_left_out_whole() {
    let mut entities = String::from("0\nLWPOLYLINE\n8\nMURI\n");
    for i in 0..=crate::dxf::MAX_VERTICES {
        entities.push_str(&format!("10\n{i}\n20\n0\n"));
    }
    let d = read_ok(&dxf("", &entities));
    assert_eq!(d.shapes(), 0, "half a drawing is worse than none of it");
    assert_eq!(d.left_out, ["1 LWPOLYLINE"]);
}

/// A block named `name`, holding `entities`, with its base point at `at`.
fn block(name: &str, at: (f64, f64), entities: &str) -> String {
    format!("0\nBLOCK\n2\n{name}\n10\n{}\n20\n{}\n{entities}0\nENDBLK\n", at.0, at.1)
}

/// An INSERT of the block `name` on `layer`, put at `at`, turned `angle` degrees and scaled by `scale`.
fn insert(layer: &str, name: &str, at: (f64, f64), angle: f64, scale: (f64, f64)) -> String {
    format!("0\nINSERT\n8\n{layer}\n2\n{name}\n10\n{}\n20\n{}\n41\n{}\n42\n{}\n50\n{angle}\n", at.0, at.1, scale.0, scale.1)
}

/// A DXF whose BLOCKS section holds `blocks` and whose ENTITIES hold `entities`.
fn with_blocks(blocks: &str, entities: &str) -> Vec<u8> {
    format!("0\nSECTION\n2\nBLOCKS\n{blocks}0\nENDSEC\n0\nSECTION\n2\nENTITIES\n{entities}0\nENDSEC\n0\nEOF\n").into_bytes()
}

/// Whether a shape is the line between these two points, to the millionth of a millimetre: a block turned a right
/// angle lands on its point through a sine, not on the number a draughtsman typed.
fn is_line(shape: &Shape, [a, b]: [P2; 2]) -> bool {
    matches!(shape, Shape::Line([p, q]) if p.dist(a) < 1e-6 && q.dist(b) < 1e-6)
}

#[test]
fn a_block_is_drawn_wherever_it_is_put_turned_and_scaled_as_the_insert_says() {
    let blocks = block("PORTA", (0.0, 0.0), &line("0", 0.0, 0.0, 800.0, 0.0));
    let entities = format!(
        "{}{}{}",
        insert("MURI", "PORTA", (1000.0, 2000.0), 0.0, (1.0, 1.0)),
        insert("MURI", "PORTA", (4000.0, 2000.0), 90.0, (1.0, 1.0)),
        insert("MURI", "PORTA", (0.0, 0.0), 0.0, (-1.0, 2.0)),
    );
    let d = read_ok(&with_blocks(&blocks, &entities));
    assert_eq!(d.shapes(), 3, "{:?}", d.layers);
    assert_eq!(d.layers[0].name, "MURI", "what is drawn on layer 0 in a block takes the layer the block is put on");
    let drawn = &d.layers[0].shapes;
    assert!(is_line(&drawn[0], [P2(1000.0, 2000.0), P2(1800.0, 2000.0)]), "{:?}", drawn[0]);
    assert!(is_line(&drawn[1], [P2(4000.0, 2000.0), P2(4000.0, 2800.0)]), "turned a right angle: {:?}", drawn[1]);
    assert!(is_line(&drawn[2], [P2(0.0, 0.0), P2(-800.0, 0.0)]), "mirrored: {:?}", drawn[2]);
    assert!(d.left_out.is_empty(), "{:?}", d.left_out);
}

#[test]
fn a_block_is_drawn_from_its_base_point_and_keeps_the_layers_its_own_lines_name() {
    // The base point is where the insertion point lands, so a block drawn away from the origin is not put twice.
    let blocks = block(
        "TAVOLO",
        (1000.0, 1000.0),
        &format!("{}{}", line("0", 1000.0, 1000.0, 1800.0, 1000.0), line("ARREDI", 1000.0, 1000.0, 1000.0, 1600.0)),
    );
    let d = read_ok(&with_blocks(&blocks, &insert("MURI", "TAVOLO", (5000.0, 0.0), 0.0, (1.0, 1.0))));
    assert_eq!(d.shapes(), 2);
    let names: Vec<&str> = d.layers.iter().map(|l| l.name.as_str()).collect();
    assert_eq!(names, ["MURI", "ARREDI"], "a line on a layer of its own keeps it; one on layer 0 takes the insert's");
    assert!(is_line(&d.layers[0].shapes[0], [P2(5000.0, 0.0), P2(5800.0, 0.0)]), "{:?}", d.layers[0].shapes[0]);
    assert!(is_line(&d.layers[1].shapes[0], [P2(5000.0, 0.0), P2(5000.0, 600.0)]), "{:?}", d.layers[1].shapes[0]);
}

#[test]
fn a_round_thing_in_a_block_is_drawn_where_the_scale_keeps_it_round() {
    let round = "0\nCIRCLE\n8\n0\n10\n0\n20\n0\n40\n250\n0\nARC\n8\n0\n10\n0\n20\n0\n40\n500\n50\n0\n51\n90\n";
    let blocks = block("TONDO", (0.0, 0.0), round);
    // Scaled evenly, a circle is a circle: the radius goes with it and an arc turns with the block.
    let d = read_ok(&with_blocks(&blocks, &insert("M", "TONDO", (100.0, 100.0), 90.0, (2.0, 2.0))));
    assert_eq!(d.shapes(), 2, "{:?}", d.layers);
    assert_eq!(d.layers[0].shapes[0], Shape::Arc { at: P2(100.0, 100.0), radius: 500.0, from: 0.0, to: 360.0 });
    match &d.layers[0].shapes[1] {
        Shape::Arc { radius, from, to, .. } => {
            assert!((*radius - 1000.0).abs() < 1e-6 && (*from - 90.0).abs() < 1e-6 && (*to - 180.0).abs() < 1e-6, "{radius} {from} {to}")
        }
        other => panic!("{other:?}"),
    }
    // Scaled unevenly it is an ellipse, which this does not draw, so it is left out and said.
    let flat = read_ok(&with_blocks(&blocks, &insert("M", "TONDO", (0.0, 0.0), 0.0, (1.0, 2.0))));
    assert_eq!(flat.shapes(), 0);
    assert_eq!(flat.left_out, ["2 round things in a block scaled into ellipses"]);
}

#[test]
fn a_block_that_holds_another_is_opened_too_and_one_that_holds_itself_does_not_run_away() {
    let blocks = format!(
        "{}{}",
        block("ANTA", (0.0, 0.0), &line("0", 0.0, 0.0, 800.0, 0.0)),
        block("PORTA", (0.0, 0.0), &format!("{}{}", line("0", 0.0, 0.0, 0.0, 100.0), insert("0", "ANTA", (0.0, 100.0), 0.0, (1.0, 1.0)))),
    );
    let d = read_ok(&with_blocks(&blocks, &insert("MURI", "PORTA", (2000.0, 0.0), 0.0, (1.0, 1.0))));
    assert_eq!(d.shapes(), 2, "{:?}", d.layers);
    assert!(is_line(&d.layers[0].shapes[1], [P2(2000.0, 100.0), P2(2800.0, 100.0)]), "{:?}", d.layers[0].shapes[1]);
    // A block that puts itself inside itself is a drawing with no end to it, and a drawing has an end.
    let itself =
        block("GIRO", (0.0, 0.0), &format!("{}{}", line("0", 0.0, 0.0, 100.0, 0.0), insert("0", "GIRO", (100.0, 0.0), 0.0, (1.0, 1.0))));
    let d = read_ok(&with_blocks(&itself, &insert("MURI", "GIRO", (0.0, 0.0), 0.0, (1.0, 1.0))));
    assert!(d.shapes() <= crate::dxf::MAX_NESTING, "{} shapes from a block inside itself", d.shapes());
    assert!(d.left_out.iter().any(|w| w.contains("deep")), "{:?}", d.left_out);
}

#[test]
fn the_words_a_survey_writes_come_in_where_it_writes_them() {
    // A `TEXT`: what it says under code 1, where it stands under 10 and 20, how tall under 40, turned by 50.
    let words = "0\nTEXT\n8\nTESTI\n1\nSoggiorno\n10\n1000\n20\n2000\n40\n250\n50\n90\n";
    let d = read_ok(&dxf("", words));
    assert_eq!(d.layers[0].name, "TESTI");
    assert_eq!(d.layers[0].shapes[0], Shape::Words { at: P2(1000.0, 2000.0), text: "Soggiorno".into(), height: 250.0, angle: 90.0 });
    assert!(d.left_out.is_empty(), "{:?}", d.left_out);
    // One that says nothing, or stands nowhere, is no word of the drawing and is counted like anything else.
    let bare = read_ok(&dxf("", "0\nTEXT\n8\nTESTI\n1\nCucina\n0\nTEXT\n8\nTESTI\n10\n0\n20\n0\n40\n250\n"));
    assert_eq!(bare.shapes(), 0);
    assert_eq!(bare.left_out, ["2 TEXT"]);
    // An `MTEXT` says the same thing with the paragraph it is written in: the formatting is not read, and what it
    // says is.
    // Its point is where it hangs from, the top left of it unless it says otherwise, so the line it stands on is a
    // word's height under that.
    let para = "0\nMTEXT\n8\nTESTI\n10\n0\n20\n0\n40\n200\n1\n{\\fArial|b1;Camera}\\Pmatrimoniale\n";
    let d = read_ok(&dxf("", para));
    assert_eq!(d.layers[0].shapes[0], Shape::Words { at: P2(0.0, -200.0), text: "Camera matrimoniale".into(), height: 200.0, angle: 0.0 });
}

#[test]
fn a_word_inside_a_block_is_written_where_the_block_puts_it() {
    // A survey draws a window as a block and writes its size in it, so a block's words come in with its lines: as
    // tall as the block makes them and turned with it.
    let blocks = block("FINESTRA", (0.0, 0.0), "0\nTEXT\n8\n0\n1\nF1\n10\n0\n20\n0\n40\n100\n");
    let d = read_ok(&with_blocks(&blocks, &insert("TESTI", "FINESTRA", (3000.0, 1000.0), 90.0, (2.0, 2.0))));
    assert_eq!(
        d.layers[0].shapes[0],
        Shape::Words { at: P2(3000.0, 1000.0), text: "F1".into(), height: 200.0, angle: 90.0 },
        "{:?}",
        d.layers[0].shapes[0]
    );
}

#[test]
fn the_words_of_a_drawing_are_drawn_under_the_plan_and_are_no_lines_of_the_building() {
    // A word is drawn with the strokes its letters are drawn with, so it is seen under a plan like everything else.
    let m = crate::model::Model::new("Test");
    let mut m = m;
    let layers = vec![crate::dxf::drawing::Layer {
        name: "TESTI".into(),
        shapes: vec![Shape::Words { at: P2(0.0, 0.0), text: "AB".into(), height: 1000.0, angle: 0.0 }],
    }];
    m.drawings.insert("rilievo.dxf".into(), std::sync::Arc::new(crate::dxf::Drawing { layers, scale: 1.0, ..Default::default() }));
    let u = crate::model::Underlay { name: "Rilievo".into(), path: "rilievo.dxf".into(), scale: 1.0, ..Default::default() };
    assert!(crate::cad_underlay::lines(&m, &u).is_empty(), "a word is no line to snap to or to trace");
    let drawn = crate::cad_underlay::words(&m, &u);
    assert!(drawn.len() >= 4, "A and B are drawn with four strokes between them: {}", drawn.len());
    assert!(drawn.iter().flat_map(|(_, points)| points).all(|p| p.1 >= -1.0), "a word stands on its line, y up: {drawn:?}");
}

#[test]
fn a_block_put_a_million_times_over_a_million_stops_at_what_a_drawing_holds() {
    // A grid of copies of a block that holds nothing draws nothing, so nothing in the drawing would ever stop it:
    // how many times a block is opened at all is what is bounded.
    let empty = block("NIENTE", (0.0, 0.0), "");
    let grid = "0\nINSERT\n8\nM\n2\nNIENTE\n10\n0\n20\n0\n70\n2000000\n71\n2000000\n44\n10\n45\n10\n";
    let d = read_ok(&with_blocks(&empty, grid));
    assert_eq!(d.shapes(), 0);
    assert!(d.left_out.iter().any(|w| w.contains("a drawing holds")), "{:?}", d.left_out);
}

#[test]
fn an_insert_of_a_block_the_file_does_not_hold_is_counted_and_nothing_else() {
    let d =
        read_ok(&with_blocks("", &format!("{}{}", insert("B", "MANCA", (0.0, 0.0), 0.0, (1.0, 1.0)), line("MURI", 0.0, 0.0, 1000.0, 0.0))));
    assert_eq!(d.shapes(), 1);
    assert_eq!(d.left_out, ["1 INSERT of a block the file doesn't hold"]);
}

#[test]
fn a_session_without_a_converter_says_what_a_dwg_is_and_stops() {
    let dir = std::env::temp_dir().join(format!("bimcraft-dwg-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("piano.dwg");
    std::fs::write(&path, b"AC1032\0\0\0\0\0\0").unwrap();
    let mut s = crate::engine::Session::new();
    let err = s.execute("dxf", &serde_json::json!({"path": path.to_string_lossy()})).expect_err("refused");
    assert!(err.contains("is a DWG") && err.contains("convert"), "{err}");
}

#[test]
fn a_session_with_one_reads_a_dwg_wherever_it_reads_a_dxf() {
    let dir = std::env::temp_dir().join(format!("bimcraft-dwg-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("convertito.dwg");
    std::fs::write(&path, b"AC1032\0\0\0\0\0\0").unwrap();
    let mut s = crate::engine::Session::new();
    // What the applications hand over, here a stand-in: the core gives it the DWG's path and takes DXF bytes back.
    s.dwg = Some(std::sync::Arc::new(|at: &std::path::Path| {
        let bytes = std::fs::read(at).map_err(|e| e.to_string())?;
        assert!(crate::dxf::is_dwg(&bytes), "it is given the DWG's own file");
        Ok((
            b"0\nSECTION\n2\nENTITIES\n0\nLINE\n8\nMURI\n10\n0\n20\n0\n11\n1000\n21\n0\n0\nENDSEC\n0\nEOF\n".to_vec(),
            vec!["3 PROXY left out".into()],
        ))
    }));
    let out = s.execute("dxf", &serde_json::json!({"path": path.to_string_lossy()})).expect("it reads");
    assert_eq!(out["shapes"], 1, "the DXF it was turned into");
    assert_eq!(out["layers"][0]["name"], "MURI");
    assert_eq!(out["converted"], serde_json::json!(["3 PROXY left out"]), "what the DWG reader said it could not read");
}

/// A linear `DIMENSION` on `layer`: the two points it measures between, a point on the line it writes the
/// measurement along, how far that line is turned, and the block a CAD drew its picture as. Its group code 3 is its
/// style and its 42 what it measures, both of which say something else of another entity, so both are here.
fn dimension(layer: &str, picture: &str, from: (f64, f64), to: (f64, f64), at: (f64, f64), angle: f64) -> String {
    format!(
        "0\nDIMENSION\n8\n{layer}\n2\n{picture}\n70\n32\n3\nARIAL\n42\n1\n10\n{}\n20\n{}\n13\n{}\n23\n{}\n14\n{}\n24\n{}\n50\n{angle}\n",
        at.0, at.1, from.0, from.1, to.0, to.1
    )
}

/// The picture a CAD draws a dimension as: a block of its own, holding the figure it prints.
fn picture(name: &str, says: &str, height: f64) -> String {
    block(name, (0.0, 0.0), &format!("0\nMTEXT\n8\n0\n10\n0\n20\n0\n40\n{height}\n1\n\\A1;{says}\n"))
}

#[test]
fn a_dimension_comes_in_as_the_measure_a_survey_writes() {
    // A survey measures a room 3500 wide and writes 350 along a line 500 below it, because it prints centimetres.
    let d =
        read_ok(&with_blocks(&picture("*D1", "350", 200.0), &dimension("QUOTE", "*D1", (0.0, 0.0), (3500.0, 0.0), (1000.0, -500.0), 0.0)));
    assert_eq!(d.layers.len(), 1, "{:?}", d.layers);
    assert_eq!(d.layers[0].name, "QUOTE");
    assert_eq!(
        d.layers[0].shapes[0],
        Shape::Measure {
            from: P2(0.0, 0.0),
            to: P2(3500.0, 0.0),
            line: [P2(0.0, -500.0), P2(3500.0, -500.0)],
            text: "350".into(),
            height: 200.0,
        },
        "{:?}",
        d.layers[0].shapes[0]
    );
    // Its picture is a block of its own and is never put anywhere, so the figure comes in once, as what it says.
    assert_eq!(d.shapes(), 1, "{:?}", d.layers);
    // Group code 3 is the style it is drawn in and not a word of it, and 42 is what it measures and not an arc read
    // straight: read as the other, a drawing of 600 dimensions says it has 600 arcs and that a room is called ARIAL.
    assert!(d.left_out.is_empty(), "{:?}", d.left_out);
}

#[test]
fn a_dimension_measures_along_its_own_line_and_not_between_its_two_points() {
    // A surveyor measures the width of a room between two corners that are not level with one another: what the
    // dimension says is the width, along the line it is written on, and not the 3132 between the two points.
    let d =
        read_ok(&with_blocks(&picture("*D1", "300", 200.0), &dimension("QUOTE", "*D1", (0.0, 0.0), (3000.0, 900.0), (0.0, -500.0), 0.0)));
    let Shape::Measure { line, .. } = &d.layers[0].shapes[0] else { panic!("{:?}", d.layers[0].shapes[0]) };
    assert_eq!(*line, [P2(0.0, -500.0), P2(3000.0, -500.0)], "the two points brought onto the line it is written on");
    assert!((line[0].dist(line[1]) - 3000.0).abs() < 1e-9, "what it measured: {line:?}");
}

#[test]
fn an_aligned_dimension_writes_along_the_two_points_it_measures_between() {
    // The other kind that measures a length: its line runs parallel to the way between its points, so what it says
    // is the whole of that way, 5000 across a room's diagonal.
    let aligned = dimension("QUOTE", "*D1", (0.0, 0.0), (3000.0, 4000.0), (-400.0, 300.0), 0.0).replace("70\n32\n", "70\n33\n");
    let d = read_ok(&with_blocks(&picture("*D1", "500", 200.0), &aligned));
    let Shape::Measure { line, .. } = &d.layers[0].shapes[0] else { panic!("{:?}", d.layers[0].shapes[0]) };
    assert!(line[0].dist(P2(-400.0, 300.0)) < 1e-9 && line[1].dist(P2(2600.0, 4300.0)) < 1e-9, "{line:?}");
    assert!((line[0].dist(line[1]) - 5000.0).abs() < 1e-9, "the whole way between them: {line:?}");
}

#[test]
fn what_a_survey_writes_over_a_dimension_is_what_the_dimension_says() {
    // 870 written over a line drawn 8800 long: the surveyor's own word on it, which is the one the drawing says, and
    // the geometry is still there to be held against it.
    let over = format!("{}1\n870\n", dimension("QUOTE", "*D1", (0.0, 0.0), (8800.0, 0.0), (0.0, -500.0), 0.0));
    let d = read_ok(&with_blocks(&picture("*D1", "880", 200.0), &over));
    let Shape::Measure { line, text, height, .. } = &d.layers[0].shapes[0] else { panic!("{:?}", d.layers[0].shapes[0]) };
    assert_eq!((text.as_str(), *height), ("870", 200.0), "the word over it, as tall as the figure it stands for");
    assert!((line[0].dist(line[1]) - 8800.0).abs() < 1e-9, "and what the drawing is drawn: {line:?}");
}

#[test]
fn a_dimension_that_measures_no_length_between_two_points_is_counted_and_not_guessed_at() {
    // An angle, a diameter, a radius: each says something this does not read, so each is counted by what it is.
    let angle = dimension("QUOTE", "*D1", (0.0, 0.0), (1000.0, 0.0), (0.0, 0.0), 0.0).replace("70\n32\n", "70\n34\n");
    let d = read_ok(&with_blocks(&picture("*D1", "90", 200.0), &angle));
    assert_eq!(d.shapes(), 0);
    assert_eq!(d.left_out, ["1 DIMENSION of an angle"]);
}

#[test]
fn a_dimension_is_drawn_under_the_plan_and_is_no_line_of_the_building() {
    // Two lines a wall's thickness apart, square to a third: read as geometry a dimension is the very thing a trace
    // looks for, so it is drawn and nothing else.
    let mut m = crate::model::Model::new("Test");
    let layers = vec![crate::dxf::drawing::Layer {
        name: "QUOTE".into(),
        shapes: vec![Shape::Measure {
            from: P2(0.0, 0.0),
            to: P2(3500.0, 0.0),
            line: [P2(0.0, -500.0), P2(3500.0, -500.0)],
            text: "350".into(),
            height: 200.0,
        }],
    }];
    m.drawings.insert("rilievo.dxf".into(), std::sync::Arc::new(crate::dxf::Drawing { layers, scale: 1.0, ..Default::default() }));
    let u = crate::model::Underlay { name: "Rilievo".into(), path: "rilievo.dxf".into(), scale: 1.0, ..Default::default() };
    assert!(crate::cad_underlay::lines(&m, &u).is_empty(), "a measurement is no line to trace or snap to");
    let drawn = crate::cad_underlay::measures(&m, &u);
    assert!(drawn.len() >= 4, "the two lines out to it, the line it is written along and the figure: {}", drawn.len());
    // The figure is written beside the line and reads the right way up, so its strokes stand above it.
    let above = drawn.iter().flat_map(|(_, points)| points).filter(|p| p.1 < -500.0).count();
    assert!(above > 0, "the figure stands beyond the line it is written along: {drawn:?}");
}

#[test]
fn what_a_drawing_measures_is_held_against_what_it_draws() {
    // Three measurements over a drawing in millimetres, printed in centimetres, as a survey prints them. Two are the
    // figure a CAD worked out; the third is a surveyor own word over it, 100 mm short of the line it stands on.
    let blocks = format!("{}{}{}", picture("*D1", "350", 200.0), picture("*D2", "280", 200.0), picture("*D3", "880", 200.0));
    let ents = format!(
        "{}{}{}1\n870\n",
        dimension("QUOTE", "*D1", (0.0, 0.0), (3500.0, 0.0), (0.0, -500.0), 0.0),
        dimension("QUOTE", "*D2", (0.0, 0.0), (2795.0, 0.0), (0.0, -900.0), 0.0),
        dimension("QUOTE", "*D3", (0.0, 0.0), (8800.0, 0.0), (0.0, -1300.0), 0.0),
    );
    let d = read_ok(&with_blocks(&blocks, &ents));
    let held = crate::dxf::measured(&d).expect("it measures something");
    assert_eq!(held.read, 3);
    assert!((held.unit - 10.0).abs() < 1e-9, "its figures are in centimetres: {} mm to one", held.unit);
    // 280 over 2795 is the rounding a drawing prints with and no disagreement; 870 over 8800 is one.
    assert_eq!(held.disagree.len(), 1, "{:?}", held.disagree);
    assert_eq!(held.disagree[0].says, "870");
    assert!((held.disagree[0].drawn - 8800.0).abs() < 1e-9, "{:?}", held.disagree[0]);
    assert!(held.disagree[0].at.dist(P2(4400.0, -1300.0)) < 1e-9, "where to go and look: {:?}", held.disagree[0]);
}

#[test]
fn a_drawing_whose_figures_are_no_numbers_is_held_against_nothing() {
    // A survey writes `var.` where a wall is not square, and a figure that is no number says no length: it is read
    // and drawn like any other, and nothing is worked out from it.
    let d =
        read_ok(&with_blocks(&picture("*D1", "var.", 200.0), &dimension("QUOTE", "*D1", (0.0, 0.0), (3500.0, 0.0), (0.0, -500.0), 0.0)));
    assert_eq!(d.shapes(), 1);
    assert!(crate::dxf::measured(&d).is_none(), "nothing to hold it against");
}

#[test]
fn a_figure_written_with_a_comma_for_its_decimal_point_is_a_number() {
    // A drawing made in Italy prints 2,80 where one made elsewhere prints 2.80, and both say the same length.
    let blocks = format!("{}{}", picture("*D1", "3,50", 200.0), picture("*D2", "2,80", 200.0));
    let ents = format!(
        "{}{}",
        dimension("QUOTE", "*D1", (0.0, 0.0), (3500.0, 0.0), (0.0, -500.0), 0.0),
        dimension("QUOTE", "*D2", (0.0, 0.0), (2800.0, 0.0), (0.0, -900.0), 0.0),
    );
    let held = crate::dxf::measured(&read_ok(&with_blocks(&blocks, &ents))).expect("it measures something");
    assert_eq!((held.read, held.disagree.len()), (2, 0), "{:?}", held.disagree);
    assert!((held.unit - 1000.0).abs() < 1e-6, "its figures are in metres: {} mm to one", held.unit);
}

#[test]
fn a_drawing_whose_units_cannot_be_what_it_says_is_told_so_by_its_own_measurements() {
    // A survey drawn in metres whose file says millimetres, printing centimetres as the real ones do: a wall 8.8
    // units long written `880`. Read as the file says, its figures come out in hundredths of a millimetre, which is
    // no unit anybody writes, and the one scale at which both what it is drawn in and what it prints are units
    // somebody writes in is a thousand to one: it is drawn in metres.
    let blocks = format!("{}{}", picture("*D1", "880", 0.2), picture("*D2", "350", 0.2));
    let ents = format!(
        "{}{}",
        dimension("QUOTE", "*D1", (0.0, 0.0), (8.8, 0.0), (0.0, -0.5), 0.0),
        dimension("QUOTE", "*D2", (0.0, 0.0), (3.5, 0.0), (0.0, -0.9), 0.0),
    );
    let held = crate::dxf::measured(&read_ok(&with_blocks(&blocks, &ents))).expect("it measures something");
    assert_eq!(held.scale_says, vec![1000.0], "its figures come out {} mm to one", held.unit);
}

#[test]
fn a_drawing_whose_units_hold_up_is_told_nothing_about_its_scale() {
    // The same survey read for what it is: its figures are centimetres, a unit a drawing prints in, and there is
    // nothing to say about the scale it was read with.
    let blocks = format!("{}{}", picture("*D1", "880", 200.0), picture("*D2", "350", 200.0));
    let ents = format!(
        "{}{}",
        dimension("QUOTE", "*D1", (0.0, 0.0), (8800.0, 0.0), (0.0, -500.0), 0.0),
        dimension("QUOTE", "*D2", (0.0, 0.0), (3500.0, 0.0), (0.0, -900.0), 0.0),
    );
    let held = crate::dxf::measured(&read_ok(&with_blocks(&blocks, &ents))).expect("it measures something");
    assert!(held.scale_says.is_empty(), "nothing to say: {:?}", held.scale_says);
}

/// A `HATCH` on `layer`, filled with the pattern `name`, over `ring` as a closed polyline boundary, with the lines
/// its pattern is drawn with after it.
fn hatch(layer: &str, name: &str, solid: bool, ring: &[(f64, f64)], rulings: &[(f64, f64)]) -> String {
    let points: String = ring.iter().map(|(x, y)| format!("10\n{x}\n20\n{y}\n")).collect();
    let lines: String = rulings
        .iter()
        .map(|(angle, gap)| {
            // The offset a pattern's lines repeat by, which the file gives turned as the lines themselves are.
            let (sin, cos) = (angle + 90.0).to_radians().sin_cos();
            format!("53\n{angle}\n43\n0\n44\n0\n45\n{}\n46\n{}\n79\n0\n", gap * cos, gap * sin)
        })
        .collect();
    format!(
        "0\nHATCH\n8\n{layer}\n10\n0\n20\n0\n2\n{name}\n70\n{}\n71\n0\n91\n1\n92\n3\n72\n0\n73\n1\n93\n{}\n{points}97\n0\n75\n1\n76\n1\n52\n0\n41\n1\n77\n0\n78\n{}\n{lines}",
        u8::from(solid),
        ring.len(),
        rulings.len(),
    )
}

/// A square of `side`, from the origin: what a survey hatches when it says a wall is brick.
fn square(side: f64) -> Vec<(f64, f64)> {
    vec![(0.0, 0.0), (side, 0.0), (side, side), (0.0, side)]
}

#[test]
fn a_hatch_comes_in_as_what_a_drawing_fills_an_area_with() {
    // A survey hatches a wall to say what it is made of: the pattern it fills with, the area it fills, and the lines
    // that pattern is drawn with — one family at 45 degrees, 3.175 apart, which is what ANSI31 is.
    let d = read_ok(&dxf("", &hatch("retini", "ANSI31", false, &square(1000.0), &[(45.0, 3.175)])));
    assert_eq!(d.layers[0].name, "retini");
    let Shape::Fill { pattern, solid, rings, rulings } = &d.layers[0].shapes[0] else { panic!("{:?}", d.layers[0].shapes[0]) };
    assert_eq!((pattern.as_str(), *solid), ("ANSI31", false));
    assert_eq!(rings.len(), 1, "{rings:?}");
    assert_eq!(rings[0], [P2(0.0, 0.0), P2(1000.0, 0.0), P2(1000.0, 1000.0), P2(0.0, 1000.0)]);
    assert_eq!(rulings.len(), 1, "{rulings:?}");
    assert!((rulings[0].angle - 45.0).abs() < 1e-9 && (rulings[0].gap - 3.175).abs() < 1e-9, "{:?}", rulings[0]);
    assert!(d.left_out.is_empty(), "{:?}", d.left_out);
}

#[test]
fn a_hatch_filled_solid_says_so_and_is_drawn_with_no_lines() {
    let d = read_ok(&dxf("", &hatch("retini", "SOLID", true, &square(500.0), &[])));
    let Shape::Fill { pattern, solid, rulings, .. } = &d.layers[0].shapes[0] else { panic!("{:?}", d.layers[0].shapes[0]) };
    assert_eq!((pattern.as_str(), *solid, rulings.len()), ("SOLID", true, 0));
}

#[test]
fn a_hatch_bounded_by_lines_and_arcs_comes_in_as_the_ring_they_draw() {
    // A boundary that is no polyline is the edges it is drawn with, one after another: here a line and the half
    // circle back over it.
    let edges = "92\n1\n93\n2\n72\n1\n10\n0\n20\n0\n11\n1000\n21\n0\n72\n2\n10\n500\n20\n0\n40\n500\n50\n0\n51\n180\n73\n1\n97\n0\n";
    let ents = format!("0\nHATCH\n8\nretini\n10\n0\n20\n0\n2\nANSI31\n70\n0\n71\n0\n91\n1\n{edges}78\n0\n");
    let d = read_ok(&dxf("", &ents));
    let Shape::Fill { rings, .. } = &d.layers[0].shapes[0] else { panic!("{:?}", d.layers[0].shapes[0]) };
    assert_eq!(rings.len(), 1, "{rings:?}");
    assert!(rings[0].len() > 10, "the arc comes in as the points along it: {}", rings[0].len());
    assert!(rings[0][0].dist(P2(0.0, 0.0)) < 1e-9, "{:?}", rings[0][0]);
    assert!(rings[0].iter().any(|p| p.dist(P2(500.0, 500.0)) < 1.0), "the top of the half circle: {:?}", rings[0]);
}

#[test]
fn a_hatch_boundary_this_does_not_read_is_counted_and_the_hatch_keeps_the_rest() {
    // A boundary drawn with a spline is one this does not read, so that ring is left out and said; the others stand.
    let spline = "92\n1\n93\n1\n72\n4\n94\n3\n97\n0\n";
    let ring = "92\n3\n72\n0\n73\n1\n93\n3\n10\n0\n20\n0\n10\n100\n20\n0\n10\n100\n20\n100\n97\n0\n";
    let ents = format!("0\nHATCH\n8\nretini\n10\n0\n20\n0\n2\nANSI31\n70\n0\n71\n0\n91\n2\n{spline}{ring}78\n0\n");
    let d = read_ok(&dxf("", &ents));
    let Shape::Fill { rings, .. } = &d.layers[0].shapes[0] else { panic!("{:?}", d.layers[0].shapes[0]) };
    assert_eq!(rings.len(), 1, "the one it can read: {rings:?}");
    assert_eq!(d.left_out, ["1 hatch boundaries drawn with a spline or an ellipse"]);
}

#[test]
fn a_hatch_is_drawn_under_the_plan_and_is_no_line_of_the_building() {
    // A hatch's boundary runs along the faces of the wall it fills, so read as geometry it would double them.
    let mut m = crate::model::Model::new("Test");
    let layers = vec![crate::dxf::drawing::Layer {
        name: "retini".into(),
        shapes: vec![Shape::Fill {
            pattern: "ANSI31".into(),
            solid: false,
            rings: vec![vec![P2(0.0, 0.0), P2(1000.0, 0.0), P2(1000.0, 300.0), P2(0.0, 300.0)]],
            rulings: vec![crate::dxf::Ruling { angle: 45.0, gap: 100.0, shift: 0.0, dashes: Vec::new() }],
        }],
    }];
    m.drawings.insert("rilievo.dxf".into(), std::sync::Arc::new(crate::dxf::Drawing { layers, scale: 1.0, ..Default::default() }));
    let u = crate::model::Underlay { name: "Rilievo".into(), path: "rilievo.dxf".into(), scale: 1.0, ..Default::default() };
    assert!(crate::cad_underlay::lines(&m, &u).is_empty(), "a hatch is no wall face to trace or snap to");
    let filled = crate::cad_underlay::fills(&m, &u);
    assert_eq!(filled.len(), 1, "{filled:?}");
    assert_eq!(filled[0].0, "retini");
    assert_eq!(filled[0].1[0], P2(0.0, 0.0), "where the underlay stands");
}
