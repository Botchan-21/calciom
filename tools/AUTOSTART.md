# CalcioM autostart (phone fork)

Goal: CalcioM starts by itself when you log in to Windows, minimised, so the
phone UI is reachable over Tailscale without opening the laptop first.
Football Life 2027 still only starts when you kick off a match from the phone.

## One-time setup

1. Build CalcioM and switch phone access on once in the game
   (Settings > Phone) and pair your phone. The switch is remembered.
2. In PowerShell, from the repo folder:

   ```powershell
   powershell -ExecutionPolicy Bypass -File tools\autostart-calciom.ps1 -Install
   ```

   This registers a Task Scheduler task named **CalcioM Phone** that runs
   30 seconds after every login (the delay lets Tailscale connect first).
   It does not start a second copy if CalcioM is already running.

## Everyday use

- Open the phone address the script prints, e.g. `http://100.x.y.z:8320/`
  (your laptop's Tailscale IP, port 8320), or use the installed home-screen
  app. The Settings page on the phone shows the same address and whether
  the laptop is reachable.
- CalcioM sits minimised on the laptop; the match itself still plays there.

## Check / remove

```powershell
powershell -ExecutionPolicy Bypass -File tools\autostart-calciom.ps1 -Status
powershell -ExecutionPolicy Bypass -File tools\autostart-calciom.ps1 -Remove
```

You can also see or disable the task in Task Scheduler under
**Task Scheduler Library > CalcioM Phone**.

## Notes

- If `calciom.exe` is not in `target\release\`, pass its path:
  `-Install -Exe C:\path\to\calciom.exe`.
- The laptop must be awake and Tailscale connected. If the phone shows
  "laptop offline", wake the laptop or check Tailscale on both devices.
- Windows sleep: if you want the phone reachable while the lid is closed,
  set the laptop to not sleep on mains power (Settings > System > Power).
