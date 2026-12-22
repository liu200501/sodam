# 读取统一版本号：优先使用已有的 SODAM_VERSION 环境变量，否则从仓库根目录 Version.json 加载。
# 输出版本号字符串；在 GitHub Actions 中可写入 GITHUB_ENV。
$ErrorActionPreference = "Stop"

if (-not $env:SODAM_VERSION) {
    $versionFile = Join-Path (Split-Path -Parent $PSScriptRoot) "Version.json"
    $json = Get-Content -Path $versionFile -Raw -Encoding UTF8 | ConvertFrom-Json
    if (-not $json.version) {
        throw "Version.json 缺少 version 字段"
    }
    $env:SODAM_VERSION = [string]$json.version
}

Write-Output $env:SODAM_VERSION
