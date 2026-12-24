use super::gpu_stats::{GpuSampler, GpuUsage};
use std::time::{Duration, Instant};
use sysinfo::{Pid, ProcessesToUpdate, System};

#[derive(Clone, Copy, Default)]
pub struct ResourceSnapshot {
    // RustBox process usage
    pub app_cpu_pct: f32,
    pub app_gpu_pct: f32,
    pub app_ram_mb: f32,
    pub app_disk_mb_s: f32,

    // Total system usage
    pub sys_cpu_pct: f32,
    pub sys_gpu_pct: f32,
    pub sys_ram_used_gb: f32,
    pub sys_ram_total_gb: f32,
    pub sys_ram_pct: f32,
    pub sys_disk_mb_s: f32,
}

pub struct ResourceSampler {
    sys: System,
    gpu: GpuSampler,
    pid: Pid,
    last_sample: Instant,
    pub snapshot: ResourceSnapshot,
}

impl ResourceSampler {
    pub fn new() -> Self {
        let pid_u32 = std::process::id();
        let pid = Pid::from_u32(pid_u32);
        let mut sys = System::new();
        sys.refresh_cpu_usage();
        sys.refresh_memory();
        sys.refresh_processes(ProcessesToUpdate::All, true);

        Self {
            sys,
            gpu: GpuSampler::new(pid_u32),
            pid,
            last_sample: Instant::now() - Duration::from_secs(2),
            snapshot: ResourceSnapshot::default(),
        }
    }

    pub fn update_if_due(&mut self) {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_sample).as_secs_f32();
        if elapsed < 0.6 {
            return;
        }
        self.last_sample = now;

        self.sys.refresh_cpu_usage();
        self.sys.refresh_memory();
        self.sys.refresh_processes(ProcessesToUpdate::All, true);

        let num_cpus = self.sys.cpus().len().max(1) as f32;
        let sys_cpu_pct = self.sys.global_cpu_usage().clamp(0.0, 100.0);

        let total_mem = self.sys.total_memory() as f64;
        let used_mem = self.sys.used_memory() as f64;
        let sys_ram_used_gb = (used_mem / (1024.0 * 1024.0 * 1024.0)) as f32;
        let sys_ram_total_gb = (total_mem / (1024.0 * 1024.0 * 1024.0)) as f32;
        let sys_ram_pct = if total_mem > 0.0 {
            ((used_mem / total_mem) * 100.0) as f32
        } else {
            0.0
        };

        let total_sys_disk_bytes: u64 = self
            .sys
            .processes()
            .values()
            .map(|p| {
                let du = p.disk_usage();
                du.read_bytes + du.written_bytes
            })
            .sum();
        let sys_disk_mb_s =
            (total_sys_disk_bytes as f32) / (1024.0 * 1024.0 * elapsed.max(0.01));

        let (app_cpu_pct, app_ram_mb, app_disk_mb_s) =
            if let Some(proc_info) = self.sys.process(self.pid) {
                let cpu = (proc_info.cpu_usage() / num_cpus).clamp(0.0, 100.0);
                let ram = (proc_info.memory() as f32) / (1024.0 * 1024.0);
                let du = proc_info.disk_usage();
                let disk = ((du.read_bytes + du.written_bytes) as f32)
                    / (1024.0 * 1024.0 * elapsed.max(0.01));
                (cpu, ram, disk)
            } else {
                (0.0, 0.0, 0.0)
            };

        let GpuUsage { app_pct, sys_pct } = self.gpu.sample();

        self.snapshot = ResourceSnapshot {
            app_cpu_pct,
            app_gpu_pct: app_pct,
            app_ram_mb,
            app_disk_mb_s,
            sys_cpu_pct,
            sys_gpu_pct: sys_pct,
            sys_ram_used_gb,
            sys_ram_total_gb,
            sys_ram_pct,
            sys_disk_mb_s,
        };
    }
}
