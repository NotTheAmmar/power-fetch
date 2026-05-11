use anyhow::{Context, Result};
use clap::Parser;
use serde::Deserialize;
use std::fs;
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
    config: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Config {
    display: Option<DisplaySettings>,
}

#[derive(Debug, Deserialize)]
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

fn load_config() -> Result<Config> {
    let args = Args::parse();

    println!("{:?}\n", args);

    let path = args.config.unwrap();

    let raw_config = fs::read_to_string(path.clone()).map_err(|_| Errors::ConfigNotFound(path))?;
    let config: Config = toml::from_str(&raw_config)
        .context("Failed to parse the display settings in config.toml")?;

    Ok(config)
}

fn display_info(display_settings: DisplaySettings) {
    if display_settings.show_motherboard {
        if let Some(mobo) = Motherboard::new() {
            println!(
                "Motherboard: {}\n",
                mobo.name().unwrap_or("Unknown".to_string())
            );
        } else {
            println!("Error when detecting Motherboard\n");
        }
    }

    let mut system = System::new();

    if display_settings.show_cpu {
        system.refresh_cpu_list(CpuRefreshKind::everything());

        if let Some(cpu) = system.cpus().first() {
            println!("CPU: {}", cpu.name());
            println!("CPU Brand: {}", cpu.brand());
        }

        std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
        system.refresh_cpu_specifics(CpuRefreshKind::everything());
        println!("CPU Usage: {} %\n", system.global_cpu_usage());
    }

    if display_settings.show_cpu_temp {
        if let Some(component) = Components::new_with_refreshed_list()
            .iter()
            .find(|&component| component.label().to_lowercase().contains("cpu"))
        {
            if let Some(temperature) = component.temperature() {
                println!("CPU Temp: {} C\n", temperature);
            }
        }
    }

    if display_settings.show_ram {
        system.refresh_memory();

        println!("RAM: {} GB", system.total_memory() / 1_000_000_000);
        println!("Used: {} GB", system.used_memory() / 1_000_000_000);
        println!(
            "Avaliable: {} GB\n",
            system.available_memory() / 1_000_000_000
        )
    }

    if display_settings.show_storage {
        let disks = Disks::new_with_refreshed_list();

        for disk in disks.iter() {
            println!("Drive Name: {:?}", disk.name());
            println!("Mount Point: {:?}", disk.mount_point());
            println!("File System: {:?}", disk.file_system());
            println!(
                "Space: {} GB available out of {} GB",
                disk.available_space() / 1_000_000_000,
                disk.total_space() / 1_000_000_000
            );
            println!("------------------------------\n");
        }
    }

    if display_settings.show_os {
        println!(
            "OS Name: {}",
            System::name().unwrap_or("Unknown".to_string())
        );
        println!(
            "OS Version: {}",
            System::os_version().unwrap_or("Unknown".to_string())
        );
        println!("Uptime: {} Hours\n", (System::uptime() / 60) / 60);
    }

    if display_settings.show_networks {
        let networks = Networks::new_with_refreshed_list();

        for (interface, network) in &networks {
            println!("Interface: {}", interface);
            for (index, ip) in network.ip_networks().iter().enumerate() {
                println!("IP {}: {}", index + 1, ip);
            }
            println!("------------------------------\n");
        }
    }
}

fn main() -> Result<()> {
    let config = load_config()?;

    println!("{:?}\n", config);

    if let Some(display) = config.display {
        display_info(display);
    }

    Ok(())
}
