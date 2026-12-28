# CalcioM autostart for the phone fork.
# Starts CalcioM at Windows login (minimised) so the phone UI is reachable over
# Tailscale without opening the laptop first. See AUTOSTART.md next to this file.
#
# Usage:
#   powershell -ExecutionPolicy Bypass -File tools\autostart-calciom.ps1            # start now
#   powershell -ExecutionPolicy Bypass -File tools\autostart-calciom.ps1 -Install   # register logon task
#   powershell -ExecutionPolicy Bypass -File tools\autostart-calciom.ps1 -Remove    # unregister logon task
#   powershell -ExecutionPolicy Bypass -File tools\autostart-calciom.ps1 -Status    # show task + process + address
param(
    [switch]$Install,
    [switch]$Remove,
    [switch]$Status,
    [string]$Exe = ""
)

$ErrorActionPreference = "Stop"
$TaskName = "CalcioM Phone"
$RepoDir = Split-Path -Parent $PSScriptRoot

function Find-CalcioM {
    if ($Exe -and (Test-Path $Exe)) { return (Resolve-Path $Exe).Path }
    $candidates = @(
        (Join-Path $RepoDir "target\release\calciom.exe"),
        (Join-Path $RepoDir "calciom.exe"),
        (Join-Path $env:USERPROFILE "calciom\target\release\calciom.exe")
    )
    foreach ($c in $candidates) { if (Test-Path $c) { return $c } }
    return $null
}

function Get-TailscaleAddress {
    # The phone address: this laptop's Tailscale IPv4 (100.64.0.0/10), port 8320.
    try {
        $ip = Get-NetIPAddress -AddressFamily IPv4 -ErrorAction Stop |
            Where-Object { $_.IPAddress -match '^100\.(6[4-9]|[7-9]\d|1[01]\d|12[0-7])\.' } |
            Select-Object -First 1 -ExpandProperty IPAddress
        if ($ip) { return "http://${ip}:8320/" }
    } catch { }
    return $null
}

if ($Remove) {
    Unregister-ScheduledTask -TaskName $TaskName -Confirm:$false -ErrorAction SilentlyContinue
    Write-Host "Removed scheduled task '$TaskName'."
    exit 0
}

if ($Install) {
    $exePath = Find-CalcioM
    if (-not $exePath) { throw "calciom.exe not found. Build first (cargo build --release --locked) or pass -Exe <path>." }
    $script = $MyInvocation.MyCommand.Path
    $action = New-ScheduledTaskAction -Execute "powershell.exe" `
        -Argument "-NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File `"$script`" -Exe `"$exePath`"" `
        -WorkingDirectory (Split-Path -Parent $exePath)
    $trigger = New-ScheduledTaskTrigger -AtLogOn -User $env:USERNAME
    # A short delay lets Tailscale come up before CalcioM binds its phone server.
    $trigger.Delay = "PT30S"
    $settings = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries `
        -StartWhenAvailable -MultipleInstances IgnoreNew -ExecutionTimeLimit (New-TimeSpan -Hours 0)
    Register-ScheduledTask -TaskName $TaskName -Action $action -Trigger $trigger -Settings $settings `
        -Description "Starts CalcioM at login so the phone UI is reachable over Tailscale (port 8320)." -Force | Out-Null
    Write-Host "Installed scheduled task '$TaskName' (starts 30s after login)."
    $addr = Get-TailscaleAddress
    if ($addr) { Write-Host "Phone address: $addr" }
    Write-Host "Make sure phone access is switched on once in CalcioM: Settings > Phone."
    exit 0
}

if ($Status) {
    $task = Get-ScheduledTask -TaskName $TaskName -ErrorAction SilentlyContinue
    Write-Host ("Scheduled task: " + $(if ($task) { $task.State } else { "not installed" }))
    $proc = Get-Process calciom -ErrorAction SilentlyContinue
    Write-Host ("CalcioM process: " + $(if ($proc) { "running (PID $($proc.Id -join ', '))" } else { "not running" }))
    $addr = Get-TailscaleAddress
    Write-Host ("Phone address: " + $(if ($addr) { $addr } else { "no Tailscale address found - is Tailscale connected?" }))
    exit 0
}

# Default: start CalcioM if it is not already running.
if (Get-Process calciom -ErrorAction SilentlyContinue) {
    Write-Host "CalcioM is already running."
    exit 0
}
$exePath = Find-CalcioM
if (-not $exePath) { throw "calciom.exe not found. Build first (cargo build --release --locked) or pass -Exe <path>." }
Start-Process -FilePath $exePath -WorkingDirectory (Split-Path -Parent $exePath) -WindowStyle Minimized
Write-Host "Started CalcioM minimised: $exePath"
$addr = Get-TailscaleAddress
if ($addr) { Write-Host "Phone address: $addr" }
