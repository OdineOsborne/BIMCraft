//! The sun through commands: `sun_settings` places the project and sets its moment or study, `graphic_display_options`'s
//! `sun_shadows` casts its shadows in the 3D view, and `export`'s `sun_study` writes a study's frames.

use serde_json::{Value, json};

use crate::engine::Session;
use crate::graphics::Look;
use crate::render::Rgb;
use crate::view3d::{Camera, Scene};

fn run(s: &mut Session, id: &str, p: Value) -> Value {
    s.execute(id, &p).unwrap_or_else(|e| panic!("{id} {p}: {e}"))
}

/// A floor 20 m square with its top at Level 1, and on it a box of walls 2 m square and 3 m tall round the origin; the sun's
/// place at 45° N, 15° E on a UTC+1 clock, on the March equinox of 2026, and the 3D view casting its shadows.
fn boxed() -> Session {
    let mut s = Session::new();
    run(&mut s, "floor", json!({"boundary": [[-10000, -10000], [10000, -10000], [10000, 10000], [-10000, 10000]]}));
    run(&mut s, "wall", json!({"points": [[-1000, -1000], [1000, -1000], [1000, 1000], [-1000, 1000], [-1000, -1000]], "height": 3000}));
    run(&mut s, "sun_settings", json!({"latitude": 45, "longitude": 15, "utc_offset": 1, "date": "2026-03-20", "shadows": true}));
    s
}

/// The 3D view's picture looking straight down on the floor (north up, 40 mm a pixel), and how bright it is at plan point
/// `(x, y)` on the floor's top.
fn brightness(s: &Session) -> impl Fn(f64, f64) -> f64 + use<> {
    let cam = Camera { azimuth: -90.0, elevation: 89.0, scale: 0.025, target: [0.0, 0.0, 0.0], width: 800, height: 800, lens: None };
    let image = Scene::new(&s.model).render_in(&cam, &[], &Look::of_3d(&s.model));
    move |x: f64, y: f64| {
        let (px, py, _) = cam.project([x, y, 0.0]);
        let Rgb(r, g, b) = image.color(px, py);
        (f64::from(r) + f64::from(g) + f64::from(b)) / 3.0
    }
}

fn at(s: &mut Session, time: &str) -> impl Fn(f64, f64) -> f64 + use<> {
    run(s, "sun_settings", json!({"time": time}));
    brightness(s)
}

#[test]
fn sun_settings_place_the_project_and_say_where_the_sun_stands() {
    let mut s = Session::new();
    let r = run(&mut s, "sun_settings", json!({}));
    assert!(r["place"].is_null() && r["note"].as_str().unwrap().contains("latitude"), "{r}");
    let r = run(&mut s, "sun_settings", json!({"latitude": 45, "longitude": 15, "utc_offset": 1, "date": "2026-03-20", "time": "12:07"}));
    // The equinox's noon at 45° N: 45° up, due south, its way along -y in the project's axes and up.
    let still = &r["still"];
    assert!((still["altitude"].as_f64().unwrap() - 45.0).abs() < 0.5, "{r}");
    assert!((still["azimuth"].as_f64().unwrap() - 180.0).abs() < 2.0, "{r}");
    let toward = still["toward"].as_array().unwrap();
    assert!(toward[1].as_f64().unwrap() < -0.69 && toward[2].as_f64().unwrap() > 0.69, "{r}");
    // A study: a frame every hour from 9 to 17, each with where the sun stands.
    let r = run(&mut s, "sun_settings", json!({"study": "single_day", "from": "09:00", "to": "17:00", "interval": 60}));
    let frames = r["frames"].as_array().unwrap();
    assert_eq!(frames.len(), 9);
    assert_eq!((frames[0]["time"].as_str(), frames[8]["time"].as_str()), (Some("09:00"), Some("17:00")));
    assert!(frames.windows(2).all(|f| f[0]["azimuth"].as_f64() < f[1]["azimuth"].as_f64()), "east to west");
    // Kept in the project, saved and read back; what is out of range is refused and changes nothing.
    assert_eq!(s.model.sun.latitude, Some(45.0));
    for bad in [
        json!({"latitude": 91}),
        json!({"longitude": "x"}),
        json!({"date": "2026-02-30"}),
        json!({"time": "25:00"}),
        json!({"interval": 0}),
        json!({"study": "weekly"}),
        json!({"study": "multi_day"}),
        json!({"colour": 1}),
        json!({"utc_offset": 20}),
    ] {
        let before = s.model.clone();
        assert!(s.execute("sun_settings", &bad).is_err(), "{bad}");
        assert_eq!(*s.model, *before, "{bad}");
    }
    let file = s.model.to_json().unwrap();
    let back = crate::model::Model::read(&file).unwrap();
    assert_eq!(back.0.sun, s.model.sun);
}

#[test]
fn a_box_casts_its_shadow_west_in_the_morning_and_east_in_the_afternoon() {
    let mut s = boxed();
    let morning = at(&mut s, "08:30");
    let afternoon = at(&mut s, "15:30");
    let (west, east) = ((-3000.0, 500.0), (3000.0, 500.0));
    // In the morning the sun is east of south: the box's shadow lies west of it, and east of it the floor is in the sun.
    assert!(morning(west.0, west.1) < morning(east.0, east.1) - 20.0, "{} {}", morning(west.0, west.1), morning(east.0, east.1));
    // In the afternoon the other way round.
    assert!(afternoon(east.0, east.1) < afternoon(west.0, west.1) - 20.0, "{} {}", afternoon(east.0, east.1), afternoon(west.0, west.1));
    // Far from the box the floor is in the sun at both.
    assert!((morning(0.0, -8000.0) - morning(east.0, east.1)).abs() < 3.0);
    // Without Cast Shadows, the view is lit as it always was: west and east alike.
    run(&mut s, "graphic_display_options", json!({"sun_shadows": false}));
    let plain = brightness(&s);
    assert!((plain(west.0, west.1) - plain(east.0, east.1)).abs() < 1.0);
}

#[test]
fn true_north_turned_45_degrees_turns_the_noon_shadow_with_it() {
    let mut s = boxed();
    // At the equinox's noon at 45° N the sun stands 45° up and due south: the box's shadow reaches 3 m north of it.
    let noon = at(&mut s, "12:07");
    let (north, north_east) = ((0.0, 3000.0), (2500.0, 2500.0));
    assert!(
        noon(north.0, north.1) < noon(north_east.0, north_east.1) - 20.0,
        "{} {}",
        noon(north.0, north.1),
        noon(north_east.0, north_east.1)
    );
    // True north 45° east of project north: true south is project south-west, so the shadow falls toward project north-east.
    let site = s.model.coordinates.active.clone();
    run(&mut s, "location", json!({"name": site, "angle": 45}));
    let r = run(&mut s, "sun_settings", json!({}));
    assert_eq!(r["true_north"], json!(45.0), "{r}");
    let toward = r["still"]["toward"].as_array().unwrap();
    assert!(toward[0].as_f64().unwrap() < -0.49 && toward[1].as_f64().unwrap() < -0.49, "toward project south-west: {r}");
    let turned = brightness(&s);
    assert!(
        turned(north_east.0, north_east.1) < turned(north.0, north.1) - 20.0,
        "{} {}",
        turned(north_east.0, north_east.1),
        turned(north.0, north.1)
    );
}

#[test]
fn export_writes_a_single_days_study_as_numbered_pictures() {
    let mut s = boxed();
    run(&mut s, "sun_settings", json!({"study": "single_day", "from": "08:00", "to": "16:00", "interval": 120}));
    let dir = std::env::temp_dir().join(format!("bimcraft-sun-study-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let r = run(&mut s, "export", json!({"format": "png", "view": "{3D}", "folder": dir.to_string_lossy(), "sun_study": true}));
    let written: Vec<String> = r["written"].as_array().unwrap().iter().map(|w| w["path"].as_str().unwrap().replace('\\', "/")).collect();
    assert_eq!(written.len(), 5, "{r}");
    assert!(written[0].ends_with(" 001.png") && written[4].ends_with(" 005.png"), "{written:?}");
    assert_eq!(r["frames"][4]["time"], json!("16:00"));
    // Each frame is a picture of its own moment: the first and the last differ.
    let (a, b) = (std::fs::read(&written[0]).unwrap(), std::fs::read(&written[4]).unwrap());
    assert!(a.starts_with(b"\x89PNG") && a != b);
    let _ = std::fs::remove_dir_all(&dir);
    // Of a plan, or without a place, it is refused.
    assert!(s.execute("export", &json!({"format": "png", "view": "Level 1", "folder": "x", "sun_study": true})).is_err());
}

/// The text of `<tag>` in `kml`, as a number.
fn tag(kml: &str, tag: &str) -> f64 {
    let open = format!("<{tag}>");
    let from = kml.find(&open).unwrap() + open.len();
    kml[from..from + kml[from..].find('<').unwrap()].parse().unwrap()
}

#[test]
fn google_earth_round_trip_places_the_project_and_turns_true_north() {
    let mut s = boxed();
    let site = s.model.coordinates.active.clone();
    run(&mut s, "location", json!({"name": site, "angle": 30}));
    run(&mut s, "sun_settings", json!({"place": "44.40651, 8.93386"}));
    let dir = std::env::temp_dir().join(format!("bimcraft-kml-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let kml = dir.join("casa.kml");
    let r = run(&mut s, "kml_export", json!({"path": kml.to_string_lossy()}));
    assert_eq!(r["written"].as_array().unwrap().len(), 2, "the KML and its picture: {r}");
    assert!(std::fs::read(dir.join("casa.png")).unwrap().starts_with(b"\x89PNG"));
    let text = std::fs::read_to_string(&kml).unwrap();
    // Turned by the angle to true north, counter-clockwise as KML turns it; centred near the place.
    assert!((tag(&text, "rotation") - 30.0).abs() < 1e-6, "{text}");
    let (n, so, e, w) = (tag(&text, "north"), tag(&text, "south"), tag(&text, "east"), tag(&text, "west"));
    assert!(((n + so) / 2.0 - 44.40651).abs() < 0.01 && ((e + w) / 2.0 - 8.93386).abs() < 0.01);
    assert!(text.contains("<Polygon>") && text.contains("<href>casa.png</href>"));
    // Read back as it was, it says the same place and angle.
    let r = run(&mut s, "kml_import", json!({"path": kml.to_string_lossy()}));
    assert!((r["latitude"].as_f64().unwrap() - 44.40651).abs() < 1e-7 && (r["true_north"].as_f64().unwrap() - 30.0).abs() < 1e-6, "{r}");
    // In Google Earth the overlay is moved 100 m north and turned to 42.5°: so is the project.
    let dlat = 100_000.0 / crate::kml::EARTH * 180.0 / std::f64::consts::PI;
    let moved = text
        .replace(&format!("<north>{n:.9}</north>"), &format!("<north>{:.9}</north>", n + dlat))
        .replace(&format!("<south>{so:.9}</south>"), &format!("<south>{:.9}</south>", so + dlat))
        .replace("<rotation>30.000000</rotation>", "<rotation>42.5</rotation>");
    assert_ne!(moved, text);
    std::fs::write(&kml, &moved).unwrap();
    let r = run(&mut s, "kml_import", json!({"path": kml.to_string_lossy()}));
    assert!((r["true_north"].as_f64().unwrap() - 42.5).abs() < 1e-6, "{r}");
    assert!((crate::sun::true_north(&s.model) - 42.5).abs() < 1e-6);
    // The origin moved north by the 100 m and round the picture's middle by the turn: by more than 90 m and under 110 m here.
    let moved_m = (s.model.sun.latitude.unwrap() - 44.40651) / dlat * 100.0;
    assert!(moved_m > 0.0 && (moved_m - 100.0).abs() < 25.0, "{moved_m}");
    // Scaled in Google Earth, it is refused and changes nothing.
    let scaled = text.replace(&format!("<north>{n:.9}</north>"), &format!("<north>{:.9}</north>", n + (n - so) * 0.2));
    std::fs::write(&kml, scaled).unwrap();
    let before = s.model.clone();
    let e = s.execute("kml_import", &json!({"path": kml.to_string_lossy()})).unwrap_err();
    assert!(e.contains("scaled"), "{e}");
    assert_eq!(*s.model, *before);
    // A KMZ goes there and back the same way.
    let kmz = dir.join("casa.kmz");
    run(&mut s, "kml_export", json!({"path": kmz.to_string_lossy()}));
    assert!(std::fs::read(&kmz).unwrap().starts_with(b"PK"));
    let r = run(&mut s, "kml_import", json!({"path": kmz.to_string_lossy()}));
    assert!((r["true_north"].as_f64().unwrap() - 42.5).abs() < 1e-6, "{r}");
    // A garbled file is refused, never a crash.
    std::fs::write(&kml, "<kml><GroundOverlay><LatLonBox><north>a").unwrap();
    assert!(s.execute("kml_import", &json!({"path": kml.to_string_lossy()})).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_place_is_pasted_as_google_maps_copies_it_and_italy_keeps_romes_clock() {
    let mut s = Session::new();
    let r = run(&mut s, "sun_settings", json!({"place": "44°24'23.4\"N 8°56'01.9\"E", "date": "2026-07-01", "time": "12:00"}));
    assert!((s.model.sun.latitude.unwrap() - 44.40650).abs() < 1e-4, "{r}");
    assert_eq!(r["place"]["time_zone"], json!("Europe/Rome"));
    assert_eq!(r["place"]["utc_offset"], json!(2.0), "summer time in July");
    assert!(r["place"]["maps"].as_str().unwrap().starts_with("https://www.google.com/maps/@44.40"));
    let r = run(&mut s, "sun_settings", json!({"date": "2026-01-15"}));
    assert_eq!(r["place"]["utc_offset"], json!(1.0), "winter time in January");
    let r = run(&mut s, "sun_settings", json!({"utc_offset": -3}));
    assert_eq!(r["place"]["time_zone"], json!("UTC-3"));
    assert!(s.execute("sun_settings", &json!({"place": "nowhere"})).is_err());
    assert!(s.execute("sun_settings", &json!({"place": "44, 8", "latitude": 1})).is_err());
    assert!(s.execute("sun_settings", &json!({"time_zone": "Mars/Olympus"})).is_err());
}
