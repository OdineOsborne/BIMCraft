//! The photovoltaic study through commands: `solar_exposure` on roof faces (the south slope takes more than the north, a tall
//! wall shades a flat roof, PVGIS's months scale the clear sky), `solar_panels` laid on a slope and in rows on a flat roof, sized
//! by count, peak power or energy, scheduled and written to IFC as `IfcSolarDevice`s.

use serde_json::{Value, json};

use crate::engine::Session;
use crate::solar;

fn run(s: &mut Session, id: &str, p: Value) -> Value {
    s.execute(id, &p).unwrap_or_else(|e| panic!("{id} {p}: {e}"))
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("{v} is no number"))
}

/// A house 16 x 10 m of walls 3 m tall, a hipped roof over it sloping 30°, at 45° N 9° E.
fn house() -> (Session, u64) {
    let mut s = Session::new();
    run(&mut s, "wall", json!({"points": [[0, 0], [16000, 0], [16000, 10000], [0, 10000]], "closed": true, "height": 3000}));
    let roof = run(&mut s, "roof", json!({"level": "Level 2", "slope": 30}))["id"].as_u64().unwrap();
    run(&mut s, "sun_settings", json!({"latitude": 45, "longitude": 9}));
    (s, roof)
}

#[test]
fn the_clear_sky_and_the_rows_spacing_are_the_published_formulas() {
    // Overhead, an air mass of 1: 1353 × 0.7. At 30° up, Kasten and Young's air mass is 1.994.
    let (dni, dhi, ghi) = solar::clear_sky(90.0);
    assert!((dni - 947.1).abs() < 0.5 && (dhi - 94.71).abs() < 0.1 && (ghi - dni - dhi).abs() < 1e-6, "{dni} {dhi} {ghi}");
    assert!((solar::clear_sky(30.0).0 - 765.5).abs() < 1.5, "{:?}", solar::clear_sky(30.0));
    assert_eq!(solar::clear_sky(-1.0), (0.0, 0.0, 0.0));
    // 1722 mm panels at 35° at 45° N: the winter noon sun 21.56° up, a gap of 1722 sin 35° / tan 21.56° = 2500 mm.
    let (gap, pitch) = solar::row_spacing(1722.0, 35.0, 45.0).unwrap();
    assert!((gap - 2500.0).abs() < 5.0 && (pitch - (1722.0 * 35f64.to_radians().cos() + gap)).abs() < 1e-9, "{gap} {pitch}");
    assert!(solar::row_spacing(1722.0, 35.0, 70.0).is_none(), "past the polar circle the winter sun never clears a row");
}

#[test]
fn pvgis_monthly_radiation_is_read_and_averaged_over_its_years() {
    let mut text =
        String::from("Latitude (decimal degrees):\t44.406\nLongitude (decimal degrees):\t8.934\nRadiation database:\tPVGIS-SARAH3\n\n");
    text.push_str("year\t\tmonth\t\tH(h)_m\n");
    for (year, k) in [(2019, 1.0), (2020, 3.0)] {
        for month in 1..=12 {
            text.push_str(&format!("{year}\t\t{month}\t\t{}\n", 10.0 * f64::from(month) + k));
        }
    }
    text.push_str("\nH(h)_m: Irradiation on horizontal plane (kWh/m2/mo)\n");
    let months = solar::read_pvgis(&text).unwrap();
    assert_eq!(months[0], 12.0);
    assert_eq!(months[11], 122.0);
    let twelve: String = (1..=12).map(|k| format!("{k}\n")).collect();
    assert_eq!(solar::read_pvgis(&twelve).unwrap()[11], 12.0);
    for bad in ["", "year\tmonth\tH(h)_m\n2019\t1\t50\n", "H(h)_m\n1\t2\n", "1\n2\n3", "year\tmonth\tH(h)_m\n2019\t13\t1e9\n"] {
        assert!(solar::read_pvgis(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn the_south_slope_takes_more_sun_than_the_north_and_pvgis_scales_it() {
    let (mut s, roof) = house();
    let r = run(&mut s, "solar_exposure", json!({"roofs": [roof], "cell": 1000}));
    assert!(r["sky"].as_str().unwrap().contains("upper bound"), "{}", r["sky"]);
    let faces = r["faces"].as_array().unwrap();
    assert_eq!(faces.len(), 4, "a hipped roof's four slopes: {r}");
    let facing = |az: f64| faces.iter().find(|f2| (f(&f2["azimuth"]) - az).abs() < 1.0).unwrap_or_else(|| panic!("no face at {az}: {r}"));
    let (south, north) = (facing(180.0), facing(0.0));
    assert!((f(&south["tilt"]) - 30.0).abs() < 0.5, "{south}");
    assert!(f(&south["kwh_m2_year"]) > 1.4 * f(&north["kwh_m2_year"]), "south {} north {}", south["kwh_m2_year"], north["kwh_m2_year"]);
    assert!(f(&south["share_of_best"]) > 0.95 && f(&south["share_of_best"]) <= 1.01, "{south}");
    // The best plane at 45° N faces south at some 35° to 45°.
    let best = &r["best"];
    assert!(f(&best["azimuth"]) == 180.0 && (25.0..=50.0).contains(&f(&best["tilt"])), "{best}");
    assert!(south["grid"].as_array().unwrap().len() as f64 >= f(&south["area_m2"]) * 0.5, "a cell a square metre");
    // PVGIS's months, each half the clear sky's on the level: everything halves.
    let flat_clear: Vec<f64> = south["monthly_kwh_m2"].as_array().unwrap().iter().map(f).collect();
    assert_eq!(flat_clear.len(), 12);
    let r2 = run(
        &mut s,
        "solar_exposure",
        json!({"roofs": [roof], "cell": 1000, "monthly": [40, 55, 95, 125, 160, 170, 180, 155, 110, 75, 45, 35]}),
    );
    assert!(r2["sky"].as_str().unwrap().contains("PVGIS"));
    assert!(f(&r2["faces"][0]["kwh_m2_year"]) < f(&r["faces"][0]["kwh_m2_year"]), "real weather gives less than the clear sky");
    assert!(s.execute("solar_exposure", &json!({"monthly": [1, 2]})).is_err());
    assert!(s.execute("solar_exposure", &json!({"pvgis": "/nonexistent.csv"})).is_err());
}

#[test]
fn a_tall_wall_shades_the_flat_roof_beside_it_and_a_flat_roof_under_pvgis_takes_its_months() {
    let mut s = Session::new();
    run(&mut s, "wall", json!({"points": [[0, 0], [10000, 0], [10000, 10000], [0, 10000]], "closed": true, "height": 3000}));
    run(&mut s, "roof", json!({"level": "Level 2", "boundary": [[0, 0], [10000, 0], [10000, 10000], [0, 10000]], "slope": 0}));
    run(&mut s, "sun_settings", json!({"latitude": 45, "longitude": 9}));
    // On the level, PVGIS's months are what an unshaded flat roof takes: 600 kWh/m² for fifty each.
    let r = run(&mut s, "solar_exposure", json!({"cell": 1000, "monthly": [50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50, 50]}));
    let face = &r["faces"][0];
    assert!(f(&face["tilt"]) < 0.5);
    assert!((f(&face["kwh_m2_year"]) - 600.0).abs() < 1.0, "{face}");
    // A wall 12 m tall along the roof's south edge: the cells by it lose their sun, those at the north edge keep it.
    run(&mut s, "wall", json!({"points": [[0, -300], [10000, -300]], "height": 12000}));
    let r = run(&mut s, "solar_exposure", json!({"cell": 1000}));
    let grid = r["faces"][0]["grid"].as_array().unwrap();
    let at = |y: f64| grid.iter().filter(|c| (f(&c[1]) - y).abs() < 1.0).map(|c| f(&c[3])).sum::<f64>();
    assert!(at(500.0) < 0.6 * at(9500.0), "by the wall {} against far from it {}", at(500.0), at(9500.0));
}

#[test]
fn panels_are_laid_on_the_south_slope_sized_by_count_peak_power_or_energy_and_scheduled() {
    let (mut s, roof) = house();
    // As many as fit, without laying them.
    let all = run(&mut s, "solar_panels", json!({"roof": roof, "cell": 1000, "dry_run": true}));
    assert!(f(&all["panels"]) >= 14.0, "{all}");
    assert!(all.get("ids").is_none());
    // 7 panels of 430 Wp make 3.01 kWp, 14 make 6.02; about 4.5 m² of module a kWp.
    for (target, n) in [(3.0, 7.0), (6.0, 14.0)] {
        let r = run(&mut s, "solar_panels", json!({"roof": roof, "cell": 1000, "target_kwp": target, "dry_run": true}));
        assert_eq!(f(&r["panels"]), n, "{r}");
        assert!((f(&r["kwp"]) - n * 0.43).abs() < 1e-9, "{r}");
        assert!((f(&r["module_m2_per_kwp"]) - 4.54).abs() < 0.01, "{r}");
    }
    // By the energy: enough panels to make 5000 kWh a year, and no more.
    let r = run(&mut s, "solar_panels", json!({"roof": roof, "cell": 1000, "target_kwh": 5000, "dry_run": true}));
    let one = f(&r["kwh_year"]) / f(&r["panels"]);
    assert!(f(&r["kwh_year"]) >= 5000.0 && f(&r["kwh_year"]) - one < 5000.0, "{r}");
    // Laid: 14 components of the Solar Panel family on the roof's face, tilted with it, each its yearly energy.
    let r = run(&mut s, "solar_panels", json!({"roof": roof, "cell": 1000, "count": 14}));
    let ids = r["ids"].as_array().unwrap();
    assert_eq!(ids.len(), 14);
    let id = ids[0].as_u64().unwrap();
    let Some(crate::model::Element::Component(c)) = s.model.elements.get(id) else { panic!("no panel") };
    let placed = s.model.component_placement(c);
    assert!((placed.axes[2][2] - 30f64.to_radians().cos()).abs() < 1e-3, "tilted with the slope: {:?}", placed.axes);
    assert!(placed.axes[2][1] < -0.4, "facing south: {:?}", placed.axes);
    let total: f64 = r["kwh_year"].as_f64().unwrap();
    // Under a clear sky every day (an upper bound: real weather at 45° N gives some 1300 kWh a kWp), 1500 to 2100 kWh a kWp.
    let per_kwp = total / f(&r["kwp"]);
    assert!((1500.0..2100.0).contains(&per_kwp), "{per_kwp} kWh/kWp: {r}");
    // Its schedule: 14 panels, their peak power and energy totalled.
    let table = run(&mut s, "schedule", json!({"name": r["schedule"]["name"]}));
    assert_eq!(
        table["elements"].as_array().map(|e| e.iter().flat_map(|x| x.as_array().cloned().unwrap_or_default()).count()),
        Some(14),
        "{table}"
    );
    // IFC: each an IfcSolarDevice of type SOLARPANEL.
    let ifc = crate::ifc::export(&s.model);
    assert_eq!(ifc.lines().filter(|l| l.contains("=IFCSOLARDEVICE(")).count(), 14);
    assert!(ifc.contains(".SOLARPANEL."));
}

#[test]
fn on_a_flat_roof_panels_stand_in_rows_spaced_for_the_winter_noon() {
    let mut s = Session::new();
    run(&mut s, "wall", json!({"points": [[0, 0], [12000, 0], [12000, 12000], [0, 12000]], "closed": true, "height": 3000}));
    let roof =
        run(&mut s, "roof", json!({"level": "Level 2", "boundary": [[0, 0], [12000, 0], [12000, 12000], [0, 12000]], "slope": 0}))["id"]
            .as_u64()
            .unwrap();
    run(&mut s, "sun_settings", json!({"latitude": 45, "longitude": 9}));
    let r = run(&mut s, "solar_panels", json!({"roof": roof, "cell": 1000, "tilt": 35}));
    assert!(r["flat"].as_bool().unwrap(), "{r}");
    let rows = &r["rows"];
    assert!((f(&rows["gap"]) - 2500.0).abs() < 5.0 && f(&rows["azimuth"]) == 180.0, "{rows}");
    let n = r["ids"].as_array().unwrap().len();
    assert!(n >= 6, "{r}");
    // Each tilted 35° and facing south, on a reference plane of its row.
    let id = r["ids"][0].as_u64().unwrap();
    let Some(crate::model::Element::Component(c)) = s.model.elements.get(id) else { panic!("no panel") };
    let placed = s.model.component_placement(c);
    assert!((placed.axes[2][2] - 35f64.to_radians().cos()).abs() < 1e-3 && placed.axes[2][1] < -0.5, "{:?}", placed.axes);
    // Turned 45° from true north, the rows turn with it: still facing true south.
    let site = s.model.coordinates.active.clone();
    run(&mut s, "location", json!({"name": site, "angle": 45}));
    let r = run(&mut s, "solar_panels", json!({"roof": roof, "cell": 1000, "tilt": 35, "dry_run": true}));
    assert!(f(&r["panels"]) >= 1.0, "{r}");
}
