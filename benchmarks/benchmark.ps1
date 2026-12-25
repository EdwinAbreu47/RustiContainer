param(
    [int]$Port = 4710,
    [string]$DockerImage = "alpine:latest"
)

$ErrorActionPreference = "Stop"

$RootDir = Split-Path -Parent $PSScriptRoot
$BenchDir = $PSScriptRoot
$Addr = "127.0.0.1:$Port"
$CsvFile = Join-Path $BenchDir "results.csv"
$MdFile = Join-Path $BenchDir "RESULTS.md"

$Timestamp = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")
$CpuInfo = Get-CimInstance Win32_Processor | Select-Object -First 1
$CpuModel = ($CpuInfo.Name -replace '\s+', ' ').Trim()
$CpuCores = $CpuInfo.NumberOfLogicalProcessors
$CsInfo = Get-CimInstance Win32_ComputerSystem
$RamTotalMb = [math]::Round($CsInfo.TotalPhysicalMemory / 1MB, 0)
$KernelVer = [System.Environment]::OSVersion.VersionString

function Get-ProcessRssMb {
    param([int]$ProcessId)
    $p = Get-Process -Id $ProcessId -ErrorAction SilentlyContinue
    if ($null -eq $p) { return "0.00" }
    return [math]::Round($p.WorkingSet64 / 1MB, 2).ToString([System.Globalization.CultureInfo]::InvariantCulture)
}

# 1) Benchmark Docker (secuencial; si no está disponible se marca N/A)
$DockerIdleMb = "N/A"
$DockerStartupMs = "N/A"
$DockerPostMb = "N/A"

$DockerCmd = Get-Command docker -ErrorAction SilentlyContinue
if ($null -ne $DockerCmd) {
    $null = & docker info 2>&1
    if ($LASTEXITCODE -eq 0) {
        $dProcs = Get-Process -Name "dockerd", "com.docker.backend", "vmmem", "vmmemWSL" -ErrorAction SilentlyContinue
        if ($dProcs) {
            $sumIdle = ($dProcs | Measure-Object -Property WorkingSet64 -Sum).Sum
            $DockerIdleMb = [math]::Round($sumIdle / 1MB, 2).ToString([System.Globalization.CultureInfo]::InvariantCulture)
        }
        $swDocker = [System.Diagnostics.Stopwatch]::StartNew()
        $null = & docker run --rm $DockerImage echo ok 2>&1
        $swDocker.Stop()
        if ($LASTEXITCODE -eq 0) {
            $DockerStartupMs = [math]::Round($swDocker.Elapsed.TotalMilliseconds, 0)
        }
        $dProcsPost = Get-Process -Name "dockerd", "com.docker.backend", "vmmem", "vmmemWSL" -ErrorAction SilentlyContinue
        if ($dProcsPost) {
            $sumPost = ($dProcsPost | Measure-Object -Property WorkingSet64 -Sum).Sum
            $DockerPostMb = [math]::Round($sumPost / 1MB, 2).ToString([System.Globalization.CultureInfo]::InvariantCulture)
        }
    }
}

# 2) Benchmark RustiContainer (Headless ENABLE_UI=false)
$BinPath = Join-Path $RootDir "rusticontainer-core\.flowrust\generated\target\release\rusticontainer-core-generated.exe"
if (-not (Test-Path $BinPath)) {
    $BinPath = Join-Path $RootDir "rusticontainer-core\.flowrust\generated\target\debug\rusticontainer-core-generated.exe"
}
if (-not (Test-Path $BinPath)) {
    Push-Location $RootDir
    & flowrust build rusticontainer-core/src/main.fr
    Pop-Location
}

$BenchData = Join-Path $RootDir "data-bench"
New-Item -ItemType Directory -Force -Path $BenchData | Out-Null

$env:ENABLE_UI = "false"
$env:SERVER_ADDR = $Addr
$env:RUSTICONTAINER_DATA_DIR = $BenchData
$env:DATABASE_URL = "sqlite://./data-bench/bench.db?mode=rwc"
$env:JWT_SECRET = "bench-secret-key"
$env:RATE_LIMIT_MAX = "1000"

$proc = Start-Process -FilePath $BinPath -WorkingDirectory $RootDir -PassThru -WindowStyle Hidden

$RcIdleMb = "0.00"
$RcStartupMs = "0"
$RcPostMb = "0.00"

try {
    $ready = $false
    for ($i = 0; $i -lt 40; $i++) {
        try {
            $h = Invoke-RestMethod -Uri "http://$Addr/health/live" -TimeoutSec 1
            $ready = $true
            break
        } catch {
            Start-Sleep -Milliseconds 200
        }
    }
    if (-not $ready) {
        throw "RustiContainer no respondió en http://$Addr/health/live"
    }

    $RcIdleMb = Get-ProcessRssMb -ProcessId $proc.Id

    $swRc = [System.Diagnostics.Stopwatch]::StartNew()
    $body = @{
        name = "bench-box"
        image = "alpine:latest"
        command = "echo ok"
        cpu_limit = 0.5
        memory_limit_mb = 64
    } | ConvertTo-Json
    $created = Invoke-RestMethod -Uri "http://$Addr/api/v1/containers" -Method Post -ContentType "application/json" -Body $body
    $cid = $created.data.id
    $null = Invoke-RestMethod -Uri "http://$Addr/api/v1/containers/$cid/start" -Method Post
    $swRc.Stop()

    $RcStartupMs = [math]::Round($swRc.Elapsed.TotalMilliseconds, 0)
    $RcPostMb = Get-ProcessRssMb -ProcessId $proc.Id

    try { Invoke-RestMethod -Uri "http://$Addr/api/v1/containers/$cid/stop" -Method Post | Out-Null } catch {}
    try { Invoke-RestMethod -Uri "http://$Addr/api/v1/containers/$cid" -Method Delete | Out-Null } catch {}
} finally {
    if ($null -ne $proc -and -not $proc.HasExited) {
        Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
        $proc.WaitForExit(3000) | Out-Null
    }
    Remove-Item -Recurse -Force $BenchData -ErrorAction SilentlyContinue
}

if (-not (Test-Path $CsvFile)) {
    "timestamp,os,kernel,cpu,cores,ram_total_mb,runtime,idle_rss_mb,startup_ms,post_load_rss_mb" | Out-File -FilePath $CsvFile -Encoding utf8
}
"$Timestamp,Windows,`"$KernelVer`",`"$CpuModel`",$CpuCores,$RamTotalMb,docker,$DockerIdleMb,$DockerStartupMs,$DockerPostMb" | Out-File -FilePath $CsvFile -Append -Encoding utf8
"$Timestamp,Windows,`"$KernelVer`",`"$CpuModel`",$CpuCores,$RamTotalMb,rusticontainer-headless,$RcIdleMb,$RcStartupMs,$RcPostMb" | Out-File -FilePath $CsvFile -Append -Encoding utf8

$md = @"
# Resultados de Benchmark — Docker vs. RustiContainer (Headless)

- **Fecha (UTC):** $Timestamp
- **Sistema:** Windows ($KernelVer)
- **CPU:** $CpuModel ($CpuCores cores)
- **RAM Total:** $RamTotalMb MiB

| Runtime | RSS en Reposo (MiB) | Carga de Arranque (ms) | RSS Post-Carga (MiB) |
| :--- | ---: | ---: | ---: |
| Docker | $DockerIdleMb | $DockerStartupMs | $DockerPostMb |
| RustiContainer (Headless) | $RcIdleMb | $RcStartupMs | $RcPostMb |
"@
$md | Out-File -FilePath $MdFile -Encoding utf8

Write-Host "Benchmark completado. Resultados guardados en $MdFile y $CsvFile"
