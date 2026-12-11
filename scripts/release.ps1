<#
.SYNOPSIS
  Dựng một bản phát hành VietShield vào dist/<phiên bản>/ (trên ổ E).

.DESCRIPTION
  Yêu cầu: openspec/changes/add-vietshield-app/specs/build-and-release/spec.md.

  Các bước: kiểm tra ổ đĩa, kiểm tra phiên bản thống nhất, kiểm tra cây làm việc sạch, dựng
  --release --locked, lập thư mục gói, ký mã (nếu có chứng thư), nén, ghi SHA256SUMS.txt.

  Ký mã: đặt VIETSHIELD_SIGN_THUMBPRINT là dấu vân tay của chứng thư ký mã trong kho chứng thư của
  người dùng (Cert:\CurrentUser\My) và VIETSHIELD_TIMESTAMP_URL là máy chủ dấu thời gian. Không có thì
  file nén mang hậu tố -unsigned và chưa nộp được vào F-Store. Khóa ký không bao giờ nằm trong kho mã.

.PARAMETER DryRun
  Dựng thử: cho phép cây làm việc còn thay đổi chưa commit, ghi vào dist/<phiên bản>-dev/.
#>
[CmdletBinding()]
param([switch]$DryRun)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent $PSScriptRoot
$utf8 = New-Object System.Text.UTF8Encoding($false)

function Stop-Release([string]$message) {
    Write-Host "LỖI: $message" -ForegroundColor Red
    exit 1
}

function Write-Utf8([string]$path, [string[]]$lines) {
    [System.IO.File]::WriteAllText($path, (($lines -join "`n") + "`n"), $utf8)
}

function Read-TomlVersion([string]$path, [string]$section) {
    $inSection = -not $section
    foreach ($line in Get-Content -LiteralPath $path -Encoding UTF8) {
        if ($line -match '^\s*\[(.+)\]\s*$') {
            $inSection = ($section -and $Matches[1] -eq $section)
            if (-not $section) { break }
            continue
        }
        if ($inSection -and $line -match '^\s*version\s*=\s*"([^"]+)"') { return $Matches[1] }
    }
    return $null
}

# 1. Vị trí: dừng trước khi dựng nếu có gì không nằm trên ổ đĩa được phép.
& (Join-Path $PSScriptRoot 'check-drive.ps1')
if ($LASTEXITCODE -ne 0) { Stop-Release 'kiểm tra ổ đĩa thất bại; chưa dựng gì.' }

# 2. Phiên bản thống nhất giữa Cargo.toml và f-app.toml.
$cargoVersion = Read-TomlVersion (Join-Path $repo 'Cargo.toml') 'workspace.package'
$manifestVersion = Read-TomlVersion (Join-Path $repo 'f-app.toml') $null
if (-not $cargoVersion) { Stop-Release 'không đọc được version trong [workspace.package] của Cargo.toml.' }
if (-not $manifestVersion) { Stop-Release 'không đọc được version trong f-app.toml.' }
if ($cargoVersion -ne $manifestVersion) {
    Stop-Release "phiên bản lệch nhau: Cargo.toml ghi $cargoVersion, f-app.toml ghi $manifestVersion."
}

# 3. Bản phát hành phải dựng từ cây làm việc sạch. Dựng thử thì không cần.
$commit = $null
$dirty = $true
Push-Location $repo
# Windows PowerShell 5.1 biến dòng lỗi của lệnh ngoài thành lỗi dừng script khi bị chuyển hướng,
# nên các lệnh git có thể báo lỗi (chưa là kho git, chưa có commit) chạy với 'Continue'.
$ErrorActionPreference = 'Continue'
try {
    if (Test-Path -LiteralPath (Join-Path $repo '.git')) {
        $commit = (& git rev-parse --verify --quiet HEAD 2>$null)
        if ($LASTEXITCODE -ne 0) { $commit = $null }
        $status = (& git status --porcelain 2>$null)
        $dirty = ($LASTEXITCODE -ne 0) -or [bool]$status -or -not $commit
    }
} finally {
    $ErrorActionPreference = 'Stop'
    Pop-Location
}
if ($dirty -and -not $DryRun) {
    Stop-Release 'cây làm việc chưa phải kho git có commit sạch. Commit thay đổi rồi chạy lại, hoặc dùng -DryRun để dựng thử.'
}
$label = $cargoVersion
if ($DryRun) { $label = "$cargoVersion-dev" }

$distRoot = Join-Path $repo 'dist'
$dist = Join-Path $distRoot $label
$package = Join-Path $dist 'windows-x64'
& (Join-Path $PSScriptRoot 'check-drive.ps1') -DistDir $dist | Out-Null
if ($LASTEXITCODE -ne 0) { Stop-Release "thư mục dist phải nằm trên ổ đĩa được phép: $dist" }

# 4. Dựng.
Push-Location $repo
try {
    & cargo build --release --locked -p vietshield-app -p vietshield-cli
    if ($LASTEXITCODE -ne 0) { Stop-Release 'cargo build thất bại.' }
    $targetDir = Join-Path $repo 'target'
    if ($env:CARGO_TARGET_DIR) { $targetDir = $env:CARGO_TARGET_DIR }
    $release = Join-Path $targetDir 'release'

    # 5. Phiên bản của tệp chạy phải trùng.
    $reported = (& (Join-Path $release 'vietshield.exe') --version)
    if ($reported -ne "VietShield $cargoVersion") {
        Stop-Release "phiên bản lệch nhau: Cargo.toml ghi $cargoVersion, 'vietshield --version' in ra '$reported'."
    }

    # 6. Danh sách thành phần bên thứ ba đi kèm tệp chạy (chỉ phụ thuộc thường, đúng nền tảng).
    $tree = (& cargo tree --locked -e normal --target x86_64-pc-windows-msvc -p vietshield-app -p vietshield-cli --prefix none --format '{p}|{l}|{r}')
    if ($LASTEXITCODE -ne 0) { Stop-Release 'cargo tree thất bại.' }
} finally {
    Pop-Location
}

$components = @()
foreach ($line in ($tree | Sort-Object -Unique)) {
    if ($line -notmatch '^(\S+) v(\S+)([^|]*)\|([^|]*)\|(.*)$') { continue }
    # Crate của chính dự án (có đường dẫn trong ngoặc) không phải bên thứ ba.
    if ($Matches[3] -match '\(.*[\\/].*\)') { continue }
    $components += [pscustomobject]@{ Name = $Matches[1]; Version = $Matches[2]; License = $Matches[4].Trim(); Source = $Matches[5].Trim() }
}
if ($components.Count -eq 0) { Stop-Release 'không lập được danh sách thành phần bên thứ ba.' }

# 7. Thư mục gói.
if (Test-Path -LiteralPath $dist) { Remove-Item -LiteralPath $dist -Recurse -Force }
New-Item -ItemType Directory -Force -Path (Join-Path $package 'licenses') | Out-Null
Copy-Item -LiteralPath (Join-Path $release 'vietshield-app.exe'), (Join-Path $release 'vietshield.exe') -Destination $package
Copy-Item -LiteralPath (Join-Path $repo 'LICENSE-MIT'), (Join-Path $repo 'LICENSE-APACHE') -Destination (Join-Path $package 'licenses')
Copy-Item -LiteralPath (Join-Path $repo 'assets\fonts\OFL.txt') -Destination (Join-Path $package 'licenses\NotoSans-OFL.txt')
Copy-Item -LiteralPath (Join-Path $repo 'f-app.toml') -Destination $dist
Copy-Item -LiteralPath (Join-Path $repo 'f-app.toml') -Destination $package

$notices = @(
    "VietShield $cargoVersion - thành phần bên thứ ba",
    '',
    'VietShield được phát hành theo MIT OR Apache-2.0 (xem licenses/).',
    'Phông Noto Sans đi kèm theo SIL Open Font License 1.1 (xem licenses/NotoSans-OFL.txt).',
    'Dữ liệu nhận diện nền của bản này được biên dịch vào tệp chạy và chỉ gồm mã băm của file thử EICAR.',
    '',
    'Các crate Rust được biên dịch vào tệp chạy:',
    ''
)
foreach ($c in $components) { $notices += "$($c.Name) $($c.Version) - $($c.License) - $($c.Source)" }
Write-Utf8 (Join-Path $dist 'THIRD_PARTY_NOTICES') $notices
Copy-Item -LiteralPath (Join-Path $dist 'THIRD_PARTY_NOTICES') -Destination (Join-Path $package 'licenses\THIRD_PARTY_NOTICES')

# SBOM dạng CycloneDX 1.5 tối giản.
$sbom = [ordered]@{
    bomFormat   = 'CycloneDX'
    specVersion = '1.5'
    version     = 1
    metadata    = [ordered]@{
        component = [ordered]@{ type = 'application'; name = 'vietshield'; version = $cargoVersion }
        properties = @(
            [ordered]@{ name = 'vietshield:commit'; value = "$commit" },
            [ordered]@{ name = 'vietshield:dry-run'; value = "$([bool]$DryRun)" }
        )
    }
    components  = @($components | ForEach-Object {
            [ordered]@{
                type     = 'library'
                name     = $_.Name
                version  = $_.Version
                purl     = "pkg:cargo/$($_.Name)@$($_.Version)"
                licenses = @([ordered]@{ expression = $_.License })
            }
        })
}
[System.IO.File]::WriteAllText((Join-Path $dist 'sbom.cdx.json'), ($sbom | ConvertTo-Json -Depth 8), $utf8)

# 8. Ký mã nếu có chứng thư.
$signed = $false
if ($env:VIETSHIELD_SIGN_THUMBPRINT) {
    $cert = Get-Item -LiteralPath "Cert:\CurrentUser\My\$($env:VIETSHIELD_SIGN_THUMBPRINT)" -ErrorAction SilentlyContinue
    if (-not $cert) { Stop-Release 'không tìm thấy chứng thư có dấu vân tay VIETSHIELD_SIGN_THUMBPRINT trong Cert:\CurrentUser\My.' }
    if (-not $env:VIETSHIELD_TIMESTAMP_URL) { Stop-Release 'thiếu VIETSHIELD_TIMESTAMP_URL (máy chủ dấu thời gian) để ký mã.' }
    foreach ($exe in Get-ChildItem -LiteralPath $package -Filter '*.exe') {
        $result = Set-AuthenticodeSignature -FilePath $exe.FullName -Certificate $cert -HashAlgorithm SHA256 -TimestampServer $env:VIETSHIELD_TIMESTAMP_URL
        if ($result.Status -ne 'Valid') { Stop-Release "ký $($exe.Name) thất bại: $($result.StatusMessage)" }
    }
    $signed = $true
}

# 9. Nén và ghi mã băm.
$zipName = "vietshield-$label-windows-x64.zip"
if (-not $signed) { $zipName = "vietshield-$label-windows-x64-unsigned.zip" }
$zip = Join-Path $dist $zipName
Compress-Archive -Path (Join-Path $package '*') -DestinationPath $zip -CompressionLevel Optimal

$sums = @()
$files = @(Get-Item -LiteralPath $zip) + @(Get-ChildItem -LiteralPath $package -Recurse -File)
foreach ($file in $files) {
    $hash = (Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
    $relative = $file.FullName.Substring($dist.Length + 1).Replace('\', '/')
    $sums += "$hash  $relative"
}
Write-Utf8 (Join-Path $dist 'SHA256SUMS.txt') $sums

Write-Host ''
Write-Host "Đã ghi bản dựng vào $dist"
Write-Host "  $zipName ($([math]::Round((Get-Item -LiteralPath $zip).Length / 1MB, 1)) MB)"
if ($DryRun) { Write-Host 'Đây là bản DỰNG THỬ (-DryRun), KHÔNG phải bản phát hành.' -ForegroundColor Yellow }
if (-not $signed) { Write-Host 'Bản này CHƯA KÝ MÃ nên chưa nộp được vào F-Store.' -ForegroundColor Yellow }
exit 0
