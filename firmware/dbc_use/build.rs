use std::fs::read_to_string;
use std::path::PathBuf;

use dbc_codegen::{Config, FeatureConfig};

fn main() -> anyhow::Result<()> {
    let dbc_path = "../plc_modules.dbc";
    let dbc_file = read_to_string(dbc_path)?;
    println!("cargo:rerun-if-changed={dbc_path}");

    let path = PathBuf::from("src/can_messages.rs");

    Config::builder()
        .dbc_name(dbc_path)
        .dbc_content(&dbc_file)
        .impl_debug(FeatureConfig::Always)
        .allow_dead_code(true)
        .build()
        .write_to_file(path)
}
