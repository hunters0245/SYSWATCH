
use sysinfo::{Disks, System};

pub struct SystemData {
    pub cpu_usage: f32,
    pub used_memory: u64,
    pub total_memory: u64,
    pub used_swap: u64,
    pub total_swap: u64,
    pub os_name: String,
    pub os_version: String,
    pub hostname: String,
    pub uptime: u64,
    pub disks: Vec<DiskData>,
    pub processes: Vec<ProcessData>,
}

pub struct DiskData {
    pub name: String,
    pub total: u64,
    pub available: u64,
}

pub struct ProcessData {
    pub pid: String,
    pub name: String,
    pub cpu: f32,
    pub memory: u64,
}

pub struct SystemMonitor {
    system: System,
    disks: Disks,
}

impl SystemMonitor {
    pub fn new() -> Self {
        let mut system = System::new_all();
        system.refresh_all();

        let disks = Disks::new_with_refreshed_list();

        Self { system, disks }
    }

    pub fn refresh(&mut self) -> SystemData {
        self.system.refresh_all();

        let cpu_usage = self.system.global_cpu_info().cpu_usage();

        let mut processes: Vec<ProcessData> = self.system
            .processes()
            .iter()
            .map(|(pid, process)| ProcessData {
                pid: pid.to_string(),
                name: process.name().to_string(),
                cpu: process.cpu_usage(),
                memory: process.memory(),
            })
            .collect();

        processes.sort_by(|a, b| {
            b.cpu.partial_cmp(&a.cpu)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        processes.truncate(10);

        let disk_data = self.disks
            .iter()
            .map(|disk| DiskData {
                name: disk.mount_point().display().to_string(),
                total: disk.total_space(),
                available: disk.available_space(),
            })
            .collect();

        SystemData {
            cpu_usage,
            used_memory: self.system.used_memory(),
            total_memory: self.system.total_memory(),
            used_swap: self.system.used_swap(),
            total_swap: self.system.total_swap(),
            os_name: System::name()
                .unwrap_or_else(|| "Unknown".to_string()),
            os_version: System::os_version()
                .unwrap_or_else(|| "Unknown".to_string()),
            hostname: System::host_name()
                .unwrap_or_else(|| "Unknown".to_string()),
            uptime: System::uptime(),
            disks: disk_data,
            processes,
        }
    }
}
