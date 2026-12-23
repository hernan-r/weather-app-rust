mod retro;
use chrono::{DateTime, Datelike, Utc};
use eframe::egui::*;
use retro::*;
use serde::Deserialize;
use std::{
    env,
    sync::mpsc::{self, Receiver},
    thread,
};
#[derive(Clone, Deserialize)]
struct Geo {
    lat: f64,
    lon: f64,
}
#[derive(Clone, Deserialize)]
struct Condition {
    description: String,
    icon: String,
}
#[derive(Clone, Deserialize)]
struct MainWeather {
    temp: f64,
    feels_like: f64,
    temp_min: f64,
    temp_max: f64,
    pressure: f64,
    humidity: f64,
}
#[derive(Clone, Deserialize)]
struct Wind {
    speed: f64,
    deg: Option<f64>,
}
#[derive(Clone, Deserialize)]
struct Current {
    timezone: i32,
    name: String,
    dt: i64,
    visibility: Option<f64>,
    main: MainWeather,
    weather: Vec<Condition>,
    wind: Wind,
    clouds: Option<Clouds>,
    sys: Option<Sys>,
}
#[derive(Clone, Deserialize)]
struct Clouds {
    all: f64,
}
#[derive(Clone, Deserialize)]
struct Sys {
    country: Option<String>,
    sunrise: Option<i64>,
    sunset: Option<i64>,
}
#[derive(Clone, Deserialize)]
struct ForecastItem {
    pop: Option<f64>,
    dt: i64,
    main: MainWeather,
    weather: Vec<Condition>,
}
#[derive(Clone, Deserialize)]
struct Forecast {
    list: Vec<ForecastItem>,
}

struct WeatherData {
    current: Current,
    forecast: Vec<ForecastItem>,
}

fn fetch(city: String, key: String) -> Result<WeatherData, String> {
    let client = reqwest::blocking::Client::builder()
        .https_only(true)
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(api_error)?;
    let places: Vec<Geo> = client
        .get("https://api.openweathermap.org/geo/1.0/direct")
        .query(&[
            ("q", city.as_str()),
            ("limit", "1"),
            ("appid", key.as_str()),
        ])
        .send()
        .map_err(api_error)?
        .error_for_status()
        .map_err(api_error)?
        .json()
        .map_err(api_error)?;
    let place = places.into_iter().next().ok_or_else(|| {
        "No encontramos esa ciudad. Prueba con ciudad y país (ej. Córdoba, AR).".to_string()
    })?;
    let coords = [
        ("lat", place.lat.to_string()),
        ("lon", place.lon.to_string()),
        ("units", "metric".into()),
        ("lang", "es".into()),
        ("appid", key),
    ];
    let current = client
        .get("https://api.openweathermap.org/data/2.5/weather")
        .query(&coords)
        .send()
        .map_err(api_error)?
        .error_for_status()
        .map_err(api_error)?
        .json()
        .map_err(api_error)?;
    let forecast: Forecast = client
        .get("https://api.openweathermap.org/data/2.5/forecast")
        .query(&coords)
        .send()
        .map_err(api_error)?
        .error_for_status()
        .map_err(api_error)?
        .json()
        .map_err(api_error)?;
    Ok(WeatherData {
        current,
        forecast: forecast.list,
    })
}

fn api_error(e: reqwest::Error) -> String {
    // La URL de reqwest puede incluir appid. Mostrar solo mensajes controlados.
    match e.status().map(|s| s.as_u16()) {
        Some(401) => "Clave API inválida o todavía no activada. Revisa OPENWEATHER_API_KEY.".into(),
        Some(404) => "No se encontró la ubicación solicitada.".into(),
        Some(429) => {
            "Se alcanzó el límite de consultas de OpenWeatherMap. Intenta más tarde.".into()
        }
        Some(code) => format!("OpenWeatherMap respondió con error {code}."),
        None if e.is_decode() => "Respuesta incompleta de OpenWeather.".into(),
        None => "No se pudo conectar. Revisá tu conexión e intentá de nuevo.".into(),
    }
}

fn sample() -> WeatherData {
    let dt = 1_798_120_800; // Fixed example, independent of the system clock.
    let main = MainWeather {
        temp: 24.,
        feels_like: 25.,
        temp_min: 22.,
        temp_max: 26.,
        pressure: 1014.,
        humidity: 63.,
    };
    let weather = vec![Condition {
        description: "Parcialmente nublado".into(),
        icon: "02d".into(),
    }];
    let forecast = (0..40)
        .map(|i| {
            let j = i % 8;
            let t = [27., 29., 25., 21., 18., 16., 19., 23.][j] + [0., -3., -5., -1., 2.][i / 8];
            let wet = (10..=19).contains(&i);
            let icon = if wet {
                "10d"
            } else {
                ["02d", "01d", "03d", "02n", "01n", "01n", "02d", "02d"][j]
            };
            ForecastItem {
                dt: dt + (i as i64 + 1) * 10800,
                main: MainWeather {
                    temp: t,
                    temp_min: t - 0.5,
                    temp_max: t + 0.5,
                    ..main.clone()
                },
                weather: vec![Condition {
                    icon: icon.into(),
                    description: if wet { "Lluvia" } else { "Nubes y claros" }.into(),
                }],
                pop: Some(if wet {
                    0.8
                } else {
                    [0.1, 0., 0.2, 0.35, 0.15, 0.05, 0., 0.1][j]
                }),
            }
        })
        .collect();
    let midnight = dt - (dt - 10800) % 86400;
    WeatherData {
        current: Current {
            name: "Córdoba".into(),
            dt,
            timezone: -10800,
            visibility: Some(10000.),
            main,
            weather,
            wind: Wind {
                speed: 4.5,
                deg: Some(45.),
            },
            clouds: Some(Clouds { all: 38. }),
            sys: Some(Sys {
                country: Some("AR".into()),
                sunrise: Some(midnight + 22260),
                sunset: Some(midnight + 73320),
            }),
        },
        forecast,
    }
}
struct App {
    city: String,
    key: String,
    edit_key: bool,
    demo: bool,
    fahrenheit: bool,
    rain: bool,
    data: WeatherData,
    error: Option<String>,
    recent: Vec<String>,
    rx: Option<Receiver<Result<WeatherData, String>>>,
}
impl App {
    fn new(ctx: &Context) -> Self {
        let mut style = (*ctx.style()).clone();
        style.visuals = Visuals::dark();
        style.visuals.extreme_bg_color = INK;
        style.visuals.override_text_color = Some(PAPER);
        style.visuals.selection.bg_fill = Color32::from_rgb(130, 26, 38);
        style.visuals.selection.stroke.color = PAPER;
        style.visuals.hyperlink_color = CORAL;
        style.visuals.widgets.hovered.bg_stroke.color = CORAL;
        style.visuals.widgets.active.bg_stroke.color = RED;
        style.spacing.item_spacing = vec2(8., 8.);
        style.spacing.interact_size.y = 30.;
        for font in style.text_styles.values_mut() {
            *font = FontId::monospace(14.);
        }
        ctx.set_style(style);
        let mut app = Self {
            city: "Córdoba, AR".into(),
            key: env::var("OPENWEATHER_API_KEY").unwrap_or_default(),
            edit_key: false,
            demo: true,
            fahrenheit: false,
            rain: false,
            data: sample(),
            error: None,
            recent: vec![
                "Córdoba, AR".into(),
                "Buenos Aires, AR".into(),
                "Montevideo, UY".into(),
            ],
            rx: None,
        };
        if !app.key.trim().is_empty() {
            app.search();
        }
        app
    }
    fn search(&mut self) {
        if self.rx.is_some() {
            return;
        }
        self.error = None;
        let key = self.key.trim().to_owned();
        if key.is_empty() {
            self.edit_key = true;
            return;
        }
        let city = self.city.trim().to_owned();
        if city.is_empty() {
            self.error = Some("Ingresá una ciudad.".into());
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        thread::spawn(move || {
            let _ = tx.send(fetch(city, key));
        });
    }
    fn poll(&mut self) {
        let Some(rx) = &self.rx else { return };
        let result = match rx.try_recv() {
            Ok(r) => r,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(_) => Err("Se interrumpió la consulta.".into()),
        };
        self.rx = None;
        match result {
            Ok(data) => {
                let name = location(&data.current);
                self.recent.retain(|s| s != &name);
                self.recent.insert(0, name);
                self.recent.truncate(4);
                self.data = data;
                self.demo = false;
                self.edit_key = false;
            }
            Err(e) => self.error = Some(e),
        }
    }
    fn degrees(&self, t: f64) -> i32 {
        (if self.fahrenheit { t * 1.8 + 32. } else { t }).round() as i32
    }
    fn date(&self, t: i64) -> DateTime<Utc> {
        DateTime::from_timestamp(t + self.data.current.timezone as i64, 0).unwrap_or_default()
    }
    fn time(&self, t: i64) -> String {
        self.date(t).format("%H:%M").to_string()
    }
    fn header(&mut self, ui: &mut Ui) {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 48.), Sense::hover());
        let p = ui.painter();
        icon(p, r.left_center() + vec2(24., 2.), "02d", 2.5);
        pixel(p, r.left_center() + vec2(56., -14.), "METEO", 4., RED);
        if r.width() > 640. {
            label(
                p,
                r.left_center() + vec2(194., 1.),
                Align2::LEFT_CENTER,
                "ESTACIÓN / 01",
                13.,
                FAINT,
            );
        }
        let status = if self.rx.is_some() {
            "CONSULTANDO..."
        } else if self.demo {
            "DATOS DE EJEMPLO"
        } else {
            "OPENWEATHER"
        };
        label(
            p,
            r.right_center(),
            Align2::RIGHT_CENTER,
            status,
            14.,
            if self.demo { GOLD } else { PAPER },
        );
        ui.horizontal(|ui| {
            let w = ui.available_width() - 299.;
            let input = ui.add_sized(
                [w, 34.],
                TextEdit::singleline(&mut self.city)
                    .margin(Margin::symmetric(9, 7))
                    .hint_text("Ciudad, país"),
            );
            if button(ui, "Buscar", 86., RED) || enter(ui, &input) {
                self.search();
            }
            if button(ui, "°C", 40., if !self.fahrenheit { RED } else { FAINT }) {
                self.fahrenheit = false;
            }
            if button(ui, "°F", 40., if self.fahrenheit { RED } else { FAINT }) {
                self.fahrenheit = true;
            }
            if button(
                ui,
                if self.edit_key {
                    "Cerrar"
                } else if self.demo {
                    "Conectar"
                } else {
                    "Clave API"
                },
                100.,
                PAPER,
            ) {
                self.edit_key = !self.edit_key;
            }
        });
        ui.horizontal_wrapped(|ui| {
            for city in self.recent.clone() {
                if ui
                    .add(Button::new(RichText::new(&city).size(12.).color(FAINT)).frame(false))
                    .clicked()
                {
                    self.city = city;
                    self.search();
                }
            }
        });
        if self.edit_key {
            ui.label("Clave de OpenWeather para esta sesión");
            ui.horizontal(|ui| {
                let input = ui.add_sized(
                    [ui.available_width() - 130., 32.],
                    TextEdit::singleline(&mut self.key)
                        .password(true)
                        .hint_text("Pegá tu clave aquí"),
                );
                if button(ui, "Conectar", 116., RED) || enter(ui, &input) {
                    self.search();
                }
            });
            ui.hyperlink_to(
                "Obtener una clave en OpenWeather",
                "https://home.openweathermap.org/api_keys",
            );
        }
        if let Some(e) = &self.error {
            ui.colored_label(CORAL, e);
        }
    }
    fn current(&self, ui: &mut Ui) {
        let c = &self.data.current;
        let sys = c.sys.as_ref();
        let date = self.date(c.dt);
        let (p, r) = panel(
            ui,
            "01  /  CONDICIONES",
            &format!("{}  {}", date.format("%d/%m"), self.time(c.dt)),
            178.,
            RED,
        );
        let cond = c.weather.first();
        let scene = Rect::from_min_max(
            pos2(r.right() - r.width() * 0.44, r.top()),
            r.right_bottom(),
        );
        landscape(&p, scene, cond.map_or("", |w| &w.icon));
        let x = r.left() + 14.;
        let y = r.top();
        let left = p.with_clip_rect(Rect::from_min_max(
            r.min,
            pos2(scene.left() - 3., r.bottom()),
        ));
        label(
            &left,
            pos2(x, y + 19.),
            Align2::LEFT_CENTER,
            location(c),
            16.,
            PAPER,
        );
        let t = format!("{}°", self.degrees(c.main.temp));
        let scale = ((scene.left() - x - 6.) / (6 * t.chars().count()) as f32)
            .floor()
            .min(8.);
        pixel(&left, pos2(x, y + 39.), &t, scale, RED);
        label(
            &left,
            pos2(x, y + 115.),
            Align2::LEFT_CENTER,
            cond.map_or("Sin descripción", |w| &w.description),
            14.,
            PAPER,
        );
        label(
            &left,
            pos2(x, y + 145.),
            Align2::LEFT_CENTER,
            format!("Sensación  {}°", self.degrees(c.main.feels_like)),
            13.,
            RED,
        );
        let solar = |t: Option<i64>| t.map(|v| self.time(v)).unwrap_or("--:--".into());
        label(
            &p,
            scene.center_bottom() - vec2(0., 13.),
            Align2::CENTER_CENTER,
            format!(
                "Sol  {} - {}",
                solar(sys.and_then(|s| s.sunrise)),
                solar(sys.and_then(|s| s.sunset))
            ),
            12.,
            RED,
        );
    }
    fn metrics(&self, ui: &mut Ui) {
        let c = &self.data.current;
        let (p, r) = panel(ui, "02  /  SENSORES", "", 178., RED);
        let direction = c
            .wind
            .deg
            .map(|d| ["N", "NE", "E", "SE", "S", "SO", "O", "NO"][(d / 45.).round() as usize % 8])
            .unwrap_or("");
        let values = [
            ("Humedad", format!("{} %", c.main.humidity)),
            (
                "Viento",
                format!("{:.0} km/h {}", c.wind.speed * 3.6, direction),
            ),
            ("Presión", format!("{} hPa", c.main.pressure)),
            (
                "Visibilidad",
                c.visibility
                    .map(|v| format!("{:.1} km", v / 1000.))
                    .unwrap_or("--".into()),
            ),
            (
                "Nubosidad",
                c.clouds
                    .as_ref()
                    .map(|v| format!("{} %", v.all))
                    .unwrap_or("--".into()),
            ),
            (
                "Mín / Máx ahora",
                format!(
                    "{}° / {}°",
                    self.degrees(c.main.temp_min),
                    self.degrees(c.main.temp_max)
                ),
            ),
        ];
        for (i, (name, value)) in values.iter().enumerate() {
            let y = r.top() + 16. + i as f32 * 29.;
            block(&p, r.left() + 12., y - 3., 6., 6., RED);
            label(
                &p,
                pos2(r.left() + 27., y),
                Align2::LEFT_CENTER,
                name,
                13.,
                FAINT,
            );
            label(
                &p,
                pos2(r.right() - 12., y),
                Align2::RIGHT_CENTER,
                value,
                14.,
                PAPER,
            );
            if i < 5 {
                block(&p, r.left() + 12., y + 14., r.width() - 24., 1., GRID);
            }
        }
    }
    fn chart(&mut self, ui: &mut Ui) {
        let (p, r) = panel(ui, "03  /  PRÓXIMAS 24 H", "", 154., RED);
        for (i, name) in ["Temperatura", "Precipitación"].iter().enumerate() {
            let tab = Rect::from_min_size(
                pos2(r.right() - 241. + i as f32 * 120., r.top() - 27.),
                vec2(118., 25.),
            );
            let response = ui
                .interact(tab, ui.id().with(("chart", i)), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            if response.clicked() {
                self.rain = i == 1;
            }
            let active = self.rain == (i == 1);
            p.rect_filled(
                tab,
                0,
                if active {
                    INK
                } else if response.hovered() {
                    PAPER
                } else {
                    RED
                },
            );
            label(
                &p,
                tab.center(),
                Align2::CENTER_CENTER,
                name,
                13.,
                if active { PAPER } else { INK },
            );
        }
        let data = &self.data.forecast[..self.data.forecast.len().min(8)];
        if data.is_empty() {
            label(
                &p,
                r.center(),
                Align2::CENTER_CENTER,
                "Sin pronóstico disponible",
                14.,
                PAPER,
            );
            return;
        }
        let min = data
            .iter()
            .map(|v| v.main.temp)
            .fold(f64::INFINITY, f64::min);
        let max = data
            .iter()
            .map(|v| v.main.temp)
            .fold(f64::NEG_INFINITY, f64::max);
        let step = (r.width() - 20.) / data.len() as f32;
        for i in 0..4 {
            block(
                &p,
                r.left() + 10.,
                r.bottom() - 30. - i as f32 * 23.,
                r.width() - 20.,
                1.,
                GRID,
            );
        }
        for (i, v) in data.iter().enumerate() {
            let x = r.left() + 10. + step * (i as f32 + 0.5);
            let y = r.bottom() - 30.;
            let (h, s, color) = if self.rain {
                let chance = v.pop.unwrap_or_default();
                (chance as f32 * 70., probability(v.pop), RAIN)
            } else {
                (
                    15. + 55. * ((v.main.temp - min) / (max - min).max(1.)) as f32,
                    format!("{}°", self.degrees(v.main.temp)),
                    if v.main.temp == max { GOLD } else { RED },
                )
            };
            let w = (step * 0.55).min(54.);
            block(&p, x - w / 2., y - h, w, h, color);
            for j in 1..(h / 6.) as i32 {
                block(&p, x - w / 2., y - j as f32 * 6., w, 1., INK);
            }
            label(
                &p,
                pos2(x, y - h - 12.),
                Align2::CENTER_CENTER,
                s,
                14.,
                PAPER,
            );
            label(
                &p,
                pos2(x, y + 15.),
                Align2::CENTER_CENTER,
                self.time(v.dt),
                12.,
                FAINT,
            );
            icon(
                &p,
                pos2(x, r.top() + 17.),
                v.weather.first().map_or("", |w| w.icon.as_str()),
                1.5,
            );
        }
    }
    fn days(&self, ui: &mut Ui) {
        let (p, r) = panel(
            ui,
            "04  /  CINCO DÍAS",
            "MÍN / MÁX    PRECIP. MÁX.",
            130.,
            RED,
        );
        let mut groups = std::collections::BTreeMap::new();
        for v in &self.data.forecast {
            groups
                .entry(self.date(v.dt).date_naive())
                .or_insert_with(Vec::new)
                .push(v);
        }
        let w = r.width() / 5.;
        for (i, (day, items)) in groups.iter().take(5).enumerate() {
            let x = r.left() + w * (i as f32 + 0.5);
            let name = ["LUN", "MAR", "MIÉ", "JUE", "VIE", "SÁB", "DOM"]
                [day.weekday().num_days_from_monday() as usize];
            let lo = items
                .iter()
                .map(|v| v.main.temp_min)
                .fold(f64::INFINITY, f64::min);
            let hi = items
                .iter()
                .map(|v| v.main.temp_max)
                .fold(f64::NEG_INFINITY, f64::max);
            let pop = items.iter().filter_map(|v| v.pop).reduce(f64::max);
            let mid = items[items.len() / 2];
            if i > 0 {
                block(&p, x - w / 2., r.top() + 10., 1., 110., GRID);
            }
            let line =
                |y, s: String, c| label(&p, pos2(x, r.top() + y), Align2::CENTER_CENTER, s, 14., c);
            line(17., format!("{name} {:02}", day.day()), FAINT);
            icon(
                &p,
                pos2(x, r.top() + 52.),
                mid.weather.first().map_or("", |v| &v.icon),
                2.3,
            );
            line(
                87.,
                format!("{}° / {}°", self.degrees(lo), self.degrees(hi)),
                PAPER,
            );
            line(111., probability(pop), RAIN);
        }
    }
}
fn location(c: &Current) -> String {
    match c.sys.as_ref().and_then(|s| s.country.as_ref()) {
        Some(country) => format!("{}, {}", c.name, country),
        None => c.name.clone(),
    }
}
fn probability(value: Option<f64>) -> String {
    value
        .map(|v| format!("{:.0}%", 100. * v))
        .unwrap_or("--".into())
}
fn enter(ui: &Ui, r: &Response) -> bool {
    r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))
}
fn button(ui: &mut Ui, name: &str, width: f32, color: Color32) -> bool {
    ui.add(
        Button::new(RichText::new(name).color(INK))
            .corner_radius(0)
            .fill(color)
            .stroke(Stroke::new(1_f32, INK))
            .min_size(vec2(width, 34.)),
    )
    .clicked()
}
fn panel(ui: &mut Ui, title: &str, detail: &str, h: f32, color: Color32) -> (Painter, Rect) {
    let (outer, _) = ui.allocate_exact_size(vec2(ui.available_width(), h + 34.), Sense::hover());
    let p = ui.painter_at(outer);
    let frame = Rect::from_min_max(outer.min, outer.max - vec2(4., 4.));
    p.rect_filled(frame.translate(vec2(4., 4.)), 0, Color32::BLACK);
    p.rect_filled(frame, 0, color);
    let r = Rect::from_min_max(frame.min + vec2(2., 28.), frame.max - vec2(2., 2.));
    p.rect_filled(r, 0, INK);
    let y = frame.top() + 14.;
    let start = frame.left() + 11.;
    label(&p, pos2(start, y), Align2::LEFT_CENTER, title, 14., INK);
    let end = frame.right() - 12.;
    label(&p, pos2(end, y), Align2::RIGHT_CENTER, detail, 12., INK);
    let x = start + title.chars().count() as f32 * 8.6 + 12.;
    let width = end - detail.chars().count() as f32 * 7.4 - 12. - x;
    if width > 0. {
        for dy in [-4., 0., 4.] {
            block(&p, x, y + dy, width, 1., INK);
        }
    }
    (p, r)
}
impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.poll();
        if self.rx.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        CentralPanel::default()
            .frame(Frame::new().fill(BACKGROUND).inner_margin(18))
            .show(ctx, |ui| {
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        self.header(ui);
                        if ui.available_width() >= 768. {
                            ui.columns(2, |cols| {
                                self.current(&mut cols[0]);
                                self.metrics(&mut cols[1]);
                            });
                        } else {
                            self.current(ui);
                            self.metrics(ui);
                        }
                        self.chart(ui);
                        self.days(ui);
                        ui.colored_label(
                            FAINT,
                            RichText::new(if self.demo {
                                "DEMO  /  Usá Conectar para consultar OpenWeather."
                            } else {
                                "OpenWeather  /  Hora local de la ciudad  /  Intervalos de 3 h"
                            })
                            .size(12.),
                        );
                    });
            });
    }
}
fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([940., 800.])
            .with_min_inner_size([570., 540.]),
        ..Default::default()
    };
    eframe::run_native(
        "Meteo · Estación meteorológica",
        options,
        Box::new(|cc| Ok(Box::new(App::new(&cc.egui_ctx)))),
    )
}
