use clap::Parser;

#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    #[arg(long, default_value_t = false)]
    json: bool,

    #[arg(long, default_value = "Config.toml")]
    config: Option<String>,
}

fn main() {
    let args = Args::parse();

    println!("{:?}", args);
}
