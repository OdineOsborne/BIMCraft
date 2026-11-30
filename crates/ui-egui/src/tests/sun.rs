//! The Sun and Shadows panel over the 3D view: the view control bar's sun button opens it; Cast Shadows sets the view's
//! Graphic Display Options; Play runs the time through the day, only looking, and Pause sets the moment it reached.

use super::*;
use bimcraft_core::graphics::Look;

fn shadows(h: &Harness<BimApp>) -> bool {
    Look::of_3d(&h.state().session.model).display().sun_shadows
}

#[test]
fn the_sun_panel_casts_shadows_and_plays_the_day_then_sets_the_moment_it_reached() {
    for rev in [false, true] {
        let mut h = if rev { app(BOX) } else { bimcraft(BOX) };
        shortcut(&mut h, "3D");
        assert_eq!(h.state().sheet, Sheet::View3D);
        press(&mut h, "Sun and Shadows");
        assert!(h.state().sun.open, "rev {rev}");
        // Without a place it says what it needs.
        assert!(h.query_by_label("Give the place's latitude and longitude for the sun").is_some(), "rev {rev}");
        h.state_mut().run("sun_settings", serde_json::json!({"latitude": 45.0, "longitude": 9.0, "utc_offset": 2}));
        h.run();
        assert!(h.query_by_label("Give the place's latitude and longitude for the sun").is_none());
        // Cast Shadows: the 3D view's, one undo step.
        assert!(!shadows(&h));
        pick(&mut h, Role::CheckBox, "Cast Shadows");
        assert!(shadows(&h), "rev {rev}");
        assert_eq!(h.state().session.history().last(), Some(&"Sun Settings"));
        // Play only looks: the project keeps its noon while the picture runs on into the afternoon.
        let steps = h.state().session.history().len();
        // While it plays the window repaints every frame: frames are stepped, not run till still.
        h.get_by_role_and_label(Role::Button, "Play").click();
        h.run_steps(30);
        assert!(h.state().sun.playing && h.state().sun.preview.is_some(), "rev {rev}");
        assert_eq!(h.state().session.model.sun.time, "12:00");
        assert_eq!(h.state().session.history().len(), steps, "playing is no step");
        // Pause sets where it got to.
        h.get_by_role_and_label(Role::Button, "Pause").click();
        h.run_steps(2);
        h.run();
        assert!(!h.state().sun.playing && h.state().sun.preview.is_none());
        let now = h.state().session.model.sun.time.clone();
        assert!(now.as_str() > "12:00", "rev {rev}: {now}");
        assert_eq!(h.state().session.history().len(), steps + 1);
        // The sun button again closes it.
        h.state_mut().toggle_sun_panel();
        h.run();
        assert!(!h.state().sun.open);
    }
}

/// A drawing with a compass rose turned 58.2° clockwise of the sheet's up, its letter turned with it: its path.
fn drawing_with_a_rose() -> std::path::PathBuf {
    let t = (90.0f64 - 58.2).to_radians();
    let (d, side) = ((t.cos(), t.sin()), (-t.sin(), t.cos()));
    let at = |along: f64, across: f64| (20_000.0 + d.0 * along + side.0 * across, 3000.0 + d.1 * along + side.1 * across);
    let (tip, tail, left, right) = (at(1500.0, 0.0), at(-1500.0, 0.0), at(0.0, 600.0), at(0.0, -600.0));
    let mut text = String::from("0\nSECTION\n2\nENTITIES\n");
    for (a, b) in [(tip, tail), (left, right), (tip, left), (tip, right)] {
        text.push_str(&format!("0\nLINE\n8\nNORD\n10\n{}\n20\n{}\n11\n{}\n21\n{}\n", a.0, a.1, b.0, b.1));
    }
    // The letter's point is the left of its line: its middle stands 1900 mm out along the arrow.
    let n = at(1650.0, 175.0);
    text.push_str(&format!("0\nTEXT\n8\nNORD\n10\n{}\n20\n{}\n40\n500\n1\nN\n50\n{}\n", n.0, n.1, -58.2));
    text.push_str("0\nENDSEC\n0\nEOF\n");
    let dir = std::env::temp_dir().join(format!("bimcraft-sun-rose-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("rosa.dxf");
    std::fs::write(&path, text).unwrap();
    path
}

#[test]
fn the_sun_panel_reads_true_north_off_the_drawings_compass_rose() {
    let mut h = bimcraft(BOX);
    let path = drawing_with_a_rose();
    h.state_mut().run("cad_underlay", serde_json::json!({"path": path.to_string_lossy()})).expect("it links");
    shortcut(&mut h, "3D");
    press(&mut h, "Sun and Shadows");
    assert_eq!(bimcraft_core::sun::true_north(&h.state().session.model), 0.0);
    press(&mut h, "Read from the drawing");
    let north = bimcraft_core::sun::true_north(&h.state().session.model);
    assert!((north - 58.2).abs() < 0.05, "{north}");
    assert!(h.state().status.text.contains("58.2"), "{}", h.state().status.text);
}
