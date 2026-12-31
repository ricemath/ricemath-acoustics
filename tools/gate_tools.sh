# Sourced by tools/gate.sh. check_tools takes a list of tools and names every missing one at once.
# A plain word is a program on PATH. "perl:Module" is a Perl module, "py:module" a Python module,
# "target:triple" an installed Rust target.
check_tools() {
  local missing=() item name installed
  for item in "$@"; do
    case "$item" in
      perl:*) name=${item#perl:}; name=${name%%=*}
        command -v perl >/dev/null 2>&1 && perl -M"${item#perl:}" -e1 >/dev/null 2>&1 || missing+=("$name") ;;
      py:*) name=${item#py:}
        command -v python3 >/dev/null 2>&1 && python3 -c "import $name" >/dev/null 2>&1 || missing+=("$name") ;;
      target:*) name=${item#target:}
        installed=$(rustup target list --installed 2>/dev/null) || installed=""
        case $'\n'"$installed"$'\n' in *$'\n'"$name"$'\n'*) ;; *) missing+=("$name") ;; esac ;;
      *) command -v "$item" >/dev/null 2>&1 || missing+=("$item") ;;
    esac
  done
  if [ "${#missing[@]}" -gt 0 ]; then
    for name in "${missing[@]}"; do printf 'MISSING TOOL: %s\n' "$name" >&2; done
    return 1
  fi
}
