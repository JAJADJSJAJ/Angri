# Enseñarle palabras a Angri en vivo (ver docs/ensenar-en-vivo.md).
# Uso, desde la carpeta rust:   .\ensenar.ps1
# La primera vez la hace nacer en el bosque y la deja crecer un poco a toda máquina (~1 minuto);
# después la abre a ritmo humano con vos adentro y el visor en el navegador. Ctrl+C la guarda y sale.
param(
    [string]$Carpeta = "datos-ensenar",
    [int]$Ritmo = 20,          # ticks por segundo con vos adentro
    [int]$Crecer = 1000000     # ticks que vive sola antes de la primera clase (~10 años suyos)
)
$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot
cargo build --release
if (-not $?) { exit 1 }
$angri = ".\target\release\angri.exe"

if (-not (Test-Path "$Carpeta\mente.txt")) {
    Write-Host "Nace Angri en el bosque y vive $Crecer ticks sola antes de conocerte..."
    & $angri vivir --carpeta $Carpeta --ticks $Crecer MUNDO=bosque OBJETOS=True
}

# el visor en otra ventana, y el navegador
Start-Process powershell -ArgumentList "-NoExit", "-Command", "& '$PSScriptRoot\target\release\angri.exe' visor --carpeta '$PSScriptRoot\$Carpeta'"
Start-Sleep -Seconds 2
Start-Process "http://127.0.0.1:8080"

Write-Host "Angri vive con vos adentro ($Ritmo ticks por segundo). Ctrl+C para guardar y salir."
& $angri vivir --carpeta $Carpeta --fran --ritmo $Ritmo
