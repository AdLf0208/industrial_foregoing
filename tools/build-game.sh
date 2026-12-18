#!/usr/bin/env bash
# Build ONE launcher game carrying this port (industrialforegoing 0.2.24), for slice 25's
# in-game leg. `gh-slice.sh prepare (hosted)` passes the port directory itself, whose `.horizon/`
# makes the launcher try to fetch the full SDK runtime tarball (currently unavailable); staging
# a clean source folder the way `ports/bellsandwhistles/tools/build-game.sh` does lets the
# launcher reuse the pinned "mod tools kept from an earlier build".
#
#   tools/build-game.sh build           # stage, native-build, export
#   tools/build-game.sh env             # print the exports for tools/e2e.sh
#   tools/build-game.sh run             # build if needed, then a leased e2e leg
set -uo pipefail

TOOLS=$(cd "$(dirname "$0")" && pwd)
PORT=$(cd "$TOOLS/.." && pwd)
ROOT=$(cd "$PORT/.." && pwd)
CAMPAIGN=$(cd "$ROOT/.." && pwd)
LAUNCHER_VERSION=0.2.92
LAUNCHER=$ROOT/_shared/bin/launcher-$LAUNCHER_VERSION/horizon-launcher
SDK_PIN=0a875da91dbb0fdcb7ba8c42c11341aa229af51a
PIN=${SDK_PIN:0:7}
RES_VERSION=26.3
E2E_ROOT=${HORIZON_E2E_ROOT:-$HOME/.cache/horizon-e2e}
DATA=$E2E_ROOT/root/data
CONFIG=$E2E_ROOT/root/config
HOME_DIR=$E2E_ROOT/root/home
VERSIONS=$DATA/horizon-launcher/versions
INSTANCE=${HORIZON_E2E_INSTANCE:-industrialforegoing-e2e-local}
MOD=industrialforegoing
OUT=$E2E_ROOT/$PIN/$MOD
STAGE=$E2E_ROOT/scratch/$MOD-mods

say() { printf '%s: %s\n' "${0##*/}" "$*" >&2; }
die() { printf '%s: %s\n' "${0##*/}" "$*" >&2; exit "${2:-1}"; }

case "$E2E_ROOT" in
    /tmp/*|/tmp) die "E2E_ROOT=$E2E_ROOT is under /tmp (a 7.5 GB tmpfs)" 2 ;;
esac
mkdir -p "$DATA" "$CONFIG" "$HOME_DIR" "$E2E_ROOT/scratch" || die "cannot create the e2e root" 3

launcher() {
    env XDG_DATA_HOME="$DATA" XDG_CONFIG_HOME="$CONFIG" HOME="$HOME_DIR" "$LAUNCHER" "$@"
}

nightly_tag() {
    launcher versions --installed --json 2>/dev/null \
        | python3 -c 'import json,sys
print(next((v for v in json.load(sys.stdin).get("installed",[]) if v.endswith("-'$PIN'")), ""))'
}

prepared() { [ -f "$VERSIONS/$1/.local/horizon-client/$RES_VERSION/horizon-resources.json" ]; }

stage_mods() {
    rm -rf "$STAGE"
    mkdir -p "$STAGE/$MOD" || die "cannot create $STAGE" 3
    tar -C "$PORT" --exclude=target --exclude=Cargo.lock --exclude=.horizon \
        --exclude='*.hmod' --exclude='*.hnmod' -cf - . | tar -C "$STAGE/$MOD" -xf - \
        || die "cannot stage $MOD" 3
}

export_version() { # tag outdir
    local tag=$1 out=$2 f
    rm -rf "$out"
    mkdir -p "$out" || die "cannot create $out" 3
    for f in "$VERSIONS/$tag"/horizon-client "$VERSIONS/$tag"/horizon-ctl \
             "$VERSIONS/$tag"/lib*.so "$VERSIONS/$tag"/horizon-wasm-std.wasm \
             "$VERSIONS/$tag"/research-lock.json "$VERSIONS/$tag"/PLAY.txt; do
        [ -e "$f" ] || continue
        ln -f "$f" "$out/" 2>/dev/null || cp -a "$f" "$out/"
    done
    [ -d "$VERSIONS/$tag/horizon-native-mods" ] && cp -a "$VERSIONS/$tag/horizon-native-mods" "$out/"
    [ -f "$VERSIONS/$tag/native-mods.json" ] && cp -a "$VERSIONS/$tag/native-mods.json" "$out/"
    ldd "$out/horizon-client" 2>/dev/null | grep -q 'not found' \
        && die "the exported game misses a library: $(ldd "$out/horizon-client" | grep 'not found' | tr '\n' ' ')" 9
    return 0
}

built_version() {
    launcher instance list --json 2>/dev/null | python3 -c '
import json, sys
instances = json.load(sys.stdin)
if isinstance(instances, dict): instances = instances.get("instances", [])
for i in instances:
    if i.get("id") == "'"$INSTANCE"'":
        print(i.get("version") or ""); break
'
}

env_block() {
    local res=$VERSIONS/$(nightly_tag)/.local/horizon-client/$RES_VERSION
    printf 'export GAME=%q\n' "$OUT/horizon-client"
    printf 'export CTL=%q\n' "$OUT/horizon-ctl"
    printf 'export CONTROL_GAME=%q\n' "$E2E_ROOT/$PIN/control/horizon-client"
    printf 'export RES=%q\n' "$res"
    printf 'export HORIZON_RES=%q\n' "$res"
    printf 'export E2E_TMP=%q\n' "$E2E_ROOT/scratch"
    printf 'export SOCK=%q\n' "$E2E_ROOT/scratch/$MOD-e2e.sock"
}

cmd_build() {
    [ -x "$LAUNCHER" ] || die "no launcher at $LAUNCHER (run ports/tools/launcher-game.sh ensure)" 2
    local tag built
    tag=$(nightly_tag)
    [ -n "$tag" ] || die "the Nightly at $PIN is not installed" 5
    prepared "$tag" || die "$tag is not prepared" 7
    launcher instance list --json 2>/dev/null | grep -q "\"$INSTANCE\"" \
        || launcher instance create "$INSTANCE" --json >&2 || die "instance create $INSTANCE failed" 8
    stage_mods
    say "native-build $STAGE ($MOD 0.2.24) against $tag"
    launcher native-build "$STAGE" --instance "$INSTANCE" --trust-native-code >&2 \
        || die "horizon-launcher native-build failed for $MOD" 10
    built=$(built_version)
    [ -n "$built" ] || die "the instance plays no version after native-build" 10
    export_version "$built" "$OUT"
    [ -d "$OUT/horizon-native-mods/$MOD" ] || die "the exported build carries no $MOD native mod" 10
    say "built $built; exported to $OUT"
}

cmd_run() {
    [ -x "$OUT/horizon-client" ] || cmd_build
    eval "$(env_block)"
    export GAME CTL CONTROL_GAME RES HORIZON_RES E2E_TMP SOCK
    exec "$ROOT/tools/build-slot.sh" run --job W1-industrialforegoing --port ports/$MOD \
        --step e2e -- bash "$PORT/tools/e2e.sh"
}

case "${1:-}" in
    build) cmd_build ;;
    env)   env_block ;;
    run)   cmd_run ;;
    *)     die "usage: $0 build|env|run" 64 ;;
esac
