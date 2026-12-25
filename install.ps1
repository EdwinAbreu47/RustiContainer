#Requires -Version 5.1
param(
    [string]$Version = $(if ($env:VERSION) { $env:VERSION } else { "latest" }),
    [string]$Repo = $(if ($env:RUSTICONTAINER_REPO) { $env:RUSTICONTAINER_REPO } else { "edwinabreu47/RustiContainer" }),
    [string]$InstallDir = $(if ($env:RUSTICONTAINER_INSTALL_DIR) { $env:RUSTICONTAINER_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA "RustiContainer\bin" })
)

$ErrorActionPreference = "Stop"

$Arch = [System.Runtime.InteropServices.RuntimeInformation]::OSArchitecture
if ($Arch -ne "X64" -and $Arch -ne "Arm64") {
    Write-Error "Arquitectura Windows no soportada: $Arch"
    exit 1
}

$Archive = "rusticontainer-windows-x86_64.zip"
if ($Version -eq "latest") {
    $BaseUrl = "https://github.com/$Repo/releases/latest/download"
} else {
    $BaseUrl = "https://github.com/$Repo/releases/download/$Version"
}

$TempDir = Join-Path ([System.IO.Path]::GetTempPath()) ("rusticontainer-install-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $TempDir | Out-Null

try {
    $ZipPath = Join-Path $TempDir $Archive
    Write-Host "Descargando $Archive desde $BaseUrl..." -ForegroundColor Cyan
    Invoke-WebRequest -Uri "$BaseUrl/$Archive" -OutFile $ZipPath -UseBasicParsing

    try {
        $SumsPath = Join-Path $TempDir "SHA256SUMS.txt"
        Invoke-WebRequest -Uri "$BaseUrl/SHA256SUMS.txt" -OutFile $SumsPath -UseBasicParsing
        $ExpectedLine = Get-Content $SumsPath | Where-Object { $_ -match "\s+$Archive$" } | Select-Object -First 1
        if ($ExpectedLine) {
            $ExpectedHash = ($ExpectedLine -split "\s+")[0].ToUpperInvariant()
            $ActualHash = (Get-FileHash -Path $ZipPath -Algorithm SHA256).Hash.ToUpperInvariant()
            if ($ActualHash -ne $ExpectedHash) {
                throw "Verificacion SHA-256 fallida para $Archive"
            }
            Write-Host "Checksum SHA-256 verificado." -ForegroundColor Green
        }
    } catch {
        Write-Warning "No se pudo verificar SHA256SUMS.txt ($($_.Exception.Message))."
    }

    $ExtractDir = Join-Path $TempDir "extract"
    Expand-Archive -Path $ZipPath -DestinationPath $ExtractDir -Force

    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    Copy-Item (Join-Path $ExtractDir "rusticontainerd.exe") (Join-Path $InstallDir "rusticontainerd.exe") -Force
    Copy-Item (Join-Path $ExtractDir "rusticontainer.exe") (Join-Path $InstallDir "rusticontainer.exe") -Force

    $UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
    if (-not $UserPath) { $UserPath = "" }
    $PathParts = $UserPath -split ";" | Where-Object { $_ -ne "" }
    if ($PathParts -notcontains $InstallDir) {
        $NewPath = if ($UserPath.TrimEnd(";") -eq "") { $InstallDir } else { "$($UserPath.TrimEnd(';'));$InstallDir" }
        [Environment]::SetEnvironmentVariable("Path", $NewPath, "User")
        $env:Path = "$env:Path;$InstallDir"
        Write-Host "Ruta agregada al PATH del usuario: $InstallDir" -ForegroundColor Green
    }

    Write-Host ""
    Write-Host "RustiContainer instalado correctamente en $InstallDir" -ForegroundColor Green
    Write-Host "Comandos rapidos (abre una nueva terminal si recien se actualizo PATH):"
    Write-Host "  rusticontainerd                 # Iniciar daemon headless"
    Write-Host "  `$env:ENABLE_UI='true'; rusticontainerd  # Iniciar con Dashboard Web /ui"
    Write-Host "  rusticontainer tui              # Abrir consola interactiva TUI"
    Write-Host "  rusticontainer ps               # Listar contenedores"
} finally {
    Remove-Item -Recurse -Force -ErrorAction SilentlyContinue $TempDir
}
