
use crate::system::{SystemData, SystemMonitor};

pub struct App {
    pub monitor: SystemMonitor,
    pub data: SystemData,
    pub running: bool,
    pub refresh_rate: u64,
}

impl App {
    pub fn new() -> Self {
        let mut monitor = SystemMonitor::new();
        let data = monitor.refresh();

        Self {
            monitor,
            data,
            running: true,
            refresh_rate: 1000,
        }
    }

    pub fn refresh(&mut self) {
        self.data = self.monitor.refresh();
    }

    pub fn quit(&mut self) {
        self.running = false;
    }
}
