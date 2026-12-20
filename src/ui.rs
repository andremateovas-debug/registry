use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    symbols,
    text::{Line, Span},
    widgets::{
        canvas::{Canvas, Points},
        Block, BorderType, Borders, Paragraph, Sparkline,
    },
    Frame,
};

use crate::{
    app::App,
    theme::{
        temp_color, temp_status, ACCENT_CYAN, ACCENT_GREEN, ACCENT_PEACH, ACCENT_RED,
        ACCENT_YELLOW, BG_COLOR, BORDER_COLOR, TEXT_MAIN, TEXT_MUTED,
    },
};

fn rounded_block(title: &str) -> Block<'_> {
    Block::default()
        .title(Span::styled(
            format!(" {} ", title),
            Style::default().fg(TEXT_MAIN).add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(BORDER_COLOR))
        .style(Style::default().bg(BG_COLOR))
}

pub fn render(f: &mut Frame, app: &App) {
    let area = f.area();
    f.render_widget(Block::default().style(Style::default().bg(BG_COLOR)), area);

    let root = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3), // Encabezado
            Constraint::Length(3), // 5 tarjetas de estado
            Constraint::Min(14),   // Paneles centrales
            Constraint::Length(7), // Matriz térmica y 3 líneas de registro
            Constraint::Length(1), // Pie de página / atajos
        ])
        .split(area);

    render_header(f, app, root[0]);
    render_pills(f, app, root[1]);

    let body = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(root[2]);

    render_cpu_panel(f, app, body[0]);
    render_right_panel(f, app, body[1]);
    render_bottom_panel(f, app, root[3]);
    render_footer(f, root[4]);
}

fn render_header(f: &mut Frame, app: &App, area: Rect) {
    let elapsed = app.start_time.elapsed().as_secs();
    let mins = elapsed / 60;
    let secs = elapsed % 60;
    let estado = if app.frozen { "PAUSADO" } else { "EN ESPERA" };

    let header = Paragraph::new(Line::from(vec![
        Span::styled(
            " 🦀 REGISTRY v0.1.0",
            Style::default().fg(ACCENT_PEACH).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!("   {} ({}) • {}   ", app.info.host, app.info.model, app.info.os),
            Style::default().fg(TEXT_MAIN).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!("{}m {}s | 500ms | Web :8080 [{}]", mins, secs, estado),
            Style::default().fg(ACCENT_YELLOW),
        ),
    ]))
    .block(rounded_block(""))
    .alignment(Alignment::Center);
    f.render_widget(header, area);
}

fn render_pills(f: &mut Frame, app: &App, area: Rect) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(20); 5])
        .split(area);

    let nvme_txt = app
        .nvme_temp
        .map(|t| format!("NVMe: {:.0}°C • OK", t))
        .unwrap_or_else(|| "NVMe: N/D".to_string());

    let wifi_txt = app
        .wifi_temp
        .map(|t| format!("Wi-Fi: {:.0}°C • OK", t))
        .unwrap_or_else(|| "Wi-Fi: N/D".to_string());

    let acpi_txt = app
        .acpi_temp
        .map(|t| format!("Chasis: {:.0}°C", t))
        .unwrap_or_else(|| "Chasis: N/D".to_string());

    let pills = [
        (
            format!("CPU: {:.0}°C • {}", app.cpu_temp, temp_status(app.cpu_temp)),
            temp_color(app.cpu_temp),
        ),
        (nvme_txt, ACCENT_GREEN),
        (wifi_txt, ACCENT_CYAN),
        (acpi_txt, TEXT_MAIN),
        ("Estado: ÓPTIMO".to_string(), ACCENT_GREEN),
    ];

    for (i, (text, color)) in pills.iter().enumerate() {
        let p = Paragraph::new(Span::styled(
            text.as_str(),
            Style::default().fg(*color).add_modifier(Modifier::BOLD),
        ))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(BORDER_COLOR)),
        )
        .alignment(Alignment::Center);
        f.render_widget(p, cols[i]);
    }
}

fn render_cpu_panel(f: &mut Frame, app: &App, area: Rect) {
    let cpu_title = format!("CPU: {}", app.info.cpu_brand);
    let block = rounded_block(&cpu_title);
    let inner = block.inner(area);
    f.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(2), // Temp principal
            Constraint::Length(1), // Barra gradiente
            Constraint::Length(5), // Núcleos
            Constraint::Min(6),    // Gráfica
        ])
        .split(inner);

    let pct = app.cpu_temp.clamp(0.0, 100.0) as usize;
    let temp_line = Line::from(vec![
        Span::styled(
            format!("{:.1}°C", app.cpu_temp),
            Style::default()
                .fg(temp_color(app.cpu_temp))
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!(
                "   mín {:.1}°C  |  pico {:.1}°C  |  {}%",
                app.cpu_min, app.cpu_peak, pct
            ),
            Style::default().fg(ACCENT_YELLOW),
        ),
    ]);
    f.render_widget(Paragraph::new(temp_line), chunks[0]);

    // Barra visual con degradado dinámico
    let bar_width = (chunks[1].width as usize).saturating_sub(2);
    let filled = (bar_width * pct) / 100;
    let bar_spans: Vec<Span> = (0..bar_width)
        .map(|i| {
            if i < filled {
                let ratio = i as f64 / bar_width.max(1) as f64;
                let color = if ratio < 0.35 {
                    ACCENT_CYAN
                } else if ratio < 0.65 {
                    ACCENT_GREEN
                } else if ratio < 0.85 {
                    ACCENT_YELLOW
                } else {
                    ACCENT_PEACH
                };
                Span::styled("█", Style::default().fg(color))
            } else {
                Span::styled("░", Style::default().fg(Color::Rgb(49, 50, 68)))
            }
        })
        .collect();
    f.render_widget(Paragraph::new(Line::from(bar_spans)), chunks[1]);

    // Lista de núcleos reales en 2 columnas
    let core_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[2]);

    let left_cores: Vec<Line> = app
        .core_temps
        .iter()
        .take(4)
        .map(|(name, t)| {
            Line::from(vec![
                Span::styled(format!("{}: ", name), Style::default().fg(TEXT_MUTED)),
                Span::styled(format!("{:.0}°C", t), Style::default().fg(temp_color(*t))),
            ])
        })
        .collect();

    let right_cores: Vec<Line> = app
        .core_temps
        .iter()
        .skip(4)
        .take(4)
        .map(|(name, t)| {
            Line::from(vec![
                Span::styled(format!("{}: ", name), Style::default().fg(TEXT_MUTED)),
                Span::styled(format!("{:.0}°C", t), Style::default().fg(temp_color(*t))),
            ])
        })
        .collect();

    f.render_widget(Paragraph::new(left_cores), core_cols[0]);
    f.render_widget(Paragraph::new(right_cores), core_cols[1]);

    // Gráfica Braille rellena de puntitos
    render_filled_chart(f, chunks[3], &app.cpu_history, 30.0, 90.0, ACCENT_PEACH);
}

fn render_right_panel(f: &mut Frame, app: &App, area: Rect) {
    let split = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(62), Constraint::Percentage(38)])
        .split(area);

    // Panel secundario con sensor real (Wi-Fi o NVMe)
    let sec_block = rounded_block("RED Y TÉRMICAS DEL SISTEMA");
    let sec_inner = sec_block.inner(split[0]);
    f.render_widget(sec_block, split[0]);

    let sec_chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([Constraint::Length(2), Constraint::Min(5)])
        .split(sec_inner);

    let sec_temp = app.wifi_temp.or(app.nvme_temp).unwrap_or(0.0);
    let sec_label = if app.wifi_temp.is_some() {
        "Adaptador Wi-Fi (iwlwifi_1)"
    } else {
        "Almacenamiento (nvme)"
    };

    let sec_info = vec![
        Line::from(Span::styled(sec_label, Style::default().fg(TEXT_MAIN))),
        Line::from(Span::styled(
            format!("{:.1}°C | Estado: {}", sec_temp, temp_status(sec_temp)),
            Style::default().fg(ACCENT_CYAN),
        )),
    ];
    f.render_widget(Paragraph::new(sec_info), sec_chunks[0]);

    // Gráfica Braille secundaria rellena de puntitos
    render_filled_chart(f, sec_chunks[1], &app.secondary_history, 25.0, 75.0, ACCENT_CYAN);

    // Almacenamiento y sistema
    let bottom_right = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(split[1]);

    let nvme_line = match app.nvme_temp {
        Some(t) => Line::from(vec![
            Span::styled("NVMe SSD: ", Style::default().fg(TEXT_MUTED)),
            Span::styled(format!("{:.1}°C (Sano)", t), Style::default().fg(ACCENT_GREEN)),
        ]),
        None => Line::from(vec![
            Span::styled("NVMe SSD: ", Style::default().fg(TEXT_MUTED)),
            Span::styled("No detectado", Style::default().fg(TEXT_MUTED)),
        ]),
    };

    let acpi_line = match app.acpi_temp {
        Some(t) => format!("ACPI/Chasis: {:.1}°C", t),
        None => "ACPI/Chasis: N/D".to_string(),
    };

    let storage = Paragraph::new(vec![
        nvme_line,
        Line::from(Span::styled(acpi_line, Style::default().fg(ACCENT_CYAN))),
        Line::from(Span::styled("Interfaz: hwmon / sysfs", Style::default().fg(TEXT_MAIN))),
    ])
    .block(rounded_block("ALMACENAMIENTO Y SENSORES"));
    f.render_widget(storage, bottom_right[0]);

    let system_info = Paragraph::new(vec![
        Line::from(Span::styled(
            format!("GPU: {}", app.info.gpu_brand),
            Style::default().fg(ACCENT_CYAN),
        )),
        Line::from(Span::styled(
            format!("RAM: {:.1} / {:.1} GiB", app.used_ram_gb, app.info.total_ram_gb),
            Style::default().fg(TEXT_MAIN),
        )),
        Line::from(Span::styled(
            format!("Kernel: {}", app.info.kernel),
            Style::default().fg(TEXT_MUTED),
        )),
    ])
    .block(rounded_block("HARDWARE Y SISTEMA"));
    f.render_widget(system_info, bottom_right[1]);
}

fn render_bottom_panel(f: &mut Frame, app: &App, area: Rect) {
    let block = rounded_block("MATRIZ TÉRMICA Y REGISTRO DE TELEMETRÍA");
    let inner = block.inner(area);
    f.render_widget(block, area);

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .horizontal_margin(1)
        .constraints([Constraint::Percentage(45), Constraint::Percentage(55)])
        .split(inner);

    let sparkline = Sparkline::default()
        .data(&app.sparkline_data)
        .max(90)
        .style(Style::default().fg(ACCENT_GREEN));
    f.render_widget(sparkline, cols[0]);

    let log_lines: Vec<Line> = app
        .logs
        .iter()
        .map(|l| Line::from(Span::styled(l.as_str(), Style::default().fg(TEXT_MUTED))))
        .collect();
    f.render_widget(Paragraph::new(log_lines), cols[1]);
}

fn render_footer(f: &mut Frame, area: Rect) {
    let footer = Paragraph::new(Line::from(vec![
        Span::styled(
            " q ",
            Style::default().fg(ACCENT_RED).add_modifier(Modifier::BOLD),
        ),
        Span::styled("Salir  |  ", Style::default().fg(TEXT_MUTED)),
        Span::styled(
            "f ",
            Style::default()
                .fg(ACCENT_YELLOW)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled("Pausar  |  ", Style::default().fg(TEXT_MUTED)),
        Span::styled(
            "r ",
            Style::default()
                .fg(ACCENT_CYAN)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled("Reiniciar pico  |  ", Style::default().fg(TEXT_MUTED)),
        Span::styled(
            "w ",
            Style::default()
                .fg(ACCENT_GREEN)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            "Vista Web (puerto 8080 - pronto)",
            Style::default().fg(TEXT_MUTED),
        ),
    ]))
    .alignment(Alignment::Left);
    f.render_widget(footer, area);
}



fn render_filled_chart(
    f: &mut Frame,
    area: Rect,
    data: &[(f64, f64)],
    y_min: f64,
    y_max: f64,
    _color: Color,
) {
    let x_min = data.first().map(|p| p.0).unwrap_or(0.0);
    let x_max = data.last().map(|p| p.0).unwrap_or(60.0).max(x_min + 1.0);

    // 5 bandas de color tipo mapa de calor / arcoíris (de abajo hacia arriba)
    let bands = [
        ACCENT_CYAN,
        ACCENT_GREEN,
        ACCENT_YELLOW,
        ACCENT_PEACH,
        ACCENT_RED,
    ];
    let mut band_points: Vec<Vec<(f64, f64)>> = vec![Vec::new(); bands.len()];
    let mut top_points: Vec<Vec<(f64, f64)>> = vec![Vec::new(); bands.len()];

    let step = (y_max - y_min) / 28.0; // Densidad vertical de puntitos

    for &(x, y) in data {
        // Clasifica cada punto de relleno según su altura
        let mut curr_y = y_min;
        while curr_y <= y {
            let ratio = ((curr_y - y_min) / (y_max - y_min)).clamp(0.0, 0.999);
            let idx = (ratio * bands.len() as f64) as usize;
            band_points[idx].push((x, curr_y));
            curr_y += step;
        }

        // Borde superior también coloreado según su valor
        let top_ratio = ((y - y_min) / (y_max - y_min)).clamp(0.0, 0.999);
        let top_idx = (top_ratio * bands.len() as f64) as usize;
        top_points[top_idx].push((x, y));
    }

    let canvas = Canvas::default()
        .marker(symbols::Marker::Braille)
        .background_color(BG_COLOR)
        .x_bounds([x_min, x_max])
        .y_bounds([y_min, y_max])
        .paint(|ctx| {
            for (i, &band_color) in bands.iter().enumerate() {
                if !band_points[i].is_empty() {
                    ctx.draw(&Points {
                        coords: &band_points[i],
                        color: band_color,
                    });
                }
                if !top_points[i].is_empty() {
                    ctx.draw(&Points {
                        coords: &top_points[i],
                        color: band_color,
                    });
                }
            }
        });

    f.render_widget(canvas, area);
}