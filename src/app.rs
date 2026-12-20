use std::time::Instant;



use crate::sensors::{SensorReader, SystemInfo};

pub struct App {
    reader: SensorReader,
    pub cpu_temp: f64,
    pub cpu_peak: f64,
    pub cpu_min: f64,
    pub nvme_temp: Option<f64>,
    pub wifi_temp: Option<f64>,
    pub acpi_temp: Option<f64>,
    pub core_temps: Vec<(String, f64)>,
    pub cpu_history: Vec<(f64, f64)>,
    pub secondary_history: Vec<(f64, f64)>,
    pub sparkline_data: Vec<u64>,
    pub tick_count: u64,
    pub start_time: Instant,
    pub frozen: bool,
    pub logs: Vec<String>,
    pub info: SystemInfo,
    pub used_ram_gb: f64,
}

impl App {
    pub fn new() -> Self {
        let (mut reader, info) = SensorReader::new();
        let initial = reader.read();

        let mut cpu_history = Vec::new();
        let mut secondary_history = Vec::new();
        let mut sparkline_data = Vec::new();

        let sec_val = initial.wifi_temp.or(initial.nvme_temp).unwrap_or(40.0);

        for i in 0..60 {
            cpu_history.push((i as f64, initial.cpu_temp));
            secondary_history.push((i as f64, sec_val));
            sparkline_data.push(initial.cpu_temp as u64);
        }

        Self {
            reader,
            cpu_temp: initial.cpu_temp,
            cpu_peak: initial.cpu_temp,
            cpu_min: initial.cpu_temp,
            nvme_temp: initial.nvme_temp,
            wifi_temp: initial.wifi_temp,
            acpi_temp: initial.acpi_temp,
            core_temps: initial.core_temps,
            cpu_history,
            secondary_history,
            sparkline_data,
            tick_count: 60,
            start_time: Instant::now(),
            frozen: false,
            logs: vec![
                format!("[INICIO] Sensores Linux (hwmon): {} zonas detectadas", initial.zone_count),
                "[WEB UI] Servidor en 127.0.0.1:8080 (próximamente)".to_string(),
                "[ESTADO] Monitoreo térmico en tiempo real activo".to_string(),
            ],
            info,
            used_ram_gb: initial.used_ram_gb,
        }
    }

    pub fn update(&mut self) {
        if self.frozen {
            return;
        }

        let snap = self.reader.read();
        self.cpu_temp = snap.cpu_temp;
        self.nvme_temp = snap.nvme_temp;
        self.wifi_temp = snap.wifi_temp;
        self.acpi_temp = snap.acpi_temp;
        self.core_temps = snap.core_temps;
        self.used_ram_gb = snap.used_ram_gb;

        if self.cpu_temp > self.cpu_peak {
            self.cpu_peak = self.cpu_temp;
        }
        if self.cpu_temp < self.cpu_min {
            self.cpu_min = self.cpu_temp;
        }

        let sec_val = self.wifi_temp.or(self.nvme_temp).unwrap_or(self.cpu_temp);

        self.cpu_history.push((self.tick_count as f64, self.cpu_temp));
        self.secondary_history.push((self.tick_count as f64, sec_val));
        self.sparkline_data.push(self.cpu_temp as u64);

        if self.cpu_history.len() > 60 {
            self.cpu_history.remove(0);
        }
        if self.secondary_history.len() > 60 {
            self.secondary_history.remove(0);
        }
        if self.sparkline_data.len() > 60 {
            self.sparkline_data.remove(0);
        }

        self.tick_count += 1;
    }

    pub fn reset_peak(&mut self) {
        self.cpu_peak = self.cpu_temp;
        self.cpu_min = self.cpu_temp;
        self.logs.push(format!("[REINICIO] Pico térmico reiniciado a {:.1}°C", self.cpu_temp));
        if self.logs.len() > 3 {
            self.logs.remove(0);
        }
    }
}