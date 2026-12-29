# Written by web-app/scripts/build_install.mjs. Change web-app/web/installer.sh instead.
UL_SELF= UL_ART='  ~[38;2;131;211;192m▄~[0m~[38;2;131;211;192m▄~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m▄~[0m~[38;2;131;211;192m▄~[0m~[38;2;131;211;192m▄~[0m~[38;2;131;211;192m▄~[0m~[38;2;131;211;192m▄~[0m~[38;2;131;211;192m▄~[0m~[38;2;131;211;192m▄~[0m~[38;2;131;211;192m▄~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m▄~[0m~[38;2;131;211;192m▄~[0m      ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m▄~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m▄~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m ~[38;2;240;246;244m▄~[0m~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m▄~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m
 ~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;240;246;244m▀~[0m~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m~[38;2;131;211;192m~[48;2;240;246;244m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;104;160;235m▀~[0m~[38;2;245;208;96m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;255;120;110m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m     ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m  ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m▄~[0m ~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m
~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;240;246;244m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;24;58;52m~[48;2;131;211;192m▀~[0m~[38;2;24;58;52m~[48;2;131;211;192m▀~[0m~[38;2;24;58;52m~[48;2;131;211;192m▀~[0m~[38;2;24;58;52m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;176;130;240m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m    ~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m ~[38;2;240;246;244m▀~[0m ~[38;2;240;246;244m▀~[0m ~[38;2;240;246;244m▀~[0m  ~[38;2;240;246;244m▀~[0m  ~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m ~[38;2;240;246;244m▀~[0m ~[38;2;240;246;244m▀~[0m ~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m ~[38;2;240;246;244m▀~[0m ~[38;2;240;246;244m▀~[0m ~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m▀~[0m
~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;24;58;52m~[48;2;24;58;52m▀~[0m~[38;2;24;58;52m~[48;2;24;58;52m▀~[0m~[38;2;24;58;52m~[48;2;24;58;52m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;24;58;52m~[48;2;24;58;52m▀~[0m~[38;2;24;58;52m~[48;2;24;58;52m▀~[0m~[38;2;24;58;52m~[48;2;24;58;52m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m    ~[38;2;240;246;244m▄~[0m    ~[38;2;240;246;244m▄~[0m  ~[38;2;240;246;244m▄~[0m ~[38;2;240;246;244m▄~[0m ~[38;2;240;246;244m▄~[0m~[38;2;240;246;244m▄~[0m~[38;2;240;246;244m▄~[0m ~[38;2;240;246;244m▄~[0m ~[38;2;240;246;244m▄~[0m ~[38;2;240;246;244m▄~[0m~[38;2;240;246;244m▄~[0m~[38;2;240;246;244m▄~[0m
~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m▀~[0m~[38;2;131;211;192m▀~[0m~[38;2;131;211;192m▀~[0m~[38;2;131;211;192m▀~[0m~[38;2;131;211;192m▀~[0m~[38;2;131;211;192m▀~[0m~[38;2;131;211;192m▀~[0m~[38;2;131;211;192m▀~[0m~[38;2;131;211;192m▀~[0m~[38;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m    ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m   ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m~[38;2;240;246;244m▄~[0m~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m▀~[0m~[38;2;240;246;244m▄~[0m~[38;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m  ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m
~[38;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m▀~[0m            ~[38;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m~[48;2;131;211;192m▀~[0m~[38;2;131;211;192m▀~[0m    ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m~[38;2;240;246;244m▄~[0m~[38;2;240;246;244m▄~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m  ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m  ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m~[38;2;240;246;244m▄~[0m~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m~[38;2;240;246;244m▄~[0m~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m  ~[38;2;240;246;244m~[48;2;240;246;244m▀~[0m'
# Puts the layouts in Steam's templates folder, on Linux and macOS: those packed at the end of the file UL_SELF, or, when run
# from one pasted line (install.sh), those of the latest release. installer.js packs both.
# An older version is replaced, with a copy kept, and a game that uses an old file by its name gets the new version in it.
# Kept to what the bash 3.2 of macOS knows.
E=$'\033'; Off="$E[0m"; Bold="$E[1m"; Dim="$E[38;2;135;140;150m"; Good="$E[38;2;126;211;133m"; Warn="$E[38;2;245;208;96m"
Bad="$E[38;2;255;120;110m"; Pill="$E[48;2;131;211;192m$E[38;2;10;36;31m"
UL_SELF=${UL_SELF#file://}
work=$(mktemp -d) && [ -d "$work" ] || exit 1
finish() { printf '%s' "$Off$E[?25h$E[?1049l"; rm -f "${work:?}"/zip "${work:?}"/*.b64 "${work:?}"/*.vdf "${work:?}"/list "${work:?}"/plan "${work:?}"/states "${work:?}"/one "${work:?}"/games "${work:?}"/backup; rmdir "$work"; }
trap finish EXIT
trap 'exit 1' INT TERM HUP

# ---------- screen ----------
if [ -n "$UL_SELF" ]; then art=$(sed -n 's/^#ART //p' "$UL_SELF"); else art=${UL_ART//\~/$E}; fi
body=()
say() { body+=("$1"); }
show() {
  printf '%s' "$E[H$E[2J"
  { echo; printf '%s\n' "$art" ''; [ ${#body[@]} -eq 0 ] || printf '%s\n' "${body[@]}"; } | while IFS= read -r line; do printf '  %s%s\n' "$line" "$Off"; done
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
      if [ $((i - 1)) -eq $at ]; then say "$Pill$Bold ${!i} $Off"; else say " ${!i}"; fi
    done
    say ''; say "${Dim}Up/Down: move   Enter: select   Esc: close"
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
fail() { body=("$Bad${Bold}That didn't work." "$1"); choose Close; exit 1; }
short() { if [ ${#1} -gt 68 ]; then printf '%s...%s' "${1:0:20}" "${1: -45}"; else printf '%s' "$1"; fi; }
open_folder() {
  [ -z "$UL_QUIET" ] || return 0
  if [ "$(uname)" = Darwin ]; then open "$1"; else (setsid xdg-open "$1" >/dev/null 2>&1 &) ; fi
}

# ---------- what is packed, and what is there ----------
sha() { if command -v sha256sum >/dev/null; then sha256sum <"$1"; else shasum -a 256 <"$1"; fi | cut -d' ' -f1; }
decode() { if [ "$(printf 'eA==' | base64 -d 2>/dev/null)" = x ]; then base64 -d; else base64 -D; fi; }
newer() { # whether version $1 is higher than $2
  awk -v a="$1" -v b="$2" 'BEGIN { n = split(a, x, "."); m = split(b, y, "."); for (i = 1; i <= n || i <= m; i++) if (x[i] + 0 != y[i] + 0) exit !(x[i] + 0 > y[i] + 0); exit 1 }'
}
unpack() {
  local broken="This installer is damaged. Download it again." i=0
  awk -v to="$work" '/^#FILE / { n++; print substr($0, 7) > (to "/list"); next } /^#END/ { done = 1; exit } n && /^#=/ { print substr($0, 3) > (to "/" n ".b64") } END { exit !(n && done) }' "$UL_SELF" || fail "$broken"
  while IFS='|' read -r id device gyro variant version sum; do
    i=$((i + 1))
    decode <"$work/$i.b64" | gunzip >"$work/$i.vdf" 2>/dev/null
    [ "$(sha "$work/$i.vdf")" = "$sum" ] || damaged=1
  done <"$work/list"
  [ -z "$damaged" ] || fail "$broken"
}
release() {
  local from=${UL_ZIP:-https://github.com/abdimoussa98/universal-steam-input-layout/releases/latest/download/universal-steam-input-layout.zip}
  local i=0 device id gyro variant name version
  body=("${Bold}Getting the newest layouts from GitHub..."); show; body=()
  curl -fsSL -o "$work/zip" "$from" 2>/dev/null || fail "The layouts couldn't be downloaded from GitHub. Check your connection and try again."
  for device in 'ibex|Steam Controller 2' 'neptune|Steam Deck' 'dse|DualSense Edge'; do
    id=${device%%|*}
    for gyro in always hold; do for variant in default alternative; do
      i=$((i + 1)); name="$id/${id}_universal-layout_$gyro-gyro_${variant}_latest.vdf"
      unzipped "$name" >"$work/$i.vdf" 2>/dev/null; version=$(version_of "$work/$i.vdf")
      [ "$version" != 0.0 ] || fail 'The latest release is not one that this knows. Use the downloads on the website instead.'
      echo "$device|$gyro|$variant|$version|$(sha "$work/$i.vdf")" >>"$work/list"
    done; done
  done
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
  local device new had states says
  while read -r device; do
    states=$(grep "^$device|" "$work/states"); new=$(printf '%s\n' "$states" | head -n 1 | cut -d'|' -f4)
    case $states in
      *'|update|'*) had=$(printf '%s\n' "$states" | grep '|update|' | cut -d'|' -f3 | highest); says="$Warn$had -> $new  replaces the older version" ;;
      *'|other|'*) says="$Warn$new, other settings  replaces what is there" ;;
      *'|new|'*) says="$Good$new  new" ;;
      *'|newer|'*) had=$(printf '%s\n' "$states" | cut -d'|' -f3 | highest); says="$Dim$had is newer than this $new, and stays" ;;
      *) says="$Dim$new  up to date" ;;
    esac
    say "$(printf '%-20s' "$device")$says"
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
damaged=; if [ -n "$UL_SELF" ]; then unpack; else release; fi
steam=$(find_steam)
while [ -z "$steam" ]; do
  body=("${Bold}Where is Steam?" "${Dim}It isn't in its usual place. Paste the path of your Steam folder and press Enter." 'Enter alone closes this.' '')
  show; body=(); printf '%s' "$E[?25h  > "; IFS= read -r typed || exit 0; printf '%s' "$E[?25l"
  [ -n "$typed" ] || exit 0
  ! is_steam "$typed" || steam=$typed
done
folder=$(templates "$steam")
plan
say "${Bold}Steam Input layouts, straight into Steam"; say "$Dim$(short "$folder")"; say ''
summary
if [ "$used_count" -gt 0 ]; then
  s=s; [ "$used_count" -ne 1 ] || s=
  say ''; say "$Dim$used_count file$s that games use keep their name and get the new version."
fi
if [ ! -s "$work/plan" ]; then
  choose 'Open the folder' Close; [ $at -ne 0 ] || open_folder "$folder"
  exit 0
fi
verb='Install now'; ! grep -qE '\|(update|other)\|' "$work/states" || verb='Update now'
choose "$verb" Close; [ $at -eq 0 ] || exit 0
body=("${Bold}Copying the layouts..."); show; body=()
why=$(install_plan 2>&1) || fail "${why:-Steam's folder can't be written to.}"
backup=$(cat "$work/backup")
say "$Good${Bold}Done. The layouts are in Steam's templates."
say "${Dim}Restart Steam if they don't show up in a game's controller layouts, under Templates."
if [ -n "$backup" ]; then say ''; say "${Dim}The files they replace are kept here:"; say "$Dim$(short "$backup")"; fi
open_folder "$folder"
choose Close
exit 0
