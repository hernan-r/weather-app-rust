# Meteo

Estación meteorológica de escritorio en Rust con una interfaz inspirada en Amiga Workbench. Usa eframe y egui, la fuente monoespaciada Hack y caracteres de píxeles dibujados en `src/retro.rs`.

## Inicio

Ejecutá `cargo run` con Rust estable. Sin clave, el tablero muestra **datos de ejemplo** de Córdoba. Podés cambiar la unidad y explorar ambos gráficos sin conexión.

Para consultar datos reales, elegí **Conectar**, pegá tu [clave de OpenWeather](https://home.openweathermap.org/api_keys) y confirmá. La clave se conserva en memoria durante la sesión. También podés definir `OPENWEATHER_API_KEY` antes de iniciar para consultar Córdoba automáticamente.

## Uso

- Escribí una ciudad y un código de país, por ejemplo `Rosario, AR`, y presioná Enter o **Buscar**.
- Alterná entre °C y °F. El viento se expresa en km/h.
- Elegí **Temperatura** o **Precipitación** para ver las próximas ocho lecturas a intervalos de tres horas.
- El resumen agrupa las primeras cinco fechas disponibles según el desfase horario de la ciudad. Muestra los extremos de los intervalos disponibles y la mayor probabilidad de precipitación de cada fecha. La primera fecha puede ser parcial.

Las consultas usan geocodificación, clima actual y pronóstico de cinco días de OpenWeather. Si falla una búsqueda, se conserva el último tablero.
