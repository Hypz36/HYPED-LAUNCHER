# SPDX-License-Identifier: GPL-3.0-or-later
# Builds HYPED-Launcher.exe into dist\ with SHA256SUMS.txt and hyped.json (what an older launcher reads to know that
# there is a newer one). Needs only cargo with the MSVC tools: the window's files are plain HTML, CSS and JavaScript,
# built into the program. No game file, no engine and no mod is inside it.
#   pwsh -File scripts\build-launcher.ps1
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$repo = Split-Path -Parent $PSScriptRoot
$src = Join-Path $repo 'launcher\src-tauri'
$version = ([regex]::Match([IO.File]::ReadAllText((Join-Path $src 'Cargo.toml')), '(?m)^version = "([^"]+)"')).Groups[1].Value
if (!$version) { throw 'No version in launcher\src-tauri\Cargo.toml' }
$home_ = [Environment]::GetFolderPath('UserProfile')
$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $home_ '.cargo' }
$rustHome = if ($env:RUSTUP_HOME) { $env:RUSTUP_HOME } else { Join-Path $home_ '.rustup' }
$saved = @{ T = $env:CARGO_TARGET_DIR; F = $env:CARGO_ENCODED_RUSTFLAGS; R = $env:RUSTFLAGS; C = $env:CFLAGS }
$target = Join-Path $repo 'target\launcher'
Push-Location $src
try {
    $env:CARGO_TARGET_DIR = $target
    $env:RUSTFLAGS = $null
    # No folder of this PC in the program.
    $env:CARGO_ENCODED_RUSTFLAGS = @("--remap-path-prefix=$repo=/source", "--remap-path-prefix=$cargoHome=/cargo", "--remap-path-prefix=$rustHome=/rustup") -join [char]0x1f
    # The C libraries (liblzma) without their asserts, whose texts hold the full path of the source on this PC.
    $env:CFLAGS = '-DNDEBUG'
    # `custom-protocol` is what `tauri build` adds: the window's files from inside the program.
    & cargo build --release --locked --features tauri/custom-protocol
    if ($LASTEXITCODE) { throw "cargo build failed ($LASTEXITCODE)" }
} finally {
    Pop-Location
    $env:CARGO_TARGET_DIR = $saved.T; $env:CARGO_ENCODED_RUSTFLAGS = $saved.F; $env:RUSTFLAGS = $saved.R; $env:CFLAGS = $saved.C
}
$out = Join-Path $repo 'dist'
New-Item -ItemType Directory -Force $out | Out-Null
$exe = Join-Path $out 'HYPED-Launcher.exe'
Copy-Item -LiteralPath (Join-Path $target 'release\hyped-launcher.exe') -Destination $exe -Force
$sha = (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash.ToLowerInvariant()
[IO.File]::WriteAllText((Join-Path $out 'SHA256SUMS.txt'), "$sha  HYPED-Launcher.exe`n")
[IO.File]::WriteAllText((Join-Path $out 'hyped.json'), (@{ version = $version } | ConvertTo-Json -Compress))
Write-Output "LAUNCHER=$exe"
Write-Output "VERSION=$version"
Write-Output "SHA256=$sha"
