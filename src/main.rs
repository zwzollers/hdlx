use std::{collections::HashMap, env, fs, path::Path};

use clap::{Parser, Subcommand};

use include_dir::{include_dir, Dir};

#[derive(Debug, Parser)] // requires `derive` feature
#[command(name = "hdlx")]
#[command(about = "unified hdl enviroment", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    Status,
    Build {
        #[arg(short = 'd')]
        device: String,
        #[arg(short = 't')]
        toolchain: String,
    },
    Simulate {
        #[arg(short = 't')]
        toolchain: String,
    },
}

#[derive(Debug, serde::Deserialize)]
struct Device {
    name: String,
    family: String,
    device: String,
    toolchains: Vec<String>,
    pin: HashMap<String, DevicePin>,
}

#[derive(Debug, serde::Deserialize)]
struct DevicePin {
    pin: String,
    speed: Option<u32>,
    size: Option<u32>,
    active: Option<String>,
}

#[derive(Debug, serde::Deserialize)]
struct Project {
    name: String,
    version: String,
    top: String,
    pins: Vec<ProjectPin>
}

#[derive(Debug, serde::Deserialize)]
struct ProjectPin {
    name: String,
    required: bool,
    active: Option<String>,
    defualt: Vec<String>,
}

static PROJECT_DIR: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/devices");

fn main() {
    let args = Cli::parse();

    let working_dir = env::current_dir().unwrap();

    let toml_path = working_dir.join(Path::new("hdlx.toml"));

    let project_config = fs::read_to_string(toml_path).expect("current directory is not an HDLX project");
    let project_config: Project = toml::from_str(&project_config).unwrap();

    println!("{project_config:#?}");

    parse_command(&args);
}

fn parse_command(args: &Cli) {
    match &args.command {
        Commands::Build { device, toolchain } => {

            let device_config = PROJECT_DIR.get_file(format!("{device}.toml")).expect("device not supported").contents_utf8().unwrap();
            let device_config: Device = toml::from_str(&device_config).unwrap();

            assert!(device_config.toolchains.contains(toolchain), "{toolchain} is not in list of supported toolchains for {device}\r\n{:?}", device_config.toolchains);
        },
        Commands::Simulate { toolchain } => {
        }
    }
}
