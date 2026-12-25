# Benchmarks — Docker vs. RustiContainer (Headless)

Este directorio contiene scripts reproducibles para comparar el consumo de memoria en reposo (RSS) y la latencia de arranque entre **Docker** y **RustiContainer (modo headless `ENABLE_UI=false`)**.

## Metodología
1. **Aislamiento secuencial:** Docker y RustiContainer se ejecutan **uno a la vez** para evitar contaminación de memoria.
2. **RSS en reposo:**
   - **Linux (`benchmark.sh`):** lee `VmRSS` desde `/proc/<pid>/status` (con respaldo `ps -o rss=`).
   - **Windows (`benchmark.ps1`):** lee `WorkingSet64` mediante `Get-Process`.
3. **Carga de prueba:** crea e inicia un contenedor de prueba mínimo y mide el tiempo total de arranque (ms) y el RSS posterior.
4. **Salida:** genera/actualiza `benchmarks/results.csv` y `benchmarks/RESULTS.md` con fecha UTC, CPU, RAM total y versión de kernel.

## Uso

### Linux (Bash)
```bash
chmod +x benchmarks/benchmark.sh
./benchmarks/benchmark.sh
```

### Windows (PowerShell)
```powershell
powershell -ExecutionPolicy Bypass -File .\benchmarks\benchmark.ps1
```
Opcionalmente puedes indicar `-Port 4710` si ya tienes otra instancia corriendo en `4700`.
