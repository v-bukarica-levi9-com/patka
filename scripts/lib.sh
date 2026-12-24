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
