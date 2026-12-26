# Packs the built exes into the portable layout and zips it.
#   powershell -ExecutionPolicy Bypass -File scripts\pack-portable.ps1
# Run after scripts\build-all.ps1. Produces dist\WinRust-Portable-x64.zip.
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$target = Join-Path $root 'target\release'
$dist = Join-Path $root 'dist'
$pack = Join-Path $dist 'WinRust-Portable'
$payload = Join-Path $root 'payload'

# The exe name in payload\ -> the subfolder it goes into under Program\.
# Mirrors the installer's own layout (src\install\*): each plugin gets its own folder.
$layout = @{
    'rs.exe'              = 'rs-search'
    'rs-launcher.exe'     = 'rs-search'
    'Task manager.exe'    = 'rtaskmgr'
    'rs-du.exe'           = 'rtaskmgr'
    'topbar.exe'          = 'topbar'
    'reshell.exe'         = 'topbar'
    'oxid-settings.exe'   = 'topbar'
    'rust-explorer.exe'   = 'rust-explorer'
    'rs-shell.exe'        = 'rust-explorer'
    'wiztree.exe'         = 'winrust-disk'
    'photoview.exe'       = 'photoview'
    'rust-settings.exe'   = 'rust-settings'
    'rust-shortcuts.exe'  = 'rust-shortcuts'
    'rs-wallpaper.exe'    = 'rust-settings'
    'wintools.exe'        = 'wintools'
    'debloat.exe'         = 'debloat'
    'purge.exe'           = 'purge'
}

# Fresh pack directory
if (Test-Path -LiteralPath $pack) { Remove-Item -LiteralPath $pack -Recurse -Force }
New-Item -ItemType Directory -Force $pack | Out-Null
$program = Join-Path $pack 'Program'
New-Item -ItemType Directory -Force $program | Out-Null
$data = Join-Path $pack 'Data'
New-Item -ItemType Directory -Force $data | Out-Null
foreach ($sub in 'config', 'user', 'local', 'setup') {
    New-Item -ItemType Directory -Force (Join-Path $data $sub) | Out-Null
}

# Copy each payload exe into its Program\ subfolder
foreach ($entry in $layout.GetEnumerator()) {
    $name = $entry.Key
    $sub = $entry.Value
    $src = Join-Path $payload $name
    if (-not (Test-Path -LiteralPath $src -PathType Leaf)) {
        throw "Payload exe not found: $src"
    }
    $dstDir = Join-Path $program $sub
    New-Item -ItemType Directory -Force $dstDir | Out-Null
    Copy-Item -LiteralPath $src -Destination (Join-Path $dstDir $name) -Force
}

# The launcher: built from plugins/portable-launcher
$launcher = Join-Path $target 'WinRust.exe'
if (-not (Test-Path -LiteralPath $launcher -PathType Leaf)) {
    throw "Launcher not found: $launcher (run scripts\build-all.ps1 first)"
}
Copy-Item -LiteralPath $launcher -Destination (Join-Path $pack 'WinRust.exe') -Force

# The installer as setup.exe (system integration tool)
$setup = Join-Path $target 'plugin-launcher.exe'
if (-not (Test-Path -LiteralPath $setup -PathType Leaf)) {
    throw "Installer not found: $setup (run scripts\build-all.ps1 first)"
}
Copy-Item -LiteralPath $setup -Destination (Join-Path $pack 'setup.exe') -Force

# Portable marker: activates portable mode
Set-Content -LiteralPath (Join-Path $pack 'portable') -Value '1' -Encoding ascii

# Default launcher config: start the overlay shell
$launcherCfg = @'
# WinRust portable launcher config
# One command per line. Blank lines and # comments are skipped.
# Program names: explorer, taskmgr, settings, shortcuts, search, setup,
# wallpaper, photoview, wiztree, disk, wintools, debloat, purge
# Or any path relative to Program\.

rs-shell --overlay
reshell
'@
Set-Content -LiteralPath (Join-Path $data 'config\launcher.txt') -Value $launcherCfg -Encoding utf8

# NativeDesktop is a registry value (HKCU\Software\rs-shell\NativeDesktop) written by setup.exe.

# Zip it
New-Item -ItemType Directory -Force $dist | Out-Null
$zip = Join-Path $dist 'WinRust-Portable-x64.zip'
if (Test-Path -LiteralPath $zip) { Remove-Item -LiteralPath $zip -Force }
Push-Location $dist
try {
    Compress-Archive -LiteralPath 'WinRust-Portable' -DestinationPath 'WinRust-Portable-x64.zip' -CompressionLevel Optimal
} finally {
    Pop-Location
}
Write-Host "done: $zip"
