use super::*;
use serde_json::{Value, json};

fn fixture() -> Value {
    let times: Vec<_> = (0..120)
        .map(|i| format!("2025-01-{:02}T{:02}:00", 1 + i / 24, i % 24))
        .collect();
    json!({
        "utc_offset_seconds": -10800,
        "current": { "time": "2025-01-01T12:00", "temperature_2m": 25.0,
            "relative_humidity_2m": 60, "apparent_temperature": 26.0,
            "weather_code": 1, "cloud_cover": 20, "pressure_msl": 1012,
            "wind_speed_10m": 3.5, "wind_direction_10m": 90, "visibility": 4500 },
        "hourly": { "time": times, "temperature_2m": vec![26; 120],
            "relative_humidity_2m": vec![58; 120], "apparent_temperature": vec![27; 120],
            "precipitation_probability": vec![20; 120], "weather_code": vec![61; 120],
            "pressure_msl": vec![1011; 120] },
        "daily": { "temperature_2m_min": [18], "temperature_2m_max": [29],
            "sunrise": ["2025-01-01T05:45"], "sunset": ["2025-01-01T20:10"] }
    })
}

#[test]
fn city_input_splits_country_code_for_open_meteo() {
    assert_eq!(parse_city("Rosario, AR"), ("Rosario", Some("AR".into())));
    assert_eq!(
        parse_city(" Buenos Aires, ar "),
        ("Buenos Aires", Some("AR".into()))
    );
    assert_eq!(parse_city("Montevideo"), ("Montevideo", None));
    assert_eq!(parse_city("Rosario, Argentina"), ("Rosario", None));
    assert_eq!(parse_city("  "), ("", None));
}

#[test]
fn converts_current_conditions_and_preserves_five_full_days() {
    let data = convert_open_meteo(fixture(), "Rosario").unwrap();
    let c = &data.current;
    assert_eq!(c.name, "Rosario");
    assert_eq!(c.timezone, -10800);
    assert_eq!(c.main.temp, 25.0);
    assert_eq!(c.main.temp_min, 18.0);
    assert_eq!(c.visibility, Some(4500.));
    assert_eq!(c.dt + c.timezone as i64, 1735732800);
    assert_eq!(
        c.sys.as_ref().unwrap().sunrise.unwrap() + c.timezone as i64,
        1735710300
    );
    assert_eq!(data.forecast.len(), 120);
    assert_eq!(data.forecast[0].dt, c.dt - 12 * 3600);
    assert_eq!(data.forecast[119].dt, c.dt + 107 * 3600);
    assert_eq!(data.forecast[13].main.temp, 26.0);
    assert_eq!(data.forecast[13].pop, Some(0.2));
    assert_eq!(
        data.forecast[13].weather[0].description,
        "Llovizna o lluvia"
    );
}

#[test]
fn chart_uses_eight_future_readings_even_near_midnight() {
    let mut raw = fixture();
    raw["current"]["time"] = json!("2025-01-01T23:45");
    for data in [
        sample(),
        convert_open_meteo(fixture(), "Rosario").unwrap(),
        convert_open_meteo(raw, "Rosario").unwrap(),
    ] {
        let chart = data.next_24h();
        assert_eq!(chart.len(), 8);
        assert!(chart[0].dt > data.current.dt);
        assert!(chart[7].dt <= data.current.dt + 86400);
        assert!(chart.windows(2).all(|w| w[1].dt - w[0].dt == 10800));
    }
}

#[test]
fn missing_optional_values_are_not_fabricated() {
    let mut raw = fixture();
    raw["current"]["visibility"] = Value::Null;
    raw["current"]["is_day"] = json!(0);
    raw["daily"]["sunrise"][0] = json!("invalid");
    raw["hourly"]["precipitation_probability"][0] = Value::Null;
    let data = convert_open_meteo(raw, "Rosario").unwrap();
    assert_eq!(data.current.visibility, None);
    assert_eq!(data.current.weather[0].icon, "02n");
    assert_eq!(data.current.sys.unwrap().sunrise, None);
    assert_eq!(probability(data.forecast[0].pop), "--");
}

#[test]
fn rejects_incomplete_or_invalid_responses() {
    for path in [
        "/hourly/time",
        "/hourly/time/1",
        "/current/time",
        "/current/temperature_2m",
        "/hourly/temperature_2m/119",
        "/utc_offset_seconds",
    ] {
        let mut raw = fixture();
        *raw.pointer_mut(path).unwrap() = Value::Null;
        assert!(convert_open_meteo(raw, "Rosario").is_err(), "{path}");
    }
}

#[test]
fn failed_search_keeps_previous_dashboard() {
    let mut app = App::new(&Context::default());
    let (tx, rx) = mpsc::channel();
    app.rx = Some(rx);
    tx.send(Err("Sin conexión".into())).unwrap();
    app.poll();
    assert!(app.rx.is_none());
    assert_eq!(app.error.as_deref(), Some("Sin conexión"));
    assert!(app.demo);
    assert_eq!(location(&app.data.current), "Rosario, AR");
}

#[test]
#[ignore = "requiere conexión a Open-Meteo"]
fn live_rosario_search() {
    let data = fetch("Rosario, AR".into()).unwrap();
    assert_eq!(location(&data.current), "Rosario, AR");
    assert_eq!(data.next_24h().len(), 8);
    assert_eq!(data.forecast.len(), 120);
}
