<#
.SYNOPSIS
  Đặt bộ nhớ đệm tải về của cargo và thư mục tạm của tiến trình dựng sang cùng ổ với kho mã.

.DESCRIPTION
  Yêu cầu: openspec/changes/add-vietshield-app/specs/build-and-release/spec.md.
  Chỉ đổi biến môi trường của phiên terminal hiện tại, nên phải nạp bằng dấu chấm:

      . scripts\dev-env.ps1

  Script không sửa biến môi trường của hệ thống hay của người dùng, và không di chuyển hay xóa bộ
  nhớ đệm đang có ở thư mục người dùng. Vì bộ nhớ đệm mới ban đầu trống, lần dựng đầu tiên sau khi
  nạp script sẽ tải lại các gói phụ thuộc (cần mạng).
#>

$vietshieldRepo = Split-Path -Parent $PSScriptRoot
$vietshieldCache = Join-Path (Split-Path -Parent $vietshieldRepo) '.cache'
$vietshieldCargoHome = Join-Path $vietshieldCache 'cargo'
$vietshieldTemp = Join-Path $vietshieldCache 'tmp'

New-Item -ItemType Directory -Force -Path $vietshieldCargoHome, $vietshieldTemp | Out-Null

# rustup tìm bộ công cụ qua RUSTUP_HOME, mặc định nằm cạnh CARGO_HOME cũ. Giữ nguyên vị trí đó để
# không phải cài lại bộ công cụ.
if (-not $env:RUSTUP_HOME) {
    $vietshieldOldRustup = Join-Path $env:USERPROFILE '.rustup'
    if (Test-Path -LiteralPath $vietshieldOldRustup) { $env:RUSTUP_HOME = $vietshieldOldRustup }
}

$env:CARGO_HOME = $vietshieldCargoHome
$env:TEMP = $vietshieldTemp
$env:TMP = $vietshieldTemp

Write-Host "CARGO_HOME = $env:CARGO_HOME"
Write-Host "TEMP, TMP  = $env:TEMP"
Write-Host "Chỉ có hiệu lực trong phiên terminal này."
