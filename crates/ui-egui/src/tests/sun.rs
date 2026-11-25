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
