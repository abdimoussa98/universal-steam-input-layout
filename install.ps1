# Puts the layouts of the latest release in Steam's templates folder. People run it from GitHub by one pasted line:
#   irm https://raw.githubusercontent.com/abdimoussa98/universal-steam-input-layout/main/install.ps1 | iex
# An older version is replaced, with a copy kept, and a game that uses an old file by its name gets the new version in it.
# It runs in the visitor's own window: all of it is in a block, to leave nothing behind, and `exit` would close the window.
& {
$ErrorActionPreference = 'Stop'
$E = [string][char]27
function Get-Rgb([string]$c, [int]$Layer = 38) { "$E[$Layer;2;${c}m" }
$Off = "$E[0m"; $Bold = "$E[1m"; $Dim = Get-Rgb '132;144;137'; $Good = Get-Rgb '143;199;154'
$Warn = Get-Rgb '227;195;124'; $Bad = Get-Rgb '240;128;112'; $Pill = (Get-Rgb '47;107;72' 48) + (Get-Rgb '241;247;242')

# ---------- screen ----------
# Hills at dusk. Each letter is a color, and two rows make one line of text. A narrow or low window leaves the picture out.
$ArtWidth = 36; $WideFrom = 100
$art = @'
..............aaaaaaaa..............
...........aaaaaaaaaaaaaa...........
.........aaaaaaaaaaaaaaaaaa.........
.......aaaaaaaaaaaaaaaaaaaaaa.......
......bbbbbbbbbbbbbbbbbbbbbbbb......
.....bbbbbbbbbbbbbbbbbffffbbbbb.....
....bbbbbbbbbbbbbbbbbffffffbbbbb....
...bbbbbbbbbbbbbbbbbffffffffbbbbb...
..ccccccccccccccccccffffffffcccccc..
..ccccccccccccccccccffffffffcccccc..
.cccccccccccccccccccffffffffccccccc.
.ccccccccccccccccccccffffffcccccccc.
.cccccccccccccccccccccffffccccccccc.
dddddddddddddddddddddddddddddddddddd
dddddddddddddddgggggdddddddddddddddd
ggggggggggggggggggggggdddddddddddddd
ggggggggggggggggggggggggdddddddddddd
gggggggggggggggggggggggggeeeeeeeeeee
gggggggggggggggggggggggggeeeeeeeeeee
hgggggggggggggggggggggggggeeeeeeeeee
hhhhhggggggggggggggggggggggeeeeeeeee
.hhhhhggggggggggggggggggggggeeeeeee.
.hhhhhhhgggggggggggggggggggggeeeeee.
.hhhhhhhhggggggggggggiigggggggeehhh.
..hhhhhhhhggggggggiiiiiiiiiiggghhh..
..hhhhhhhhhggggggiiiiiiiiiiiiiiiii..
...hhhhhhhhhggggiiiiiiiiiiiiiiiii...
....hhhhhhhhhggiiiiiiiiiiiiiiiii....
.....hhhhhhhhhiiiiiiiiiiiiiiiii.....
......hhhhhhhiiiiiiiiiiiiiiiii......
.......jjjjjjjjiiiiiiiiiiiiii.......
.........jjjjjjjjjjiiiiiiii.........
...........jjjjjjjjjjiiii...........
..............jjjjjjjj..............
'@ -split '\r?\n'
$colors = @{}
$i = 0; foreach ($c in '20;34;50 28;48;64 42;68;82 64;96;104 98;132;130 240;220;160 94;142;130 58;112;88 34;80;58 18;50;36' -split ' ') { $colors["$([char](97 + $i))"] = $c; $i++ }
$picture = @(for ($y = 0; $y -lt $art.Count; $y += 2) {
  $line = ''; $last = ''
  for ($x = 0; $x -lt $ArtWidth; $x++) {
    $top = "$($art[$y][$x])"; $low = "$($art[$y + 1][$x])"
    # Half a cell in the letters' color, and the other half in the background's, where there is one.
    if ($top -ne '.' -and $low -ne '.') { $style = (Get-Rgb $colors[$top]) + (Get-Rgb $colors[$low] 48); $half = [char]0x2580 }
    elseif ($top -ne '.') { $style = $Off + (Get-Rgb $colors[$top]); $half = [char]0x2580 }
    elseif ($low -ne '.') { $style = $Off + (Get-Rgb $colors[$low]); $half = [char]0x2584 }
    else { $style = $Off; $half = ' ' }
    if ($style -ne $last) { $line += $style; $last = $style }
    $line += $half
  }
  $line + $Off
})
$heading = "$Good${Bold}Universal Layout$Off$Dim for Steam Input"
$piped = [Console]::IsInputRedirected
function Test-Wide {
  $w, $h = if ($env:UL_SIZE) { $env:UL_SIZE -split 'x' } else { try { [Console]::WindowWidth, [Console]::WindowHeight } catch { 80, 24 } }
  [int]$w -ge $WideFrom -and [int]$h -ge 21
}
function Show-Screen([string[]]$Lines) {
  $lines = @($heading, '') + $Lines
  if (Test-Wide) {
    # Beside the picture, in its middle.
    $above = [Math]::Max(0, [Math]::Floor(($picture.Count - $lines.Count) / 2)); $lines = @('') * $above + $lines
    $lines = @(for ($i = 0; $i -lt [Math]::Max($picture.Count, $lines.Count); $i++) { $(if ($i -lt $picture.Count) { $picture[$i] } else { ' ' * $ArtWidth }) + "     $($lines[$i])" })
  }
  [Console]::Write("$E[H$E[2J`r`n" + (($lines | ForEach-Object { "  $_$Off" }) -join "`r`n"))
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
    for ($i = 0; $i -lt $Items.Count; $i++) { $lines += if ($i -eq $at) { "$Pill$Bold  $($Items[$i])  $Off" } else { "  $($Items[$i])" } }
    Show-Screen ($lines + '' + "$Dim$([char]0x2191)/$([char]0x2193) move   Enter select   Esc close")
    switch (Read-Key) {
      'UpArrow' { $at = ($at + $Items.Count - 1) % $Items.Count }
      'DownArrow' { $at = ($at + 1) % $Items.Count }
      'Enter' { return $at }
      'Escape' { return $Items.Count - 1 }
    }
  }
}
function Limit-Text([string]$t) { if ($t.Length -gt 54) { $t.Substring(0, 16) + '...' + $t.Substring($t.Length - 35) } else { $t } }
# Lines short enough to stand beside the picture.
function Split-Text([string]$t) {
  $line = ''
  foreach ($word in $t -split '\s+') { if ($line -and $line.Length + $word.Length -ge 54) { $line; $line = $word } else { $line = "$line $word".Trim() } }
  $line
}
function Open-Folder([string]$path) { if (-not $env:UL_QUIET) { Start-Process explorer.exe "`"$path`"" } }

# ---------- what is packed, and what is there ----------
$utf8 = New-Object Text.UTF8Encoding $false
function Get-Hash([byte[]]$bytes) { $sha = [Security.Cryptography.SHA256]::Create(); ([BitConverter]::ToString($sha.ComputeHash($bytes)) -replace '-').ToLower() }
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
  $all = @(foreach ($device in @('ibex', 'Steam Controller 2'), @('neptune', 'Steam Deck'), @('dse', 'DualSense Edge'), @('generic', 'Generic controller')) {
    foreach ($gyro in 'always', 'hold') { foreach ($variant in 'default', 'alternative') {
      $name = "$($device[0])_universal-layout_$gyro-gyro_$variant"; $bytes = $files["${name}_latest.vdf"]
      if ($bytes -and $utf8.GetString($bytes) -match '"title"\s+"[^"\n]* :: (\d+(\.\d+)+)"') {
        @{ Id = $device[0]; Device = $device[1]; Gyro = $gyro; Variant = $variant; Version = $Matches[1]; Sha = Get-Hash $bytes; Bytes = $bytes; Name = "$name.vdf" }
      }
    } }
  })
  # Releases up to December 2026 have no generic layouts.
  $generic = @($all | Where-Object { $_.Id -eq 'generic' }).Count
  if ($all.Count - $generic -ne 12 -or $generic -notin 0, 4) { throw 'The latest release is not one that this knows. Use the downloads on the website instead.' }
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
    $color, $number, $says = if ($states -contains 'update') { $Warn, "$(($all | Where-Object State -eq update | Sort-Object Had | Select-Object -Last 1).Had) $([char]0x2192) $version", 'update' }
    elseif ($states -contains 'other') { $Warn, $version, 'replaces settings' }
    elseif ($states -contains 'new') { $Good, $version, 'new' }
    elseif ($states -contains 'newer') { $Dim, "$($had.Had)", 'newer, stays' }
    else { $Dim, $version, 'up to date' }
    "$Off$($group.Name.PadRight(20))$color$($number.PadRight(15))$says"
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
$encoding = [Console]::OutputEncoding
try {
  [Console]::OutputEncoding = $utf8
  [Console]::Write("$E[?1049h$E[?25l")
  $layouts = @(Read-Release)
  $steam = Find-Steam
  while (-not $steam) {
    Show-Screen @("${Bold}Where is Steam?", '', "${Dim}It isn't in its usual place. Paste the path of your", "${Dim}Steam folder and press Enter. Enter alone closes this.")
    [Console]::Write("`r`n`r`n$E[?25h  > "); $typed = "$([Console]::ReadLine())".Trim().Trim('"'); [Console]::Write("$E[?25l")
    if (-not $typed) { return }
    if (Test-Path -LiteralPath "$typed\controller_base") { $steam = $typed }
  }
  $folder = "$steam\controller_base\templates"
  $plan = @(Get-Plan $steam $layouts); $changes = @($plan | Where-Object { $_.Write -or $_.Remove }); $used = ($plan | Measure-Object Used -Sum).Sum
  $updates = @($plan | Where-Object { $_.State -in 'update', 'other' })
  $says = if ($updates) { 'Your layouts can be updated' } elseif ($changes) { 'Ready to install' } else { 'Your layouts are up to date' }
  $head = @("$Bold$says", '') + @(Get-Summary $plan) + ''
  if ($used) { $head += "$Dim$used file$(if ($used -ne 1) { 's' }) your games use will be updated too." }
  if (@($changes | ForEach-Object { $_.Write + $_.Remove } | Where-Object { Test-Path -LiteralPath "$folder\$_" })) { $head += "${Dim}A copy of the old files is kept." }
  $head += "$Dim$(Limit-Text $folder)"
  if (-not $changes) {
    if ((Read-Choice $head @('Open the folder', 'Close')) -eq 0) { Open-Folder $folder }
    return
  }
  $verb = if ($updates) { 'Update now' } else { 'Install now' }
  if ((Read-Choice $head @($verb, 'Close')) -ne 0) { return }
  Show-Screen @("${Bold}Copying the layouts...")
  $backup = Install-Plan $steam $plan
  $done = @("$Good${Bold}Done. The layouts are in Steam's templates.", '', "${Dim}You find them in a game's controller layouts,", "${Dim}under Templates. Not there? Restart Steam.")
  if ($layouts | Where-Object { $_.Id -eq 'generic' }) { $done += '', "${Dim}For a generic one, turn this on in Steam's controller", "${Dim}settings: Enable Steam Input for generic controllers." }
  if ($backup) { $done += '', "${Dim}The old files are kept here:", "$Dim$(Limit-Text $backup)" }
  Open-Folder $folder
  [void](Read-Choice $done @('Close'))
} catch {
  [void](Read-Choice (@("$Bad${Bold}That didn't work.", '') + @(Split-Text $_.Exception.Message)) @('Close'))
} finally {
  [Console]::Write("$Off$E[?25h$E[?1049l"); [Console]::OutputEncoding = $encoding
}
}
