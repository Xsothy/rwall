//! Background weather poller, off the render thread; results arrive over a channel.
//!
//! What it's like *right now* comes from the nearest airport's weather report (METAR,
//! aviationweather.gov, free, no key): real observations, every 30-60 min. Open-Meteo's
//! "current" values are a forecast model's guess for this 15-minute slot, and in the
//! tropics a model can show a storm while it's only cloudy. Open-Meteo still supplies the
//! hourly forecast and sunrise/sunset, and the current weather when no airport is close
//! enough or its report is too old.
use crate::config::WeatherNow;
#[cfg(feature = "net")]
pub use net::*;

/// Live weather: off the render thread, results arrive over a channel (desktop only).
#[cfg(feature = "net")]
mod net {
use super::*;
use crate::config::{Hour, WeatherCfg};
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

pub enum Msg {
    Now(WeatherNow),
    Error(String),
}

/// Start polling. Dropping the returned receiver stops the thread at its next send.
pub fn spawn(cfg: WeatherCfg) -> Receiver<Msg> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let mut loc = None;
        // Some(None) = looked, and there is no airport close enough
        let mut station: Option<Option<Station>> = None;
        loop {
            let result = (|| {
                if loc.is_none() {
                    loc = Some(locate(&cfg)?);
                }
                let (lat, lon) = loc.unwrap();
                let mut now = current(lat, lon, cfg.min_rain)?;
                if station.is_none() {
                    match find_station(&cfg, lat, lon) {
                        Ok(s) => {
                            crate::log(&match &s {
                                Some(s) => format!("weather: observations from {} ({}, {:.0} km away)", s.id, s.name, s.km),
                                None => format!("weather: no airport within {:.0} km, using the Open-Meteo forecast", cfg.station_km),
                            });
                            station = Some(s);
                        }
                        Err(e) => crate::log(&format!("weather: airport lookup failed, using the forecast for now: {e}")),
                    }
                }
                if let Some(Some(st)) = &station {
                    match observe(&st.id, cfg.obs_minutes, now.is_day, now.utc_offset_s) {
                        Ok(Some(obs)) => obs.apply(&mut now, cfg.min_rain),
                        Ok(None) => {
                            now.source = "forecast".into();
                            crate::log(&format!("weather: {} report older than {} min, using the forecast", st.id, cfg.obs_minutes));
                        }
                        Err(e) => {
                            now.source = "forecast".into();
                            crate::log(&format!("weather: {} report failed, using the forecast: {e}", st.id));
                        }
                    }
                }
                Ok(now)
            })();
            let msg = match result {
                Ok(now) => Msg::Now(now),
                Err(e) => Msg::Error(e),
            };
            let failed = matches!(msg, Msg::Error(_));
            if tx.send(msg).is_err() {
                return; // config changed or app quitting
            }
            // retry sooner after a failure (offline at boot, etc.)
            let wait = if failed { 2 } else { cfg.minutes };
            std::thread::sleep(Duration::from_secs(wait * 60));
        }
    });
    rx
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new().timeout(Duration::from_secs(15)).build()
}

fn locate(cfg: &WeatherCfg) -> Result<(f64, f64), String> {
    if let (Some(lat), Some(lon)) = (cfg.lat, cfg.lon) {
        return Ok((lat, lon));
    }
    if cfg.city.trim().is_empty() {
        return Err("set city or latitude/longitude in [weather]".into());
    }
    let v: serde_json::Value = agent()
        .get("https://geocoding-api.open-meteo.com/v1/search")
        .query("name", cfg.city.trim())
        .query("count", "1")
        .call()
        .map_err(|e| format!("geocoding: {e}"))?
        .into_json()
        .map_err(|e| format!("geocoding: {e}"))?;
    let r = v["results"].get(0).ok_or_else(|| format!("city '{}' not found", cfg.city))?;
    match (r["latitude"].as_f64(), r["longitude"].as_f64()) {
        (Some(a), Some(b)) => Ok((a, b)),
        _ => Err("geocoding: bad response".into()),
    }
}

fn current(lat: f64, lon: f64, min_rain: f32) -> Result<WeatherNow, String> {
    let v: serde_json::Value = agent()
        .get("https://api.open-meteo.com/v1/forecast")
        .query("latitude", &lat.to_string())
        .query("longitude", &lon.to_string())
        .query("current", "temperature_2m,apparent_temperature,relative_humidity_2m,weather_code,is_day,wind_speed_10m,precipitation,cloud_cover")
        .query("hourly", "temperature_2m,weather_code,is_day,precipitation_probability")
        .query("forecast_hours", "6")
        .query("daily", "sunrise,sunset")
        .query("forecast_days", "1")
        .query("timezone", "auto")
        .call()
        .map_err(|e| format!("weather: {e}"))?
        .into_json()
        .map_err(|e| format!("weather: {e}"))?;
    let c = &v["current"];
    let code = c["weather_code"].as_i64().ok_or("weather: missing weather_code")?;
    let day = c["is_day"].as_i64().unwrap_or(1) == 1;
    // `precipitation` covers the preceding 15-minute step
    let rain_mm_h = c["precipitation"].as_f64().unwrap_or(0.0) as f32 * 4.0;
    let mut cond = condition(code, day);
    if cond == "rain" && rain_mm_h < min_rain {
        cond = "cloudy";
    }
    let f = |v: &serde_json::Value| v.as_f64().unwrap_or(0.0) as f32;
    let h = &v["hourly"];
    let hourly = (0..h["time"].as_array().map_or(0, |a| a.len()))
        .map(|i| Hour {
            label: if i == 0 { "Now".into() } else { clock(&h["time"][i]).get(..2).unwrap_or("").to_string() },
            code: h["weather_code"][i].as_i64().unwrap_or(3),
            is_day: h["is_day"][i].as_i64().unwrap_or(1) == 1,
            temp_c: f(&h["temperature_2m"][i]),
            rain_chance: f(&h["precipitation_probability"][i]),
        })
        .collect();
    Ok(WeatherNow {
        cond,
        source: "forecast".into(),
        rain_mm_h,
        sunrise_min: hhmm(&v["daily"]["sunrise"][0]).unwrap_or(6.0 * 60.0),
        sunset_min: hhmm(&v["daily"]["sunset"][0]).unwrap_or(18.0 * 60.0),
        utc_offset_s: v["utc_offset_seconds"].as_i64().unwrap_or(0),
        wind_kmh: f(&c["wind_speed_10m"]),
        temp_c: f(&c["temperature_2m"]),
        code,
        is_day: day,
        feels_c: f(&c["apparent_temperature"]),
        humidity: f(&c["relative_humidity_2m"]),
        hourly,
        cloud_cover: f(&c["cloud_cover"]),
    })
}

/// An airport that publishes weather reports.
struct Station {
    id: String,
    name: String,
    km: f64,
}

fn distance_km(a: (f64, f64), b: (f64, f64)) -> f64 {
    let (la1, la2) = (a.0.to_radians(), b.0.to_radians());
    let (dla, dlo) = ((b.0 - a.0).to_radians(), (b.1 - a.1).to_radians());
    let h = (dla / 2.0).sin().powi(2) + la1.cos() * la2.cos() * (dlo / 2.0).sin().powi(2);
    6371.0 * 2.0 * h.sqrt().asin()
}

fn metar(query: &[(&str, &str)]) -> Result<Vec<serde_json::Value>, String> {
    let mut req = agent().get("https://aviationweather.gov/api/data/metar").query("format", "json");
    for (k, v) in query {
        req = req.query(k, v);
    }
    let resp = req.call().map_err(|e| format!("metar: {e}"))?;
    if resp.status() == 204 {
        return Ok(Vec::new()); // no reports
    }
    let v: serde_json::Value = resp.into_json().map_err(|e| format!("metar: {e}"))?;
    Ok(v.as_array().cloned().unwrap_or_default())
}

/// `[weather] station`: an ICAO code, "off", or empty = the nearest one within `station_km`.
fn find_station(cfg: &WeatherCfg, lat: f64, lon: f64) -> Result<Option<Station>, String> {
    let want = cfg.station.trim().to_ascii_uppercase();
    if want == "OFF" {
        return Ok(None);
    }
    let reports = if want.is_empty() {
        let d = cfg.station_km / 111.0; // degrees of latitude
        let dl = d / lat.to_radians().cos().max(0.1);
        let bbox = format!("{:.3},{:.3},{:.3},{:.3}", lat - d, lon - dl, lat + d, lon + dl);
        metar(&[("bbox", &bbox)])?
    } else {
        metar(&[("ids", &want)])?
    };
    let best = reports
        .iter()
        .filter_map(|r| {
            let id = r["icaoId"].as_str()?.to_string();
            let km = distance_km((lat, lon), (r["lat"].as_f64()?, r["lon"].as_f64()?));
            let name = r["name"].as_str().unwrap_or("").split(',').next().unwrap_or("").trim().to_string();
            Some(Station { id, name, km })
        })
        .filter(|s| !want.is_empty() || s.km <= cfg.station_km)
        .min_by(|a, b| a.km.total_cmp(&b.km));
    Ok(best)
}

/// What an airport saw.
#[derive(Debug, PartialEq)]
struct Obs {
    station: String,
    /// "16:30" local time
    at: String,
    cond: &'static str,
    code: i64,
    rain_mm_h: f32,
    cloud: f32,
    wind_kmh: Option<f32>,
    temp_c: Option<f32>,
}

impl Obs {
    fn apply(self, now: &mut WeatherNow, min_rain: f32) {
        now.cond = self.cond;
        now.code = self.code;
        now.rain_mm_h = self.rain_mm_h;
        if now.cond == "rain" && now.rain_mm_h < min_rain {
            now.cond = "cloudy";
            now.code = 3;
        }
        now.cloud_cover = self.cloud;
        if let Some(w) = self.wind_kmh {
            now.wind_kmh = w;
        }
        if let Some(t) = self.temp_c {
            now.temp_c = t;
        }
        now.source = format!("{} {}", self.station, self.at);
    }
}

/// The station's latest report, if it's younger than `max_age_min`.
fn observe(station: &str, max_age_min: u64, day: bool, utc_offset_s: i64) -> Result<Option<Obs>, String> {
    let reports = metar(&[("ids", station)])?;
    let now_s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
    Ok(reports.first().and_then(|r| parse_metar(r, now_s, max_age_min, day, utc_offset_s)))
}

/// One METAR (aviationweather.gov JSON) -> our weather. `day` picks clear_day / clear_night;
/// `utc_offset_s` turns the report time into local time.
fn parse_metar(r: &serde_json::Value, now_s: i64, max_age_min: u64, day: bool, utc_offset_s: i64) -> Option<Obs> {
    let t = r["obsTime"].as_i64()?;
    if now_s - t > max_age_min as i64 * 60 {
        return None;
    }
    // cloud: the most covered layer
    let cover_pct = |c: &str| match c {
        "FEW" => 20.0,
        "SCT" => 45.0,
        "BKN" => 75.0,
        "OVC" | "OVX" => 100.0,
        _ => 0.0, // CLR SKC NSC CAVOK
    };
    let mut cloud: f32 = r["clouds"].as_array().map_or(0.0, |l| l.iter().filter_map(|c| c["cover"].as_str()).map(cover_pct).fold(0.0, f32::max));
    let visib_mi = match &r["visib"] {
        serde_json::Value::Number(n) => n.as_f64().unwrap_or(10.0) as f32,
        v => v.as_str().and_then(|s| s.trim_end_matches('+').parse().ok()).unwrap_or(10.0),
    };
    // present weather: "-RA", "+TSRA", "VCSH BR"... (VC = nearby, not here)
    let wx = r["wxString"].as_str().unwrap_or("");
    let (mut cond, mut code, mut rain) = ("", 0i64, 0.0f32);
    let mut nearby = false;
    for tok in wx.split_whitespace() {
        if tok.starts_with("VC") {
            nearby = true;
            continue;
        }
        let k = if tok.starts_with('-') { 0 } else if tok.starts_with('+') { 2 } else { 1 };
        let p = tok.trim_start_matches(['-', '+']);
        let has = |s: &str| p.contains(s);
        let rank = |c: &str| match c { "storm" => 4, "snow" => 3, "rain" => 2, "fog" => 1, _ => 0 };
        let (c, cd, mm) = if has("TS") {
            ("storm", 95, [2.0, 6.0, 12.0][k])
        } else if has("SN") || has("SG") || has("PL") {
            ("snow", [71, 73, 75][k], 0.0)
        } else if has("RA") || has("SH") || has("GR") || has("GS") || has("UP") {
            ("rain", [61, 63, 65][k], [1.5, 4.0, 10.0][k])
        } else if has("DZ") {
            ("rain", [51, 53, 55][k], [0.5, 1.0, 2.0][k])
        } else if has("FG") && !has("MI") && !has("BC") && visib_mi < 0.62 {
            ("fog", 45, 0.0) // real fog: under 1 km
        } else {
            continue;
        };
        if rank(c) > rank(cond) {
            (cond, code, rain) = (c, cd, mm);
        }
    }
    if cond.is_empty() {
        if nearby {
            cloud = cloud.max(60.0); // showers or a storm nearby: at least cloudy
        }
        (cond, code) = if cloud >= 40.0 {
            ("cloudy", if cloud >= 75.0 { 3 } else { 2 })
        } else {
            (if day { "clear_day" } else { "clear_night" }, if cloud > 0.0 { 1 } else { 0 })
        };
    }
    let local = (t + utc_offset_s).rem_euclid(86400);
    Some(Obs {
        station: r["icaoId"].as_str().unwrap_or("").to_string(),
        at: format!("{:02}:{:02}", local / 3600, local % 3600 / 60),
        cond,
        code,
        rain_mm_h: rain,
        cloud,
        wind_kmh: r["wspd"].as_f64().map(|kt| (kt * 1.852) as f32),
        temp_c: r["temp"].as_f64().map(|c| c as f32),
    })
}

/// "2026-11-04T06:05" -> "06:05".
fn clock(v: &serde_json::Value) -> &str {
    v.as_str().and_then(|s| s.split('T').nth(1)).unwrap_or("--:--")
}

/// "2026-11-04T06:05" -> minutes after midnight.
fn hhmm(v: &serde_json::Value) -> Option<f32> {
    let s = v.as_str()?.split('T').nth(1)?;
    let (h, m) = s.split_once(':')?;
    Some(h.parse::<f32>().ok()? * 60.0 + m.parse::<f32>().ok()?)
}

/// WMO weather code -> our condition names.
fn condition(code: i64, day: bool) -> &'static str {
    match code {
        45 | 48 => "fog",
        51..=67 | 80..=82 => "rain",
        71..=77 | 85 | 86 => "snow",
        95..=99 => "storm",
        2 | 3 => "cloudy",
        _ if day => "clear_day",
        _ => "clear_night",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn obs(wx: Option<&str>, clouds: &[&str], visib: serde_json::Value, day: bool) -> Obs {
        let mut r = json!({ "icaoId": "VDTI", "obsTime": 1000, "temp": 32, "wspd": 6, "visib": visib,
            "clouds": clouds.iter().map(|c| json!({ "cover": c, "base": 1500 })).collect::<Vec<_>>() });
        if let Some(wx) = wx {
            r["wxString"] = json!(wx);
        }
        parse_metar(&r, 1000 + 600, 90, day, 0).unwrap()
    }

    #[test]
    fn reads_what_the_airport_sees() {
        // the report that started this: scattered cloud, a storm cloud somewhere around -> cloudy, not storm
        let o = obs(None, &["SCT", "FEW"], json!("6+"), true);
        assert_eq!((o.cond, o.cloud, o.temp_c, o.at.as_str()), ("cloudy", 45.0, Some(32.0), "00:16"));
        assert_eq!(obs(Some("VCSH"), &["FEW"], json!("6+"), true).cond, "cloudy");
        assert_eq!(obs(Some("VCTS"), &[], json!(10), false).cond, "cloudy");
        assert_eq!(obs(None, &["FEW"], json!("10+"), false).cond, "clear_night");
        assert_eq!(obs(None, &[], json!("10+"), true).cond, "clear_day");
        let r = obs(Some("-RA"), &["BKN"], json!(5), true);
        assert_eq!((r.cond, r.rain_mm_h), ("rain", 1.5));
        assert_eq!(obs(Some("+SHRA"), &["OVC"], json!(2), true).rain_mm_h, 10.0);
        assert_eq!(obs(Some("TSRA"), &["BKN"], json!(4), true).cond, "storm");
        assert_eq!(obs(Some("-RA BR"), &["OVC"], json!(3), true).cond, "rain");
        // mist is not fog; real fog needs < 1 km
        assert_eq!(obs(Some("BR"), &["OVC"], json!(2), true).cond, "cloudy");
        assert_eq!(obs(Some("FG"), &["OVX"], json!(0.25), true).cond, "fog");
        assert_eq!(obs(Some("BCFG"), &[], json!(0.25), true).cond, "clear_day");
    }

    #[test]
    fn old_reports_are_ignored() {
        let r = json!({ "icaoId": "VDTI", "obsTime": 1000, "clouds": [] });
        assert!(parse_metar(&r, 1000 + 91 * 60, 90, true, 0).is_none());
        assert!(parse_metar(&r, 1000 + 89 * 60, 90, true, 0).is_some());
        // local time: Phnom Penh is UTC+7
        assert_eq!(parse_metar(&r, 1000, 90, true, 7 * 3600).unwrap().at, "07:16");
    }

    #[test]
    fn distance() {
        // Phnom Penh centre -> Techo airport: ~22 km
        let d = distance_km((11.5625, 104.916), (11.36, 104.9213));
        assert!((d - 22.5).abs() < 1.0, "{d}");
    }
}

}

/// Weather looks you can force from the widget or `[weather] simulate`. Index 0 = live.
pub const SIMS: [&str; 7] = ["live", "clear", "cloudy", "rain", "storm", "fog", "snow"];

/// A made-up observation for simulation `sim` (1..=6), keeping the real reading's
/// temperature/sun times when there is one. `day` picks clear day vs clear night.
pub fn synth(sim: usize, base: Option<&WeatherNow>, day: bool) -> WeatherNow {
    let mut w = base.cloned().unwrap_or(WeatherNow {
        cond: "cloudy", wind_kmh: 8.0, temp_c: 28.0, rain_mm_h: 0.0,
        sunrise_min: 360.0, sunset_min: 1080.0, utc_offset_s: 0,
        code: 3, is_day: day, feels_c: 30.0, humidity: 70.0, hourly: Vec::new(), cloud_cover: 50.0,
        source: String::new(),
    });
    // (condition, WMO code, cloud %, rain mm/h, wind km/h). Rain blows hard and a storm as
    // hard as the wallpaper goes (50 km/h = wind 2.0): you pick them to see the weather
    let (cond, code, cloud, rain, wind) = match SIMS.get(sim).copied().unwrap_or("live") {
        "clear" => (if day { "clear_day" } else { "clear_night" }, 0, 5.0, 0.0, 6.0),
        "cloudy" => ("cloudy", 3, 90.0, 0.0, 10.0),
        "rain" => ("rain", 63, 100.0, 4.0, 35.0),
        "storm" => ("storm", 95, 100.0, 12.0, 50.0),
        "fog" => ("fog", 45, 80.0, 0.0, 3.0),
        "snow" => ("snow", 73, 90.0, 0.0, 12.0),
        _ => return w,
    };
    w.cond = cond;
    w.code = code;
    w.is_day = day;
    w.cloud_cover = cloud;
    w.rain_mm_h = rain;
    w.wind_kmh = wind;
    w.source = "simulated".into();
    w
}
