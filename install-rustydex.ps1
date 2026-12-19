$ErrorActionPreference = "Stop"

$installDir = Join-Path $env:LOCALAPPDATA "Rustydex\bin"
New-Item -ItemType Directory -Force -Path $installDir | Out-Null

$root = Split-Path $PSScriptRoot -Parent
$apps = @(
    @{ Name = "rusty-photos.exe";     Src = Join-Path $root "rusty-photos\target\release\rusty-photos.exe" },
    @{ Name = "rusty-convert.exe";    Src = Join-Path $root "rusty-convert\target\release\rusty-convert.exe" },
    @{ Name = "rusty-downloader.exe"; Src = Join-Path $root "rusty-downloader\target\release\rusty-downloader.exe" },
    @{ Name = "rusty-drop.exe";       Src = Join-Path $root "rusty-drop\target\release\rusty-drop.exe" },
    @{ Name = "rustydex-hub.exe";     Src = Join-Path $PSScriptRoot "target\release\rustydex-hub.exe" }
)

foreach ($n in @("rusty-photos","rusty-convert","rusty-downloader","rusty-drop","rustydex-hub")) {
    Get-Process -Name $n -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
}
Start-Sleep -Milliseconds 300

foreach ($app in $apps) {
    if (-not (Test-Path -LiteralPath $app.Src)) {
        throw "Missing binary: $($app.Src)"
    }
    $dest = Join-Path $installDir $app.Name
    Copy-Item -LiteralPath $app.Src -Destination $dest -Force
    Write-Output "Installed: $dest"
}

# Write versions.json so Hub knows exact installed tags
$versions = @{
    versions = @{
        "rusty-photos"     = "v0.2.0"
        "rusty-convert"    = "v0.1.0"
        "rusty-downloader" = "v0.1.0"
        "rusty-drop"       = "v0.1.0"
    }
} | ConvertTo-Json -Depth 3
Set-Content -Path (Join-Path $installDir "versions.json") -Value $versions -Encoding UTF8

# Update Rusty Convert right-click menu to point to installed exe
$convertExe = Join-Path $installDir "rusty-convert.exe"
$regConvert = "HKCU\Software\Classes\*\shell\RustyConvert"
& reg.exe add $regConvert /ve /d "Rusty Convert ile Dönüştür" /f | Out-Null
& reg.exe add $regConvert /v "Icon" /d "`"$convertExe`",0" /f | Out-Null
& reg.exe add "$regConvert\command" /ve /d "`"$convertExe`" `"%1`"" /f | Out-Null

# Update Rusty Photos file association command & icon to installed exe
$photosExe = Join-Path $installDir "rusty-photos.exe"
& reg.exe add "HKCU\Software\Classes\RustyPhotos.Media\DefaultIcon" /ve /d "`"$photosExe`",0" /f | Out-Null
& reg.exe add "HKCU\Software\Classes\RustyPhotos.Media\shell\open\command" /ve /d "`"$photosExe`" `"%1`"" /f | Out-Null
& reg.exe add "HKCU\Software\Classes\Applications\rusty-photos.exe\shell\open\command" /ve /d "`"$photosExe`" `"%1`"" /f | Out-Null

# Create Desktop & Start Menu shortcuts for Rustydex Hub
$hubExe = Join-Path $installDir "rustydex-hub.exe"
$wsh = New-Object -ComObject WScript.Shell

$desktopLnk = Join-Path ([Environment]::GetFolderPath("Desktop")) "Rustydex Hub.lnk"
$sc = $wsh.CreateShortcut($desktopLnk)
$sc.TargetPath = $hubExe
$sc.WorkingDirectory = $installDir
$sc.IconLocation = "$hubExe,0"
$sc.Description = "Rustydex Hub — Launcher & Updater"
$sc.Save()

$startDir = [Environment]::GetFolderPath("Programs")
$startLnk = Join-Path $startDir "Rustydex Hub.lnk"
$sc2 = $wsh.CreateShortcut($startLnk)
$sc2.TargetPath = $hubExe
$sc2.WorkingDirectory = $installDir
$sc2.IconLocation = "$hubExe,0"
$sc2.Description = "Rustydex Hub — Launcher & Updater"
$sc2.Save()

Write-Output "Shortcuts created:"
Write-Output "  - $desktopLnk"
Write-Output "  - $startLnk"
Write-Output "Rustydex installation complete!"
