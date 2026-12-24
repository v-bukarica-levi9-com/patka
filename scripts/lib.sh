# Shared rules of the scripts in scripts/. Source it with `. "${0%/*}/lib.sh"`; never run it.
# POSIX sh only. Exit codes: 1 a prerequisite or version is missing, 2 usage error, 4 unsupported system.

# lib_init <script>: the first command of every script after sourcing this file.
lib_init() {
    lib_script=$1
    lib_root="${0%/*}/.."
    lib_system_check
    PATH="$PATH:${CARGO_HOME:-$HOME/.cargo}/bin"
}

# lib_system_check: only macOS ARM64 and Linux ARM64 are supported.
lib_system_check() {
    lib_uname_s=$(uname -s)
    lib_uname_m=$(uname -m)
    case "$lib_uname_s/$lib_uname_m" in
        Darwin/arm64 | Linux/aarch64 | Linux/arm64) ;;
        *)
            echo "$lib_script: unsupported system $lib_uname_s $lib_uname_m: supported are macOS ARM64 and Linux ARM64" >&2
            exit 4
            ;;
    esac
}

# lib_parse_options <usage> <allowed option>... -- "$@"
lib_parse_options() {
    lib_usage=$1
    shift
    lib_allowed=" "
    while [ "$#" -gt 0 ] && [ "$1" != "--" ]; do
        lib_allowed="$lib_allowed$1 "
        shift
    done
    [ "$#" -gt 0 ] && shift
    for lib_arg in "$@"; do
        case "$lib_arg" in
            -h | --help)
                echo "$lib_usage"
                exit 0
                ;;
        esac
    done
    for lib_arg in "$@"; do
        case "$lib_allowed" in
            *" $lib_arg "*) ;;
            *) lib_unknown_option "$lib_arg" ;;
        esac
        case "$lib_arg" in
            --devcontainer) opt_devcontainer=1 ;;
            --yes) opt_yes=1 ;;
            *) lib_unknown_option "$lib_arg" ;;
        esac
    done
}

lib_unknown_option() {
    echo "$lib_script: unknown option $1" >&2
    echo "$lib_usage" >&2
    exit 2
}

lib_nl='
'

lib_version_error() {
    echo "$lib_script: cannot read the $1 version from $2" >&2
    exit 1
}

# lib_toolchain_version: sets lib_toolchain from `channel` of rust-toolchain.toml.
lib_toolchain_version() {
    lib_toolchain=
    if [ -f "$lib_root/rust-toolchain.toml" ]; then
        lib_toolchain=$(sed -n 's/^channel[ ]*=[ ]*"\([^"]*\)"[ ]*$/\1/p' "$lib_root/rust-toolchain.toml")
    fi
    lib_check_version "$lib_toolchain" toolchain rust-toolchain.toml
}

# lib_cargo_deny_version: sets lib_cargo_deny from the Dockerfile.
lib_cargo_deny_version() {
    lib_cargo_deny=
    if [ -f "$lib_root/.devcontainer/Dockerfile" ]; then
        lib_cargo_deny=$(sed -n 's/^ARG CARGO_DENY_VERSION=\(.*\)$/\1/p' "$lib_root/.devcontainer/Dockerfile")
    fi
    lib_check_version "$lib_cargo_deny" cargo-deny .devcontainer/Dockerfile
}

# lib_check_version <value> <what> <file>: only X.Y.Z (one line) is accepted.
lib_check_version() {
    case "$1" in
    *"$lib_nl"*) lib_version_error "$2" "$3" ;;
    esac
    if printf '%s\n' "$1" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+$'; then
        return 0
    fi
    lib_version_error "$2" "$3"
}

# lib_toolchain_components: sets lib_components (space separated) from rust-toolchain.toml.
lib_toolchain_components() {
    lib_components=
    if [ -f "$lib_root/rust-toolchain.toml" ]; then
        lib_components=$(sed -n 's/^components[ ]*=[ ]*\[\(.*\)\][ ]*$/\1/p' "$lib_root/rust-toolchain.toml" | sed 's/"//g; s/,/ /g')
    fi
    lib_component_list=
    for lib_c in $lib_components; do
        if ! printf '%s\n' "$lib_c" | grep -Eq '^[a-z0-9-]+$'; then
            lib_version_error toolchain rust-toolchain.toml
        fi
        lib_component_list="$lib_component_list $lib_c"
    done
    lib_components=${lib_component_list# }
}

# lib_find_tool <name>: prints the path of the tool; fails when there is none.
lib_find_tool() {
    command -v "$1" && return 0
    lib_bin="${CARGO_HOME:-$HOME/.cargo}/bin/$1"
    if [ -x "$lib_bin" ]; then
        echo "$lib_bin"
        return 0
    fi
    return 1
}

# lib_is_tty: true when stdin is a terminal (ALG_SCRIPTS_ASSUME_TTY=1 stands in for one in tests).
lib_is_tty() {
    [ -t 0 ] || [ "${ALG_SCRIPTS_ASSUME_TTY:-}" = 1 ]
}

# ---- Prerequisite checks. Each prints one line, keeps its result in a have_* variable
# (1 found, 0 not) and adds the name of what is missing to lib_missing. ----
lib_missing=
lib_missing_count=0

# lib_add_missing <name>
lib_add_missing() {
    lib_missing="${lib_missing:+$lib_missing, }$1"
    lib_missing_count=$((lib_missing_count + 1))
}

# lib_missing_summary: prints `<n> missing: <names>`.
lib_missing_summary() {
    echo "$lib_missing_count missing: $lib_missing"
}

lib_check_git() {
    have_git=0
    if lib_find_tool git >/dev/null; then
        have_git=1
        echo "ok: git"
        return 0
    fi
    lib_add_missing git
    if [ "$lib_uname_s" = Darwin ]; then
        echo "missing: git: run xcode-select --install"
    else
        echo "missing: git: install the package git with your system's package manager (needs administrator rights)"
    fi
}

lib_check_cc() {
    have_cc=0
    if lib_find_tool cc >/dev/null; then
        have_cc=1
        echo "ok: cc"
        return 0
    fi
    lib_add_missing cc
    if [ "$lib_uname_s" = Darwin ]; then
        echo "missing: cc: run xcode-select --install"
    else
        echo "missing: cc: install build-essential (Debian, Ubuntu) or gcc with your system's package manager (needs administrator rights)"
    fi
}

lib_check_curl() {
    have_curl=0
    if lib_find_tool curl >/dev/null; then
        have_curl=1
        echo "ok: curl"
        return 0
    fi
    lib_add_missing curl
    echo "missing: curl: install the package curl with your system's package manager (needs administrator rights)"
}

lib_check_rustup() {
    have_rustup=0
    if lib_find_tool rustup >/dev/null; then
        have_rustup=1
        echo "ok: rustup"
        return 0
    fi
    lib_add_missing rustup
    echo "missing: rustup: run scripts/setup, or see https://rustup.rs"
}

# lib_check_toolchain <version> <components, space separated>: needs lib_check_rustup first.
# Only `rustup` is called: the cargo and rustc proxies may download a toolchain.
lib_check_toolchain() {
    have_toolchain=0
    if [ "$have_rustup" != 1 ]; then
        lib_add_missing "toolchain $1"
        echo "missing: toolchain $1: needs rustup"
        return 0
    fi
    if ! rustup toolchain list 2>/dev/null | grep -Eq "^$1([- ]|\$)"; then
        lib_add_missing "toolchain $1"
        echo "missing: toolchain $1: run scripts/setup"
        return 0
    fi
    lib_installed=$(rustup component list --installed --toolchain "$1" 2>/dev/null)
    lib_shown=
    lib_ok=1
    for lib_c in $2; do
        lib_shown="${lib_shown:+$lib_shown, }$lib_c"
        if ! printf '%s\n' "$lib_installed" | grep -Eq "^$lib_c(-|\$)"; then
            lib_ok=0
            lib_add_missing "toolchain $1 component $lib_c"
            echo "missing: toolchain $1 component $lib_c: run scripts/setup"
        fi
    done
    if [ "$lib_ok" = 1 ]; then
        have_toolchain=1
        echo "ok: toolchain $1 ($lib_shown)"
    fi
}

# lib_check_cargo_deny <version>: needs lib_check_rustup first.
lib_check_cargo_deny() {
    have_cargo_deny=0
    if [ "$have_rustup" != 1 ]; then
        lib_add_missing "cargo-deny $1"
        echo "missing: cargo-deny $1: needs rustup"
        return 0
    fi
    lib_found=
    if lib_find_tool cargo-deny >/dev/null; then
        lib_found=$(cargo-deny --version 2>/dev/null | sed -n 's/^cargo-deny \([0-9][0-9.]*\).*$/\1/p' | head -n 1)
    fi
    if [ -z "$lib_found" ]; then
        lib_add_missing "cargo-deny $1"
        echo "missing: cargo-deny $1: run scripts/setup"
    elif [ "$lib_found" != "$1" ]; then
        lib_add_missing "cargo-deny $1"
        echo "wrong version: cargo-deny $lib_found, needs $1: run scripts/setup"
    else
        have_cargo_deny=1
        echo "ok: cargo-deny $1"
    fi
}

# lib_check_container_engine <required: 1 or 0>: have_engine is docker, podman or empty.
lib_check_container_engine() {
    have_engine=
    for lib_e in docker podman; do
        if lib_find_tool "$lib_e" >/dev/null; then
            have_engine=$lib_e
            echo "ok: container engine $lib_e"
            return 0
        fi
    done
    if [ "$1" = 1 ]; then
        lib_add_missing "container engine"
        echo "missing: container engine: install Docker (https://docs.docker.com/get-docker/) or Podman (https://podman.io)"
    else
        echo "skipped: container engine: only needed for the Dev Container (run scripts/doctor --devcontainer)"
    fi
}
