use serde::{Deserialize, Serialize};

/// Host environment captured alongside GPU data.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HostInfo {
    pub hostname: String,
    pub os: String,
    pub os_version: Option<String>,
    pub os_build: Option<String>,
    pub architecture: String,
    pub cpu_model: Option<String>,
    pub physical_memory_mib: u64,
}

pub fn collect() -> HostInfo {
    let (os, os_version, os_build) = windows_version();
    let (cpu_model, physical_memory_mib) = cpu_memory();
    HostInfo {
        hostname: std::env::var("COMPUTERNAME")
            .or_else(|_| std::env::var("HOSTNAME"))
            .unwrap_or_else(|_| sysinfo::System::host_name().unwrap_or_else(|| "unknown".into())),
        os,
        os_version,
        os_build,
        architecture: std::env::consts::ARCH.to_string(),
        cpu_model,
        physical_memory_mib,
    }
}

fn cpu_memory() -> (Option<String>, u64) {
    let mut system = sysinfo::System::new();
    system.refresh_cpu_all();
    system.refresh_memory();
    let cpu = system
        .cpus()
        .first()
        .map(|cpu| cpu.brand().trim().to_string());
    let memory = system.total_memory() / (1024 * 1024);
    (cpu.filter(|value| !value.is_empty()), memory)
}

#[cfg(windows)]
fn windows_version() -> (String, Option<String>, Option<String>) {
    use winreg::RegKey;
    use winreg::enums::HKEY_LOCAL_MACHINE;

    let fallback = ("Windows".to_string(), None::<String>, None::<String>);
    let key = match RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
    {
        Ok(key) => key,
        Err(_) => return fallback,
    };

    let product: Option<String> = key.get_value("ProductName").ok();
    let build: Option<String> = key.get_value("CurrentBuildNumber").ok();
    let display: Option<String> = key.get_value("DisplayVersion").ok();

    let os = match (&product, &build) {
        (Some(product), Some(build))
            if product.contains("Windows 10")
                && build.parse::<u32>().map(|b| b >= 22000).unwrap_or(false) =>
        {
            "Windows 11".to_string()
        }
        (Some(product), _) => product.clone(),
        _ => "Windows".to_string(),
    };

    (os, display, build)
}

#[cfg(not(windows))]
fn windows_version() -> (String, Option<String>, Option<String>) {
    (std::env::consts::OS.to_string(), None, None)
}
