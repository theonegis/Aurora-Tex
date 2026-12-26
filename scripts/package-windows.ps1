# Run with Windows PowerShell 5.1+ or PowerShell 7 and NSIS 3.
$ErrorActionPreference = 'Stop'
if ($env:OS -ne 'Windows_NT') { throw 'Build the Windows installer on Windows.' }
Push-Location (Join-Path $PSScriptRoot '..')
$cache = $env:CARGO_TARGET_DIR
$work = Join-Path ([IO.Path]::GetTempPath()) ("AuroraTex-" + [guid]::NewGuid())
try {
    $nsis = (Get-Command makensis.exe -ErrorAction SilentlyContinue).Source
    if (!$nsis) {
        $nsis = @($env:ProgramFiles, [Environment]::GetFolderPath('ProgramFilesX86')) |
            Where-Object { $_ } | ForEach-Object { Join-Path $_ 'NSIS\makensis.exe' } |
            Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
    }
    if (!$nsis) { throw 'Install NSIS 3 or add makensis.exe to PATH.' }
    New-Item -ItemType Directory -Path $work | Out-Null
    if (!$cache) { $env:CARGO_TARGET_DIR = Join-Path $work 'target' }
    $metadata = cargo metadata --locked --no-deps --format-version 1
    if ($LASTEXITCODE -ne 0) { throw 'Cargo metadata failed.' }
    $pkg = ($metadata | ConvertFrom-Json).packages | Where-Object { $_.name -eq 'aurora-tex' }
    $version = $pkg.version
    if ($version -notmatch '^\d+\.\d+\.\d+$') { throw 'Expected a numeric version in Cargo.toml.' }
    $hostLine = rustc -vV | Select-String '^host: '
    $arch = ($hostLine.Line -split ' ')[1].Split('-')[0]
    cargo build --locked --release --bin aurora-tex
    if ($LASTEXITCODE -ne 0) { throw 'Cargo release build failed.' }
    $binary = (Resolve-Path (Join-Path $env:CARGO_TARGET_DIR 'release\aurora-tex.exe')).Path
    $name = "AuroraTex-$version-$arch-Setup.exe"
    $output = Join-Path $work $name
    & $nsis '/V2' "/DVERSION=$version" "/DBINARY=$binary" "/DOUTPUT=$output" 'packaging\windows.nsi'
    if ($LASTEXITCODE -ne 0 -or !(Test-Path -LiteralPath $output)) { throw 'NSIS failed.' }
    New-Item -ItemType Directory -Path dist -Force | Out-Null
    Move-Item -LiteralPath $output -Destination (Join-Path 'dist' $name) -Force
    Write-Output "Built dist\$name"
} finally {
    $env:CARGO_TARGET_DIR = $cache
    if (Test-Path -LiteralPath $work) { Remove-Item -LiteralPath $work -Recurse -Force }
    Pop-Location
}
