# PowerShell 7, .NET SDKs 8 and 9, Rust stable x86_64-pc-windows-msvc.
param([string]$Godot)
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)
$root = (Get-Location).Path
$work = Join-Path $root 'build/windows'
New-Item -ItemType Directory -Force -Path $work | Out-Null
function Invoke-Checked {
    param([string]$Stage, [string]$Program, [string[]]$Arguments)
    $log = Join-Path $work "$Stage.log"
    & $Program @Arguments *> $log
    $code = $LASTEXITCODE
    Get-Content $log -Tail 16
    if ($code -ne 0) {
        $summary = ((Get-Content $log | Where-Object { $_ -match '(?i)error|exception|panic|failed|not found|absente|moteur C#' } | Select-Object -First 6) -join ' ')
        $tail = ((Get-Content $log -Tail 18 | ForEach-Object { $_.Substring(0, [Math]::Min(134, $_.Length)) }) -join ' ')
        Write-Output "::error::$Stage ($code) $tail"
        if ($IsWindows -and $code -lt 0) {
            Start-Sleep -Seconds 4
            $event = Get-WinEvent -FilterHashtable @{ LogName='Application'; Id=1000; StartTime=(Get-Date).AddMinutes(-5) } -ErrorAction SilentlyContinue | Where-Object { $_.Message -match 'Godot' } | Select-Object -First 1
            if ($event) { Write-Output "::error::$(($event.Message -replace '[\r\n]+',' '))" }
        }
        throw "$Stage ($code) $summary"
    }
}
try {
    if (!$Godot) {
        $zip = Join-Path $work 'godot.zip'
        Invoke-WebRequest 'https://github.com/godotengine/godot-builds/releases/download/4.7.2-stable/Godot_v4.7.2-stable_mono_win64.zip' -OutFile $zip
        if ((Get-FileHash $zip -Algorithm SHA256).Hash -ne 'a2a48473a7414c5f19fab690518caebb738c09ef9601f6bd2388676a7f53b3c0') {
            throw 'Unexpected Godot archive'
        }
        Expand-Archive -Path $zip -DestinationPath $work -Force
        $Godot = (Get-ChildItem $work -Recurse -Filter '*_console.exe' | Select-Object -First 1).FullName
    }
    if (!$Godot -or !(Test-Path $Godot)) { throw 'Missing Godot .NET console executable' }
    $packages = Join-Path (Split-Path $Godot) 'GodotSharp/Tools/nupkgs'
    $env:DOTNET_CLI_TELEMETRY_OPTOUT = '1'
    $env:RUST_MIN_STACK = '16777216'
    Invoke-Checked 'rust' 'cargo' @('build','--manifest-path','rust/Cargo.toml','--release','--locked','-p','terraforge-godot')
    $native = 'godot/addons/terraforge/game/native/windows'
    New-Item -ItemType Directory -Force -Path $native | Out-Null
    Copy-Item rust/target/release/terraforge.dll $native -Force
    Invoke-Checked 'dotnet' 'dotnet' @('build','godot/TerraForge.csproj',"-p:RestoreAdditionalProjectSources=$packages",'-p:NuGetAudit=false')
    Invoke-Checked 'import' $Godot @('--headless','--path','godot','--import')
    Invoke-Checked 'smoke' $Godot @('--headless','--path','godot','--script',"$root/tests/smoke.gd")
    if (!(Select-String -Path "$work/smoke.log" -SimpleMatch 'PASS | 124 parameters')) { throw 'Missing native smoke test result' }
    Invoke-Checked 'close' $Godot @('--headless','--path','godot','--script',"$root/tests/close.gd")
    if (!(Select-String -Path "$work/close.log" -SimpleMatch 'PASS | scene closed')) { throw 'Missing shutdown test result' }
    Invoke-Checked 'gameplay' 'python' @('tests/gameplay.py','--godot',$Godot)
    Invoke-Checked 'preview' 'python' @('tests/preview.py','--godot',$Godot)
} catch {
    Write-Output "::error::$($_.Exception.Message)"
    exit 1
}
