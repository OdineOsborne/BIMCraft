//! The Sun panel over the 3D view (the view control bar's Sun button), as Edificius's Shadows and Lights and Revit's Sun Settings:
//! Cast Shadows on or off; the project's place, typed or pasted as Google Maps copies it (or in degrees, minutes and seconds),
//! Open in Google Maps (the system's browser goes there, never the app), and Google Earth's round trip (`kml_export`,
//! `kml_import`); the clock (Europe/Rome's or hours ahead of UTC); the date and the time of day each with a slider, and Play, which
//! runs the time through the day. Dragging or playing only looks (`Shown::sun`, the picture lit at that moment, nothing changed);
//! letting go, or Pause, sets it with `sun_settings`, one undo step.

use bimcraft_core::model::Element;
use bimcraft_core::sun::{self, Day, Moment};
use egui::{Context, DragValue, OpenUrl, Slider, TextEdit};
use serde_json::json;

use crate::lang::t;
use crate::{BimApp, Sheet};

/// How many minutes of the day go by in a second of Play.
const PLAY_SPEED: f64 = 120.0;

/// The panel's state: whether it shows, the moment it is looking at before it sets it, and whether it is playing.
#[derive(Default)]
pub(crate) struct SunPanel {
    pub(crate) open: bool,
    /// The moment shown while a slider is dragged or the day plays; none, the project's own.
    pub(crate) preview: Option<Moment>,
    pub(crate) playing: bool,
    /// Where Play is in the day, minutes, between frames.
    clock: f64,
    /// The place as it is being typed or pasted.
    pub(crate) typed: Option<String>,
}

impl BimApp {
    /// Whether the 3D view the 3D tab shows casts the sun's shadows.
    fn sun_shadows_now(&self) -> bool {
        let m = &self.session.model;
        matches!(self.active_3d().and_then(|v| m.elements.get(v)), Some(Element::View3D(v)) if v.display.sun_shadows)
    }

    /// The Sun panel: opened and closed by the view control bar's Sun button.
    pub(crate) fn toggle_sun_panel(&mut self) {
        self.sun.open = !self.sun.open;
        if !self.sun.open {
            self.stop_sun();
        }
    }

    /// Play stopped, the moment it reached set.
    fn stop_sun(&mut self) {
        if let Some(at) = self.sun.preview.take() {
            self.set_sun_moment(at);
        }
        self.sun.playing = false;
    }

    fn set_sun_moment(&mut self, at: Moment) {
        self.run("sun_settings", json!({"date": at.day.text(), "time": sun::clock(at.minutes)}));
    }

    pub(crate) fn sun_window(&mut self, ctx: &Context) {
        if !self.sun.open || self.sheet != Sheet::View3D {
            if self.sun.playing {
                self.stop_sun();
            }
            return;
        }
        let m = std::sync::Arc::clone(&self.session.model);
        let settings = m.sun.clone();
        let now =
            self.sun.preview.or_else(|| settings.still()).unwrap_or(Moment { day: Day { year: 2026, month: 6, day: 21 }, minutes: 720 });
        if self.sun.playing {
            // Through the study's hours (the day's light from 6 to 20 for a still), round again past its end.
            let (from, to) = match settings.study {
                sun::Study::Still => (360.0, 1200.0),
                _ => (f64::from(sun::minutes(&settings.from).unwrap_or(360)), f64::from(sun::minutes(&settings.to).unwrap_or(1200))),
            };
            let dt = ctx.input(|i| f64::from(i.stable_dt)).min(0.25);
            self.sun.clock = if self.sun.clock < from || self.sun.clock >= to { from } else { self.sun.clock + dt * PLAY_SPEED };
            self.sun.preview = Some(Moment { minutes: (self.sun.clock.round() as u32).min(1440), ..now });
            ctx.request_repaint();
        }
        let (mut shadows, was_shadows) = (self.sun_shadows_now(), self.sun_shadows_now());
        let place = sun::place(&m);
        let shown_place = place.map_or_else(String::new, |(lat, lon)| format!("{lat:.6}, {lon:.6}"));
        let mut typed = self.sun.typed.clone().unwrap_or_else(|| shown_place.clone());
        let (mut rome, mut offset) = match place.map(|(lat, lon)| settings.zone(lat, lon)) {
            Some(sun::Zone::Rome) => (true, 1.0),
            Some(sun::Zone::Fixed(h)) => (false, h),
            None => (settings.time_zone.is_some() || settings.utc_offset.is_none(), settings.utc_offset.unwrap_or(1.0)),
        };
        let (was_rome, was_offset) = (rome, offset);
        let (mut set_place, mut maps, mut earth_out, mut earth_in) = (false, false, false, false);
        // True north: the active location's angle, typed here or read off the compass roses of the drawing under the plan.
        let was_north = sun::true_north(&m);
        let mut north = was_north;
        let (mut set_north, mut read_north) = (false, false);
        let has_drawing = m.elements.values().any(|e| matches!(e, Element::Underlay(_)));
        let mut day_of_year = (now.day.number() - Day { year: now.day.year, month: 1, day: 1 }.number() + 1) as u32;
        let year_days =
            (Day { year: now.day.year, month: 12, day: 31 }.number() - Day { year: now.day.year, month: 1, day: 1 }.number() + 1) as u32;
        let mut minutes = now.minutes;
        let (mut play, mut done_dragging, mut dragging) = (false, false, false);
        let mut solar_asked = crate::solar::Asked::default();
        let mut open = true;
        egui::Window::new(t("Sun and Shadows"))
            .id(egui::Id::new("sun-panel"))
            .open(&mut open)
            .resizable(false)
            .collapsible(true)
            .default_pos(self.view_rect.right_top() + egui::vec2(-300.0, 40.0))
            .show(ctx, |ui| {
                ui.checkbox(&mut shadows, t("Cast Shadows")).on_hover_text(t("Lit by the sun, each surface casting its shadow"));
                ui.separator();
                ui.label(t("Place (latitude, longitude)"));
                let r = ui
                    .add_sized([260.0, 20.0], TextEdit::singleline(&mut typed).hint_text("44.40651, 8.93386"))
                    .on_hover_text(t("Paste what Google Maps copies on a right click, or degrees, minutes and seconds"));
                set_place = r.lost_focus() && typed.trim() != shown_place;
                ui.horizontal(|ui| {
                    ui.label(t("True north"));
                    let r = ui
                        .add(DragValue::new(&mut north).range(0.0..=360.0).speed(0.5).max_decimals(2).suffix("°"))
                        .on_hover_text(t("Degrees from project north to true north, clockwise"));
                    set_north = r.drag_stopped() || (r.changed() && !r.dragged());
                    read_north = ui
                        .add_enabled(has_drawing, egui::Button::new(t("Read from the drawing")))
                        .on_hover_text(t("Takes true north from the compass roses of the drawing under the plan"))
                        .clicked();
                });
                ui.horizontal(|ui| {
                    maps = ui.add_enabled(place.is_some(), egui::Button::new(t("Open in Google Maps"))).clicked();
                    earth_out = ui.button(t("Export to Google Earth...")).clicked();
                    earth_in = ui.button(t("Place from Google Earth...")).clicked();
                });
                ui.horizontal(|ui| {
                    ui.checkbox(&mut rome, t("Italian time (CET/CEST)"));
                    ui.add_enabled_ui(!rome, |ui| {
                        ui.label(t("Hours from UTC"));
                        ui.add(DragValue::new(&mut offset).range(-12.0..=14.0).speed(0.5));
                    });
                });
                if place.is_none() {
                    ui.label(t("Give the place's latitude and longitude for the sun"));
                }
                ui.separator();
                ui.label(format!(
                    "{}: {}",
                    t("Date"),
                    Day::from_number(Day { year: now.day.year, month: 1, day: 1 }.number() + i64::from(day_of_year) - 1).text()
                ));
                let r = ui.add(Slider::new(&mut day_of_year, 1..=year_days).text(t("Day")));
                dragging |= r.dragged();
                done_dragging |= r.drag_stopped() || (r.changed() && !r.dragged());
                let r =
                    ui.add(Slider::new(&mut minutes, 0..=1440).step_by(5.0).custom_formatter(|v, _| sun::clock(v as u32)).text(t("Time")));
                dragging |= r.dragged();
                done_dragging |= r.drag_stopped() || (r.changed() && !r.dragged());
                solar_asked = crate::solar::section(ui, &mut self.solar, place.is_some());
                ui.horizontal(|ui| {
                    let label = if self.sun.playing { t("Pause") } else { t("Play") };
                    play = ui.button(label).on_hover_text(t("Runs the time through the day")).clicked();
                    if let Some(p) = place.and_then(|_| sun::position_at(&m, now)) {
                        ui.label(format!("{} {:.1}°  {} {:.1}°", t("Altitude"), p.altitude, t("Azimuth"), p.azimuth));
                    }
                });
            });
        if shadows != was_shadows {
            let view = self.active_3d().map_or_else(|| json!("{3D}"), |id| json!(id));
            self.run("sun_settings", json!({"shadows": shadows, "view": view}));
        }
        self.sun.typed = Some(typed.clone()).filter(|t| *t != shown_place && !set_place);
        if set_place && self.run("sun_settings", json!({"place": typed.trim()})).is_some() {
            self.sun.typed = None;
        }
        if set_north && (north - was_north).abs() > 1e-9 {
            self.run("location", json!({"name": m.coordinates.active, "angle": north}));
        }
        if read_north && let Some(r) = self.run("cad_north", json!({"apply": true})) {
            let angle = r["angle"].as_f64().unwrap_or_default();
            let roses = r["roses"].as_array().map_or(0, Vec::len).to_string();
            let text = crate::lang::tf("True north {}°, read from {} compass roses", &[&format!("{angle:.1}"), &roses]);
            self.status = crate::Status { text, error: false };
        }
        if rome != was_rome || (!rome && offset != was_offset) {
            let clock = if rome {
                json!({"time_zone": "Europe/Rome", "utc_offset": null})
            } else {
                json!({"time_zone": null, "utc_offset": offset})
            };
            self.run("sun_settings", clock);
        }
        if let Some((lat, lon)) = place.filter(|_| maps) {
            ctx.open_url(OpenUrl::new_tab(sun::maps_url(lat, lon)));
        }
        if earth_out {
            let dialog = rfd::AsyncFileDialog::new()
                .add_filter("Google Earth (KMZ)", &["kmz"])
                .add_filter("KML", &["kml"])
                .set_file_name("plan.kmz");
            self.ask_file(ctx, dialog, true, |app, path| {
                if app.run("kml_export", json!({"path": path})).is_some() {
                    app.status = crate::Status { text: crate::lang::tf("Written {}", &[&path.display().to_string()]), error: false };
                }
            });
        }
        if earth_in {
            let dialog = rfd::AsyncFileDialog::new().add_filter("Google Earth (KML, KMZ)", &["kml", "kmz"]);
            self.ask_file(ctx, dialog, false, |app, path| {
                app.run("kml_import", json!({"path": path}));
            });
        }
        let picked =
            Moment { day: Day::from_number(Day { year: now.day.year, month: 1, day: 1 }.number() + i64::from(day_of_year) - 1), minutes };
        if dragging && !self.sun.playing {
            self.sun.preview = Some(picked);
        } else if done_dragging && !self.sun.playing {
            self.sun.preview = None;
            self.set_sun_moment(picked);
        }
        if play {
            if self.sun.playing {
                self.stop_sun();
            } else {
                self.sun.playing = true;
                self.sun.clock = f64::from(now.minutes);
            }
        }
        self.solar_asked(ctx, solar_asked);
        if !open {
            self.sun.open = false;
            self.stop_sun();
        }
    }
}
