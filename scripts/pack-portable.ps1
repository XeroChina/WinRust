# Packs the built exes into the portable layout and zips it.
#   powershell -ExecutionPolicy Bypass -File scripts\pack-portable.ps1
# Run after scripts\build-all.ps1: it copies the payload into Program\, builds the slim installer
# (no embedded payload) as setup.exe and writes payload-map.txt. Produces dist\WinRust-Portable-x64.zip.
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$target = Join-Path $root 'target\release'
$dist = Join-Path $root 'dist'
$pack = Join-Path $dist 'WinRust-Portable'
$payload = Join-Path $root 'payload'

# The exe name in payload\ -> the subfolder it goes into under Program\.
# Mirrors the installer's own layout (src\install\*): each plugin gets its own folder.
# view-bar-spotify.exe is not here: the installer puts it in the signed-in user's profile, outside the pack.
$layout = @{
    'rs.exe'              = 'rs-search'
    'rs-launcher.exe'     = 'rs-search'
    'Task manager.exe'    = 'rtaskmgr'
    'rs-du.exe'           = 'rtaskmgr'
    'topbar.exe'          = 'topbar'
    'reshell.exe'         = 'topbar'
    'oxid-settings.exe'   = 'topbar'
    'rusty-lyrics.exe'    = 'topbar'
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

# payload-map.txt: for every payload exe, the subfolder it sits in under Program\ and the SHA256 it must have.
# The portable setup.exe reads this and refuses to install a file that does not match: Program\ is user-writable,
# so it must not decide on its own what gets installed as a SYSTEM task.
$map = Join-Path $pack 'payload-map.txt'
$mapLines = foreach ($entry in $layout.GetEnumerator() | Sort-Object Name) {
    # two joins: Join-Path takes a third child only in PowerShell 6.1+, CI runs this under 5.1
    $file = Join-Path (Join-Path $program $entry.Value) $entry.Key
    $sha = (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant()
    "{0} = {1} | {2}" -f $entry.Key, $entry.Value, $sha
}
# Written without a BOM: Windows PowerShell 5.1 (what CI runs) adds one with -Encoding utf8, and the first
# entry would then fail the check the installer runs on it.
[System.IO.File]::WriteAllLines($map, $mapLines, (New-Object System.Text.UTF8Encoding($false)))

# The launcher: built from plugins/portable-launcher
$launcher = Join-Path $target 'WinRust.exe'
if (-not (Test-Path -LiteralPath $launcher -PathType Leaf)) {
    throw "Launcher not found: $launcher (run scripts\build-all.ps1 first)"
}
Copy-Item -LiteralPath $launcher -Destination (Join-Path $pack 'WinRust.exe') -Force

# The installer as setup.exe (system integration tool): built without the embedded payload, so it reads the exes
# from Program\ above instead of carrying a second copy of them. A separate target dir keeps it from overwriting
# the system installer at target\release\plugin-launcher.exe, which CI uploads as its own artifact.
$slimTarget = Join-Path $root 'target\slim'
Push-Location $root
try {
    cargo build --release --locked --no-default-features -p plugin-launcher --target-dir $slimTarget | Out-Null
    if ($LASTEXITCODE) { throw 'cargo build failed: the portable setup.exe (slim installer)' }
} finally {
    Pop-Location
}
$slim = Join-Path $slimTarget 'release\plugin-launcher.exe'
if (-not (Test-Path -LiteralPath $slim -PathType Leaf)) {
    throw "Slim installer not found: $slim"
}
Copy-Item -LiteralPath $slim -Destination (Join-Path $pack 'setup.exe') -Force

# Portable marker: activates portable mode
Set-Content -LiteralPath (Join-Path $pack 'portable') -Value '1' -Encoding ascii

# Default setup.ini: the components `setup.exe auto` installs. The default selection (install all without
# extras: no rust-explorer replacement, no wintools, debloat or purge). Written without a BOM (CI runs 5.1).
$setupIni = @'
# WinRust setup.ini — setup.exe auto installs the components listed here.
# One component per line; the installer GUI rewrites this file with the current state.
# A wintools line lists its tools: comma-separated IDs, or all/none.
# native_desktop = off replaces Explorer with rust-explorer (needs topbar); on keeps Explorer.
topbar
rust-search
rtaskmgr-win32
wiztree
photoview
rust-settings
rust-shortcuts
'@
[System.IO.File]::WriteAllLines((Join-Path $pack 'setup.ini'), $setupIni, (New-Object System.Text.UTF8Encoding($false)))

# Default launcher config: start the overlay shell. Written without a BOM: Windows PowerShell 5.1 (what CI runs)
# adds one with -Encoding utf8, and a leading BOM would hide the first line's command name from the launcher.
$launcherCfg = @'
# WinRust portable launcher config
# One command per line. Blank lines and # comments are skipped.
# Program names: explorer, taskmgr, settings, shortcuts, search, setup,
# wallpaper, photoview, wiztree, disk, wintools, debloat, purge
# Or any path relative to Program\.

rs-shell --overlay
reshell
'@
[System.IO.File]::WriteAllText((Join-Path $data 'config\launcher.txt'), "$launcherCfg`n", (New-Object System.Text.UTF8Encoding($false)))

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
