//! 读取仓库根目录的 Version.json，把真实版本号注入为编译期环境变量 SODAM_VERSION。
//! Cargo.toml 里的 0.0.0 只是 Cargo 要求的占位版本号，不是应用版本。

use std::path::PathBuf;

fn main() {
    let manifest_dir =
        PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("缺少 CARGO_MANIFEST_DIR"));
    let version_file = manifest_dir.join("../../Version.json");
    println!("cargo:rerun-if-changed={}", version_file.display());

    let raw = std::fs::read_to_string(&version_file)
        .unwrap_or_else(|err| panic!("读取 {} 失败：{err}", version_file.display()));
    let json: serde_json::Value =
        serde_json::from_str(&raw).unwrap_or_else(|err| panic!("解析 Version.json 失败：{err}"));
    let version = json
        .get("version")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| panic!("Version.json 缺少非空的 version 字段"));

    println!("cargo:rustc-env=SODAM_VERSION={version}");
}
