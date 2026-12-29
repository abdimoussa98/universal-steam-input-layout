# Written by web-app/scripts/build_install.mjs. Change web-app/web/installer.ps1 instead.
& {
$UL_ART = @'
  ~[38;2;131;211;192m▄~[0m~[38;2;131;211;192m▄~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m▄~[0m~[38;2;131;211;192m▄~[0m~[38;2;131;211;192m▄~[0m~[38;2;131;211;192m▄~[0m~[38;2;131;211;192m▄~[0m~[38;2;131;211;192m▄~[0m~[38;2;131;211;192m▄~[0m~[38;2;131;211;192m▄~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m▄~[0m~[38;2;131;211;192m▄~[0m      ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m▄~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m▄~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m ~[38;2;240;246;244m▄~[0m~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m▄~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m
 ~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;240;246;244m▀~[0m~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m~[38;2;131;211;192m~[48;2;240;246;244m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;104;160;235m▀~[0m~[38;2;245;208;96m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;255;120;110m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m     ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m  ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m▄~[0m ~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m
~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;240;246;244m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;24;58;52m~[48;2;131;211;192m▀~[0m~[38;2;24;58;52m~[48;2;131;211;192m▀~[0m~[38;2;24;58;52m~[48;2;131;211;192m▀~[0m~[38;2;24;58;52m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;176;130;240m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m    ~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m ~[38;2;240;246;244m▀~[0m ~[38;2;240;246;244m▀~[0m ~[38;2;240;246;244m▀~[0m  ~[38;2;240;246;244m▀~[0m  ~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m ~[38;2;240;246;244m▀~[0m ~[38;2;240;246;244m▀~[0m ~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m ~[38;2;240;246;244m▀~[0m ~[38;2;240;246;244m▀~[0m ~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m
~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;24;58;52m~[48;2;24;58;52m▀~[0m~[38;2;24;58;52m~[48;2;24;58;52m▀~[0m~[38;2;24;58;52m~[48;2;24;58;52m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;24;58;52m~[48;2;24;58;52m▀~[0m~[38;2;24;58;52m~[48;2;24;58;52m▀~[0m~[38;2;24;58;52m~[48;2;24;58;52m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m    ~[38;2;240;246;244m▄~[0m    ~[38;2;240;246;244m▄~[0m  ~[38;2;240;246;244m▄~[0m ~[38;2;240;246;244m▄~[0m ~[38;2;240;246;244m▄~[0m~[38;2;240;246;244m▄~[0m~[38;2;240;246;244m▄~[0m ~[38;2;240;246;244m▄~[0m ~[38;2;240;246;244m▄~[0m ~[38;2;240;246;244m▄~[0m~[38;2;240;246;244m▄~[0m~[38;2;240;246;244m▄~[0m
~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m▀~[0m~[38;2;131;211;192m▀~[0m~[38;2;131;211;192m▀~[0m~[38;2;131;211;192m▀~[0m~[38;2;131;211;192m▀~[0m~[38;2;131;211;192m▀~[0m~[38;2;131;211;192m▀~[0m~[38;2;131;211;192m▀~[0m~[38;2;131;211;192m▀~[0m~[38;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m    ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m   ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m~[38;2;240;246;244m▄~[0m~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m▄~[0m~[38;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m  ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m
~[38;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m▀~[0m            ~[38;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m▀~[0m    ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m~[38;2;240;246;244m▄~[0m~[38;2;240;246;244m▄~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m  ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m  ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m~[38;2;240;246;244m▄~[0m~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m~[38;2;240;246;244m▄~[0m~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m  ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m
'@
# Puts the layouts in Steam's templates folder: those packed at the end of the file UL_SELF, or, when run from one pasted line
# (install.ps1), those of the latest release. installer.js packs both. It never says `exit`, which would close the visitor's window.
# An older version is replaced, with a copy kept, and a game that uses an old file by its name gets the new version in it.
$ErrorActionPreference = 'Stop'
$E = [string][char]27
function Get-Rgb([string]$c, [int]$Layer = 38) { "$E[$Layer;2;${c}m" }
$Off = "$E[0m"; $Bold = "$E[1m"; $Accent = Get-Rgb '131;211;192'; $Dim = Get-Rgb '135;140;150'; $Good = Get-Rgb '126;211;133'
$Warn = Get-Rgb '245;208;96'; $Bad = Get-Rgb '255;120;110'; $Pill = (Get-Rgb '131;211;192' 48) + (Get-Rgb '10;36;31')

# ---------- screen ----------
$piped = [Console]::IsInputRedirected
function Show-Screen([string[]]$Lines) {
  [Console]::Write("$E[H$E[2J`r`n" + ((@($ui.Art) + '' + $Lines | ForEach-Object { "  $_$Off" }) -join "`r`n"))
}
function Read-Key {
  if ($piped) { $l = [Console]::In.ReadLine(); if ($null -eq $l) { return 'Escape' }; return $l.Trim() }
  "$([Console]::ReadKey($true).Key)"
}
# Arrow keys and Enter. Returns the number of the choice, and the last one, which always closes, for Esc.
function Read-Choice([string[]]$Body, [string[]]$Items) {
  $at = 0
  while ($true) {
    $lines = @($Body) + ''
    for ($i = 0; $i -lt $Items.Count; $i++) { $lines += if ($i -eq $at) { "$Pill$Bold $($Items[$i]) $Off" } else { " $($Items[$i])" } }
    Show-Screen ($lines + '' + "${Dim}Up/Down: move   Enter: select   Esc: close")
    switch (Read-Key) {
      'UpArrow' { $at = ($at + $Items.Count - 1) % $Items.Count }
      'DownArrow' { $at = ($at + 1) % $Items.Count }
      'Enter' { return $at }
      'Escape' { return $Items.Count - 1 }
    }
  }
}
function Limit-Text([string]$t) { if ($t.Length -gt 68) { $t.Substring(0, 20) + '...' + $t.Substring($t.Length - 45) } else { $t } }
function Open-Folder([string]$path) { if (-not $env:UL_QUIET) { Start-Process explorer.exe "`"$path`"" } }

# ---------- what is packed, and what is there ----------
$utf8 = New-Object Text.UTF8Encoding $false
function Get-Hash([byte[]]$bytes) { $sha = [Security.Cryptography.SHA256]::Create(); ([BitConverter]::ToString($sha.ComputeHash($bytes)) -replace '-').ToLower() }
function Read-Packed {
  $all = @(); $now = $null; $text = $null
  foreach ($line in [IO.File]::ReadAllLines($env:UL_SELF)) {
    if ($line.StartsWith('#ART ')) { $ui.Art += $line.Substring(5); continue }
    if (($line -eq '#END' -or $line.StartsWith('#FILE ')) -and $now) {
      $in = New-Object IO.Compression.GZipStream((New-Object IO.MemoryStream(, [Convert]::FromBase64String($text.ToString()))), [IO.Compression.CompressionMode]::Decompress)
      $out = New-Object IO.MemoryStream; $in.CopyTo($out); $now.Bytes = $out.ToArray(); $all += $now; $now = $null
    }
    if ($line.StartsWith('#FILE ')) {
      $id, $device, $gyro, $variant, $version, $sha = $line.Substring(6) -split '\|'
      $now = @{ Id = $id; Device = $device; Gyro = $gyro; Variant = $variant; Version = $version; Sha = $sha; Name = "${id}_universal-layout_$gyro-gyro_$variant.vdf" }
      $text = New-Object Text.StringBuilder
    } elseif ($now -and $line.StartsWith('#=')) { [void]$text.Append($line, 2, $line.Length - 2) }
  }
  if ($all.Count -eq 0 -or @($all | Where-Object { (Get-Hash $_.Bytes) -ne $_.Sha }).Count) { throw 'This installer is damaged. Download it again.' }
  $all
}
function Read-Release {
  $from = if ($env:UL_ZIP) { $env:UL_ZIP } else { 'https://github.com/abdimoussa98/universal-steam-input-layout/releases/latest/download/universal-steam-input-layout.zip' }
  Show-Screen @("${Bold}Getting the newest layouts from GitHub...")
  Add-Type -AssemblyName System.IO.Compression
  [Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
  try {
    $zip = New-Object IO.Compression.ZipArchive (New-Object IO.MemoryStream(, (New-Object Net.WebClient).DownloadData($from)))
    $files = @{}
    foreach ($entry in $zip.Entries | Where-Object Name -like '*.vdf') {
      $in = $entry.Open(); $out = New-Object IO.MemoryStream; $in.CopyTo($out); $files[$entry.Name] = $out.ToArray()
    }
  } catch { throw "The layouts couldn't be downloaded from GitHub. Check your connection and try again." }
  $all = @(foreach ($device in @('ibex', 'Steam Controller 2'), @('neptune', 'Steam Deck'), @('dse', 'DualSense Edge')) {
    foreach ($gyro in 'always', 'hold') { foreach ($variant in 'default', 'alternative') {
      $name = "$($device[0])_universal-layout_$gyro-gyro_$variant"; $bytes = $files["${name}_latest.vdf"]
      if ($bytes -and $utf8.GetString($bytes) -match '"title"\s+"[^"\n]* :: (\d+(\.\d+)+)"') {
        @{ Id = $device[0]; Device = $device[1]; Gyro = $gyro; Variant = $variant; Version = $Matches[1]; Sha = Get-Hash $bytes; Bytes = $bytes; Name = "$name.vdf" }
      }
    } }
  })
  if ($all.Count -ne 12) { throw 'The latest release is not one that this knows. Use the downloads on the website instead.' }
  $all
}
function Find-Steam {
  if ($env:UL_STEAM) { return $env:UL_STEAM }
  $places = @((Get-ItemProperty 'HKCU:\Software\Valve\Steam' -ErrorAction SilentlyContinue).SteamPath
    (Get-ItemProperty 'HKLM:\SOFTWARE\WOW6432Node\Valve\Steam' -ErrorAction SilentlyContinue).InstallPath
    "${env:ProgramFiles(x86)}\Steam", "$env:ProgramFiles\Steam")
  $places | Where-Object { $_ -and (Test-Path -LiteralPath "$_\controller_base") } | Select-Object -First 1 | ForEach-Object { [IO.Path]::GetFullPath($_) }
}
# The version stands at the end of a layout's title, before any numbers of the visitor's own.
function Get-LayoutVersion([IO.FileInfo]$file) {
  $head = (Get-Content -LiteralPath $file.FullName -TotalCount 40 -Encoding UTF8) -join "`n"
  if ($head -match '"title"\s+"[^"\n]* :: (\d+(\.\d+)+)( :: [^"\n]*)?"' -or $file.Name -match '_(\d+(\.\d+)+)') { [version]$Matches[1] } else { [version]'0.0' }
}
# Files of the same layout: today's name, and those of earlier releases, which had the version in them.
function Get-Pattern($layout) {
  $end = '(_\d+(\.\d+)+)?(_rws-.*)?( \(\d+\))?\.vdf$'
  $new = "^$($layout.Id)_universal-layout_$($layout.Gyro)-gyro_$($layout.Variant)$end"
  if ($layout.Gyro -ne 'always') { return $new }
  $before = if ($layout.Id -eq 'neptune') { '(neptune_)?' } else { "$($layout.Id)_" }
  "$new|^${before}single-set-$($layout.Variant)_hold-gyro$end"
}
function Get-Plan([string]$steam, $layouts) {
  $folder = "$steam\controller_base\templates"
  $there = @(Get-ChildItem -LiteralPath $folder -Filter *.vdf -File -ErrorAction SilentlyContinue)
  $games = @(Get-ChildItem "$([Management.Automation.WildcardPattern]::Escape($steam))\steamapps\common\Steam Controller Configs\*\config\configset*.vdf" -ErrorAction SilentlyContinue |
      ForEach-Object { [IO.File]::ReadAllText($_.FullName) }) -join "`n"
  foreach ($layout in $layouts) {
    $pattern = Get-Pattern $layout; $write = @(); $remove = @(); $had = $null
    foreach ($file in $there | Where-Object { $_.Name -match $pattern }) {
      $version = Get-LayoutVersion $file; if ($null -eq $had -or $version -gt $had) { $had = $version }
      $used = $games.IndexOf("`"$($file.Name)`"", [StringComparison]::OrdinalIgnoreCase) -ge 0
      if ($file.Name -ne $layout.Name -and -not $used) { $remove += $file.Name }
      elseif ((Get-Hash ([IO.File]::ReadAllBytes($file.FullName))) -ne $layout.Sha) { $write += $file.Name }
    }
    if (-not (Test-Path -LiteralPath "$folder\$($layout.Name)")) { $write += $layout.Name }
    $new = [version]$layout.Version
    $state = if ($null -eq $had) { 'new' } elseif ($had -gt $new) { 'newer' } elseif (-not ($write + $remove)) { 'same' } elseif ($had -lt $new) { 'update' } else { 'other' }
    if ($state -eq 'newer') { $write = @(); $remove = @() }
    [pscustomobject]@{ Layout = $layout; State = $state; Had = $had; Write = $write; Remove = $remove; Used = @($write | Where-Object { $_ -ne $layout.Name }).Count }
  }
}
function Get-Summary($plan) {
  foreach ($group in $plan | Group-Object { $_.Layout.Device }) {
    $all = @($group.Group); $version = $all[0].Layout.Version; $had = $all | Where-Object Had | Sort-Object Had | Select-Object -Last 1
    $states = @($all.State)
    $says = if ($states -contains 'update') { "$Warn$(($all | Where-Object State -eq update | Sort-Object Had | Select-Object -Last 1).Had) -> $version  replaces the older version" }
    elseif ($states -contains 'other') { "$Warn$version, other settings  replaces what is there" }
    elseif ($states -contains 'new') { "$Good$version  new" }
    elseif ($states -contains 'newer') { "$Dim$($had.Had) is newer than this $version, and stays" }
    else { "$Dim$version  up to date" }
    "$Off$($group.Name.PadRight(20))$says"
  }
}
function Install-Plan([string]$steam, $plan) {
  $folder = "$steam\controller_base\templates"; $backup = "$steam\controller_base\universal-layout-backup\$(Get-Date -Format 'yyyy-MM-dd_HH-mm-ss')"
  [void][IO.Directory]::CreateDirectory($folder)
  $old = @($plan | ForEach-Object { $_.Write + $_.Remove } | Where-Object { Test-Path -LiteralPath "$folder\$_" })
  # Every copy is made before the first file changes.
  if ($old) { [void][IO.Directory]::CreateDirectory($backup); foreach ($name in $old) { [IO.File]::Copy("$folder\$name", "$backup\$name", $true) } }
  foreach ($one in $plan) {
    foreach ($name in $one.Write) {
      [IO.File]::WriteAllBytes("$folder\$name.part", $one.Layout.Bytes)
      Move-Item -LiteralPath "$folder\$name.part" "$folder\$name" -Force
    }
    foreach ($name in $one.Remove) { [IO.File]::Delete("$folder\$name") }
  }
  if ($old) { $backup }
}

# ---------- start ----------
$encoding = [Console]::OutputEncoding; $ui = @{ Art = @() }
try {
  [Console]::OutputEncoding = $utf8
  [Console]::Write("$E[?1049h$E[?25l")
  $layouts = @(if ($env:UL_SELF) { Read-Packed } else { $ui.Art = $UL_ART.Replace('~', $E) -split '\r?\n'; Read-Release })
  $steam = Find-Steam
  while (-not $steam) {
    Show-Screen @("${Bold}Where is Steam?", "${Dim}It isn't in its usual place. Paste the path of your Steam folder and press Enter.", 'Enter alone closes this.', '')
    [Console]::Write("$E[?25h  > "); $typed = "$([Console]::ReadLine())".Trim().Trim('"'); [Console]::Write("$E[?25l")
    if (-not $typed) { return }
    if (Test-Path -LiteralPath "$typed\controller_base") { $steam = $typed }
  }
  $folder = "$steam\controller_base\templates"
  $plan = @(Get-Plan $steam $layouts); $changes = @($plan | Where-Object { $_.Write -or $_.Remove }); $used = ($plan | Measure-Object Used -Sum).Sum
  $head = @("${Bold}Steam Input layouts, straight into Steam", "$Dim$(Limit-Text $folder)", '') + @(Get-Summary $plan)
  if ($used) { $head += '', "$Dim$used file$(if ($used -ne 1) { 's' }) that games use keep their name and get the new version." }
  if (-not $changes) {
    if ((Read-Choice $head @('Open the folder', 'Close')) -eq 0) { Open-Folder $folder }
    return
  }
  $verb = if (@($plan | Where-Object { $_.State -in 'update', 'other' })) { 'Update now' } else { 'Install now' }
  if ((Read-Choice $head @($verb, 'Close')) -ne 0) { return }
  Show-Screen @("${Bold}Copying the layouts...")
  $backup = Install-Plan $steam $plan
  $done = @("$Good${Bold}Done. The layouts are in Steam's templates.", "${Dim}Restart Steam if they don't show up in a game's controller layouts, under Templates.")
  if ($backup) { $done += '', "${Dim}The files they replace are kept here:", "$Dim$(Limit-Text $backup)" }
  Open-Folder $folder
  [void](Read-Choice $done @('Close'))
} catch {
  [void](Read-Choice @("$Bad${Bold}That didn't work.", "$Off$($_.Exception.Message)") @('Close'))
} finally {
  [Console]::Write("$Off$E[?25h$E[?1049l"); [Console]::OutputEncoding = $encoding
}
}
