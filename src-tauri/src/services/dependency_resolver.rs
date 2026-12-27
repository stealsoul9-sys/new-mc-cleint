use crate::models::{
    minecraft_profile::MinecraftProfile, CompatibilityReport, InstalledItem, ProjectDependency,
    ProjectType, ProjectVersion,
};

pub struct DependencyResolver;

impl DependencyResolver {
    /// Checks version compatibility against the target profile and identifies missing required dependencies.
    pub fn check_compatibility(
        profile: &MinecraftProfile,
        project_type: ProjectType,
        version: &ProjectVersion,
        installed: &[InstalledItem],
    ) -> CompatibilityReport {
        let mut warnings = Vec::new();
        let mut missing_dependencies: Vec<ProjectDependency> = Vec::new();

        // Check Minecraft version compatibility
        if !version.game_versions.is_empty()
            && !version
                .game_versions
                .iter()
                .any(|v| v == &profile.minecraft_version)
        {
            warnings.push(format!(
                "This file targets Minecraft {:?}, which does not match profile '{}' ({}).",
                version.game_versions, profile.name, profile.minecraft_version
            ));
        }

        // Check loader compatibility for mods
        if project_type == ProjectType::Mod && !version.loaders.is_empty() {
            let target_loader = profile.loader.as_str();
            if !version
                .loaders
                .iter()
                .any(|l| l.eq_ignore_ascii_case(target_loader))
            {
                warnings.push(format!(
                    "Loader mismatch: profile '{}' uses {}, but this version supports {:?}.",
                    profile.name, target_loader, version.loaders
                ));
            }
        }

        // Check required & incompatible dependencies
        for dep in &version.dependencies {
            match dep.dependency_type.as_str() {
                "required" => {
                    if let Some(pid) = &dep.project_id {
                        let already_installed = installed.iter().any(|i| &i.project_id == pid);
                        if !already_installed {
                            missing_dependencies.push(dep.clone());
                        }
                    }
                }
                "incompatible" => {
                    if let Some(pid) = &dep.project_id {
                        if let Some(conflict) = installed.iter().find(|i| &i.project_id == pid) {
                            warnings.push(format!(
                                "Marked incompatible with installed item '{}'.",
                                conflict.title
                            ));
                        }
                    }
                }
                _ => {}
            }
        }

        let compatible = warnings.is_empty();
        CompatibilityReport {
            compatible,
            warnings,
            missing_dependencies,
        }
    }
}
