use ratatui::style::Color;

pub const BG_COLOR: Color = Color::Rgb(24, 24, 37);
pub const BORDER_COLOR: Color = Color::Rgb(88, 91, 112);
pub const TEXT_MAIN: Color = Color::Rgb(205, 214, 244);
pub const TEXT_MUTED: Color = Color::Rgb(147, 153, 178);
pub const ACCENT_CYAN: Color = Color::Rgb(137, 220, 235);
pub const ACCENT_GREEN: Color = Color::Rgb(166, 227, 161);
pub const ACCENT_YELLOW: Color = Color::Rgb(249, 226, 175);
pub const ACCENT_PEACH: Color = Color::Rgb(250, 179, 135);
pub const ACCENT_RED: Color = Color::Rgb(243, 139, 168);

pub fn temp_color(temp: f64) -> Color {
    if temp < 45.0 {
        ACCENT_CYAN
    } else if temp < 60.0 {
        ACCENT_GREEN
    } else if temp < 75.0 {
        ACCENT_YELLOW
    } else if temp < 85.0 {
        ACCENT_PEACH
    } else {
        ACCENT_RED
    }
}

pub fn temp_status(temp: f64) -> &'static str {
    if temp < 45.0 {
        "FRÍO"
    } else if temp < 65.0 {
        "NORMAL"
    } else if temp < 80.0 {
        "CALIENTE"
    } else {
        "ALTA"
    }
}