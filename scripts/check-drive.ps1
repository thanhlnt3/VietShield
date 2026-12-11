<#
.SYNOPSIS
  Kiểm tra kho mã, thư mục bản dựng và thư mục dist của VietShield nằm trên ổ đĩa được phép.

.DESCRIPTION
  Yêu cầu: openspec/changes/add-vietshield-app/specs/build-and-release/spec.md.
  Ổ đĩa được phép mặc định là E (để ổ hệ thống C không bị đầy); đổi bằng biến môi trường
  VIETSHIELD_BUILD_DRIVE (ví dụ trên CI). Script thoát với mã 1 khi có đường dẫn sai chỗ.

.PARAMETER MinFreeGB
  Cảnh báo khi ổ đĩa còn trống ít hơn mức này (GB). Mặc định 10.

.PARAMETER DistDir
  Thư mục bản phát hành cần kiểm tra. Mặc định là dist/ trong kho mã.
#>
[CmdletBinding()]
param(
    [double]$MinFreeGB = 10,
    [string]$DistDir
)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot

$drive = 'E'
if ($env:VIETSHIELD_BUILD_DRIVE) {
    $drive = $env:VIETSHIELD_BUILD_DRIVE.Trim().TrimEnd(':', '\', '/').ToUpperInvariant()
}
if ($drive -notmatch '^[A-Z]$') {
    Write-Host "LỖI: VIETSHIELD_BUILD_DRIVE phải là một chữ cái ổ đĩa (ví dụ E), không phải '$($env:VIETSHIELD_BUILD_DRIVE)'." -ForegroundColor Red
    exit 1
}

# Đi theo junction và symlink: thư mục target trên ổ E mà trỏ sang ổ C thì vẫn làm đầy ổ C.
function Resolve-RealPath([string]$path) {
    $full = [System.IO.Path]::GetFullPath($path)
    for ($i = 0; $i -lt 16; $i++) {
        if (-not (Test-Path -LiteralPath $full)) { break }
        $item = Get-Item -LiteralPath $full -Force
        if (-not $item.LinkType -or -not $item.Target) { break }
        $next = @($item.Target)[0]
        if (-not [System.IO.Path]::IsPathRooted($next)) {
            $next = Join-Path (Split-Path -Parent $full) $next
        }
        $full = [System.IO.Path]::GetFullPath($next)
    }
    return $full
}

function Get-DriveLetter([string]$path) {
    $root = [System.IO.Path]::GetPathRoot($path)
    if ($root -match '^([A-Za-z]):') { return $Matches[1].ToUpperInvariant() }
    return $null
}

# Thư mục bản dựng: CARGO_TARGET_DIR nếu có (cargo ưu tiên biến này hơn .cargo/config.toml),
# không thì theo cấu hình của kho mã.
if ($env:CARGO_TARGET_DIR) {
    $targetDir = $env:CARGO_TARGET_DIR
    if (-not [System.IO.Path]::IsPathRooted($targetDir)) { $targetDir = Join-Path (Get-Location).Path $targetDir }
} else {
    $targetDir = Join-Path $repo 'target'
    $config = Join-Path $repo '.cargo\config.toml'
    if (Test-Path -LiteralPath $config) {
        $line = Get-Content -LiteralPath $config -Encoding UTF8 | Where-Object { $_ -match '^\s*target-dir\s*=\s*"(.+)"' } | Select-Object -First 1
        if ($line -and $line -match '^\s*target-dir\s*=\s*"(.+)"') {
            $configured = $Matches[1].Replace('\\', '\')
            if ([System.IO.Path]::IsPathRooted($configured)) { $targetDir = $configured } else { $targetDir = Join-Path $repo $configured }
        }
    }
}
if (-not $DistDir) { $DistDir = Join-Path $repo 'dist' }

$checks = @(
    @{ Name = 'kho mã'; Path = $repo },
    @{ Name = 'thư mục bản dựng'; Path = $targetDir },
    @{ Name = 'thư mục dist'; Path = $DistDir }
)

$failed = $false
foreach ($check in $checks) {
    $real = Resolve-RealPath $check.Path
    $letter = Get-DriveLetter $real
    if ($letter -ne $drive) {
        Write-Host "LỖI: $($check.Name) phải nằm trên ổ ${drive}: $real" -ForegroundColor Red
        $failed = $true
    } else {
        Write-Host "OK: $($check.Name) nằm trên ổ ${drive}: $real"
    }
}

if ($failed) {
    if ($env:CARGO_TARGET_DIR) {
        Write-Host "Biến môi trường CARGO_TARGET_DIR đang là '$($env:CARGO_TARGET_DIR)'. Bỏ biến này hoặc trỏ nó về ổ $drive." -ForegroundColor Yellow
    }
    Write-Host "Đổi ổ đĩa được phép bằng biến môi trường VIETSHIELD_BUILD_DRIVE (mặc định E)." -ForegroundColor Yellow
    exit 1
}

try {
    $info = New-Object System.IO.DriveInfo("${drive}:\")
    $freeGB = [math]::Round($info.AvailableFreeSpace / 1GB, 1)
    Write-Host "Ổ $drive ($($info.VolumeLabel)) còn trống $freeGB GB."
    if ($freeGB -lt $MinFreeGB) {
        Write-Warning "Ổ $drive còn dưới $MinFreeGB GB. Chạy 'cargo clean' trong $repo để giải phóng chỗ."
    }
} catch {
    Write-Warning "Không đọc được dung lượng ổ ${drive}: $($_.Exception.Message)"
}
exit 0
