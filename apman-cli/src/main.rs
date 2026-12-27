use clap::{Parser, Subcommand};
use apman_core::application;
use apman_device::distro;
use apman_device::distro::OsType;
use apman_device::model::get_model_type;
use apman_device::network::{NetworkDeviceDescriptor, get_network_devices, remove_unimportant_devices};
#[derive(Parser)]
struct Cli {
	#[command(subcommand)]
	command: Commands
}
#[derive(Subcommand)]
enum Commands {
	Version,
	Device {
        #[command(subcommand)]
        action: DeviceAction,
    },
}

#[derive(Subcommand)]
enum DeviceAction {
    Info,
    List {
		#[arg(short = 'a', long)]
		show_all: bool
	},
}

fn main() {
	let cli = Cli::parse();

	match cli.command {
		Commands::Version => {
			println!("apman version {}", application::VERSION);
			println!("commit {}", application::GIT_HASH);
		},
		Commands::Device { action } => match action {
            DeviceAction::Info => {

            }
            DeviceAction::List {show_all}=> {
                println!("listing devices...");
				let osinf = distro::get_os_info();
				let modelinf = get_model_type();
				match osinf {
					OsType::Linux { distro, release, .. } => {

						println!("Detected network devices:");
						if (!show_all) {
							for item in remove_unimportant_devices(get_network_devices()) {
								println!("    {} - State: {}, Addr: {}, Type: {}", item.name, item.state, item.address, item.network_device_type);
							}
						} else {
							for item in  get_network_devices() {
								println!("    {} - State: {}, Addr: {}, Type: {}", item.name, item.state, item.address, item.network_device_type);
							}
						}


					}
					_ => {}
				}
            }
        },
	}
	
}
