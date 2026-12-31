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
      r:*) name=${item#r:}
        command -v Rscript >/dev/null 2>&1 && Rscript -e "quit(status = !requireNamespace('$name', quietly = TRUE))" >/dev/null 2>&1 || missing+=("$name") ;;
      cargo:*) name=${item#cargo:}
        command -v cargo >/dev/null 2>&1 && cargo "$name" --version >/dev/null 2>&1 || missing+=("cargo $name") ;;
      php:*) name=${item#php:}
        command -v php >/dev/null 2>&1 && php -r "exit(extension_loaded('$name') ? 0 : 1);" >/dev/null 2>&1 || missing+=("php $name") ;;
      ada:*) name=${item#ada:}
        command -v gprls >/dev/null 2>&1 && gprls -P "$name" >/dev/null 2>&1 || missing+=("$name") ;;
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
