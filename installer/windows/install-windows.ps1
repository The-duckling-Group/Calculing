# Duckling Calc — Zero-Warning Windows Installer (PowerShell)
# Aufruf in PowerShell:
#   irm https://github.com/The-duckling-Group/Calculing/releases/latest/download/install-windows.ps1 | iex

$ErrorActionPreference = "Stop"
$Repo = "The-duckling-Group/Calculing"
$SetupUrl = "https://github.com/$Repo/releases/latest/download/DucklingCalc-Setup-2.0.1-x86_64.exe"
$TempSetup = Join-Path $env:TEMP "DucklingCalc-Setup-x86_64.exe"

Write-Host "==> Lade Duckling Calc Setup herunter..." -ForegroundColor Cyan
Invoke-WebRequest -Uri $SetupUrl -OutFile $TempSetup -UseBasicParsing

# Entfernt das Browser Mark-of-the-Web (Zone.Identifier), sodass kein SmartScreen-Dialog erscheint
Unblock-File -Path $TempSetup -ErrorAction SilentlyContinue

Write-Host "==> Starte benutzerfreundliche Installation (ohne Admin-Zwang)..." -ForegroundColor Green
Start-Process -FilePath $TempSetup -ArgumentList "/S" -Wait

$ExePath = Join-Path $env:LOCALAPPDATA "Programs\DucklingCalc\DucklingCalc.exe"
if (Test-Path $ExePath) {
    Unblock-File -Path $ExePath -ErrorAction SilentlyContinue
    Write-Host "==> Duckling Calc wurde erfolgreich installiert! Starte Anwendung..." -ForegroundColor Green
    Start-Process -FilePath $ExePath
}
