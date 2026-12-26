# Meteo

Estación meteorológica de escritorio en Rust con una interfaz inspirada en Amiga Workbench. Usa eframe y egui, la fuente monoespaciada Hack y caracteres de píxeles dibujados en `src/retro.rs`.

## Inicio

Ejecutá `cargo run` con Rust estable. Sin clave, el tablero muestra **datos de ejemplo** de Córdoba. Podés cambiar la unidad y explorar ambos gráficos sin conexión.

Para consultar datos reales, buscá una ciudad: la aplicación usa la API gratuita de [Open-Meteo](https://open-meteo.com/en/docs), sin clave API.

## Uso

- Escribí una ciudad y un código de país, por ejemplo `Rosario, AR`, y presioná Enter o **Buscar**.
- Alterná entre °C y °F. El viento se expresa en km/h.
- Elegí **Temperatura** o **Precipitación** para ver las próximas ocho lecturas a intervalos de tres horas.
- El resumen agrupa las primeras cinco fechas disponibles según el desfase horario de la ciudad. Muestra los extremos de los intervalos disponibles y la mayor probabilidad de precipitación de cada fecha. La primera fecha puede ser parcial.

Las consultas usan geocodificación y pronóstico horario de cinco días de Open-Meteo. Si falla una búsqueda, se conserva el último tablero.
