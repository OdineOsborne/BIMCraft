//! The sun: where it stands in the sky over the project's place at a date and a time, and the project's Sun Settings (Revit's):
//! a still moment, a single day's study or a study over many days, each a list of moments ([`Sun::frames`]). The 3D view casts
//! shadows from it where its Graphic Display Options say ([`crate::view3d::DisplayOptions::sun_shadows`]); area: [views and
//! graphics](../../../docs/areas/views-and-graphics.md#sun-and-shadows).
//!
//! The position is NOAA's Solar Calculator's (Global Monitoring Laboratory, "General Solar Position Calculations" and the
//! spreadsheet NOAA_Solar_Calculations_day.xls), which takes its formulas from Jean Meeus, *Astronomical Algorithms* (2nd ed.,
//! 1998), chapters 25 (the sun's coordinates, low accuracy) and 28 (the equation of time): good to about a hundredth of a degree
//! for the years 1800 to 2100, with the atmosphere's refraction NOAA adds near the horizon.

use serde::{Deserialize, Serialize};

use crate::view3d::P3;

/// The most frames a study makes: a year of days at every quarter of an hour is far more than anyone animates.
pub const MAX_FRAMES: usize = 2000;

/// What a study is, as Revit's Sun Settings name them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Study {
    /// One moment: `date` at `time`.
    #[default]
    Still,
    /// One day, `date`, from `from` to `to` every `interval` minutes.
    SingleDay,
    /// Every `days` days from `date` to `end_date`, each from `from` to `to` every `interval` minutes.
    MultiDay,
}

impl Study {
    pub fn name(self) -> &'static str {
        match self {
            Study::Still => "still",
            Study::SingleDay => "single_day",
            Study::MultiDay => "multi_day",
        }
    }
}

/// The project's place under the sun and its Sun Settings: the place's `latitude` and `longitude` (degrees, north and east
/// positive) and its clock, as Revit's Location dialog has them, apart from the shared coordinates; and the study. Dates are
/// `YYYY-MM-DD`, times `HH:MM` on the place's clock. The clock is `utc_offset` hours ahead of UTC where it is given (summer
/// time and all); else its `time_zone`'s rules ([`TIME_ZONES`]); else, for a place in Italy, Europe/Rome's; else UTC.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sun {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latitude: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub longitude: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub utc_offset: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_zone: Option<String>,
    #[serde(default)]
    pub study: Study,
    #[serde(default = "midsummer")]
    pub date: String,
    #[serde(default = "noon")]
    pub time: String,
    #[serde(default = "nine")]
    pub from: String,
    #[serde(default = "five")]
    pub to: String,
    /// Minutes between frames, 1 to 720.
    #[serde(default = "hour")]
    pub interval: u32,
    /// A multi-day study's last day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// Days between a multi-day study's days, 1 to 366.
    #[serde(default = "one_day")]
    pub days: u32,
}

fn midsummer() -> String {
    "2026-06-21".into()
}
fn noon() -> String {
    "12:00".into()
}
fn nine() -> String {
    "09:00".into()
}
fn five() -> String {
    "17:00".into()
}
fn hour() -> u32 {
    60
}
fn one_day() -> u32 {
    1
}

impl Default for Sun {
    fn default() -> Sun {
        Sun {
            latitude: None,
            longitude: None,
            utc_offset: None,
            time_zone: None,
            study: Study::Still,
            date: midsummer(),
            time: noon(),
            from: nine(),
            to: five(),
            interval: hour(),
            end_date: None,
            days: one_day(),
        }
    }
}

/// A day, as the calendar has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Day {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

impl Day {
    /// `YYYY-MM-DD`, a real day of a year from 1800 to 2200.
    pub fn parse(s: &str) -> Result<Day, String> {
        let bad = || format!("`{s}` is no date: give it as YYYY-MM-DD, a year from 1800 to 2200");
        let parts: Vec<&str> = s.trim().split('-').collect();
        let [y, m, d] = parts.as_slice() else { return Err(bad()) };
        let (year, month, day) =
            (y.parse::<i32>().map_err(|_| bad())?, m.parse::<u32>().map_err(|_| bad())?, d.parse::<u32>().map_err(|_| bad())?);
        if !(1800..=2200).contains(&year) || !(1..=12).contains(&month) || day < 1 || day > days_in(year, month) {
            return Err(bad());
        }
        Ok(Day { year, month, day })
    }

    /// Days since 1970-01-01 (Howard Hinnant's `days_from_civil`).
    pub fn number(self) -> i64 {
        let y = i64::from(self.year) - i64::from(self.month <= 2);
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let m = i64::from(self.month);
        let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + i64::from(self.day) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146097 + doe - 719468
    }

    /// The day `n` days since 1970-01-01 (`civil_from_days`).
    pub fn from_number(n: i64) -> Day {
        let z = n + 719468;
        let era = z.div_euclid(146097);
        let doe = z - era * 146097;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        Day { year: (yoe + era * 400 + i64::from(month <= 2)) as i32, month, day }
    }

    pub fn text(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

fn days_in(year: i32, month: u32) -> u32 {
    match month {
        4 | 6 | 9 | 11 => 30,
        2 if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 => 29,
        2 => 28,
        _ => 31,
    }
}

/// `HH:MM`, minutes from midnight (24:00 is the day's end).
pub fn minutes(s: &str) -> Result<u32, String> {
    let bad = || format!("`{s}` is no time: give it as HH:MM, from 00:00 to 24:00");
    let (h, m) = s.trim().split_once(':').ok_or_else(bad)?;
    let (h, m) = (h.parse::<u32>().map_err(|_| bad())?, m.parse::<u32>().map_err(|_| bad())?);
    if m >= 60 || h > 24 || (h == 24 && m > 0) {
        return Err(bad());
    }
    Ok(h * 60 + m)
}

/// Minutes from midnight as `HH:MM`.
pub fn clock(minutes: u32) -> String {
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

/// One moment of a study: a day and the minutes from its midnight on the place's clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    pub day: Day,
    pub minutes: u32,
}

/// Where the sun stands: degrees above the horizon (refraction included, negative under it) and from true north, clockwise.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Position {
    pub altitude: f64,
    pub azimuth: f64,
}

impl Sun {
    /// Whatever is wrong with it, said so it can be put right.
    pub fn check(&self) -> Result<(), String> {
        if let Some(lat) = self.latitude
            && !(lat.is_finite() && (-90.0..=90.0).contains(&lat))
        {
            return Err(format!("the sun's latitude is {lat}; give degrees from -90 (south) to 90 (north)"));
        }
        if let Some(lon) = self.longitude
            && !(lon.is_finite() && (-180.0..=180.0).contains(&lon))
        {
            return Err(format!("the sun's longitude is {lon}; give degrees from -180 (west) to 180 (east)"));
        }
        if let Some(h) = self.utc_offset
            && !(h.is_finite() && (-12.0..=14.0).contains(&h))
        {
            return Err(format!("the sun's utc_offset is {h}; give hours ahead of UTC, -12 to 14"));
        }
        if let Some(z) = &self.time_zone
            && !TIME_ZONES.contains(&z.as_str())
        {
            return Err(format!("the sun's time zone `{z}` isn't one this knows: {}; or give `utc_offset`", TIME_ZONES.join(", ")));
        }
        Day::parse(&self.date)?;
        for t in [&self.time, &self.from, &self.to] {
            minutes(t)?;
        }
        if !(1..=720).contains(&self.interval) {
            return Err(format!("the sun study's interval is {} minutes; give 1 to 720", self.interval));
        }
        if !(1..=366).contains(&self.days) {
            return Err(format!("the sun study's days are {}; give 1 to 366 days between its days", self.days));
        }
        if let Some(end) = &self.end_date {
            Day::parse(end)?;
        }
        if self.study != Study::Still && minutes(&self.to)? < minutes(&self.from)? {
            return Err(format!("the sun study runs from {} to {}: its end is before its start", self.from, self.to));
        }
        if self.study == Study::MultiDay {
            let end = self.end_date.as_deref().ok_or("a multi-day sun study needs its `end_date`")?;
            if Day::parse(end)? < Day::parse(&self.date)? {
                return Err(format!("the sun study runs from {} to {end}: its last day is before its first", self.date));
            }
        }
        let n = self.count();
        if n > MAX_FRAMES {
            return Err(format!("the sun study makes {n} frames, past the {MAX_FRAMES} it may; widen its interval or its days"));
        }
        Ok(())
    }

    /// The place's latitude and longitude, where both are given.
    pub fn place(&self) -> Option<(f64, f64)> {
        Some((self.latitude?, self.longitude?))
    }

    /// The moment a still picture shows: `date` at `time`.
    pub fn still(&self) -> Option<Moment> {
        Some(Moment { day: Day::parse(&self.date).ok()?, minutes: minutes(&self.time).ok()? })
    }

    fn times(&self) -> Vec<u32> {
        let (Ok(a), Ok(b)) = (minutes(&self.from), minutes(&self.to)) else { return Vec::new() };
        let step = self.interval.max(1) as usize;
        (a..=b).step_by(step).collect()
    }

    fn day_list(&self) -> Vec<Day> {
        let Ok(first) = Day::parse(&self.date) else { return Vec::new() };
        match self.study {
            Study::MultiDay => {
                let Some(last) = self.end_date.as_deref().and_then(|e| Day::parse(e).ok()) else { return Vec::new() };
                (first.number()..=last.number()).step_by(self.days.max(1) as usize).take(MAX_FRAMES + 1).map(Day::from_number).collect()
            }
            _ => vec![first],
        }
    }

    /// How many frames its study makes.
    pub fn count(&self) -> usize {
        match self.study {
            Study::Still => 1,
            _ => self.day_list().len().saturating_mul(self.times().len()),
        }
    }

    /// The moments its study shows, in order: one for a still, every interval of the day for a single day, and of each day for
    /// many days.
    pub fn frames(&self) -> Vec<Moment> {
        match self.study {
            Study::Still => self.still().into_iter().collect(),
            _ => {
                let times = self.times();
                self.day_list()
                    .into_iter()
                    .flat_map(|day| times.iter().map(move |&minutes| Moment { day, minutes }))
                    .take(MAX_FRAMES)
                    .collect()
            }
        }
    }

    /// Where the sun stands at `at` over the place; none without a place.
    pub fn position(&self, at: Moment) -> Option<Position> {
        let (lat, lon) = self.place()?;
        Some(position(lat, lon, self.offset(lat, lon, at), at.day, f64::from(at.minutes)))
    }

    /// The time zone its clock keeps at a place: its `utc_offset` as given, its `time_zone`, Europe/Rome's in Italy, else UTC.
    pub fn zone(&self, lat: f64, lon: f64) -> Zone {
        match (self.utc_offset, self.time_zone.as_deref()) {
            (Some(h), _) => Zone::Fixed(h),
            (None, Some("Europe/Rome")) => Zone::Rome,
            (None, Some(_)) => Zone::Fixed(0.0),
            (None, None) if in_italy(lat, lon) => Zone::Rome,
            (None, None) => Zone::Fixed(0.0),
        }
    }

    /// How many hours its clock is ahead of UTC at `at`, at a place.
    pub fn offset(&self, lat: f64, lon: f64, at: Moment) -> f64 {
        self.zone(lat, lon).offset(at)
    }
}

/// The time zones a place's clock may keep by name, with their summer time: Italy's (and most of the EU's at UTC+1).
pub const TIME_ZONES: [&str; 1] = ["Europe/Rome"];

/// What a clock keeps: an offset from UTC all year, or Europe/Rome's rules (CET, UTC+1; CEST, UTC+2, from 02:00 on the last
/// Sunday of March to 03:00 on the last Sunday of October, as the EU's Directive 2000/84/EC has it since 1996: earlier years
/// are reckoned by the same rule).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Zone {
    Fixed(f64),
    Rome,
}

impl Zone {
    pub fn offset(self, at: Moment) -> f64 {
        match self {
            Zone::Fixed(h) => h,
            Zone::Rome => {
                let last_sunday = |month: u32| {
                    let last = Day { year: at.day.year, month, day: days_in(at.day.year, month) };
                    // 1970-01-01 was a Thursday: 0 is a Sunday.
                    let weekday = (last.number() + 4).rem_euclid(7) as u32;
                    Day { day: last.day - weekday, ..last }
                };
                let (from, to) = (last_sunday(3), last_sunday(10));
                let summer = (at.day > from && at.day < to) || (at.day == from && at.minutes >= 120) || (at.day == to && at.minutes < 180);
                if summer { 2.0 } else { 1.0 }
            }
        }
    }

    /// Its name, as `sun_settings` says it.
    pub fn name(self) -> String {
        match self {
            Zone::Fixed(h) => format!("UTC{h:+}"),
            Zone::Rome => "Europe/Rome".into(),
        }
    }
}

/// Whether a place is in Italy, roughly: within the box round the mainland, Sicily and Sardinia (35.4° to 47.1° N, 6.6° to 18.6°
/// E), less what of France, Switzerland, Austria and the Balkans the box takes in that matters to a clock (none: all keep CET).
fn in_italy(lat: f64, lon: f64) -> bool {
    (35.4..=47.1).contains(&lat) && (6.6..=18.6).contains(&lon)
}

/// A place as people copy it: Google Maps's `44.40651, 8.93386` (latitude, then longitude), or degrees, minutes and seconds
/// with their hemispheres (`44°24'23.4"N 8°56'01.9"E`, any of the marks, minutes and seconds optional; S and W negative).
pub fn parse_place(text: &str) -> Result<(f64, f64), String> {
    let bad = || {
        format!(
            "`{text}` is no place: give the latitude and the longitude as Google Maps copies them (44.40651, 8.93386) or in degrees, \
             minutes and seconds (44°24'23.4\"N 8°56'01.9\"E)"
        )
    };
    let t = text.trim().to_uppercase();
    if t.is_empty() || t.len() > 200 {
        return Err(bad());
    }
    let hemispheres = t.chars().any(|c| matches!(c, 'N' | 'S' | 'E' | 'W' | 'O'));
    let (lat, lon) = if hemispheres {
        // Each coordinate: up to three numbers, then its hemisphere.
        let (mut lat, mut lon, mut numbers, mut number) = (None, None, Vec::<f64>::new(), String::new());
        for c in t.chars().chain(std::iter::once(' ')) {
            if c.is_ascii_digit() || c == '.' || (c == ',' && !number.is_empty() && !number.contains('.')) {
                number.push(if c == ',' { '.' } else { c });
                continue;
            }
            if !number.is_empty() {
                numbers.push(number.parse().map_err(|_| bad())?);
                number.clear();
            }
            if matches!(c, 'N' | 'S' | 'E' | 'W' | 'O') {
                let [d, m, s] = match numbers.as_slice() {
                    [d] => [*d, 0.0, 0.0],
                    [d, m] => [*d, *m, 0.0],
                    [d, m, s] => [*d, *m, *s],
                    _ => return Err(bad()),
                };
                if m >= 60.0 || s >= 60.0 {
                    return Err(bad());
                }
                let v = d + m / 60.0 + s / 3600.0;
                match c {
                    'N' => lat = Some(v),
                    'S' => lat = Some(-v),
                    'E' => lon = Some(v),
                    // West, and Italian's Ovest.
                    _ => lon = Some(-v),
                }
                numbers.clear();
            }
        }
        (lat.ok_or_else(bad)?, lon.ok_or_else(bad)?)
    } else {
        let parts: Vec<&str> = t.split([',', ' ', ';', '\t']).filter(|p| !p.is_empty()).collect();
        let [a, b] = parts.as_slice() else { return Err(bad()) };
        (a.parse::<f64>().map_err(|_| bad())?, b.parse::<f64>().map_err(|_| bad())?)
    };
    if !(lat.is_finite() && lon.is_finite() && (-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lon)) {
        return Err(bad());
    }
    Ok((lat, lon))
}

/// Google Maps at a place, as close as a street: what the desktop's Open in Google Maps hands the system's browser.
pub fn maps_url(lat: f64, lon: f64) -> String {
    format!("https://www.google.com/maps/@{lat:.6},{lon:.6},19z")
}

/// Where the sun stands over latitude `lat`, longitude `lon` (degrees, north and east positive) on `day` at `minutes` past
/// midnight on a clock `utc_offset` hours ahead of UTC: NOAA's Solar Calculator.
pub fn position(lat: f64, lon: f64, utc_offset: f64, day: Day, minutes: f64) -> Position {
    let (rad, deg) = (f64::to_radians, f64::to_degrees);
    // The Julian day. 1970-01-01 0h UT is JD 2440587.5.
    let jd = 2440587.5 + day.number() as f64 + (minutes - utc_offset * 60.0) / 1440.0;
    let (decl, eot) = ephemeris(jd);
    let decl = rad(decl);
    // True solar time, and the hour angle.
    let tst = (minutes + eot + 4.0 * lon - 60.0 * utc_offset).rem_euclid(1440.0);
    let ha = if tst / 4.0 < 0.0 { tst / 4.0 + 180.0 } else { tst / 4.0 - 180.0 };
    let phi = rad(lat);
    let cos_zenith = (phi.sin() * decl.sin() + phi.cos() * decl.cos() * rad(ha).cos()).clamp(-1.0, 1.0);
    let zenith = cos_zenith.acos();
    // Its azimuth from north, clockwise.
    let across = phi.cos() * zenith.sin();
    let azimuth = if across.abs() < 1e-12 {
        if lat > 0.0 { 180.0 } else { 0.0 }
    } else {
        let a = deg(((phi.sin() * cos_zenith - decl.sin()) / across).clamp(-1.0, 1.0).acos());
        if ha > 0.0 { (a + 180.0).rem_euclid(360.0) } else { (540.0 - a).rem_euclid(360.0) }
    };
    // The atmosphere's refraction, as NOAA approximates it.
    let h = 90.0 - deg(zenith);
    let refraction = if h > 85.0 {
        0.0
    } else {
        let te = rad(h).tan();
        let arcsec = if h > 5.0 {
            58.1 / te - 0.07 / te.powi(3) + 0.000086 / te.powi(5)
        } else if h > -0.575 {
            1735.0 + h * (-518.2 + h * (103.4 + h * (-12.79 + h * 0.711)))
        } else {
            -20.772 / te
        };
        arcsec / 3600.0
    };
    Position { altitude: h + refraction, azimuth }
}

/// The sun's apparent declination (degrees) and the equation of time (minutes) at Julian day `jd`: Meeus's low-accuracy
/// formulas, as NOAA's calculator works them.
fn ephemeris(jd: f64) -> (f64, f64) {
    let (rad, deg) = (f64::to_radians, f64::to_degrees);
    // Centuries since J2000.0.
    let t = (jd - 2451545.0) / 36525.0;
    // The sun's geometric mean longitude and anomaly, the orbit's eccentricity (Meeus 25.2 to 25.4).
    let l0 = (280.46646 + t * (36000.76983 + t * 0.0003032)).rem_euclid(360.0);
    let m = 357.52911 + t * (35999.05029 - 0.0001537 * t);
    let e = 0.016708634 - t * (0.000042037 + 0.0000001267 * t);
    // Its equation of the centre, true and apparent longitude.
    let c = rad(m).sin() * (1.914602 - t * (0.004817 + 0.000014 * t))
        + rad(2.0 * m).sin() * (0.019993 - 0.000101 * t)
        + rad(3.0 * m).sin() * 0.000289;
    let omega = 125.04 - 1934.136 * t;
    let lambda = l0 + c - 0.00569 - 0.00478 * rad(omega).sin();
    // The obliquity of the ecliptic (Meeus 22.2), corrected; the declination.
    let eps0 = 23.0 + (26.0 + (21.448 - t * (46.815 + t * (0.00059 - t * 0.001813))) / 60.0) / 60.0;
    let eps = eps0 + 0.00256 * rad(omega).cos();
    let decl = deg((rad(eps).sin() * rad(lambda).sin()).asin());
    // The equation of time, minutes (Meeus 28.3).
    let y = (rad(eps) / 2.0).tan().powi(2);
    let eot = 4.0
        * deg(y * (2.0 * rad(l0)).sin() - 2.0 * e * rad(m).sin() + 4.0 * e * y * rad(m).sin() * (2.0 * rad(l0)).cos()
            - 0.5 * y * y * (4.0 * rad(l0)).sin()
            - 1.25 * e * e * (2.0 * rad(m)).sin());
    (decl, eot)
}

/// Where project `m` lies: its Sun Settings' latitude and longitude, else where its site's map system puts its origin.
pub fn place(m: &crate::model::Model) -> Option<(f64, f64)> {
    if let Some(p) = m.sun.place() {
        return Some(p);
    }
    let g = m.georeference.as_ref()?;
    let code = g.map()?.code;
    let q = g.to_shared([0.0; 3]);
    let (lon, lat) = crate::crs::to_wgs84(code, q[0], q[1]).ok()?;
    (lat.is_finite() && lon.is_finite()).then_some((lat, lon))
}

/// How far true north is turned from project north, degrees clockwise: the active site's angle (Revit's Angle to True North).
pub fn true_north(m: &crate::model::Model) -> f64 {
    m.georeference.as_ref().map_or(0.0, |g| g.rotation).rem_euclid(360.0)
}

/// Where the sun stands over project `m` at `at`; none without a place.
pub fn position_at(m: &crate::model::Model, at: Moment) -> Option<Position> {
    let (lat, lon) = place(m)?;
    Some(position(lat, lon, m.sun.offset(lat, lon, at), at.day, f64::from(at.minutes)))
}

/// The way toward the sun over project `m` at `at`, in its own axes; none without a place.
pub fn toward_at(m: &crate::model::Model, at: Moment) -> Option<P3> {
    Some(toward(position_at(m, at)?, true_north(m)))
}

/// The way toward the sun at the moment project `m`'s Sun Settings show (a still's, or a study's first frame).
pub fn toward_now(m: &crate::model::Model) -> Option<P3> {
    toward_at(m, m.sun.frames().first().copied().or_else(|| m.sun.still())?)
}

/// The way toward the sun at `p` in the project's own axes (x east of project north's, y project north, z up), unit: true north
/// is `true_north` degrees clockwise from project north (the active site's angle, Revit's Angle to True North).
pub fn toward(p: Position, true_north: f64) -> P3 {
    // A way at true azimuth A stands at A + true_north from project north: true north is that far clockwise of it.
    let (alt, az) = (p.altitude.to_radians(), (p.azimuth + true_north).to_radians());
    [alt.cos() * az.sin(), alt.cos() * az.cos(), alt.sin()]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(s: &str) -> Day {
        Day::parse(s).unwrap()
    }

    #[test]
    fn days_count_from_1970_both_ways() {
        assert_eq!(day("1970-01-01").number(), 0);
        assert_eq!(day("2000-03-01").number(), 11017);
        for s in ["1800-01-01", "1999-12-31", "2024-02-29", "2026-11-25", "2200-12-31"] {
            assert_eq!(Day::from_number(day(s).number()).text(), s);
        }
        for bad in ["2026-02-29", "2026-13-01", "2026-1", "1700-01-01", "x"] {
            assert!(Day::parse(bad).is_err(), "{bad}");
        }
        assert_eq!((minutes("07:30"), minutes("24:00")), (Ok(450), Ok(1440)));
        assert!(minutes("24:01").is_err() && minutes("12:60").is_err() && minutes("noon").is_err());
    }

    /// Meeus, *Astronomical Algorithms* (2nd ed.), example 25.a: 1992 October 13 at 0h TD (JD 2448908.5), the sun's apparent
    /// declination -7.78507°; example 28.b, the equation of time then, +13m 42.6s (the low-accuracy formula 28.3, +13m 42.7s).
    #[test]
    fn the_declination_and_the_equation_of_time_are_meeus_examples() {
        let (decl, eot) = ephemeris(2448908.5);
        assert!((decl + 7.78507).abs() < 0.002, "declination {decl} against -7.78507");
        assert!((eot - (13.0 + 42.7 / 60.0)).abs() < 0.02, "equation of time {eot} min against 13.71");
    }

    /// NREL's Solar Position Algorithm report (Reda and Andreas, NREL/TP-560-34302, 2003, its worked example): 2003 October 17
    /// at 12:30:30 on a UTC-7 clock, at 39.742476° N, 105.1786° W, the topocentric zenith 50.11162° and azimuth 194.34024° (from
    /// north, eastward). SPA is good to 0.0003°; NOAA's formulas, to about a hundredth, and its refraction is for a standard
    /// atmosphere where SPA's example takes 820 mbar and 11 °C (some 0.004° less): within 0.03°.
    #[test]
    fn the_position_is_nrels_spa_example() {
        let p = position(39.742476, -105.1786, -7.0, day("2003-10-17"), 12.0 * 60.0 + 30.5);
        assert!((90.0 - p.altitude - 50.11162).abs() < 0.03, "zenith {} against 50.11162", 90.0 - p.altitude);
        assert!((p.azimuth - 194.34024).abs() < 0.03, "azimuth {} against 194.34024", p.azimuth);
    }

    #[test]
    fn at_an_equinox_the_noon_sun_stands_ninety_less_the_latitude_up_and_due_south() {
        // The March equinox of 2026 is on the 20th, at 14:46 UTC: the declination is within a tenth of a degree of 0 all day.
        for lat in [0.0, 30.0, 45.4642, 60.0] {
            let best = (600..840)
                .map(|m| position(lat, 15.0, 1.0, day("2026-03-20"), f64::from(m)))
                .max_by(|a, b| a.altitude.total_cmp(&b.altitude))
                .unwrap();
            assert!((best.altitude - (90.0 - lat)).abs() < 0.5, "{lat}: {best:?}");
            if lat > 1.0 {
                assert!((best.azimuth - 180.0).abs() < 2.0, "{lat}: {best:?}");
            }
        }
    }

    /// Rome, 41.9028° N 12.4964° E, on midsummer's day on a UTC+2 clock: east of south in the morning, west in the evening,
    /// at its highest 90° less the latitude plus the tilt of the earth's axis (23.44°), and under the horizon at midnight.
    #[test]
    fn rome_at_midsummer_morning_and_afternoon() {
        let sun = Sun { latitude: Some(41.9028), longitude: Some(12.4964), utc_offset: Some(2.0), ..Sun::default() };
        let at = |m: u32| sun.position(Moment { day: day("2026-06-21"), minutes: m }).unwrap();
        let morning = at(600);
        assert!(morning.azimuth > 90.0 && morning.azimuth < 135.0 && morning.altitude > 45.0 && morning.altitude < 65.0, "{morning:?}");
        let evening = at(1020);
        assert!(evening.azimuth > 250.0 && evening.azimuth < 285.0 && evening.altitude > 25.0 && evening.altitude < 45.0, "{evening:?}");
        let top = (700..900).map(at).max_by(|a, b| a.altitude.total_cmp(&b.altitude)).unwrap();
        assert!((top.altitude - (90.0 - 41.9028 + 23.4377)).abs() < 0.1, "{top:?}");
        assert!(at(0).altitude < -20.0);
    }

    #[test]
    fn true_north_turns_the_way_to_the_sun() {
        let p = Position { altitude: 0.0, azimuth: 90.0 };
        let east = toward(p, 0.0);
        assert!((east[0] - 1.0).abs() < 1e-9 && east[1].abs() < 1e-9);
        // True north 45° east of project north: true east is project south-east, so the sun due east stands there.
        let turned = toward(p, 45.0);
        let h = std::f64::consts::FRAC_1_SQRT_2;
        assert!((turned[0] - h).abs() < 1e-9 && (turned[1] + h).abs() < 1e-9, "{turned:?}");
    }

    #[test]
    fn rome_keeps_cet_in_winter_and_cest_from_the_last_sunday_of_march_to_the_last_of_october() {
        let at = |d: &str, h: u32| Moment { day: day(d), minutes: h * 60 };
        let rome = Zone::Rome;
        // 2026: summer time from Sunday 29 March to Sunday 25 October.
        assert_eq!(rome.offset(at("2026-01-15", 12)), 1.0);
        assert_eq!(rome.offset(at("2026-03-29", 1)), 1.0);
        assert_eq!(rome.offset(at("2026-03-29", 3)), 2.0);
        assert_eq!(rome.offset(at("2026-06-21", 12)), 2.0);
        assert_eq!(rome.offset(at("2026-10-25", 2)), 2.0);
        assert_eq!(rome.offset(at("2026-10-25", 4)), 1.0);
        assert_eq!(rome.offset(at("2026-12-25", 12)), 1.0);
        // 2027's: 28 March and 31 October.
        assert_eq!((rome.offset(at("2027-03-27", 12)), rome.offset(at("2027-03-28", 12))), (1.0, 2.0));
        assert_eq!((rome.offset(at("2027-10-30", 12)), rome.offset(at("2027-10-31", 12))), (2.0, 1.0));
        // A place in Italy keeps Rome's clock unless told otherwise; elsewhere, UTC; an offset given is kept all year.
        let mut sun = Sun::default();
        assert_eq!((sun.zone(44.4, 8.9), sun.zone(-23.5, -46.6)), (Zone::Rome, Zone::Fixed(0.0)));
        sun.utc_offset = Some(-3.0);
        assert_eq!(sun.zone(44.4, 8.9), Zone::Fixed(-3.0));
    }

    #[test]
    fn a_place_reads_as_google_maps_copies_it_or_in_degrees_minutes_and_seconds() {
        let near = |(a, b): (f64, f64), (c, d): (f64, f64)| (a - c).abs() < 1e-6 && (b - d).abs() < 1e-6;
        assert!(near(parse_place("44.40651, 8.93386").unwrap(), (44.40651, 8.93386)));
        assert!(near(parse_place(" -23.5505,-46.6333 ").unwrap(), (-23.5505, -46.6333)));
        let dms = parse_place("44°24'23.4\"N 8°56'01.9\"E").unwrap();
        assert!(near(dms, (44.0 + 24.0 / 60.0 + 23.4 / 3600.0, 8.0 + 56.0 / 60.0 + 1.9 / 3600.0)), "{dms:?}");
        let south_west = parse_place("23° 33′ 1.8″ S, 46° 38′ W").unwrap();
        assert!(near(south_west, (-(23.0 + 33.0 / 60.0 + 1.8 / 3600.0), -(46.0 + 38.0 / 60.0))), "{south_west:?}");
        for bad in ["", "44.4", "91, 8", "44, 181", "44°61'N 8°E", "x, y", "44.4 N", "44.4, 8.9, 3"] {
            assert!(parse_place(bad).is_err(), "{bad}");
        }
        assert_eq!(maps_url(44.40651, 8.93386), "https://www.google.com/maps/@44.406510,8.933860,19z");
    }

    #[test]
    fn a_study_lists_its_frames() {
        let mut sun = Sun { study: Study::SingleDay, from: "08:00".into(), to: "18:00".into(), interval: 30, ..Sun::default() };
        assert_eq!(sun.check(), Ok(()));
        let f = sun.frames();
        assert_eq!((f.len(), f[0].minutes, f[20].minutes), (21, 480, 1080));
        sun.study = Study::MultiDay;
        assert!(sun.check().is_err(), "it needs its last day");
        sun.end_date = Some("2026-06-27".into());
        sun.days = 3;
        assert_eq!(sun.check(), Ok(()));
        let f = sun.frames();
        assert_eq!(f.len(), 3 * 21);
        assert_eq!((f[21].day.text(), f[42].day.text()), ("2026-06-24".to_string(), "2026-06-27".to_string()));
        sun.interval = 1;
        sun.days = 1;
        sun.end_date = Some("2026-12-31".into());
        assert!(sun.check().unwrap_err().contains("frames"));
    }
}
