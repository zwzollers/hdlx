use std::{collections::HashMap, env, fs, path::Path};

use clap::{Parser, Subcommand};

use include_dir::{Dir, include_dir};

use std::fs::File;
use std::io::prelude::*;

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
    pins: HashMap<String, DevicePin>,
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
    pins: Vec<ProjectPin>,
}

#[derive(Debug, serde::Deserialize)]
struct ProjectPin {
    name: String,
    required: bool,
    active: Option<String>,
    defualt: Vec<String>,
}

#[derive(Debug)]
struct ProjectDevicePin {
    name: String,
    pin: String,
    invert: bool,
}

static PROJECT_DIR: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/devices");

fn main() {
    let working_dir = env::current_dir().unwrap();
    let toml_path = working_dir.join(Path::new("hdlx.toml"));

    let project_config =
        fs::read_to_string(toml_path).expect("current directory is not an HDLX project");
    let project_config: Project = toml::from_str(&project_config).unwrap();

    let args = Cli::parse();
    parse_command(&args, project_config, &working_dir);
}

fn parse_command(args: &Cli, project_config: Project, working_dir: &Path) {
    match &args.command {
        Commands::Build { device, toolchain } => {
            let device_config = PROJECT_DIR
                .get_file(format!("{device}.toml"))
                .expect("device not supported")
                .contents_utf8()
                .unwrap();
            let device_config: Device = toml::from_str(&device_config).unwrap();

            assert!(
                device_config.toolchains.contains(toolchain),
                "{toolchain} is not in list of supported toolchains for {device}\r\n{:?}",
                device_config.toolchains
            );

            let mut device_pin_list: Vec<ProjectDevicePin> = Vec::new();

            for ppin in project_config.pins {
                for pin_id in ppin.defualt {
                    if let Some(dpin) = device_config.pins.get(&pin_id) {
                        let project_active = if let Some(active) = &ppin.active {
                            active
                        } else {
                            "high"
                        };
                        let device_active = if let Some(active) = &dpin.active {
                            active
                        } else {
                            "high"
                        };

                        let invert = project_active != device_active;

                        device_pin_list.push(ProjectDevicePin {
                            name: ppin.name.clone(),
                            pin: dpin.pin.clone(),
                            invert,
                        });
                        break;
                    }
                }
            }

            let build_dir = working_dir.join(Path::new(&format!("target/{toolchain}/")));

            let top_file_path = build_dir.join(Path::new("top.v"));

            std::fs::create_dir_all(build_dir).unwrap();

            generate_device_top(device_pin_list, &top_file_path);

            match toolchain.as_str() {
                "quartus" => {
                    println!("run quartus prj gen");
                    println!("compile");
                }
                _ => (),
            }
        }
        Commands::Simulate { toolchain } => {}
        Commands::Status => {}
    }
}

fn generate_device_top(device_pin_list: Vec<ProjectDevicePin>, top_file_path: &Path) {
    let top_code = format!("module top ({});\r\n\t{} top ({});\r\nendmodule;");

    println!("{top_file_path:?}");

    let mut file = File::create(top_file_path).unwrap();
    file.write_all(top_code.as_bytes()).unwrap();
}
