//! Предкомпиляция

fn main() -> anyhow::Result<()> {
    embuild::espidf::sysenv::output();

    // Генерируем код на основе DBC файла
    dbc_combine_codegen(&["../ek_modules.dbc"], "src/can_msg.rs")?;

    Ok(())
}

/// Функция объединяет несколько DBC файлов, и на основе объединённого файла генерирует код
fn dbc_combine_codegen(input: &[&str], output: &str) -> anyhow::Result<()> {
    use std::fs::read_to_string;
    use std::path::PathBuf;

    use dbc_codegen::{Config, FeatureConfig};

    let output_file = PathBuf::from(output);

    let dbc_name = input.join(",");

    let dbc_content = input
        .iter()
        .map(|f| {
            println!("cargo:rerun-if-changed={f}");
            read_to_string(f)
        })
        .collect::<Result<Vec<_>, _>>()?
        .join("\n");

    Config::builder()
        .allow_dead_code(true)
        .check_ranges(FeatureConfig::Always)
        .dbc_name(&dbc_name)
        .dbc_content(&dbc_content)
        .impl_debug(FeatureConfig::Always)
        .impl_embedded_can_frame(FeatureConfig::Always)
        .impl_error(FeatureConfig::Always)
        .build()
        .write_to_file(output_file)
}
