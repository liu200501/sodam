//! 便携版数据路径：所有数据都放在程序可执行文件所在目录，不碰系统盘用户目录。
//!
//! - 配置：`<程序目录>/config.json`
//! - 日志：`<程序目录>/logs/`
//! - 缓存：`<程序目录>/cache/`（音频、封面、场景缓存都在里面）
//!
//! 保留 `SODAM_DATA_DIR` 覆盖整个根目录（测试/特殊部署用）；单项环境变量覆盖
//! (`SODAM_CONFIG_PATH` / `SODAM_LOG_DIR` / `SODAM_CACHE_DIR`) 仍在各自入口优先。

use std::path::PathBuf;

/// 便携版数据根目录：程序可执行文件所在目录。
pub fn root() -> PathBuf {
    if let Some(dir) = std::env::var_os("SODAM_DATA_DIR").filter(|path| !path.is_empty()) {
        return PathBuf::from(dir);
    }
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(PathBuf::from))
        .filter(|dir| !dir.as_os_str().is_empty())
        .unwrap_or_else(|| PathBuf::from("."))
}

/// 配置文件：`<程序目录>/config.json`。
pub fn config_file() -> PathBuf {
    root().join("config.json")
}

/// 日志目录：`<程序目录>/logs`。
pub fn logs_dir() -> PathBuf {
    root().join("logs")
}

/// 缓存根目录：`<程序目录>/cache`。
pub fn cache_dir() -> PathBuf {
    root().join("cache")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_dir_override_keeps_everything_under_portable_root() {
        let _lock = crate::env_test_lock();
        let dir = tempfile::tempdir().unwrap();
        let _guard = crate::EnvGuard::set("SODAM_DATA_DIR", dir.path().as_os_str());
        assert_eq!(root(), dir.path());
        assert_eq!(config_file(), dir.path().join("config.json"));
        assert_eq!(logs_dir(), dir.path().join("logs"));
        assert_eq!(cache_dir(), dir.path().join("cache"));
    }

    #[test]
    fn default_root_is_next_to_the_executable() {
        let _lock = crate::env_test_lock();
        let previous = std::env::var_os("SODAM_DATA_DIR");
        std::env::remove_var("SODAM_DATA_DIR");
        let expected = std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(PathBuf::from))
            .unwrap_or_else(|| PathBuf::from("."));
        let actual = root();
        if let Some(previous) = previous {
            std::env::set_var("SODAM_DATA_DIR", previous);
        }
        assert_eq!(actual, expected);
    }
}
