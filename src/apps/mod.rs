pub mod catalog;
pub mod winget;

pub use catalog::{AppBundle, AppCategory, AppEntry, build_app_catalog};
pub use winget::{
    InstalledAppsCache, WingetStatus, bootstrap_or_repair_winget, check_winget_status,
    fetch_installed_packages, find_winget_executable, install_package, install_packages_batch,
    parse_winget_list_output, reset_winget_sources, uninstall_package,
};
