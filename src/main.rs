use anyhow::{Context, Result};
use clap::Parser;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Write};
use sysinfo::{Components, CpuRefreshKind, Disks, Motherboard, Networks, System};
use thiserror::Error;

#[derive(Error, Debug)]
enum Errors {
    #[error("Could not find the config file at '{0}'")]
    ConfigNotFound(String),

    #[error("The config file contains invalid TOML syntax")]
    InvalidConfig(#[from] toml::de::Error),
}

#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    #[arg(long, default_value_t = false)]
    json: bool,

    #[arg(long, default_value = "Config.toml")]
    config: String,
}

#[derive(Debug, Deserialize)]
struct Config {
    display: Option<DisplaySettings>,
}

#[derive(Debug, Deserialize, Clone)]
struct DisplaySettings {
    #[serde(default)]
    show_motherboard: bool,

    #[serde(default)]
    show_cpu: bool,

    #[serde(default)]
    show_cpu_temp: bool,

    #[serde(default)]
    show_ram: bool,

    #[serde(default)]
    show_storage: bool,

    #[serde(default)]
    show_os: bool,

    #[serde(default)]
    show_networks: bool,
}

#[derive(Serialize, Default, Debug)]
struct DiskOutputData {
    disk_name: Option<String>,
    disk_mount_point: Option<String>,
    disk_filesystem: Option<String>,
    disk_total_space_bytes: Option<u64>,
    disk_available_space_bytes: Option<u64>,
}

#[derive(Serialize, Default, Debug)]
struct NetworkOutputData {
    network_interface: Option<String>,
    network_ips: Option<Vec<String>>,
}

#[derive(Serialize, Default, Debug)]
struct OutputData {
    motherboard_name: Option<String>,
    cpu_name: Option<String>,
    cpu_brand: Option<String>,
    cpu_usage: Option<f32>,
    cpu_temperature: Option<f32>,
    total_memory_bytes: Option<u64>,
    used_memory_bytes: Option<u64>,
    available_memory_bytes: Option<u64>,
    disks: Option<Vec<DiskOutputData>>,
    os_name: Option<String>,
    os_version: Option<String>,
    os_uptime_seconds: Option<u64>,
    networks: Option<Vec<NetworkOutputData>>,
}

fn load_config(path: String) -> Result<Config> {
    let raw_config = fs::read_to_string(path.clone()).map_err(|_| Errors::ConfigNotFound(path))?;
    let config: Config = toml::from_str(&raw_config)
        .context("Failed to parse the display settings in config.toml")?;

    Ok(config)
}

fn get_system_data(display_settings: DisplaySettings) -> OutputData {
    let mut mobo_name = None;
    let mut cpu_name = None;
    let mut cpu_brand = None;
    let mut cpu_usage = None;
    let mut cpu_temperature = None;
    let mut total_memory_bytes = None;
    let mut used_memory_bytes = None;
    let mut available_memory_bytes = None;
    let mut disks_data = Vec::new();
    let mut os_name = None;
    let mut os_version = None;
    let mut os_uptime_seconds = None;
    let mut networks_data = Vec::new();

    if display_settings.show_motherboard {
        if let Some(mobo) = Motherboard::new() {
            mobo_name = mobo.name();
        }
    }

    let mut system = System::new();

    if display_settings.show_cpu {
        system.refresh_cpu_list(CpuRefreshKind::everything());

        if let Some(cpu) = system.cpus().first() {
            cpu_name = Some(cpu.name().to_string());
            cpu_brand = Some(cpu.brand().to_string());
        }

        std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
        system.refresh_cpu_specifics(CpuRefreshKind::everything());
        cpu_usage = Some(system.global_cpu_usage());
    }

    if display_settings.show_cpu_temp {
        if let Some(component) = Components::new_with_refreshed_list()
            .iter()
            .find(|&component| component.label().to_lowercase().contains("cpu"))
        {
            cpu_temperature = component.temperature();
        }
    }

    if display_settings.show_ram {
        system.refresh_memory();

        total_memory_bytes = Some(system.total_memory());
        used_memory_bytes = Some(system.used_memory());
        available_memory_bytes = Some(system.available_memory());
    }

    if display_settings.show_storage {
        let disks = Disks::new_with_refreshed_list();

        for disk in disks.iter() {
            disks_data.push(DiskOutputData {
                disk_name: Some(disk.name().to_string_lossy().to_string()),
                disk_mount_point: Some(disk.mount_point().to_string_lossy().to_string()),
                disk_filesystem: Some(disk.file_system().to_string_lossy().to_string()),
                disk_total_space_bytes: Some(disk.total_space()),
                disk_available_space_bytes: Some(disk.available_space()),
            });
        }
    }

    if display_settings.show_os {
        os_name = System::name();
        os_version = System::os_version();
        os_uptime_seconds = Some(System::uptime());
    }

    if display_settings.show_networks {
        let networks = Networks::new_with_refreshed_list();

        for (interface, network) in &networks {
            networks_data.push(NetworkOutputData {
                network_interface: Some(interface.to_owned()),
                network_ips: Some(
                    network
                        .ip_networks()
                        .into_iter()
                        .map(|ip| format!("{}", ip))
                        .collect(),
                ),
            });
        }
    }

    OutputData {
        motherboard_name: mobo_name,
        cpu_name: cpu_name,
        cpu_brand: cpu_brand,
        cpu_usage: cpu_usage,
        cpu_temperature: cpu_temperature,
        total_memory_bytes: total_memory_bytes,
        used_memory_bytes: used_memory_bytes,
        available_memory_bytes: available_memory_bytes,
        disks: if disks_data.is_empty() {
            None
        } else {
            Some(disks_data)
        },
        os_name: os_name,
        os_version: os_version,
        os_uptime_seconds: os_uptime_seconds,
        networks: if networks_data.is_empty() {
            None
        } else {
            Some(networks_data)
        },
    }
}

fn format_info(display_settings: DisplaySettings, output_data: OutputData) -> String {
    let mut out = String::new();

    if display_settings.show_motherboard {
        out.push_str(&format!(
            "Motherboard: {}\n\n",
            output_data
                .motherboard_name
                .unwrap_or("Unknown".to_string())
        ));
    }

    if display_settings.show_cpu {
        out.push_str(&format!(
            "CPU: {}\n",
            output_data.cpu_name.unwrap_or("Unknown".to_string())
        ));
        out.push_str(&format!(
            "CPU Brand: {}\n",
            output_data.cpu_brand.unwrap_or("Unknown".to_string())
        ));
        if let Some(usage) = output_data.cpu_usage {
            out.push_str(&format!("CPU Usage: {} %\n\n", usage));
        } else {
            out.push_str("CPU Usage: Unknown\n\n");
        }
    }

    if display_settings.show_cpu_temp {
        if let Some(temp) = output_data.cpu_temperature {
            out.push_str(&format!("CPU Temp: {} C\n\n", temp));
        } else {
            out.push_str("CPU Temp: Unknown\n\n");
        }
    }

    if display_settings.show_ram {
        out.push_str(&format!(
            "RAM: {} GB\n",
            output_data.total_memory_bytes.unwrap_or_default() / 1_000_000_000
        ));
        out.push_str(&format!(
            "Used: {} GB\n",
            output_data.used_memory_bytes.unwrap_or_default() / 1_000_000_000
        ));
        out.push_str(&format!(
            "Available: {} GB\n\n",
            output_data.available_memory_bytes.unwrap_or_default() / 1_000_000_000
        ));
    }

    if display_settings.show_storage {
        for disk in output_data.disks.unwrap_or_default() {
            out.push_str(&format!(
                "Drive Name: {}\n",
                disk.disk_name.unwrap_or_else(|| "Unknown".to_string())
            ));
            out.push_str(&format!(
                "Mount Point: {}\n",
                disk.disk_mount_point
                    .unwrap_or_else(|| "Unknown".to_string())
            ));
            out.push_str(&format!(
                "File System: {}\n",
                disk.disk_filesystem
                    .unwrap_or_else(|| "Unknown".to_string())
            ));
            out.push_str(&format!(
                "Space: {} GB available out of {} GB\n",
                disk.disk_available_space_bytes.unwrap_or_default() / 1_000_000_000,
                disk.disk_total_space_bytes.unwrap_or_default() / 1_000_000_000
            ));
            out.push_str("------------------------------\n\n");
        }
    }

    if display_settings.show_os {
        out.push_str(&format!(
            "OS Name: {}\n",
            output_data.os_name.unwrap_or_else(|| "Unknown".to_string())
        ));
        out.push_str(&format!(
            "OS Version: {}\n",
            output_data
                .os_version
                .unwrap_or_else(|| "Unknown".to_string())
        ));
        if let Some(uptime) = output_data.os_uptime_seconds {
            out.push_str(&format!("Uptime: {} Hours\n\n", (uptime / 60) / 60));
        } else {
            out.push_str("Uptime: Unknown\n\n");
        }
    }

    if display_settings.show_networks {
        for network in output_data.networks.unwrap_or_default() {
            out.push_str(&format!(
                "Interface: {}\n",
                network
                    .network_interface
                    .unwrap_or_else(|| "Unknown".to_string())
            ));
            for (index, ip) in network.network_ips.unwrap_or_default().iter().enumerate() {
                out.push_str(&format!("IP {}: {}\n", index + 1, ip));
            }
            out.push_str("------------------------------\n\n");
        }
    }

    out
}

fn main() -> Result<()> {
    let args = Args::parse();

    let config = load_config(args.config)?;

    if let Some(display) = config.display {
        let output_data = get_system_data(display.clone());

        let output = if args.json {
            serde_json::to_string_pretty(&output_data)
                .context("Failed to serialize output as JSON")?
                + "\n"
        } else {
            format_info(display, output_data)
        };

        let mut stdout = io::stdout().lock();
        if let Err(e) = stdout.write_all(output.as_bytes()) {
            if e.kind() != io::ErrorKind::BrokenPipe {
                return Err(e).context("Failed writing output to stdout");
            }
        }
    }

    Ok(())
}
