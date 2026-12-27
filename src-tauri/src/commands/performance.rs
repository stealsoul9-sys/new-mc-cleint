use crate::services::performance_detector::{
    HardwareReport, OptimizationModSpec, PerformanceDetector,
};

#[tauri::command]
pub fn detect_hardware() -> HardwareReport {
    PerformanceDetector::detect()
}

#[tauri::command]
pub fn get_optimization_catalog() -> Vec<OptimizationModSpec> {
    PerformanceDetector::optimization_catalog()
}
