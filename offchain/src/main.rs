use clap::Parser;

mod app;
mod bytes;
mod cmd;
mod config;
mod connector;
mod plutus_data;
mod script_params;

fn main() {
    let _ = dotenvy::dotenv();
    cmd::Cmd::parse().run();
}
