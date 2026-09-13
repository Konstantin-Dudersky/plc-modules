use dbc_codegen2::{CodegenConfig, CodegenPipeline, Language};
use std::collections::HashMap;

fn main() -> anyhow::Result<()> {
    let config = CodegenConfig {
        inputs: vec!["../ek_modules.dbc".to_string()],
        output: "src/can_messages.rs".to_string(),
        lang: Language::Rust,
        enum_other: false,
        enum_dedup: false,
        allow_unrestricted_ranges: false,
        rust_code_injections: HashMap::new(),
        cpp_code_injections: HashMap::new(),
        generate_tests: true,
        separate: false,
    };

    CodegenPipeline::run(config)
}
