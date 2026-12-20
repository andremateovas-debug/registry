use std::{fs, process::Command};
use sysinfo::{Components, System};

pub struct SystemInfo {
    pub host: String,
    pub model: String,
    pub os: String,
    pub kernel: String,
    pub cpu_brand: String,
    pub gpu_brand: String,
    pub total_ram_gb: f64,
}

impl SystemInfo {
    pub fn collect(sys: &System) -> Self {
        let host = System::host_name().unwrap_or_else(|| "linux".to_string());
        let os = System::name().unwrap_or_else(|| "Linux".to_string());
        let kernel = System::kernel_version().unwrap_or_else(|| "?".to_string());
        let cpu_brand = sys
            .cpus()
            .first()
            .map(|c| c.brand().trim().to_string())
            .unwrap_or_else(|| "CPU desconocida".to_string());

        let model = fs::read_to_string("/sys/devices/virtual/dmi/id/product_version")
            .or_else(|_| fs::read_to_string("/sys/devices/virtual/dmi/id/product_name"))
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|_| "PC Linux".to_string());

        let gpu_brand = detect_gpu();
        let total_ram_gb = sys.total_memory() as f64 / (1024.0 * 1024.0 * 1024.0);

        Self {
            host,
            model,
            os,
            kernel,
            cpu_brand,
            gpu_brand,
            total_ram_gb,
        }
    }
}

fn detect_gpu() -> String {
    if let Ok(output) = Command::new("lspci").output() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            if line.contains("VGA compatible controller")
                || line.contains("3D controller")
                || line.contains("Display controller")
            {
                if let Some(name) = line.split(": ").nth(1) {
                    // Recorta el "(rev xx)" final si existe
                    let clean = name.split(" (rev").next().unwrap_or(name).trim();
                    return clean.to_string();
                }
            }
        }
    }
    "Gráficos integrados".to_string()
}

pub struct SensorSnapshot {
    pub cpu_temp: f64,
    pub used_ram_gb: f64,
    pub core_temps: Vec<(String, f64)>,
    pub nvme_temp: Option<f64>,
    pub wifi_temp: Option<f64>,
    pub acpi_temp: Option<f64>,
    pub zone_count: usize,
}

pub struct SensorReader {
    sys: System,
    components: Components,
}

impl SensorReader {
    pub fn new() -> (Self, SystemInfo) {
        let mut sys = System::new_all();
        sys.refresh_all();
        let info = SystemInfo::collect(&sys);
        let components = Components::new_with_refreshed_list();
        (Self { sys, components }, info)
    }

    pub fn read(&mut self) -> SensorSnapshot {
        self.sys.refresh_cpu_usage();
        self.sys.refresh_memory();
        self.components.refresh(true);

        let mut cpu_temp: Option<f64> = None;
        let mut nvme_temp: Option<f64> = None;
        let mut wifi_temp: Option<f64> = None;
        let mut acpi_temp: Option<f64> = None;
        let mut core_temps: Vec<(String, f64)> = Vec::new();

        for c in self.components.iter() {
            let label = c.label().to_lowercase();
            let Some(temp) = c.temperature().map(|t| t as f64) else {
                continue;
            };

            if label.contains("package") || label.contains("tctl") || label.contains("tdie") {
                cpu_temp = Some(temp);
            } else if label.contains("core") {
                core_temps.push((c.label().to_string(), temp));
                if cpu_temp.is_none() {
                    cpu_temp = Some(temp);
                }
            } else if label.contains("nvme") || label.contains("composite") {
                nvme_temp = Some(temp);
            } else if label.contains("iwlwifi") || label.contains("wifi") {
                wifi_temp = Some(temp);
            } else if label.contains("acpitz") {
                acpi_temp = Some(temp);
            }
        }

        core_temps.sort_by(|a, b| a.0.cmp(&b.0));

        let final_cpu = cpu_temp.unwrap_or_else(|| {
            let usage = self.sys.global_cpu_usage() as f64;
            40.0 + (usage * 0.4)
        });

        let used_ram_gb = self.sys.used_memory() as f64 / (1024.0 * 1024.0 * 1024.0);

        SensorSnapshot {
            cpu_temp: final_cpu,
            used_ram_gb,
            core_temps,
            nvme_temp,
            wifi_temp,
            acpi_temp,
            zone_count: self.components.len(),
        }
    }
}