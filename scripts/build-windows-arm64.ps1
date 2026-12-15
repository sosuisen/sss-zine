<#
.SYNOPSIS
Builds sss-zine natively for Windows on ARM64 (aarch64-pc-windows-msvc).

.DESCRIPTION
Freya's Skia has no prebuilt library for Windows on ARM64, so the build of
freya-skia-bindings compiles Skia from its source. On Windows this fails with
"GetFullPathNameA(...): The filename or extension is too long": ninja reads the
paths of the Skia headers, which go from the target folder up to the Skia source
in the Cargo registry, and some of them are longer than 260 characters.
Turning on LongPathsEnabled in the registry did not help.

This script makes the paths short:

1. It copies the Skia source from the Cargo registry to a short folder
   (C:\s\skia) and gives it to the build with SKIA_SOURCE_DIR.
   The copy leaves out src\ports\fontations\Cargo.toml, a symbolic link that
   the build does not use.
2. It builds into a short target folder (C:\t) with CARGO_TARGET_DIR.
3. It gives ninja to the build with SKIA_NINJA_COMMAND. It takes ninja from
   PATH, or else the one that comes with Visual Studio.

Then it runs cargo with the arguments that you give, for the package sss-zine.
Without arguments, it runs "cargo build".
The environment variables are set only while cargo runs.

The first build compiles Skia and takes a long time. Later builds reuse it.
When the version of freya-skia-bindings in Cargo.lock changes, the script
copies the new Skia source again.

Install these tools once:

    winget install Ninja-build.Ninja
    winget install LLVM.LLVM
    winget install Python.Python.3.15

You also need Visual Studio with the C++ tools and the Windows SDK, as for
any build of sss-zine on Windows. Developer Mode was on in Windows when this
build was first made to work (2026-12-15); the Skia source has symbolic links.

The Skia source comes into the Cargo registry when cargo first builds
freya-skia-bindings. If the script cannot find it, run "cargo build -p sss-zine"
once without the script. That build fails on the long paths, but it leaves the
source in the registry.

When you do not need a native ARM64 exe, build for x64 instead. An x64 exe
also runs on Windows on ARM64, and its build needs none of the steps above:

    cargo +1.100.1-x86_64-pc-windows-msvc run -p sss-zine

.EXAMPLE
scripts\build-windows-arm64.ps1

.EXAMPLE
scripts\build-windows-arm64.ps1 run

.EXAMPLE
scripts\build-windows-arm64.ps1 build --release
#>
$ErrorActionPreference = 'Stop'

[string[]] $cargoArgs = if ($args.Count -gt 0) { $args } else { @('build') }
$sourceRoot = 'C:\s'
$targetDir = 'C:\t'

if ($env:PROCESSOR_ARCHITECTURE -ne 'ARM64') {
    throw 'build-windows-arm64.ps1 runs only on Windows on ARM64.'
}

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$lock = Get-Content (Join-Path $root 'Cargo.lock') -Raw
if ($lock -notmatch 'name = "freya-skia-bindings"\r?\nversion = "([^"]+)"') {
    throw 'Cargo.lock has no freya-skia-bindings.'
}
$version = $Matches[1]

$cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $HOME '.cargo' }
$registrySkia = Get-ChildItem (Join-Path $cargoHome 'registry\src') -Directory |
    ForEach-Object { Join-Path $_.FullName "freya-skia-bindings-$version\skia" } |
    Where-Object { Test-Path (Join-Path $_ 'DEPS') } |
    Select-Object -First 1
if (-not $registrySkia) {
    throw "The Skia source of freya-skia-bindings $version is not in the Cargo registry. Run 'cargo build -p sss-zine' once without this script, then run the script again."
}

$skia = Join-Path $sourceRoot 'skia'
$versionFile = Join-Path $sourceRoot 'skia.version'
$copiedVersion = if (Test-Path $versionFile) { (Get-Content $versionFile -Raw).Trim() } else { '' }
if ($copiedVersion -ne $version) {
    Write-Host "Copying the Skia source of freya-skia-bindings $version to $skia"
    $fontationsLink = Join-Path $registrySkia 'src\ports\fontations\Cargo.toml'
    robocopy $registrySkia $skia /MIR /XF $fontationsLink /NFL /NDL /NJH /NJS /NP | Out-Host
    if ($LASTEXITCODE -ge 8) {
        throw "robocopy failed with exit code $LASTEXITCODE."
    }
    Set-Content $versionFile $version
}

$ninja = Get-Command ninja -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source
if (-not $ninja) {
    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    if (Test-Path $vswhere) {
        $vs = & $vswhere -latest -property installationPath
        $vsNinja = Join-Path $vs 'Common7\IDE\CommonExtensions\Microsoft\CMake\Ninja\ninja.exe'
        if (Test-Path $vsNinja) {
            $ninja = $vsNinja
        }
    }
}
if (-not $ninja) {
    throw 'ninja is not found. Run: winget install Ninja-build.Ninja'
}

$names = 'SKIA_SOURCE_DIR', 'SKIA_NINJA_COMMAND', 'CARGO_TARGET_DIR'
$saved = @{}
foreach ($name in $names) {
    $saved[$name] = [Environment]::GetEnvironmentVariable($name)
}
try {
    $env:SKIA_SOURCE_DIR = $skia
    $env:SKIA_NINJA_COMMAND = $ninja
    $env:CARGO_TARGET_DIR = $targetDir
    & cargo @cargoArgs -p sss-zine
    $code = $LASTEXITCODE
}
finally {
    foreach ($name in $names) {
        [Environment]::SetEnvironmentVariable($name, $saved[$name])
    }
}
exit $code
