#!/usr/bin/env bash
# 读取统一版本号：优先使用已有的 SODAM_VERSION 环境变量，否则从仓库根目录 Version.json 加载。
# 用法：source scripts/version.sh

_sodam_script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
if [[ -z "${SODAM_VERSION:-}" ]]; then
  _sodam_version_file="${_sodam_script_dir}/../Version.json"
  SODAM_VERSION=$(sed -n 's/.*"version"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' "${_sodam_version_file}" | head -n1)
fi
if [[ -z "${SODAM_VERSION:-}" ]]; then
  echo "无法从 Version.json 读取版本号" >&2
  return 1 2>/dev/null || exit 1
fi
export SODAM_VERSION
unset _sodam_script_dir _sodam_version_file
