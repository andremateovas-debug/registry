use sysinfo::{Components, System};

pub struct SensorSnapshot {
    pub cpu_temp: f64,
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
    pub fn new() -> Self {
        let mut sys = System::new_all();
        sys.refresh_all();
        let components = Components::new_with_refreshed_list();
        Self { sys, components }
    }

    pub fn read(&mut self) -> SensorSnapshot {
        self.sys.refresh_cpu_usage();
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

        // Ordena los núcleos alfabéticamente para mantener la lista estable
        core_temps.sort_by(|a, b| a.0.cmp(&b.0));

        let final_cpu = cpu_temp.unwrap_or_else(|| {
            let usage = self.sys.global_cpu_usage() as f64;
            40.0 + (usage * 0.4)
        });

        SensorSnapshot {
            cpu_temp: final_cpu,
            core_temps,
            nvme_temp,
            wifi_temp,
            acpi_temp,
            zone_count: self.components.len(),
        }
    }
}