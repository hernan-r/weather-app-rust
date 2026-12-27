<div align="center">
  <img src="Meteo.png" width="96" height="96" alt="">
  <h1>Meteo</h1>
  <p><a href="README.md" lang="es">Español</a> · <strong>English</strong></p>
  <p><strong>Current weather and a five-day forecast on a retro desktop dashboard.</strong></p>
  <p>
    <a href="https://www.rust-lang.org/"><img alt="Rust · 2024 edition" src="https://img.shields.io/badge/Rust-2024-FF4044?style=flat-square&amp;logo=rust&amp;logoColor=white&amp;labelColor=1B1416"></a>
    <a href="https://docs.rs/eframe/0.31.1/eframe/"><img alt="eframe and egui 0.31" src="https://img.shields.io/badge/eframe_%2B_egui-0.31-FFC35A?style=flat-square&amp;labelColor=1B1416"></a>
    <a href="https://open-meteo.com/en/docs"><img alt="Open-Meteo · no API key required" src="https://img.shields.io/badge/Open--Meteo-no_API_key_required-87D3E8?style=flat-square&amp;labelColor=1B1416"></a>
  </p>
  <p>
    <a href="#quick-start">Quick start</a> ·
    <a href="#dashboard">Dashboard</a> ·
    <a href="#frequently-asked-questions">Frequently asked questions</a> ·
    <a href="#development">Development</a>
  </p>
  <img src="docs/images/meteo-demo.png" width="940" alt="Meteo dashboard with sample data for Rosario: 24 °C, partly cloudy skies, a temperature chart and a five-day forecast.">
</div>

## Quick start

You’ll need [stable Rust with Cargo](https://www.rust-lang.org/tools/install) and a graphical desktop session. Download the repository via **Code → Download ZIP** or clone it with Git. Open a terminal in the folder containing `Cargo.toml` and run:

```sh
cargo run --locked
```

Meteo starts with **DATOS DE EJEMPLO** (sample data) for Rosario, Argentina. Once the dependencies are downloaded, you can explore the demo offline.

**To check live weather**, enter `Montevideo, UY` and press <kbd>Enter</kbd> or click **Buscar** (Search). When the header changes to **OPEN-METEO**, the dashboard shows the city’s weather in local time. To refresh the data, repeat the search or select a recent city.

## Dashboard

| Panel | What it shows |
| :--- | :--- |
| **01 · Conditions** | Temperature, feels-like temperature, sky conditions, sunrise and sunset. |
| **02 · Sensors** | Humidity, wind in km/h, pressure, visibility, cloud cover and today’s low and high temperatures. |
| **03 · Next 24 hours** | Eight readings spaced three hours apart. Switch between **Temperatura** (Temperature) and **Precipitación** (Precipitation) to see degrees or the chance of precipitation. |
| **04 · Five days** | Today and the next four days, with each day’s low and high temperatures and peak chance of precipitation. |

The **°C** and **°F** buttons switch all temperatures without sending another request. A `--` indicates that a reading is unavailable.

## Frequently asked questions

<details>
<summary><strong>How do I tell cities with the same name apart?</strong></summary>

Add a comma followed by the two-letter country code, for example `Córdoba, AR` or `Córdoba, ES`. Meteo uses the first match returned by the search service. Full country names do not filter the results.

</details>

<details>
<summary><strong>Why do I still see the previous city?</strong></summary>

If a search fails, Meteo shows a message and keeps the previous dashboard. Check the city and time in the **Condiciones** (Conditions) panel. If you’ve reached Open-Meteo’s request limit, wait before searching again.

</details>

<details>
<summary><strong>What data does Meteo send when I search?</strong></summary>

Meteo sends the city name and optional country code to the geocoding service. It then requests a forecast using the location’s coordinates. Recent cities are stored in memory for the duration of the session.

</details>

## Development

| File | Contents |
| :--- | :--- |
| [`src/main.rs`](src/main.rs) | Open-Meteo requests, data conversion and dashboard panels. |
| [`src/retro.rs`](src/retro.rs) | Color palette, pixel lettering, icons and landscapes. |
| [`src/tests.rs`](src/tests.rs) | Tests using local data and an optional live API request. |

### Verify changes

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

By default, tests do not contact external services. To include a live search for Rosario and verify the five-day forecast, run the following with an internet connection:

```sh
cargo test --locked -- --include-ignored
```

To build the optimized executable:

```sh
cargo build --release --locked
```

Cargo writes the executable to `target/release/weather-app-rust` (`weather-app-rust.exe` on Windows).

## Sources and attribution

Weather data by [Open-Meteo](https://open-meteo.com/) under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Meteo uses the [geocoding](https://open-meteo.com/en/docs/geocoding-api) and [forecast](https://open-meteo.com/en/docs) APIs, converts units and groups hourly readings by local date. The screenshot shows sample data.

---

<p align="center">Created by <a href="https://github.com/hernan-r">hernan-r</a></p>
