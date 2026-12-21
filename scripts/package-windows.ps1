<#
.SYNOPSIS
Builds the installer of sss-zine for Windows, an MSI file for 64-bit Windows.

.DESCRIPTION
The script builds the app in release mode and makes
target\release\sss-zine-<version>-windows-x64.msi.
If CARGO_TARGET_DIR is set, the files go into its release folder instead.
The last line of the output is the path of the MSI file.

The app is built with the C runtime inside the exe file (crt-static).
So the app starts on a PC that has no Visual C++ Redistributable.
The script fails if the exe file still asks for the DLLs of the runtime.

The version comes from the version of the crate sss-zine.
An installer of the same version may replace the installed app. light.exe
warns about this (ICE61, warning 1076), and the script turns the warning off.
The installer is not signed.

Install the WiX Toolset 3 once, and put the folder of candle.exe and
light.exe on the PATH:

    https://github.com/wixtoolset/wix3/releases

The script also runs llvm-readobj. It comes with the llvm-tools-preview
component of Rust, which rust-toolchain.toml names.

.EXAMPLE
scripts\package-windows.ps1
#>
$ErrorActionPreference = 'Stop'

function Invoke-Tool {
    $tool = $args[0]
    $toolArgs = @($args | Select-Object -Skip 1)
    & $tool @toolArgs
    if ($LASTEXITCODE -ne 0) {
        throw "$tool failed with the exit code $LASTEXITCODE."
    }
}

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

Invoke-Tool cargo build --release -p sss-zine --config "target.x86_64-pc-windows-msvc.rustflags=['-C','target-feature=+crt-static']"

$pkgid = Invoke-Tool cargo pkgid -p sss-zine
$version = ($pkgid -split '[#@]')[-1]
$targetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }
$release = Join-Path $targetDir 'release'
$exe = Join-Path $release 'sss-zine.exe'

$sysroot = Invoke-Tool rustc --print sysroot
$rustHost = (Invoke-Tool rustc -vV | Select-String '^host: (.+)$').Matches[0].Groups[1].Value
$readobj = Join-Path $sysroot "lib\rustlib\$rustHost\bin\llvm-readobj.exe"
$runtime = Invoke-Tool $readobj --coff-imports $exe | Select-String 'Name: (VCRUNTIME|MSVCP)'
if ($runtime) {
    throw "sss-zine.exe still needs the DLLs of the C runtime: $($runtime -join ', ')"
}

$object = Join-Path $release 'sss-zine.wixobj'
$msi = Join-Path $release "sss-zine-$version-windows-x64.msi"
Invoke-Tool candle -nologo -arch x64 "-dVersion=$version" "-dExe=$exe" -out $object packaging\windows\sss-zine.wxs | Out-Host
Invoke-Tool light -nologo -spdb -sw1076 -out $msi $object | Out-Host

Write-Output $msi
