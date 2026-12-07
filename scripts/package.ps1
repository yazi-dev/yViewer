$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
try {
    cargo build --release
    New-Item -ItemType Directory -Force -Path .\dist | Out-Null
    Copy-Item .\target\release\yviewer.exe .\dist\yViewer.exe -Force
    Copy-Item .\LICENSE .\dist\LICENSE -Force
    Copy-Item .\README.md .\dist\README.md -Force
    Copy-Item .\README.tr.md .\dist\README.tr.md -Force
    Compress-Archive -Path .\dist\yViewer.exe,.\dist\LICENSE,.\dist\README.md,.\dist\README.tr.md -DestinationPath .\dist\yViewer-windows-x64.zip -Force
    $compiler = Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 6\ISCC.exe'
    if (Test-Path $compiler) { & $compiler .\installer.iss; if ($LASTEXITCODE -ne 0) { throw "Inno Setup failed: $LASTEXITCODE" } }
    Get-FileHash .\dist\yViewer.exe -Algorithm SHA256
} finally {
    Pop-Location
}
