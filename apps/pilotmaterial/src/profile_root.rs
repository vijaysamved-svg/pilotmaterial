//! PilotMaterial-specific nightly profile specification for `craft-nightly`.

use std::ffi::OsString;
use std::path::PathBuf;

use craft_nightly::AppProfileSpec;

/// Canonical lowercase app identifier shared with DeskPilot Launcher.
pub const APP_ID: &str = "pilotmaterial";

/// The private recovery folder inside the nightly profile (the same name the stable app's autosave
/// folder takes under its Documents folder).
const RECOVERY: &str = pilotmaterial_ui_egui::data_root::RECOVERY;

/// Returns PilotMaterial's [`AppProfileSpec`] populated from the current process environment.
pub fn spec() -> AppProfileSpec {
    spec_with_env(&|key| std::env::var_os(key))
}

fn spec_with_env(env: &impl Fn(&str) -> Option<OsString>) -> AppProfileSpec {
    AppProfileSpec {
        app_id: APP_ID,
        display_name: "PilotMaterial",
        stable_dir_names: &["pilotmaterial", "PilotMaterial"],
        stable_package_id: "com.deskpilot.pilotmaterial",
        nightly_package_id: "com.deskpilot.pilotmaterial.nightly",
        profile_root_env: None,
        forbidden_env_vars: &["PILOTMATERIAL_DATA_DIR", "PILOTMATERIAL_CACHE_DIR", "PILOTMATERIAL_NO_PREFS"],
        portable_markers: &["portable.txt"],
        folder_only_entries: &[RECOVERY, "cache", "cache/previews"],
        extra_forbidden_roots: extra_forbidden_roots(env),
    }
}

fn non_empty_abs(env: &impl Fn(&str) -> Option<OsString>, key: &str) -> Option<PathBuf> {
    let value = env(key)?;
    if value.is_empty() {
        return None;
    }
    let path = PathBuf::from(value);
    if path.is_absolute() { Some(path) } else { None }
}

fn extra_forbidden_roots(env: &impl Fn(&str) -> Option<OsString>) -> Vec<PathBuf> {
    let mut roots = Vec::new();
    // Stable Documents/PilotMaterial folder holding autosaves and exported documents.
    if let Some(home) = non_empty_abs(env, "USERPROFILE").or_else(|| non_empty_abs(env, "HOME")) {
        roots.push(home.join("Documents").join("PilotMaterial"));
    }
    #[cfg(target_os = "windows")]
    {
        // The MSI's default per-machine folder (pilotmaterial.wxs).
        for key in ["ProgramW6432", "ProgramFiles", "ProgramFiles(x86)"] {
            if let Some(base) = non_empty_abs(env, key) {
                roots.push(base.join("PilotMaterial"));
            }
        }
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        roots.extend(["/usr/bin/pilotmaterial", "/usr/local/bin/pilotmaterial", "/opt/pilotmaterial"].map(PathBuf::from));
        // The stable Flatpak keeps its data in its own per-app folder.
        if let Some(home) = non_empty_abs(env, "HOME") {
            roots.push(home.join(".var/app/com.deskpilot.pilotmaterial"));
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(home) = non_empty_abs(env, "HOME") {
            let library = home.join("Library");
            roots.push(library.join("Preferences/com.deskpilot.pilotmaterial.plist"));
            roots.push(library.join("Saved Application State/com.deskpilot.pilotmaterial.savedState"));
            roots.push(home.join("Applications/PilotMaterial.app"));
        }
        roots.push(PathBuf::from("/Applications/PilotMaterial.app"));
    }
    roots
}

#[cfg(test)]
#[path = "profile_root.test.rs"]
mod tests;
