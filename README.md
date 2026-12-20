# registry

![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)
![Linux](https://img.shields.io/badge/Linux-FCC624?style=for-the-badge&logo=linux&logoColor=black)
![Windows](https://img.shields.io/badge/Windows-0078D6?style=for-the-badge&logo=windows&logoColor=white)
![macOS](https://img.shields.io/badge/macOS-000000?style=for-the-badge&logo=apple&logoColor=white)

Monitor de telemetría y temperaturas en tiempo real para consola (y próximamente web): moderno, ligero y escrito en **Rust**.

![Preview](assets/preview.png)

## Características actuales (`v0.1.0` - Linux)
- **TUI moderna en consola:** Interfaz en español con bordes redondeados, tarjetas de estado y paleta estilo *Catppuccin / Tokyo Night*.
- **Gráficas térmicas con degradado:** Área bajo la curva rellena con puntos *Braille* y mapa de calor dinámico (cian → verde → amarillo → durazno → rojo).
- **Lectura real de sensores:** Compatible con `hwmon` / `thermal_zone` en Linux (`coretemp`, `nvme`, `iwlwifi`, `acpitz`).
- **Detección automática de hardware:** Muestra el modelo del equipo, CPU, GPU, RAM usada/total, sistema operativo y kernel sin depender de herramientas externas.
- **Bajo consumo:** Diseñado para monitorear en segundo plano sin afectar el rendimiento ni las temperaturas.

## En camino (Roadmap)
- [ ] **Interfaz Web integrada:** Servidor local en el puerto `:8080` para consultar la telemetría desde el navegador.
- [ ] **Soporte multiplataforma:** Módulos de sensores para Windows y macOS.
- [ ] **Temas intercambiables:** Cambio en caliente entre paletas modernas (`t Toggle Theme`).

## Instalación y uso

### Opción 1: Descargar binario (sin instalar Rust)
Descarga el binario `registry-linux-x86_64` desde la sección de [**Releases**](https://github.com/andremateovas-debug/registry/releases):

```bash
chmod +x registry-linux-x86_64
./registry-linux-x86_64

```

### Opción 2: Compilar desde el código fuente

Requiere tener instalado **Rust** (`cargo`):

```bash
git clone [https://github.com/andremateovas-debug/registry.git](https://github.com/andremateovas-debug/registry.git)
cd registry
cargo run --release

```

## Atajos de teclado

| Tecla | Acción |
| --- | --- |
| `q` / `Esc` | Salir de la aplicación |
| `f` | Pausar / reanudar la lectura de sensores |
| `r` | Reiniciar temperatura mínima y pico máximo |
| `w` | Vista Web en `:8080` *(próximamente)* |

## Estructura del proyecto

```text
src/
├── main.rs      # Loop principal, terminal (crossterm) y eventos de teclado
├── app.rs       # Estado de la aplicación, historiales y registros
├── sensors.rs   # Lectura de sensores en Linux y detección de hardware
├── theme.rs     # Paleta de colores y lógica de mapa de calor
└── ui.rs        # Renderizado de paneles y gráficas (ratatui)

```

## Stack tecnológico

* **Core & TUI:** Rust, `ratatui`, `crossterm`, `sysinfo`
* **Web UI:** *(Por definir)*

## Licencia

Distribuido bajo licencia Apache-2.0 / MIT.
(preview.png)`.

```
