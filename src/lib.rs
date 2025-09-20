use serde::Deserialize;
use syn::{parse_file, File};
use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen]
pub fn format(input: &str, config: Option<Config>) -> Result<String, String> {
    let config = config
        .map(|x| serde_wasm_bindgen::from_value::<RustConfig>(x.clone()))
        .transpose()
        .map_err(|op| op.to_string())?
        .unwrap_or_default();

    // 解析 Rust 代码
    let syntax_tree: File = parse_file(input).map_err(|e| format!("解析错误: {}", e))?;

    // 格式化代码
    let formatted = if config.use_tabs {
        // 使用 tab 缩进
        let formatted = prettyplease::unparse(&syntax_tree);
        // 将 4 个空格替换为 tab
        formatted.replace("    ", "\t")
    } else {
        // 使用默认的空格缩进
        prettyplease::unparse(&syntax_tree)
    };

    Ok(formatted)
}

#[wasm_bindgen(typescript_custom_section)]
const TS_Config: &'static str = r#"
export interface Config {
	/**
	 * When set to true, uses tabs for indentation instead of spaces
	 *
	 * Default: false
	 */
	use_tabs?: boolean;
}"#;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(typescript_type = "Config")]
    pub type Config;
}

#[derive(Deserialize, Clone, Default)]
struct RustConfig {
    #[serde(alias = "useTabs")]
    pub use_tabs: bool,
}