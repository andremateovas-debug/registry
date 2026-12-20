# registry

Monitor de telemetría y temperaturas en tiempo real para consola y web: moderno, ligero y multiplataforma, escrito en **Rust**.


## Características (en desarrollo)
- **TUI moderna en consola:** Paneles con bordes redondeados, mapas de calor dinámicos y gráficas en tiempo real.
- **Bajo consumo:** Pensado para ejecutarse en segundo plano sin afectar el rendimiento ni las temperaturas.
- **Multiplataforma:** Compatible con Linux, Windows y macOS.
- **Interfaz Web (próximamente):** Servidor integrado para consultar la telemetría desde el navegador en un puerto local.


## Stack planeado
- **Core & TUI:** Rust, `ratatui`, `crossterm`, `sysinfo`
- **Web UI:** *(Por definir)*


## Instalación y uso
```bash
git clone [https://github.com/andremateovas-debug/registry.git](https://github.com/andremateovas-debug/registry.git)
cd registry
cargo run --release