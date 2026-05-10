use clap::Parser;
use serde::Deserialize;
use std::fs;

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
    show_cpu: bool,

    #[serde(default)]
    show_cpu_temp: bool,

    #[serde(default)]
    show_ram: bool,

    #[serde(default)]
    show_storage: bool,

    #[serde(default)]
    show_os: bool,
}

fn main() {
    let args = Args::parse();

    println!("{:?}", args);

    if let Some(config_path) = args.config {
        let raw_config = fs::read_to_string(config_path).expect("Failed to read Config.toml");
        let config: Config = toml::from_str(&raw_config).expect("Failed to parse Config.toml");

        println!("{:?}", config);
    }
}
