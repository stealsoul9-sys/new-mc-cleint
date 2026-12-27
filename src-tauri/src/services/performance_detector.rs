use crate::services::java_manager::JavaManager;
use serde::{Deserialize, Serialize};
use sysinfo::System;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareReport {
    pub cpu_brand: String,
    pub cpu_cores: usize,
    pub total_memory_mb: u64,
    pub available_memory_mb: u64,
    pub os_name: String,
    pub java_versions: Vec<String>,
    pub recommended_profile: String,
    pub recommended_memory_mb: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizationModSpec {
    pub slug: String,
    pub name: String,
    pub loaders: Vec<String>,
    pub purpose: String,
    pub profiles: Vec<String>,
}

pub struct PerformanceDetector;

impl PerformanceDetector {
    pub fn detect() -> HardwareReport {
        let mut sys = System::new_all();
        sys.refresh_memory();
        sys.refresh_cpu_all();

        let cpu_brand = sys
            .cpus()
            .first()
            .map(|c| c.brand().trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Unknown CPU".to_string());
        let cpu_cores = sys.cpus().len().max(1);
        let total_memory_mb = sys.total_memory() / (1024 * 1024);
        let available_memory_mb = sys.available_memory() / (1024 * 1024);
        let os_name = System::long_os_version().unwrap_or_else(|| std::env::consts::OS.to_string());

        let java_versions = JavaManager::detect_installations()
            .into_iter()
            .map(|j| format!("Java {} ({})", j.major, j.version))
            .collect();

        // Conservative RAM recommendation (avoid over-allocating)
        let recommended_memory_mb: u32 = if total_memory_mb >= 16384 {
            6144
        } else if total_memory_mb >= 8192 {
            4096
        } else if total_memory_mb >= 4096 {
            2560
        } else {
            1536
        };

        let recommended_profile = if total_memory_mb <= 6144 || cpu_cores <= 4 {
            "ultra_performance"
        } else if total_memory_mb >= 16384 && cpu_cores >= 8 {
            "visual_quality"
        } else {
            "balanced"
        }
        .to_string();

        HardwareReport {
            cpu_brand,
            cpu_cores,
            total_memory_mb,
            available_memory_mb,
            os_name,
            java_versions,
            recommended_profile,
            recommended_memory_mb,
        }
    }

    pub fn optimization_catalog() -> Vec<OptimizationModSpec> {
        vec![
            OptimizationModSpec {
                slug: "sodium".into(),
                name: "Sodium".into(),
                loaders: vec!["fabric".into(), "neoforge".into(), "quilt".into()],
                purpose: "Modern rendering engine replacement for frame-time stability.".into(),
                profiles: vec!["ultra_performance".into(), "balanced".into(), "visual_quality".into()],
            },
            OptimizationModSpec {
                slug: "lithium".into(),
                name: "Lithium".into(),
                loaders: vec!["fabric".into(), "neoforge".into(), "quilt".into()],
                purpose: "General game-logic and tick optimization without altering gameplay.".into(),
                profiles: vec!["ultra_performance".into(), "balanced".into()],
            },
            OptimizationModSpec {
                slug: "ferrite-core".into(),
                name: "FerriteCore".into(),
                loaders: vec!["fabric".into(), "forge".into(), "neoforge".into(), "quilt".into()],
                purpose: "Reduces Minecraft memory footprint.".into(),
                profiles: vec!["ultra_performance".into(), "balanced".into()],
            },
            OptimizationModSpec {
                slug: "immediatelyfast".into(),
                name: "ImmediatelyFast".into(),
                loaders: vec!["fabric".into(), "forge".into(), "neoforge".into()],
                purpose: "Optimizes immediate-mode HUD, text, and entity rendering.".into(),
                profiles: vec!["ultra_performance".into(), "balanced".into()],
            },
            OptimizationModSpec {
                slug: "entityculling".into(),
                name: "Entity Culling".into(),
                loaders: vec!["fabric".into(), "forge".into(), "neoforge".into(), "quilt".into()],
                purpose: "Skips rendering entities and block entities hidden behind walls.".into(),
                profiles: vec!["ultra_performance".into(), "balanced".into()],
            },
            OptimizationModSpec {
                slug: "modernfix".into(),
                name: "ModernFix".into(),
                loaders: vec!["fabric".into(), "forge".into(), "neoforge".into()],
                purpose: "Improves startup times and reduces peak RAM usage.".into(),
                profiles: vec!["ultra_performance".into(), "balanced".into()],
            },
        ]
    }
}
