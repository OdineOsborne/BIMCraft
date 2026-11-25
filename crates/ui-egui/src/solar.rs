//! The photovoltaic study in the Sun and Shadows panel: Solar Exposure runs `solar_exposure` on every roof (with a PVGIS monthly
//! radiation file the user downloaded, for the real weather; without, the clear sky, said to be an upper bound), the 3D view
//! shows it as a map of dots in their colours with a legend, and Lay Panels runs `solar_panels` on the roof selected, to a peak
//! power or as many as fit.

use bimcraft_core::model::Element;
use egui::{Color32, Context, DragValue, RichText, Ui};
use serde_json::json;

use crate::BimApp;
use crate::lang::{t, tf};

/// What the panel's photovoltaic part holds between frames.
#[derive(Default)]
pub(crate) struct Solar {
    /// The roofs' solar exposure, as `solar_exposure` last gave it.
    pub(crate) exposure: Option<Exposure>,
    /// Whether the 3D view shows it as a map, with its legend.
    pub(crate) show_map: bool,
    /// The panels' target, kWp (0: as many as fit), and what `solar_panels` last said.
    pub(crate) target_kwp: f64,
    pub(crate) panels: Option<String>,
    /// A PVGIS monthly radiation file to scale the clear sky by.
    pub(crate) pvgis: Option<std::path::PathBuf>,
}

/// A solar exposure study, for the map: each cell's [x, y, z, kWh/m² a year], their least and most, and what it says.
pub(crate) struct Exposure {
    pub(crate) cells: Vec<[f64; 4]>,
    pub(crate) range: (f64, f64),
    pub(crate) summary: String,
    pub(crate) clear_sky: bool,
}

/// What the part's buttons asked for this frame.
#[derive(Default)]
pub(crate) struct Asked {
    study: bool,
    pvgis: bool,
    lay: bool,
}

/// The colour of `k` between `lo` and `hi` on the map: blue, through green and yellow, to red.
pub(crate) fn ramp(k: f64, (lo, hi): (f64, f64)) -> Color32 {
    let t = if hi > lo { ((k - lo) / (hi - lo)).clamp(0.0, 1.0) } else { 1.0 } as f32;
    let stops: [(f32, [u8; 3]); 4] = [(0.0, [40, 70, 200]), (0.33, [40, 180, 90]), (0.66, [240, 210, 40]), (1.0, [220, 40, 30])];
    let mut c = stops[0].1;
    for w in stops.windows(2) {
        let ((a, ca), (b, cb)) = (w[0], w[1]);
        if t >= a && t <= b {
            let u = (t - a) / (b - a);
            c = std::array::from_fn(|i| (f32::from(ca[i]) + (f32::from(cb[i]) - f32::from(ca[i])) * u) as u8);
        }
    }
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], 220)
}

/// The photovoltaic part of the Sun and Shadows panel, `placed` where the project has a place for the sun.
pub(crate) fn section(ui: &mut Ui, s: &mut Solar, placed: bool) -> Asked {
    let mut asked = Asked::default();
    ui.separator();
    ui.label(RichText::new(t("Solar Exposure")).strong());
    ui.horizontal(|ui| {
        asked.study = ui.add_enabled(placed, egui::Button::new(t("Study the Roofs"))).clicked();
        asked.pvgis =
            ui.button(t("PVGIS File...")).on_hover_text(t("Monthly radiation downloaded from PVGIS, for the real weather")).clicked();
    });
    if let Some(f) = &s.pvgis {
        ui.label(format!("PVGIS: {}", f.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()));
    }
    if let Some(e) = &s.exposure {
        ui.label(&e.summary);
        if e.clear_sky {
            ui.label(RichText::new(t("Clear sky: an upper bound, not the weather")).color(crate::style::pal().error));
        }
        ui.checkbox(&mut s.show_map, t("Show Exposure Map"));
    }
    ui.label(RichText::new(t("Photovoltaic Panels")).strong());
    ui.horizontal(|ui| {
        ui.label(t("Peak Power (kWp)"));
        ui.add(DragValue::new(&mut s.target_kwp).range(0.0..=1000.0).speed(0.1));
    });
    asked.lay = ui.add_enabled(placed, egui::Button::new(t("Lay Panels on the Selected Roof"))).clicked();
    if let Some(r) = &s.panels {
        ui.label(r);
    }
    asked
}

impl BimApp {
    /// What the photovoltaic part's buttons asked, done.
    pub(crate) fn solar_asked(&mut self, ctx: &Context, asked: Asked) {
        if asked.study {
            self.study_roofs();
        }
        if asked.pvgis {
            let dialog = rfd::AsyncFileDialog::new().add_filter("PVGIS", &["csv", "txt"]);
            self.ask_file(ctx, dialog, false, |app, path| {
                app.solar.pvgis = Some(path);
                app.study_roofs();
            });
        }
        if asked.lay {
            self.lay_panels();
        }
    }

    /// `solar_exposure` on every roof, kept for the map.
    pub(crate) fn study_roofs(&mut self) {
        let mut p = json!({"cell": 500});
        if let Some(f) = &self.solar.pvgis {
            p["pvgis"] = json!(f);
        }
        let Some(r) = self.run("solar_exposure", p) else { return };
        let mut cells = Vec::new();
        let mut lines = Vec::new();
        for f in r["faces"].as_array().into_iter().flatten() {
            for c in f["grid"].as_array().into_iter().flatten() {
                let n = |k: usize| c.get(k).and_then(serde_json::Value::as_f64).unwrap_or(0.0);
                cells.push([n(0), n(1), n(2), n(3)]);
            }
            let n = |k: &str| f[k].as_f64().unwrap_or(0.0);
            lines.push(tf(
                "{}: {} kWh/m² a year, {}% of the best ({}° facing {}°)",
                &[
                    &f["roof"].to_string(),
                    &format!("{:.0}", n("kwh_m2_year")),
                    &format!("{:.0}", n("share_of_best") * 100.0),
                    &format!("{:.0}", n("tilt")),
                    &format!("{:.0}", n("azimuth")),
                ],
            ));
        }
        let range = cells.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), c| (lo.min(c[3]), hi.max(c[3])));
        let clear_sky = !r["sky"].as_str().unwrap_or_default().starts_with("PVGIS");
        self.solar.exposure = Some(Exposure { cells, range, summary: lines.join("\n"), clear_sky });
        self.solar.show_map = true;
    }

    /// `solar_panels` on the roof selected, to the target peak power (or as many as fit).
    pub(crate) fn lay_panels(&mut self) {
        let m = &self.session.model;
        let roof = self.selection.iter().copied().find(|id| matches!(m.elements.get(*id), Some(Element::Roof(_))));
        let Some(roof) = roof else {
            self.status = crate::Status { text: t("select a roof to lay the panels on").into(), error: true };
            return;
        };
        let mut p = json!({"roof": roof});
        if self.solar.target_kwp > 0.0 {
            p["target_kwp"] = json!(self.solar.target_kwp);
        }
        if let Some(f) = &self.solar.pvgis {
            p["pvgis"] = json!(f);
        }
        if let Some(r) = self.run("solar_panels", p) {
            let n = |k: &str| r[k].as_f64().unwrap_or(0.0);
            self.solar.panels = Some(tf(
                "{} panels, {} kWp, about {} kWh a year",
                &[&format!("{:.0}", n("panels")), &format!("{:.2}", n("kwp")), &format!("{:.0}", n("kwh_year"))],
            ));
        }
    }
}

/// The map of the roofs' exposure over the 3D view's picture, and its legend.
pub(crate) fn paint_map(s: &Solar, p: &egui::Painter, cam: &bimcraft_core::view3d::Camera, rect: egui::Rect, ppp: f32) {
    {
        let Some(e) = s.exposure.as_ref().filter(|_| s.show_map) else { return };
        let r = (cam.scale * 250.0 / f64::from(ppp)).clamp(1.5, 12.0) as f32;
        for c in &e.cells {
            let (x, y, _) = cam.project([c[0], c[1], c[2] + 50.0]);
            p.circle_filled(rect.min + egui::vec2(x as f32 / ppp, y as f32 / ppp), r, ramp(c[3], e.range));
        }
        let at = rect.left_bottom() + egui::vec2(12.0, -60.0);
        for k in 0..=20 {
            let x = at.x + k as f32 * 8.0;
            let colour = ramp(e.range.0 + (e.range.1 - e.range.0) * f64::from(k) / 20.0, e.range);
            p.rect_filled(egui::Rect::from_min_size(egui::pos2(x, at.y), egui::vec2(8.0, 12.0)), 0.0, colour);
        }
        let (font, ink) = (egui::FontId::proportional(11.0), crate::style::pal().text);
        p.text(at + egui::vec2(0.0, 14.0), egui::Align2::LEFT_TOP, format!("{:.0}", e.range.0), font.clone(), ink);
        p.text(at + egui::vec2(168.0, 14.0), egui::Align2::RIGHT_TOP, format!("{:.0} kWh/m²", e.range.1), font, ink);
    }
}
