use clap::Parser;
use serde::Deserialize;
use std::fs;
use sysinfo::{Components, CpuRefreshKind, Disks, Motherboard, Networks, System};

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
    display: DisplaySettings,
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

fn main() {
    let args = Args::parse();

    println!("{:?}\n", args);

    if let Some(config_path) = args.config {
        let raw_config = fs::read_to_string(config_path).expect("Failed to read Config.toml");
        let config: Config = toml::from_str(&raw_config).expect("Failed to parse Config.toml");

        println!("{:?}\n", config);

        if config.display.show_motherboard {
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

        if config.display.show_cpu {
            system.refresh_cpu_list(CpuRefreshKind::everything());

            println!("CPU: {}", system.cpus().first().unwrap().name());
            println!("CPU Brand: {}", system.cpus().first().unwrap().brand());

            std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
            system.refresh_cpu_usage();
            println!(
                "CPU Usage: {} %\n",
                system.cpus().first().unwrap().cpu_usage()
            );
        }

        if config.display.show_cpu_temp {
            Components::new_with_refreshed_list()
                .iter()
                .find(|&component| component.label().to_lowercase().contains("cpu"))
                .inspect(|&component| {
                    println!("CPU Temp: {} C\n", component.temperature().unwrap())
                });
        }

        if config.display.show_ram {
            system.refresh_memory();

            println!("RAM: {} GB", system.total_memory() / 1_000_000_000);
            println!("Used: {} GB", system.used_memory() / 1_000_000_000);
            println!(
                "Avaliable: {} GB\n",
                system.available_memory() / 1_000_000_000
            )
        }

        if config.display.show_storage {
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

        if config.display.show_os {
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

        if config.display.show_networks {
            let networks = Networks::new_with_refreshed_list();

            for (interface, network) in &networks {
                println!("Interface: {}", interface);
                for (index, ip) in network.ip_networks().iter().enumerate() {
                    println!("IP {}: {}", index + 1, ip);
                }
                println!("MAC: {}", network.mac_address());
                println!("------------------------------\n");
            }
        }
    }
}
