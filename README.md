# power_fetch

A small Rust CLI for printing current hardware / system information (CPU usage, CPU temperature, RAM, disks, OS info, network interfaces), controlled via a TOML config file.

## Features

- Motherboard name (best-effort; may be unavailable on some platforms)
- CPU name/brand and global CPU usage
- CPU temperature (best-effort; depends on available sensors)
- RAM total/used/available
- Storage devices (mount point, filesystem, available/total)
- OS name/version and uptime
- Network interfaces and IPs

This project uses the [`sysinfo`](https://crates.io/crates/sysinfo) crate for system inspection.

## Install

From source (local checkout):

```bash
cargo build --release
```

The binary will be at `target/release/power_fetch`.

You can also install it into Cargo’s bin directory:

```bash
cargo install --path .
```

## Usage

```bash
power_fetch --config Config.toml
```

If you installed with `cargo install --path .`, the config path is resolved relative to your current working directory.

### CLI flags

- `--config <path>`: Path to the TOML config file. Defaults to `Config.toml`.
- `--json`: Output the collected data as JSON (instead of human-readable text).

## Configuration

The config file is TOML with a `[display]` section:

```toml
[display]
show_motherboard = false
show_cpu = true
show_cpu_temp = true
show_ram = true
show_storage = true
show_os = true
show_networks = true
```

### Display keys

- `show_motherboard`: Print motherboard name (if detectable).
- `show_cpu`: Print CPU name/brand and global CPU usage.
- `show_cpu_temp`: Print CPU temperature (if a CPU sensor can be found).
- `show_ram`: Print total/used/available memory.
- `show_storage`: Print information for each disk.
- `show_os`: Print OS name/version and uptime.
- `show_networks`: Print each network interface and its IP networks.

## JSON Output

When `--json` is set, the program prints a single JSON object to stdout (pretty-printed).

Fields are only populated when the corresponding `show_*` setting is enabled; otherwise they will be `null`.

Top-level fields:

- `motherboard_name`
- `cpu_name`, `cpu_brand`, `cpu_usage`, `cpu_temperature`
- `total_memory_bytes`, `used_memory_bytes`, `available_memory_bytes`
- `disks[]`: `disk_name`, `disk_mount_point`, `disk_filesystem`, `disk_total_space_bytes`, `disk_available_space_bytes`
- `os_name`, `os_version`, `os_uptime_seconds`
- `networks[]`: `network_interface`, `network_ips[]`

Example:

```json
{
  "motherboard_name": null,
  "cpu_name": "Example CPU",
  "cpu_brand": "Example Brand",
  "cpu_usage": 12.34,
  "cpu_temperature": 55.0,
  "total_memory_bytes": 17179869184,
  "used_memory_bytes": 8589934592,
  "available_memory_bytes": 8589934592,
  "disks": [
    {
      "disk_name": "nvme0n1",
      "disk_mount_point": "/",
      "disk_filesystem": "ext4",
      "disk_total_space_bytes": 512110190592,
      "disk_available_space_bytes": 1234567890
    }
  ],
  "os_name": "Linux",
  "os_version": "6.x",
  "os_uptime_seconds": 12345,
  "networks": [
    {
      "network_interface": "wlan0",
      "network_ips": ["192.168.1.10/24"]
    }
  ]
}
```

## Development

```bash
cargo run -- --config Config.toml
```

## License
Unlicensed (public domain). See [LICENSE](/home/ammar/Programs/Rust/power_fetch/LICENSE).
