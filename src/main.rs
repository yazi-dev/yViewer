#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod audio;
mod gpu;
mod remote;
mod server;
mod startup;
mod ui;

use config::Config;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let relay = args.iter().any(|arg| arg == "--relay");
    let headless = args.iter().any(|arg| arg == "--headless");
    let auto_start = args.iter().any(|arg| arg == "--autostart");
    let config = Config::load();
    if headless {
        let settings = std::sync::Arc::new(std::sync::Mutex::new(config));
        let stats = std::sync::Arc::new(server::Stats::default());
        match server::start(settings, stats, relay) {
            Ok(_server) => loop { std::thread::park(); },
            Err(error) => { eprintln!("Could not start: {error}"); std::process::exit(1); }
        }
    } else if let Err(error) = ui::launch(config, relay, auto_start) { eprintln!("{error}"); }
}
