fn main() -> anyhow::Result<()> {
    dbc_code(
        &["../ek_modules.dbc", "../add_file.dbc"],
        "src/can_messages.rs",
    )
}

fn dbc_code(input: &[&str], output: &str) -> anyhow::Result<()> {
    use std::fs::read_to_string;
    use std::path::PathBuf;

    use dbc_codegen::{Config, FeatureConfig};

    let output_file = PathBuf::from(output);

    let dbc_name = input.join(",");

    let dbc_content = input
        .iter()
        .map(|f| {
            println!("cargo:rerun-if-changed={f}");
            read_to_string(f).unwrap()
        })
        .collect::<Vec<_>>()
        .join("\n");

    Config::builder()
        .dbc_name(&dbc_name)
        .dbc_content(&dbc_content)
        .impl_debug(FeatureConfig::Always)
        .allow_dead_code(true)
        .build()
        .write_to_file(output_file)
}
