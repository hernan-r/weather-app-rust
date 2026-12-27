<div align="center">
  <img src="Meteo.png" width="96" height="96" alt="">
  <h1>Meteo</h1>
  <p><strong>Español</strong> · <a href="README.en.md" lang="en">English</a></p>
  <p><strong>El tiempo actual y el pronóstico de cinco días en un tablero de escritorio con estética retro.</strong></p>
  <p>
    <a href="https://www.rust-lang.org/es/"><img alt="Rust · edición 2024" src="https://img.shields.io/badge/Rust-2024-FF4044?style=flat-square&amp;logo=rust&amp;logoColor=white&amp;labelColor=1B1416"></a>
    <a href="https://docs.rs/eframe/0.31.1/eframe/"><img alt="eframe y egui 0.31" src="https://img.shields.io/badge/eframe_%2B_egui-0.31-FFC35A?style=flat-square&amp;labelColor=1B1416"></a>
    <a href="https://open-meteo.com/en/docs"><img alt="Open-Meteo · sin clave de API" src="https://img.shields.io/badge/Open--Meteo-sin_clave_de_API-87D3E8?style=flat-square&amp;labelColor=1B1416"></a>
  </p>
  <p>
    <a href="#inicio-rápido">Inicio rápido</a> ·
    <a href="#el-tablero">El tablero</a> ·
    <a href="#preguntas-frecuentes">Preguntas frecuentes</a> ·
    <a href="#desarrollo">Desarrollo</a>
  </p>
  <img src="docs/images/meteo-demo.png" width="940" alt="Tablero de Meteo con datos de ejemplo de Rosario: 24 °C, cielo parcialmente nublado, gráfico de temperatura y pronóstico de cinco días.">
</div>

## Inicio rápido

Necesitás [Rust estable con Cargo](https://www.rust-lang.org/tools/install) y una sesión gráfica. Descargá el repositorio desde **Code → Download ZIP** o clonalo con Git. Abrí una terminal en la carpeta que contiene `Cargo.toml` y ejecutá:

```sh
cargo run --locked
```

Meteo arranca con **DATOS DE EJEMPLO** de Rosario, Argentina. Una vez descargadas las dependencias, podés explorar la demo sin conexión.

**Para consultar el tiempo real**, escribí `Montevideo, UY` y presioná <kbd>Enter</kbd> o **Buscar**. Cuando el encabezado cambie a **OPEN-METEO**, vas a ver los datos de la ciudad en su hora local. Para actualizarlos, repetí la búsqueda o elegí una ciudad reciente.

## El tablero

| Panel | Qué podés consultar |
| :--- | :--- |
| **01 · Condiciones** | Temperatura, sensación térmica, estado del cielo y horarios de salida y puesta del sol. |
| **02 · Sensores** | Humedad, viento en km/h, presión, visibilidad, nubosidad y temperaturas mínima y máxima de hoy. |
| **03 · Próximas 24 h** | Ocho lecturas separadas por tres horas. Alterná entre **Temperatura** y **Precipitación** para ver los grados o la probabilidad de precipitación. |
| **04 · Cinco días** | Hoy y los cuatro días siguientes, con las temperaturas extremas y la mayor probabilidad de precipitación de cada fecha. |

Los botones **°C** y **°F** cambian todas las temperaturas sin repetir la consulta. Un valor `--` indica que el dato no está disponible.

## Preguntas frecuentes

<details>
<summary><strong>¿Cómo distingo ciudades con el mismo nombre?</strong></summary>

Agregá el código de país de dos letras después de una coma, por ejemplo `Córdoba, AR` o `Córdoba, ES`. Meteo usa la primera coincidencia que devuelve el buscador. El nombre completo del país no se usa como filtro.

</details>

<details>
<summary><strong>¿Por qué sigo viendo la ciudad anterior?</strong></summary>

Si la búsqueda falla, Meteo muestra un mensaje y conserva el último tablero. Revisá la ciudad y la hora del panel **Condiciones**. Si alcanzaste el límite de consultas de Open-Meteo, esperá antes de volver a buscar.

</details>

<details>
<summary><strong>¿Qué datos se envían al buscar?</strong></summary>

Meteo envía el nombre de la ciudad y, si lo indicás, el código de país al servicio de geocodificación. Después consulta el pronóstico con las coordenadas de esa ubicación. Las ciudades recientes se guardan en memoria durante la sesión.

</details>

## Desarrollo

| Archivo | Contenido |
| :--- | :--- |
| [`src/main.rs`](src/main.rs) | Consultas a Open-Meteo, conversión de datos y paneles de la interfaz. |
| [`src/retro.rs`](src/retro.rs) | Paleta de colores, tipografía de píxeles, íconos y paisajes. |
| [`src/tests.rs`](src/tests.rs) | Pruebas con datos locales y consulta opcional a la API real. |

### Verificar los cambios

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Por defecto, las pruebas no consultan servicios externos. Para incluir la búsqueda real de Rosario y verificar el pronóstico de cinco días, ejecutá con conexión:

```sh
cargo test --locked -- --include-ignored
```

Para compilar el ejecutable optimizado:

```sh
cargo build --release --locked
```

Cargo genera `target/release/weather-app-rust` (`weather-app-rust.exe` en Windows).

## Fuentes y atribución

Datos meteorológicos de [Open-Meteo](https://open-meteo.com/) bajo [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/deed.es). Meteo usa las API de [geocodificación](https://open-meteo.com/en/docs/geocoding-api) y [pronóstico](https://open-meteo.com/en/docs), convierte unidades y agrupa las lecturas horarias por fecha local. Los datos de la captura son de ejemplo.

---

<p align="center">Creada por <a href="https://github.com/hernan-r">hernan-r</a></p>
