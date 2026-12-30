# Puts the layouts of the latest release in Steam's templates folder, on macOS and Linux. People run it from GitHub by one pasted line:
#   bash -c "$(curl -fsSL https://raw.githubusercontent.com/abdimoussa98/universal-steam-input-layout/main/install.sh)"
# An older version is replaced, with a copy kept, and a game that uses an old file by its name gets the new version in it.
# Kept to what the bash 3.2 of macOS knows.
E=$'\033'; Off="$E[0m"; Bold="$E[1m"; Dim="$E[38;2;132;144;137m"; Good="$E[38;2;143;199;154m"; Warn="$E[38;2;227;195;124m"
Bad="$E[38;2;240;128;112m"; Pill="$E[48;2;47;107;72m$E[38;2;241;247;242m"
work=$(mktemp -d) && [ -d "$work" ] || exit 1
finish() { printf '%s' "$Off$E[?25h$E[?1049l"; rm -f "${work:?}"/zip "${work:?}"/*.vdf "${work:?}"/list "${work:?}"/plan "${work:?}"/states "${work:?}"/one "${work:?}"/games "${work:?}"/backup; rmdir "$work"; }
trap finish EXIT
trap 'exit 1' INT TERM HUP

# ---------- screen ----------
# Hills at dusk. Each letter is a color, and two rows make one line of text. A narrow or low window leaves the picture out.
letters=abcdefghij
colors=('20;34;50' '28;48;64' '42;68;82' '64;96;104' '98;132;130' '240;220;160' '94;142;130' '58;112;88' '34;80;58' '18;50;36')
picture=()
color() { local before=${letters%%"$1"*}; code=${colors[${#before}]}; }
while IFS= read -r top && IFS= read -r low; do
  line=; last=
  for ((x = 0; x < ${#top}; x++)); do
    a=${top:x:1}; b=${low:x:1}
    # Half a cell in the letters' color, and the other half in the background's, where there is one.
    if [ "$a$b" != "$last" ]; then
      last=$a$b
      case $last in
        ..) line+=$Off; half=' ' ;;
        ?.) color "$a"; line+="$Off$E[38;2;${code}m"; half=▀ ;;
        .?) color "$b"; line+="$Off$E[38;2;${code}m"; half=▄ ;;
        *) color "$a"; line+="$E[38;2;${code}m"; color "$b"; line+="$E[48;2;${code}m"; half=▀ ;;
      esac
    fi
    line+=$half
  done
  picture+=("$line$Off")
done <<'ART'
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
ART
heading="$Good${Bold}Universal Layout$Off$Dim for Steam Input"
body=()
say() { body+=("$1"); }
wide() { # whether the picture fits, on a terminal that has its colors
  local size=$UL_SIZE
  if [ -z "$size" ]; then size=$(stty size 2>/dev/null) || return 1; size="${size#* }x${size% *}"; fi
  [ "${size%x*}" -ge 100 ] && [ "${size#*x}" -ge 21 ] && { [ -n "$COLORTERM" ] || [ "$(uname)" != Darwin ]; }
}
show() {
  local lines=("$heading" '' "${body[@]}") above=0 rows=0 i left
  if wide; then
    # Beside the picture, in its middle.
    rows=${#picture[@]}; above=$(((rows - ${#lines[@]}) / 2)); [ $above -gt 0 ] || above=0
  fi
  [ $((above + ${#lines[@]})) -le $rows ] || [ $rows -eq 0 ] || rows=$((above + ${#lines[@]}))
  printf '%s\n' "$E[H$E[2J"
  if [ $rows -eq 0 ]; then printf "  %s$Off\n" "${lines[@]}"; return; fi
  for ((i = 0; i < rows; i++)); do
    left=${picture[i]:-                                    }
    if [ $i -lt $above ]; then printf '  %s\n' "$left"; else printf '  %s     %s\n' "$left" "${lines[i - above]}$Off"; fi
  done
}
read_key() {
  local more=
  if [ ! -t 0 ]; then IFS= read -r key || key=Escape; return; fi
  IFS= read -rsn1 key || key=$E
  if [ "$key" = "$E" ]; then
    # An arrow is Esc and two more at once. bash 3.2 waits in whole seconds.
    IFS= read -rsn2 -t 1 more
    case $more in '[A' | 'OA') key=UpArrow ;; '[B' | 'OB') key=DownArrow ;; *) key=Escape ;; esac
  elif [ -z "$key" ]; then key=Enter; fi
}
# Arrow keys and Enter, below what `say` gathered. Sets `at` to the number of the choice, and to the last, which always closes, for Esc.
choose() {
  local text=("${body[@]}") i
  at=0
  while :; do
    body=("${text[@]}" '')
    for ((i = 1; i <= $#; i++)); do
      if [ $((i - 1)) -eq $at ]; then say "$Pill$Bold  ${!i}  $Off"; else say "  ${!i}"; fi
    done
    say ''; say "$Dim↑/↓ move   Enter select   Esc close"
    show; read_key
    case $key in
      UpArrow) at=$(((at + $# - 1) % $#)) ;;
      DownArrow) at=$(((at + 1) % $#)) ;;
      Enter) break ;;
      Escape) at=$(($# - 1)); break ;;
    esac
  done
  body=()
}
fail() {
  local line
  body=("$Bad${Bold}That didn't work." '')
  while IFS= read -r line || [ -n "$line" ]; do say "$line"; done < <(printf '%s' "$1" | fold -s -w 54)
  choose Close; exit 1
}
short() { if [ ${#1} -gt 54 ]; then printf '%s...%s' "${1:0:16}" "${1: -35}"; else printf '%s' "$1"; fi; }
open_folder() {
  [ -z "$UL_QUIET" ] || return 0
  if [ "$(uname)" = Darwin ]; then open "$1"; else (setsid xdg-open "$1" >/dev/null 2>&1 &) ; fi
}

# ---------- what is packed, and what is there ----------
sha() { if command -v sha256sum >/dev/null; then sha256sum <"$1"; else shasum -a 256 <"$1"; fi | cut -d' ' -f1; }
newer() { # whether version $1 is higher than $2
  awk -v a="$1" -v b="$2" 'BEGIN { n = split(a, x, "."); m = split(b, y, "."); for (i = 1; i <= n || i <= m; i++) if (x[i] + 0 != y[i] + 0) exit !(x[i] + 0 > y[i] + 0); exit 1 }'
}
release() {
  local from=${UL_ZIP:-https://github.com/abdimoussa98/universal-steam-input-layout/releases/latest/download/universal-steam-input-layout.zip}
  local i=0 device id gyro variant name version
  body=("${Bold}Getting the newest layouts from GitHub..."); show; body=()
  curl -fsSL -o "$work/zip" "$from" 2>/dev/null || fail "The layouts couldn't be downloaded from GitHub. Check your connection and try again."
  for device in 'ibex|Steam Controller 2' 'neptune|Steam Deck' 'dse|DualSense Edge' 'generic|Generic controller'; do
    id=${device%%|*}
    # Releases up to December 2026 have no generic layouts.
    if [ $id = generic ] && ! packed "$id/"; then continue; fi
    for gyro in always hold; do for variant in default alternative; do
      i=$((i + 1)); name="$id/${id}_universal-layout_$gyro-gyro_${variant}_latest.vdf"
      unzipped "$name" >"$work/$i.vdf" 2>/dev/null; version=$(version_of "$work/$i.vdf")
      [ "$version" != 0.0 ] || fail 'The latest release is not one that this knows. Use the downloads on the website instead.'
      echo "$device|$gyro|$variant|$version|$(sha "$work/$i.vdf")" >>"$work/list"
    done; done
  done
}
packed() { # whether the release has a file whose name has $1
  LC_ALL=C grep -qaF "$1" "$work/zip"
}
unzipped() { # the file $1 of the release
  if command -v unzip >/dev/null; then unzip -p "$work/zip" "$1"
  elif command -v bsdtar >/dev/null; then bsdtar -xOf "$work/zip" "$1"
  else python3 -c 'import sys, zipfile; sys.stdout.buffer.write(zipfile.ZipFile(sys.argv[1]).read(sys.argv[2]))' "$work/zip" "$1"; fi
}
templates() { # where Steam at $1 keeps them
  if [ -d "$1/Steam.AppBundle" ]; then echo "$1/Steam.AppBundle/Steam/Contents/MacOS/controller_base/templates"; else echo "$1/controller_base/templates"; fi
}
is_steam() { [ -d "$1/Steam.AppBundle" ] || [ -d "$1/controller_base" ]; }
find_steam() {
  local place
  if [ -n "$UL_STEAM" ]; then echo "$UL_STEAM"; return; fi
  for place in "$HOME/Library/Application Support/Steam" "$HOME/.steam/steam" "$HOME/.local/share/Steam" \
    "$HOME/.var/app/com.valvesoftware.Steam/.local/share/Steam" "$HOME/snap/steam/common/.local/share/Steam"; do
    if is_steam "$place"; then (cd "$place" && pwd -P); return; fi
  done
}
# The version stands at the end of a layout's title, before any numbers of the visitor's own.
version_of() {
  local found
  found=$(head -n 40 "$1" | sed -nE 's/.*"title"[[:space:]]+"[^"]* :: ([0-9]+(\.[0-9]+)+)( :: [^"]*)?".*/\1/p' | head -n 1)
  [ -n "$found" ] || found=$(basename "$1" | sed -nE 's/.*_([0-9]+(\.[0-9]+)+).*/\1/p')
  echo "${found:-0.0}"
}
# Files of the same layout: today's name, and those of earlier releases, which had the version in them.
pattern() {
  local end='(_[0-9]+(\.[0-9]+)+)?(_rws-.*)?( \([0-9]+\))?\.vdf$' before="$1_"
  local new="^$1_universal-layout_$2-gyro_$3$end"
  [ "$1" != neptune ] || before='(neptune_)?'
  if [ "$2" = always ]; then echo "$new|^${before}single-set-$3_hold-gyro$end"; else echo "$new"; fi
}
# Writes "write|remove <number> <name>" for each file to change to $work/plan, and "<device>|<state>|<had>|<version>" to $work/states.
plan() {
  local i=0 file name match state had version used
  : >"$work/plan"; : >"$work/states"; used_count=0
  cat "$steam/steamapps/common/Steam Controller Configs/"*/config/configset*.vdf >"$work/games" 2>/dev/null
  while IFS='|' read -r id device gyro variant new sum; do
    i=$((i + 1)); had=; : >"$work/one"
    match=$(pattern "$id" "$gyro" "$variant"); name="${id}_universal-layout_$gyro-gyro_$variant.vdf"
    for file in "$folder"/*.vdf; do
      [ -f "$file" ] || continue
      used=$(basename "$file")
      printf '%s\n' "$used" | grep -qE "$match" || continue
      version=$(version_of "$file")
      if [ -z "$had" ] || newer "$version" "$had"; then had=$version; fi
      if [ "$used" != "$name" ] && ! grep -qiF "\"$used\"" "$work/games"; then echo "remove $i $used" >>"$work/one"
      elif [ "$(sha "$file")" != "$sum" ]; then echo "write $i $used" >>"$work/one"; fi
    done
    [ -e "$folder/$name" ] || echo "write $i $name" >>"$work/one"
    if [ -z "$had" ]; then state=new
    elif newer "$had" "$new"; then state=newer; : >"$work/one"
    elif [ ! -s "$work/one" ]; then state=same
    elif newer "$new" "$had"; then state=update
    else state=other; fi
    cat "$work/one" >>"$work/plan"
    used_count=$((used_count + $(grep '^write' "$work/one" | grep -cvF " $name")))
    echo "$device|$state|$had|$new" >>"$work/states"
  done <"$work/list"
}
highest() { local best= one; while read -r one; do if [ -z "$best" ] || newer "$one" "$best"; then best=$one; fi; done; echo "$best"; }
summary() {
  local device new had states says color number wide
  while read -r device; do
    states=$(grep "^$device|" "$work/states"); new=$(printf '%s\n' "$states" | head -n 1 | cut -d'|' -f4)
    case $states in
      *'|update|'*) had=$(printf '%s\n' "$states" | grep '|update|' | cut -d'|' -f3 | highest); color=$Warn number="$had → $new" wide=$((${#had} + ${#new} + 3)) says=update ;;
      *'|other|'*) color=$Warn number=$new wide=${#new} says='replaces settings' ;;
      *'|new|'*) color=$Good number=$new wide=${#new} says=new ;;
      *'|newer|'*) had=$(printf '%s\n' "$states" | cut -d'|' -f3 | highest); color=$Dim number=$had wide=${#had} says='newer, stays' ;;
      *) color=$Dim number=$new wide=${#new} says='up to date' ;;
    esac
    say "$(printf '%-20s' "$device")$color$number$(printf "%$((15 - wide))s" '')$says"
  done < <(cut -d'|' -f1 "$work/states" | awk '!seen[$0]++')
}
install_plan() {
  local what i name backup=
  mkdir -p "$folder" || return 1
  # Every copy is made before the first file changes.
  while read -r what i name; do
    [ -e "$folder/$name" ] || continue
    [ -n "$backup" ] || { backup="$(dirname "$folder")/universal-layout-backup/$(date +%Y-%m-%d_%H-%M-%S)"; mkdir -p "$backup" || return 1; }
    cp -p "$folder/$name" "$backup/$name" || return 1
  done <"$work/plan"
  printf '%s' "$backup" >"$work/backup"
  while read -r what i name; do
    if [ "$what" = remove ]; then rm -f "${folder:?}/${name:?}" || return 1
    else cp "$work/$i.vdf" "$folder/$name.part" && mv -f "$folder/$name.part" "$folder/$name" || return 1; fi
  done <"$work/plan"
}

# ---------- start ----------
printf '%s' "$E[?1049h$E[?25l"
release
steam=$(find_steam)
while [ -z "$steam" ]; do
  body=("${Bold}Where is Steam?" '' "${Dim}It isn't in its usual place. Paste the path of your" "${Dim}Steam folder and press Enter. Enter alone closes this.")
  show; body=(); printf '\n%s' "$E[?25h  > "; IFS= read -r typed || exit 0; printf '%s' "$E[?25l"
  [ -n "$typed" ] || exit 0
  ! is_steam "$typed" || steam=$typed
done
folder=$(templates "$steam")
plan
verb='Install now'; title='Ready to install'
if [ ! -s "$work/plan" ]; then title='Your layouts are up to date'
elif grep -qE '\|(update|other)\|' "$work/states"; then verb='Update now'; title='Your layouts can be updated'; fi
say "$Bold$title"; say ''
summary
say ''
if [ "$used_count" -gt 0 ]; then
  s=s; [ "$used_count" -ne 1 ] || s=
  say "$Dim$used_count file$s your games use will be updated too."
fi
while read -r what i name; do
  if [ -e "$folder/$name" ]; then say "${Dim}A copy of the old files is kept."; break; fi
done <"$work/plan"
say "$Dim$(short "$folder")"
if [ ! -s "$work/plan" ]; then
  choose 'Open the folder' Close; [ $at -ne 0 ] || open_folder "$folder"
  exit 0
fi
choose "$verb" Close; [ $at -eq 0 ] || exit 0
body=("${Bold}Copying the layouts..."); show; body=()
why=$(install_plan 2>&1) || fail "${why:-Steam's folder can't be written to.}"
backup=$(cat "$work/backup")
say "$Good${Bold}Done. The layouts are in Steam's templates."
say ''; say "${Dim}You find them in a game's controller layouts,"; say "${Dim}under Templates. Not there? Restart Steam."
if grep -q '^generic|' "$work/list"; then say ''; say "${Dim}For a generic one, turn this on in Steam's controller"; say "${Dim}settings: Enable Steam Input for generic controllers."; fi
if [ -n "$backup" ]; then say ''; say "${Dim}The old files are kept here:"; say "$Dim$(short "$backup")"; fi
open_folder "$folder"
choose Close
exit 0
