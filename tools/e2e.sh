#!/usr/bin/env bash
# In-game check for Industrial Foregoing (slices 1-4): the Water Condensator
# condenses water from the FE in its buffer, one 100 mB per water source block
# beside it (half, for free, without power), and nothing below two sources; the
# Core item set (four machine frames, three gears, plastic, 16 lenses) registers
# and reads back, a frame drops itself, and the carried recipes craft — the
# condensator from the tags, the pity frame, the three gears and the 16 lens
# recolours; a machine broken with FE and water in it drops an item that puts
# them back; and its two `titanium:augments` slots take a speed and an
# efficiency addon whose arithmetic the bar reads.
#
# Every mod command is typed with `ctl chat "/cmd"` because `ctl command` runs
# the console path and bypasses the native `perform_command` hook.
#
# The End, in the void at x=200 (away from the central island, its dragon egg
# and the ambient item entities of a generated level). The machine stands at
# x=202 on the stone floor; the recipe leg uses a crafting table on its own
# platform at x=211, z=10 so the machine's column cannot hide it.
#
# Each leg resets the buffer, the tank and the bar through the harness
# commands, then forces the bar to 1 and waits two ticks: with the bar's
# cooldown (10 ticks when powered, 50 when not, 100 when idle) only the one
# attempt can run inside that window, so the numbers are exact.
#
# The package is one flat `.hmod` (code and content together), so the game must
# be one the launcher built with it — no `--dev-mod`, no embedded copy:
#
#   eval "$(ports/tools/hosted workflow env (gh-slice.sh) industrialforegoing)"
#   build-slot.sh run --job e2e-industrialforegoing --port ports/industrialforegoing \
#       --step e2e -- bash ports/industrialforegoing/tools/e2e.sh
#
# The **control leg** is the same script on `GAME=$CONTROL_GAME`: the same
# Nightly, unmodified, with no `libindustrialforegoing.so` and no
# `horizon-native-mods/industrialforegoing/`. It fails at the first assertion
# below (the machine item does not register), which is what makes the modded
# run evidence.
#
# SELFTEST=1 flips leg B's 200 mB assertion (it must FAIL), proving the scenario
# can fail; a run that fails there never reaches the augment legs, so
# SELFTEST=augments leaves leg B alone and flips leg O's four-a-tick fall
# instead — the augment family's own counterfactual. SELFTEST=contents does the
# same for leg L: it asserts 5,001 mB come back from the broken machine's item,
# so the run must fail at that assertion — the contents family's. SELFTEST=core
# is the Core item set's: leg U asserts the red lens arrived twice.
# SELFTEST=laser flips BD's charge; SELFTEST=fluid flips BJ's 10 mB of ether;
# SELFTEST=slaughter flips CC's 200 mB of pink slime; SELFTEST=nether flips CL's
# 100 mB of lava (the Nether leg, slice 10); SELFTEST=crusher flips CO's
# `20 x experience` essence by one mB (the mob crusher, slice 11); SELFTEST=duplicator flips
# CU's one spawned cow to two (the mob duplicator, slice 12); SELFTEST=rancher flips DA's 1,000 mB
# of milk by one (the animal rancher, slice 13); SELFTEST=sewage flips DL's 50 mB of sewage by one
# (the sewage chain, slice 15); SELFTEST=plantfert flips DN's crop age by one (the plant
# fertilizer, slice 16); SELFTEST=plantgather flips DO's wheat count by one (the plant
# gatherer, slice 17); SELFTEST=plantsower flips DP's planted crop state to an age-1 wheat
# (the plant sower, slice 18); SELFTEST=fluidplacer flips DQ's written fluid to lava (the
# fluid placer, slice 19); SELFTEST=blockplacer flips DR's placed block to dirt (the
# block placer, slice 20); SELFTEST=blockbreaker flips DS's routed drop id to dirt (the
# block breaker, slice 21); SELFTEST=fluidcollector flips DT's collected fluid id to lava (the
# fluid collector, slice 22); SELFTEST=fluidsieving flips DU's declared dust to dirt (the fluid
# sieving machine, slice 23); SELFTEST=washing flips DV's declared output fluid to lava (the
# washing factory, slice 24); SELFTEST=fermentation flips DW's declared output fluid to lava (the
# fermentation station, slice 25); SELFTEST=mycelial flips DX's buffer rise from the artefacts
# 50 FE/t plain rate to 51 (the magma mycelial generator, slice 26); SELFTEST=furnace flips DY's
# buffer rise from the artefacts 80 FE/t rate to 81 (the furnace mycelial generator, slice 27;
# SELFTEST=mycelial flips DY's expectation the same way, but DX fails first under that token);
# SELFTEST=ender flips DZ's buffer rise from the artefacts 40 FE/t pearl rate to 41 (the ender
# mycelial generator, slice 28); SELFTEST=explosive flips EA's buffer rise from the artefacts
# 160 FE/t gunpowder rate to 161 (the explosive mycelial generator, slice 29);
# SELFTEST=frosty flips EB's buffer rise from the artefacts 5 FE/t snowball rate to 6 (the
# frosty mycelial generator, slice 30).
# SELFTEST=halitosis flips EC's buffer rise from the artefacts 40 FE/t dragon_breath rate to 41
# (the halitosis mycelial generator, slice 31). SELFTEST=pink flips ED's buffer rise from the
# artefacts 135 FE/t pink-path rate to 136 (the pink mycelial generator, slice 32).
# SELFTEST=netherstar flips EE's buffer rise from the artefacts 4000 FE/t nether_star rate
# to 4001 (the netherstar mycelial generator, slice 33).
# SELFTEST=death flips FF's buffer rise from the artefacts 20 FE/t rotten_flesh rate
# to 21 (the death mycelial generator, slice 34).
# SELFTEST=firework flips FG's buffer rise from the artefacts 60 FE/t plain-rocket rate
# to 61 (the rocket mycelial generator, slice 35). SELFTEST=crimed flips FH's buffer rise
# from the artefacts 20 FE/t crimson-fungus rate to 21 (the crimed mycelial generator,
# slice 36). SELFTEST=meatallurgic flips FI's buffer rise from the artefacts 200 FE/t
# meat-plus-ingot rate to 201 (the meatallurgic mycelial generator, slice 37).
# SELFTEST=culinary flips FJ's buffer rise from the artefacts 1024 FE/t cooked-beef rate
# to 1025 (the culinary mycelial generator, slice 38).
# SELFTEST=potion expects FK's deferred brewed potion to have raised the buffer by the
# artefacts 40 FE/t strong-strength rate (0.2.42 defers brewed potions: the pin has no
# potion-effects readback, blocked(potion_effects_readback)) — the leg fails naming the
# observed 0 (the potion mycelial generator, slice 39; deferral slice 45).
# SELFTEST=disenchantment flips FL's buffer rise from the artefacts 160 FE/t sharpness rate
# to 161 (the disenchantment mycelial generator, slice 40).
# SELFTEST=deathaura flips FM's inside-cow health from the artefacts 9.5 to 9
# (the death mycelial generator's onTick damage aura, slice 43).
# SELFTEST=frostyaura flips FN's inside-cow active effect from the artefacts
# minecraft:slowness reading to none (the frosty onTick slowness aura, slice 44).
# SELFTEST=witheaura flips FO's inside-cow active effect from the artefacts
# minecraft:wither reading to none (the netherstar onTick wither aura, slice 46).
# SELFTEST=levitationaura flips FP's inside-cow active effect from the artefacts
# minecraft:levitation reading to none (the rocket onTick levitation aura, slice 47).
# SELFTEST=explosion pins FQ's 50% roll to the non-exploding branch, so the cow-damage
# assertion must fail (the explosive generator's onTick explosion, slice 48).
# SELFTEST=push flips FR's neighbour-buffer rise from the pushed 160 FE to 161, so the
# neighbour assertion must fail (the mycelial generators' neighbour FE push, slice 49).
# SELFTEST=reactor flips FS's reactor buffer after one producing bar tick from 25,000,000 FE
# to 25,000,001, so that assertion must fail (the Mycelial Reactor, slice 50).
# SELFTEST=bioreactor flips FT's biofuel after one two-slot operation from 268 mB to 267,
# so that assertion must fail (the BioReactor, slice 51).
# SELFTEST=biofuel flips FU's buffer after one mB from 640 FE to 641, so that assertion must
# fail (the Biofuel Generator, slice 52).
# SELFTEST=pitiful flips FV's buffer after one coal tick from 30 FE to 31, so that assertion
# must fail (the Pitiful Generator, slice 53).
# SELFTEST=resourceful flips FW's smelted iron count from 1 to 2, so that assertion must fail
# (the Resourceful Furnace, slice 54).
# SELFTEST=sludge flips FX's drained sludge from 0 mB left to 1, so that assertion must fail
# (the Sludge Refiner, slice 55).
# SELFTEST=baby flips GB's babies left in the working area from 0 to 1, so that assertion must fail
# (the Animal Baby Separator, slice 56).
# SELFTEST=feeder flips GG's wheat left after a pair from 1 to 0, so that assertion must fail
# (the Animal Feeder, slice 58).
set -Eeuo pipefail
export LC_ALL=C
[ -z "${IF_DEBUG:-}" ] || set -x

CLONE=${CLONE:-$PWD}
PORT=${PORT:-$CLONE}
CTL=${CTL:-}
GAME=${GAME:-}
RES=${RES:-${HORIZON_RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}}
SOCK=${SOCK:-${E2E_TMP:-/tmp/opencode}/industrialforegoing-e2e.sock}
SELFTEST=${SELFTEST:-0}
# The hosted workflow accepts a selftest leg that failed at an inverted assertion only when
# the log carries the marker it greps for: `(selftest, must fail)` for SELFTEST=1 and
# `(selftest: must fail)` for a family name. State it here, before anything runs.
if [ "$SELFTEST" = 1 ]; then
    echo "(selftest, must fail) SELFTEST=1: the inverted assertion is expected to fail this run"
elif [ "$SELFTEST" != 0 ]; then
    echo "(selftest: must fail) SELFTEST=$SELFTEST: the inverted assertion is expected to fail this run"
fi
KEEP=${KEEP:-0}
WORLD=IndustrialForegoingE2E
# The add-on's own jar: its `laser_drill_ore` file and biome tag are the surface slice 7
# unblocks. It is installed in the scratch world **before the run's opening**, because its
# biome tag table is built at world load.
SOULS_JAR=$CLONE/ports/_shared/licence-cache/industrial-foregoing-souls-1.21.1-1.10.7.jar
# Where the machine stands: the End's void, far from the central island.
X0=200
SX=$((X0 + 2))
# The dissolution chamber (slice 5): its own platform east of the condensator's.
CX=220
CHAMBER_ID=industrialforegoing:dissolution_chamber
FE_CAP=10000
WATER_CAP=16000

[ -n "$CTL" ] || {
    echo "CTL is unset: eval \"\$(ports/tools/hosted workflow env (gh-slice.sh) industrialforegoing)\"" >&2
    exit 1
}
[ -n "$GAME" ] || {
    echo "GAME is unset: the SDK package is compiled into the game by the launcher." >&2
    echo "  ports/tools/gh-slice.sh prepare (hosted) industrialforegoing" >&2
    echo "  eval \"\$(ports/tools/hosted workflow env (gh-slice.sh) industrialforegoing)\"" >&2
    exit 1
}
[ -x "$CTL" ] || { echo "missing horizon-ctl: $CTL" >&2; exit 1; }
[ -x "$GAME" ] || { echo "missing horizon-client: $GAME" >&2; exit 1; }
[ -d "$RES/assets" ] || { echo "missing prepared resources: $RES" >&2; exit 1; }

# `E2E_TMP` is where a run keeps its world: `/tmp` is a 7.5 GB tmpfs, so the launcher
# exports a scratch root on the data disk and this honours it.
SCRATCH=$(mktemp -d "${E2E_TMP:-/tmp/opencode}"/industrialforegoing-home.XXXXXX)
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")" "$XDG_CONFIG_HOME"
rm -f "$SOCK"

ctl() {
    # A long wait is measured on the game's own clock: `ctl wait N` has returned after
    # 8 ticks of a 130-tick request on a loaded runner (measured 2026-12-23, run
    # 51412031011), and every operation window in this harness is a long wait. Short
    # waits stay as floors.
    if [ "${1:-}" = wait ] && [ "${2:-}" -gt 10 ] 2>/dev/null; then
        wait_ticks "$2"
    else
        "$CTL" --socket "$SOCK" --timeout 180 "$@"
    fi
}
game_time() {
    "$CTL" --socket "$SOCK" --timeout 180 command "time query gametime" 2>/dev/null \
        | jq -r '.chat[0] // empty' | sed -n 's/.*is \([0-9][0-9]*\) tick.*/\1/p'
}
wait_ticks() { # wait_ticks N: block until the game's own clock advanced N ticks
    local want=$1 t0 now i
    t0=$(game_time)
    if [ -z "$t0" ]; then "$CTL" --socket "$SOCK" --timeout 180 wait "$want" >/dev/null; return; fi
    for i in $(seq 1 2000); do
        "$CTL" --socket "$SOCK" --timeout 180 wait 5 >/dev/null 2>&1 || true
        now=$(game_time)
        [ -n "$now" ] || continue
        [ "$((now - t0))" -ge "$want" ] && return 0
    done
    fail "wait_ticks $want: the game clock did not advance that far"
}
say() { ctl chat "/$1" >/dev/null; }
# Diagnostics first, verdict last: check-slice.py reads the verdict from the
# log tail, so the 60-line dump after FAIL hid slice 25's counterfactual.
# The player/world state and the machine's own saved compound are what tell a
# frozen block entity (no tick) from a slow one; the game log alone did not.
diag() {
    ctl state 2>/dev/null | jq -c '{dimension, player: .player.position, ticks, screen}' >&2 || true
    if [ -n "${SX:-}" ]; then
        ctl command "data get block $SX 101 0" 2>/dev/null \
            | jq -r '.chat[0] // empty' 2>/dev/null | cut -c1-1200 >&2 || true
    fi
}
fail() { ctl logs --lines 120 >&2 || true; diag; echo "FAIL: $*" >&2; exit 1; }
on_error() { ctl logs --lines 120 >&2 || true; diag; echo "FAIL: line $1: '$2' exited $?" >&2; }
trap 'on_error "$LINENO" "$BASH_COMMAND"' ERR

cleanup() {
    local status=$?
    ctl quit >/dev/null 2>&1 || true
    sleep 1
    if [ "$KEEP" = 1 ]; then
        echo "kept scratch: $SCRATCH" >&2
    else
        rm -rf "$SCRATCH" 2>/dev/null || true
    fi
    # Last line of every run: `check-e2e-logs.py` reads it as the verdict.
    echo "EXIT:$status"
}
trap cleanup EXIT

# `quit` is answered before the process lets go of the socket: a relaunch too soon is
# refused as "a game is already listening" (measured on this campaign; undergarden's fix).
# Wait, bounded, until the game stops answering.
stop_game() {
    ctl quit >/dev/null 2>&1 || true
    for _ in $(seq 1 60); do
        ctl state >/dev/null 2>&1 || return 0
        sleep 1
    done
    return 0
}

launch() { # launch [WORLD]
    local world=${1:-$WORLD}
    rm -f "$SOCK"
    cd "$SCRATCH"
    # The reply is kept, not discarded: a refused launch (a listening game, a crash, a
    # timeout) is the error text the next failure report needs.
    if ! "$CTL" --socket "$SOCK" launch --game "$GAME" --world "$world" --seed 20261105 --creative \
        --offscreen --wait --resources "$RES" >"$SCRATCH/launch.log" 2>&1
    then
        echo "launch failed ($world):" >&2
        cat "$SCRATCH/launch.log" >&2
        return 1
    fi
    ctl wait-ready 120
    # A reopened world can come back with the pause menu up (`pause_on_lost_focus`); with the
    # server paused the chat commands queue and no readout arrives (measured 2026-11-22: the
    # add-on leg's first post-reopen `info` worked, the next never answered).
    ctl resume >/dev/null 2>&1 || true
    wait_chat_roundtrip || fail "the player's chat path never answered a launch"
    ctl wait 40
}

# Wait until the player's chat path answers: a vanilla chat command whose reply is a new
# `[CHAT]` line. Required after a launch and after every **dimension change** — a `tp`
# across dimensions drops chat lines until the client has finished the transfer, which is
# what made slice 10's first runs fail phase A with "no fresh info reply" under load.
wait_chat_roundtrip() {
    local i
    for i in $(seq 1 30); do
        ctl chat "/time query gametime" >/dev/null 2>&1 || true
        # The ctl's own wait, not a log grep: it subscribes to the chat line and answers
        # only when a *new* one arrives, so a dropped send costs one retry, not a parse race.
        if ctl wait-for chat "The game time is" --timeout 10 >/dev/null 2>&1; then
            return 0
        fi
    done
    return 1
}

block_name() { ctl block "$1" "$2" "$3" | jq -r '.name // .block // empty'; }

# The newest chat line matching PATTERN whose own `t=` is past PREV_T, from BOTH
# the game log and the live messages window (the log can lag or stop): sets
# CHAT_LINE (empty when none is fresher) and CHAT_T. One helper for every family's
# info reader, so none of them trusts the log alone.
chat_newest() { # chat_newest PATTERN PREV_T
    local pattern=$1 prev=${2:--999999} cand t source
    CHAT_LINE=""
    CHAT_T=-999999
    for source in logs messages; do
        if [ "$source" = logs ]; then
            cand=$(ctl logs --lines 400 | grep -E "\[CHAT\] $pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
        else
            cand=$(ctl messages 40 | jq -r '.chat[]' | grep -E "$pattern" | head -1 || true)
        fi
        [ -n "$cand" ] || continue
        t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
        [ -n "$t" ] || continue
        if [ "$t" -gt "$CHAT_T" ]; then
            CHAT_LINE=$cand
            CHAT_T=$t
        fi
    done
    [ "$CHAT_T" -gt "$prev" ] || CHAT_LINE=""
}

# The End's void at X0: a stone floor and clear air above it. The player is
# teleported first, so the chunks the fills touch are loaded. The floor is laid
# before the machine is placed: a player standing over the void falls.
arena() {
    ctl command "execute in minecraft:the_end run tp @s $X0.5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$X0" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the End arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((X0 - 10)) 100 -14 $((X0 + 6)) 100 14 minecraft:stone" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "execute in minecraft:the_end run fill $((X0 - 10)) 101 -14 $((X0 + 6)) 108 14 minecraft:air" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $X0.5 101 0.5" >/dev/null
    ctl wait 20
    wait_chat_roundtrip || fail "the chat path never answered after the End transfer"
    [ "$(block_name "$X0" 100 0)" = "minecraft:stone" ] || fail "the arena floor is not stone"
    [ "$(block_name "$X0" 101 0)" = "minecraft:air" ] || fail "the arena air above the floor is not air"
}

# `/industrialforegoing info X Y Z`: the line, then the parsed fields in
# ENERGY, WATER, SOURCES, PROGRESS, T.
info() { # info X Y Z
    local pattern='Water Condensator at .*, sources ' line="" best="" best_t=-999999 t cand source attempt
    local before_t=${INFO_T:-0}
    # A **new** readout from the newest line of **both** sources: the game's own `[CHAT]`
    # log (complete and ordered) and the live `ctl messages` window. Slice 10 measured the
    # log stopping at the launch while the window still answered, so either alone is a
    # flaky oracle; the line's own `t=` is what says it is newer than the previous read.
    for attempt in $(seq 1 120); do
        # Re-sent every attempt: a chat line is dropped while the client is finishing a
        # dimension transfer, and a readout is idempotent. The real sleep is a floor too —
        # a `wait 2` before the server ticks passes immediately.
        say "industrialforegoing info $1 $2 $3"
        ctl wait 2 >/dev/null
        sleep 0.2
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 400 | grep "\[CHAT\] $pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 40 | jq -r '.chat[]' | grep -E "$pattern" | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$before_t" ]; then
            line=$best
            break
        fi
    done
    INFO_T=$best_t
    INFO_LINE=$line
    [ -n "$INFO_LINE" ] || fail "no fresh /industrialforegoing info reply"
    eval "$(python3 "$PORT/tools/parse_info.py" "$INFO_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the info line did not parse: $INFO_LINE"
    # Reconcile the seated augments with the block entity's saved data. At
    # c666da0 the readout has answered the pre-merge value of a field a command
    # had just merged (the augments read 1.00 while the saved slots already held
    # Efficiency 0.8, run 51372419876; the tank read 16000 while the saved data
    # held the merged 1000, run 51369736921), while a value the machine itself
    # writes reads fresh. The augments only change by an external merge and then
    # stay, so the saved slots are the authoritative value here. The buffer, the
    # tank and the bar are NOT reconciled: they move every tick, and a saved read
    # runs tens of ticks after the line, so it would report a later moment.
    local saved sp ef
    saved=$(ctl command "data get block $1 $2 $3" | jq -r '.chat[0] // empty')
    if grep -q 'industrialforegoing:water_condensator' <<<"$saved"; then
        # The first of each type wins, as Augments::from_slots reads the slots.
        sp=$(sed -n 's/.*Speed: \([0-9][0-9.]*\).*/\1/p' <<<"$saved" | head -1)
        ef=$(sed -n 's/.*Efficiency: \([0-9][0-9.]*\).*/\1/p' <<<"$saved" | head -1)
        SPEED=$(python3 -c 'import sys; print(int(float(sys.argv[1])))' "${sp:-1}")
        EFFICIENCY=$(printf '%.2f' "${ef:-1.0}")
        PROGRESS_MAX=$(python3 -c 'import math,sys; print(max(1, math.floor(100*float(sys.argv[1]))))' "$EFFICIENCY")
    fi
    echo "  $INFO_LINE" >&2
}

# Put N water source blocks on the machine's sides (east, west, south, north,
# up, down — in that order) and clear the rest. The down one is the floor cell,
# restored to stone when it is not a source.
#
# The shell around the machine is cleared first: water from an earlier leg flows
# back into a face within a tick, and a face holding water it did not place makes
# the source count (and therefore the water condensed) wrong. The machine's own
# cell and the floor under it are never touched.
#
# The first fill is the wide one: water spread from a previous leg reaches up to
# seven blocks, sits outside the shell and flows back in (re-forming sources) the
# moment the shell is cleared. `replace minecraft:water` sweeps every water block
# in a 13x5x13 box without touching the machine, the floor or anything else.
sources_n() { # sources_n N
    local want=$1 i=0 off
    ctl command "execute in minecraft:the_end run fill $((SX - 6)) 100 -6 $((SX + 6)) 104 6 minecraft:air replace minecraft:water" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((SX - 1)) 101 -3 $((SX - 1)) 103 3 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((SX + 1)) 101 -3 $((SX + 1)) 103 3 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((SX - 1)) 101 -1 $((SX + 1)) 103 -1 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((SX - 1)) 101 1 $((SX + 1)) 103 1 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((SX - 1)) 102 -1 $((SX + 1)) 103 1 minecraft:air" >/dev/null
    for off in "203 101 0" "201 101 0" "202 101 1" "202 101 -1" "202 102 0" "202 100 0"; do
        i=$((i + 1))
        if [ "$i" -le "$want" ]; then
            ctl command "execute in minecraft:the_end run setblock $off minecraft:water" >/dev/null
        elif [ "$off" = "202 100 0" ]; then
            ctl command "execute in minecraft:the_end run setblock $off minecraft:stone" >/dev/null
        fi
    done
    ctl wait 8 >/dev/null
    if [ -n "${SRC_DEBUG:-}" ]; then
        echo "  faces: east=$(block_name $((SX + 1)) 101 0) west=$(block_name $((SX - 1)) 101 0)" \
             "north=$(block_name "$SX" 101 1) south=$(block_name "$SX" 101 -1)" \
             "up=$(block_name "$SX" 102 0) down=$(block_name "$SX" 100 0)" >&2
    fi
}

# One attempt with the given state: park the bar at 100 first (so no attempt can
# fire while the tank and buffer are being reset), set the sources, the buffer
# and the tank, then force the bar to 1 and wait just long enough for exactly
# one attempt (the shortest cooldown is 10 ticks). Leaves ENERGY, WATER,
# SOURCES, PROGRESS and T set.
#
# Retried while the readout still shows another source count: on a loaded
# hosted runner the chat commands and `ctl wait`s can outrun the server, so the
# parked bar may still be holding the *previous* attempt's count when the
# readout runs (measured: phase C read 2 after phase B, twice on 2026-12-21).
# The retry re-primes the same state; the caller's own expect() still asserts
# the exact value, so nothing is weakened.
attempt() { # attempt SOURCES ENERGY WATER
    local want=$1 try
    for try in 1 2 3 4 5 6; do
        say "industrialforegoing progress $SX 101 0 100"
        sources_n "$want"
        say "industrialforegoing energy $SX 101 0 $2"
        say "industrialforegoing water $SX 101 0 $3"
        ctl wait 2 >/dev/null
        say "industrialforegoing progress $SX 101 0 1"
        ctl wait 2 >/dev/null
        info "$SX" 101 0
        [ "$SOURCES" = "$want" ] && return 0
        echo "  (attempt retry $try: sources $SOURCES, expected $want)" >&2
    done
}

expect() { # expect NAME ACTUAL WANT
    [ "$2" = "$3" ] || fail "$1 is $2, expected $3"
}

# Put the player in survival and **wait until the state says so**: a `gamemode` command
# runs a tick later, and a break that lands before it is a creative break (no drops). A
# loaded box needed the wait on 2026-11-22: phase L read `drops: {}` because the break
# raced the mode switch.
ensure_survival() {
    local mode attempt
    for attempt in $(seq 1 20); do
        ctl command "gamemode survival @s" >/dev/null
        ctl wait 2 >/dev/null
        mode=$(ctl state | jq -r '.gamemode // .game_mode // empty')
        case "$mode" in
            survival|0) return 0 ;;
        esac
    done
    fail "the player is still in mode '$mode', not survival, before the break"
}

# Put one machine item in the player's first hotbar slot and select it: `give`
# may fill a main-inventory slot that `select ITEM` cannot reach.
hold_machine() {
    ctl command "item replace entity @s hotbar.0 with industrialforegoing:water_condensator 1" >/dev/null
    ctl wait 4 >/dev/null
    ctl select 1 >/dev/null
    ctl wait 2 >/dev/null
}

# Place the machine at X Y Z from the held item and check the block appeared.
place_machine() { # place_machine X Y Z
    local x=$1 y=$2 z=$3
    ctl command "execute in minecraft:the_end run tp @s $((x - 2)).5 $y $z.5" >/dev/null
    ctl wait 6 >/dev/null
    hold_machine
    place_held "$x" "$y" "$z"
}

# Place the machine that is already in the hotbar (no `/give`): the drop a break leaves
# behind is the only source of that item, so this is what proves the item carries the
# machine's contents.
place_held() { # place_held X Y Z
    local x=$1 y=$2 z=$3
    ctl command "execute in minecraft:the_end run tp @s $((x - 2)).5 $y $z.5" >/dev/null
    ctl wait 6 >/dev/null
    ctl look-at-block "$x" $((y - 1)) "$z" up >/dev/null 2>&1 \
        || fail "cannot aim at the floor under $x,$y,$z"
    # The rotation reaches the server a tick after the aim: placing at once would
    # use the previous yaw (and the machine would face the wrong way).
    ctl wait 6 >/dev/null
    ctl place "$x" "$y" "$z" --item industrialforegoing:water_condensator >/dev/null \
        || fail "the held machine did not place at $x,$y,$z"
    ctl wait 6 >/dev/null
    [ "$(block_name "$x" "$y" "$z")" = "industrialforegoing:water_condensator" ] \
        || fail "the held machine did not place at $x,$y,$z (got '$(block_name "$x" "$y" "$z")')"
}


# ---------------------------------------------------------------------------
# The dissolution chamber (slice 5)
# ---------------------------------------------------------------------------

# Its own platform east of the condensator's arena: stone at y=100, air above,
# and the barrel under the floor for the hopper leg.
chamber_arena() {
    ctl command "execute in minecraft:the_end run tp @s $((CX + 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$CX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the chamber arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((CX - 6)) 100 -6 $((CX + 6)) 100 6 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((CX - 6)) 101 -6 $((CX + 6)) 108 6 minecraft:air" >/dev/null
    ctl wait 8
    ctl command "execute in minecraft:the_end run tp @s $((CX - 2)).5 101 0.5" >/dev/null
    ctl wait 12
    [ "$(block_name "$CX" 100 0)" = "minecraft:stone" ] || fail "the chamber arena floor is not stone"
}

# Place the chamber **already in the hotbar** (the drop a break leaves), no `/give`: the
# only source of that item is the broken machine, which is what proves it carries the contents.
place_held_chamber() {
    ctl command "execute in minecraft:the_end run tp @s $((CX - 2)).5 101 0.5" >/dev/null
    ctl wait 6
    ctl look-at-block "$CX" 100 0 up >/dev/null 2>&1 || fail "cannot aim at the chamber's floor"
    ctl wait 6
    ctl place "$CX" 101 0 --item "$CHAMBER_ID" >/dev/null || fail "the carried chamber did not place"
    ctl wait 6
    [ "$(block_name "$CX" 101 0)" = "$CHAMBER_ID" ] \
        || fail "the carried chamber did not place at $CX (got '$(block_name "$CX" 101 0)')"
}

place_chamber() {
    ctl command "item replace entity @s hotbar.0 with $CHAMBER_ID 1" >/dev/null
    ctl wait 6
    ctl select 1 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((CX - 2)).5 101 0.5" >/dev/null
    ctl wait 6
    ctl look-at-block "$CX" 100 0 up >/dev/null 2>&1 || fail "cannot aim at the chamber's floor"
    ctl wait 8
    ctl place "$CX" 101 0 --item "$CHAMBER_ID" >/dev/null || fail "the chamber did not place"
    ctl wait 6
    [ "$(block_name "$CX" 101 0)" = "$CHAMBER_ID" ] \
        || fail "the chamber did not place at $CX (got '$(block_name "$CX" 101 0)')"
}

# `/industrialforegoing info` of the chamber, parsed into the F_* variables.
# Freshness by the reply's own `t=`, read from both the game log and the live
# messages window (the log can lag or stop, as info() records): the newest line
# newer than the previous read wins. The variables are initialised first, so a
# chamber that never answers reports its own failure instead of an unbound one.
cbar() {
    # One info command at a time (see linfo): re-sending on every poll lets slow
    # replies pile up, and a later read then accepts an answer generated before
    # the intervening commands.
    local pattern='Dissolution Chamber at ' line="" best="" best_t=-999999 t cand source attempt poll
    local before_t=${CBAR_T:--999999}
    for attempt in $(seq 1 20); do
        say "industrialforegoing info $CX 101 0"
        for poll in $(seq 1 12); do
            ctl wait 2 >/dev/null
            sleep 0.2
            best=""
            best_t=-999999
            for source in logs messages; do
                if [ "$source" = logs ]; then
                    cand=$(ctl logs --lines 400 | grep "\[CHAT\] $pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
                else
                    cand=$(ctl messages 40 | jq -r '.chat[]' | grep -E "$pattern" | head -1 || true)
                fi
                [ -n "$cand" ] || continue
                t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
                [ -n "$t" ] || continue
                if [ "$t" -gt "$best_t" ]; then
                    best=$cand
                    best_t=$t
                fi
            done
            if [ -n "$best" ] && [ "$best_t" -gt "$before_t" ]; then
                line=$best
                CBAR_T=$best_t
                CBAR_LINE=$line
                eval "$(python3 "$PORT/tools/parse_chamber.py" "$CBAR_LINE")"
                [ "${ok:-0}" = 1 ] || fail "the chamber info line did not parse: $CBAR_LINE"
                echo "  $CBAR_LINE" >&2
                return 0
            fi
        done
    done
    fail "no fresh /industrialforegoing info reply for the chamber"
}

# The chamber's matched recipe, retried: the tick that computes it runs after the
# inputs land, and a loaded runner can be a few ticks late. Every try prints the
# line (cbar does), so a grid that never matches shows its items over time.
cbar_match() { # cbar_match RECIPE
    local try
    for try in $(seq 1 20); do
        cbar
        [ "$F_RECIPE" = "$1" ] && return 0
        echo "  (match retry $try: recipe $F_RECIPE, items $F_ITEMS, expected $1)" >&2
        wait_ticks 20 >/dev/null
    done
    fail "the chamber's recipe is $F_RECIPE, expected $1 (items $F_ITEMS)"
}

# One `/industrialforegoing` command of the chamber at its position, its arguments in
# one string (`progress 0`, `fluid latex 2000`).
csay() {
    local sub=${1%% *} rest=""
    [ "$sub" != "$1" ] && rest=${1#* }
    say "industrialforegoing $sub $CX 101 0${rest:+ $rest}"
}

# Put one item into chamber input `slot` (0-7) through the container capability, as
# vanilla's `/item replace block` does: server-side, so the machine's own tick sees it.
feed() { # feed SLOT ITEM
    ctl command "item replace block $CX 101 0 container.$1 with $2 1" >/dev/null \
        || fail "could not put $2 into the chamber's input slot $1"
    ctl wait 2
    # The container capability is the authority on what the machine holds: a
    # write that the ticking block entity drops must fail here, with the slot
    # named, not later as a recipe that matched nothing.
    local got
    got=$(chamber_slot "$1")
    [ "$got" = "$2 x1" ] \
        || fail "the chamber's slot $1 reads '$got' after feeding $2"
}

# Clear every input slot the harness filled.
empty_inputs() {
    for slot in 0 1 2 3 4 5 6 7; do
        ctl command "item replace block $CX 101 0 container.$slot with minecraft:air" >/dev/null
    done
    ctl wait 4
}

# The three output slots, as `<item> x<count>` joined by commas (empty ones left out).
chamber_outputs() {
    ctl container "$CX" 101 0 | jq -r \
        '.slots[8:11] | map(select(. != null)) | map("\(.item) x\(.count)") | join(", ")'
}

# The items in chamber slot `n`, as `<item> x<count>` or `empty`.
chamber_slot() { # chamber_slot N
    ctl container "$CX" 101 0 | jq -r --argjson n "$1" \
        '.slots[$n] | if . == null then "empty" else "\(.item) x\(.count)" end'
}

# The recipe of the jar for the white lens: four glass panes and a white dye, in
# latex. Slots 0-3 the panes, slot 4 the dye.
feed_lens() {
    for slot in 0 1 2 3; do feed "$slot" minecraft:glass_pane; done
    feed 4 minecraft:white_dye
}

# The simple frame's eight items (its recipe's order, one per slot).
feed_simple_frame() {
    feed 0 industrialforegoing:plastic
    feed 1 industrialforegoing:machine_frame_pity
    feed 2 industrialforegoing:plastic
    feed 3 minecraft:nether_brick
    feed 4 minecraft:nether_brick
    feed 5 minecraft:iron_ingot
    feed 6 industrialforegoing:gold_gear
    feed 7 minecraft:iron_ingot
}

# The advanced frame's eight items: the plastics, the **crafted** simple frame, the
# netherite scraps, the gold ingots and the **crafted** diamond gear.
feed_advanced_frame() {
    feed 0 industrialforegoing:plastic
    feed 1 industrialforegoing:machine_frame_simple
    feed 2 industrialforegoing:plastic
    feed 3 minecraft:netherite_scrap
    feed 4 minecraft:netherite_scrap
    feed 5 minecraft:gold_ingot
    feed 6 industrialforegoing:diamond_gear
    feed 7 minecraft:gold_ingot
}

echo "== launch (The End arena, the one package carries content and code) =="
# One open creates the scratch world; the add-on's own data pack is then installed and the
# world reopened, because the level's biome tag table is built at load. This happens once,
# before the scenario, so no leg has to run across a mid-scenario relaunch (a reopened
# world on this box stopped answering chat commands, measured 2026-11-22).
launch
stop_game
WORLD_DIR=$(dirname "$(find "$SCRATCH" -name level.dat -print -quit)")
[ -n "$WORLD_DIR" ] || fail "the scratch world has no level.dat"
PACK=$WORLD_DIR/datapacks/if-souls-surface
mkdir -p "$PACK/data/industrialforegoingsouls/recipe/laser_drill_ore" \
         "$PACK/data/industrialforegoingsouls/tags/worldgen/biome"
cat > "$PACK/pack.mcmeta" <<'META'
{
  "pack": {
    "pack_format": 15,
    "description": "industrialforegoingsouls' own laser_drill_ore surface, as its package ships it",
    "supported_formats": {"min_inclusive": 1, "max_inclusive": 9999}
  }
}
META
if [ -f "$SOULS_JAR" ]; then
    unzip -p "$SOULS_JAR" data/industrialforegoingsouls/recipe/laser_drill_ore/echo_shard.json \
        > "$PACK/data/industrialforegoingsouls/recipe/laser_drill_ore/echo_shard.json"
else
    # Hosted runs have no licence cache (slice 42 synthesized this fixture in
    # its workflow; slicing it in here keeps the harness self-contained). The
    # bytes are the add-on jar's own echo_shard.json, verified against it.
    echo "  souls jar absent (hosted): synthesizing the add-on's echo_shard recipe fixture"
    cat > "$PACK/data/industrialforegoingsouls/recipe/laser_drill_ore/echo_shard.json" <<'JSON'
{
  "type": "industrialforegoing:laser_drill_ore",
  "catalyst": {
    "item": "industrialforegoing:blue_laser_lens"
  },
  "output": {
    "count": 1,
    "item": "minecraft:echo_shard"
  },
  "rarity": [
    {
      "biome_filter": {
        "blacklist": [],
        "whitelist": [
          "industrialforegoingsouls:deep_dark"
        ]
      },
      "depth_max": 20,
      "depth_min": -64,
      "dimension_filter": {
        "blacklist": [],
        "whitelist": []
      },
      "weight": 1
    }
  ]
}
JSON
fi
printf '{"values":["minecraft:deep_dark"]}\n' \
    > "$PACK/data/industrialforegoingsouls/tags/worldgen/biome/deep_dark.json"
launch
# The second open's player is a fresh identity: grant the op the harness setters need.
ctl command "op @a" >/dev/null 2>&1 || true
# Peaceful: the survival legs (phase S's break, U's recolours, L and AE) must not race an
# enderman, and nothing here asserts a mob. A death mid-craft hides the assertion under it.
ctl command "difficulty peaceful" >/dev/null
arena
# The game refuses a carried recipe or advancement file it cannot read, and says
# so in its own log; neither may happen for this package's data.
LOAD_ERRORS=$(ctl logs --lines 400 | grep -c -E "\[load-items/ERROR\]|\[horizon-recipes/ERROR\]|\[horizon-advancements/ERROR\]" || true)
expect "the recipe/advancement load errors in the game's log" "${LOAD_ERRORS:-0}" 0
ctl command "item replace entity @s hotbar.0 with industrialforegoing:water_condensator 1" >/dev/null
ctl wait 4 >/dev/null
ctl inventory | jq -e '[.hotbar[], .main[] | select(.item == "industrialforegoing:water_condensator")] | length >= 1' >/dev/null \
    || fail "the machine item did not register: $(ctl inventory | jq -c '{hotbar,main}')"

echo "== A: a machine placed from its item is empty, with no sources =="
place_machine "$SX" 101 0
info "$SX" 101 0
expect "the buffer" "$ENERGY" 0
expect "the tank" "$WATER" 0
expect "the sources" "$SOURCES" 0
expect "the bar's maximum" "$PROGRESS_MAX" 100
# The player placed it from the west, looking east: Titanium's FOUR_WAY turns
# the machine's face toward its placer.
expect "the facing" "$FACING" "west"
echo "  block $(block_name "$SX" 101 0), $ENERGY/$FE_CAP FE, water $WATER/$WATER_CAP mB, facing $FACING"

echo "== B: two sources and 5,000 FE: 200 mB for 1,000 FE, cooldown 10 =="
attempt 2 5000 0
expect "the sources" "$SOURCES" 2
expect "the water" "$WATER" 200
expect "the buffer" "$ENERGY" 4000
if [ "$SELFTEST" = 1 ]; then
    echo "(selftest: asserting 201 mB)"
    expect "the water" "$WATER" 201
fi
# The chat round trip costs a few ticks, so the bar is a little below 10; the
# point is that it is the 10-tick powered cooldown, not 50 or 100.
[ "$PROGRESS" -le 10 ] && [ "$PROGRESS" -ge 1 ] \
    || fail "the powered cooldown is $PROGRESS, expected 1..10 of 100"
echo "  two sources: +$WATER mB, $ENERGY FE left, bar $PROGRESS/$PROGRESS_MAX"

echo "== C: one source condenses nothing (the rule is two or more) =="
attempt 1 5000 0
expect "the sources" "$SOURCES" 1
expect "the water" "$WATER" 0
expect "the buffer" "$ENERGY" 5000
echo "  one source: +0 mB, the buffer untouched"

echo "== D: no sources condense nothing =="
attempt 0 5000 0
expect "the sources" "$SOURCES" 0
expect "the water" "$WATER" 0
expect "the buffer" "$ENERGY" 5000

echo "== E: without 1,000 FE two sources give half, for free, cooldown 50 =="
attempt 2 999 0
expect "the sources" "$SOURCES" 2
expect "the water" "$WATER" 100
expect "the buffer" "$ENERGY" 999
[ "$PROGRESS" -le 50 ] && [ "$PROGRESS" -ge 1 ] \
    || fail "the unpowered cooldown is $PROGRESS, expected 1..50 of 100"
echo "  999 FE: +$WATER mB for free, bar $PROGRESS/$PROGRESS_MAX"

echo "== F: three sources condense 300 mB =="
attempt 3 5000 0
expect "the sources" "$SOURCES" 3
expect "the water" "$WATER" 300
expect "the buffer" "$ENERGY" 4000

echo "== G: six sources condense 600 mB =="
attempt 6 5000 0
expect "the sources" "$SOURCES" 6
expect "the water" "$WATER" 600
expect "the buffer" "$ENERGY" 4000
echo "  six sources: +$WATER mB, $ENERGY FE left"

echo "== H: a nearly full tank stops at 16,000 mB and the FE is still spent =="
attempt 2 5000 15900
expect "the water" "$WATER" 16000
expect "the buffer" "$ENERGY" 4000
echo "  tank $WATER/$WATER_CAP mB, the operation still cost 1,000 FE"

echo "== I: the tank is a real fluid handler: /drain takes water out =="
# Park the machine and prove the state the drain starts from. The tank is read
# through the game's own `data get block` (the canonical saved data the fluid
# capability itself reads), not only through the info readout: at c666da0 the
# readout has answered the pre-merge tank while the saved data already held the
# merged one (measured 2026-12-23, runs 51352040953/51355784028/51364697722:
# saved 1000 at +1 and +3 ticks, info 16000). Every step is asserted and the
# readout is printed beside it so a divergence stays visible in the log.
say "industrialforegoing progress $SX 101 0 100"
for try in 1 2 3 4 5 6; do
    sources_n 0
    info "$SX" 101 0
    [ "$SOURCES" = 0 ] && break
    echo "  (source clear retry $try: sources $SOURCES, expected 0)" >&2
done
expect "the sources before the drain" "$SOURCES" 0
tank_saved() {
    ctl command "data get block $SX 101 0 fluids" | jq -r '.chat[0] // empty' \
        | sed -n 's/.*Amount: \([0-9][0-9]*\).*/\1/p' | head -1
}
say "industrialforegoing water $SX 101 0 1000"
ctl wait 2 >/dev/null
expect "the tank before the drain (saved data)" "$(tank_saved)" 1000
say "industrialforegoing drain $SX 101 0 400"
ctl wait 4 >/dev/null
DRAIN_LINE=$(ctl messages 12 | jq -r '.chat[]' | grep -m1 'drained' || true)
echo "  $DRAIN_LINE" >&2
case "$DRAIN_LINE" in
    *"drained 400 mB of minecraft:water"*) ;;
    *) fail "the tank refused a real drain: $DRAIN_LINE" ;;
esac
expect "the water after the drain (saved data)" "$(tank_saved)" 600
# Diagnostic only (no assertion): when does the readout / the saved data move?
for step in 1 2 3 4 5; do
    ctl wait 2 >/dev/null
    echo "  (after the drain +$((step * 2)): saved '$(tank_saved)')" >&2
done
info "$SX" 101 0
echo "  (info after the drain: $WATER mB)" >&2

echo "== J: left alone, the machine keeps condensing on its own bar =="
attempt 2 5000 0
expect "the water after one attempt" "$WATER" 200
ctl wait 40 >/dev/null
info "$SX" 101 0
# The tank and the bar are asserted from the block entity's saved data (the store
# the fluid capability reads): at c666da0 the info readout has answered a stale
# tank/progress while the saved data moved (measured 2026-12-23, run 51369736921:
# saved 600 at +2..+10 ticks after a drain whose info still read 16000).
SAVED_W=$(tank_saved)
SAVED_P=$(ctl command "data get block $SX 101 0 progress" | jq -r '.chat[0] // empty' \
    | sed -n 's/.*block data: \(-\?[0-9][0-9]*\).*/\1/p')
echo "  (unattended: info water $WATER progress $PROGRESS; saved water ${SAVED_W:-?} progress ${SAVED_P:-?})" >&2
[ "${SAVED_W:-0}" -ge 400 ] || fail "only ${SAVED_W:-?} mB saved after 40 unattended ticks, expected at least 400 (info read $WATER)"
[ "$ENERGY" -le 4000 ] || fail "$ENERGY FE left after 40 unattended ticks, expected at most 4000"
echo "  unattended: $SAVED_W mB and $ENERGY FE left after 40 more ticks"

echo "== K: the carried recipes craft (the condensator from the tags, the frame, the gears) =="
# Its own platform, away from the machine and its water: a table beside the running
# machine would sit in the crosshair of its own block column.
ctl command "execute in minecraft:the_end run fill 208 100 6 214 100 12 minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_end run fill 208 101 6 214 104 12 minecraft:air" >/dev/null
ctl command "execute in minecraft:the_end run setblock 211 101 10 minecraft:crafting_table" >/dev/null
ctl command "execute in minecraft:the_end run tp @s 210.5 101 10.5" >/dev/null
ctl wait 12 >/dev/null
[ "$(block_name 211 101 10)" = "minecraft:crafting_table" ] \
    || fail "the crafting table did not place: '$(block_name 211 101 10)'"
python3 "$PORT/tools/craft_recipe.py" "$SOCK" "$CTL" 211 101 10 \
    || fail "the carried shaped recipes did not craft"

echo "== R: every ModuleCore id of this slice registers and reads back =="
ctl command "gamemode creative @s" >/dev/null
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
# The 24 ids the slice declares: the four frames, the three gears, plastic and
# the 16 coloured lenses. Each is given and read back out of the inventory, so a
# declaration the game refused shows up here rather than as an absent item.
NEW_IDS="
industrialforegoing:machine_frame_pity
industrialforegoing:machine_frame_simple
industrialforegoing:machine_frame_advanced
industrialforegoing:machine_frame_supreme
industrialforegoing:iron_gear
industrialforegoing:gold_gear
industrialforegoing:diamond_gear
industrialforegoing:plastic
industrialforegoing:dryrubber
industrialforegoing:fluid_extractor
industrialforegoing:latex_processing_unit
industrialforegoing:white_laser_lens
industrialforegoing:orange_laser_lens
industrialforegoing:magenta_laser_lens
industrialforegoing:light_blue_laser_lens
industrialforegoing:yellow_laser_lens
industrialforegoing:lime_laser_lens
industrialforegoing:pink_laser_lens
industrialforegoing:gray_laser_lens
industrialforegoing:light_gray_laser_lens
industrialforegoing:cyan_laser_lens
industrialforegoing:purple_laser_lens
industrialforegoing:blue_laser_lens
industrialforegoing:brown_laser_lens
industrialforegoing:green_laser_lens
industrialforegoing:red_laser_lens
industrialforegoing:black_laser_lens
"
for id in $NEW_IDS; do
    ctl give "$id" 1 >/dev/null || fail "the game refused $id"
done
ctl wait 8 >/dev/null
COUNTS=$(ctl inventory | jq -c '.counts')
for id in $NEW_IDS; do
    [ "$(echo "$COUNTS" | jq -r --arg id "$id" '.[$id] // 0')" = 1 ] \
        || fail "$id did not read back out of the inventory: $(echo "$COUNTS" | jq -c --arg id "$id" '{($id): .[$id]}')"
done
echo "  the 24 Core ids read back: $(echo "$NEW_IDS" | wc -w) items"

# The four frames are blocks too: placed, read back by id, then cleared.
ctl command "execute in minecraft:the_end run fill 192 101 -4 196 101 0 minecraft:air" >/dev/null
i=0
for frame in machine_frame_pity machine_frame_simple machine_frame_advanced machine_frame_supreme; do
    ctl command "execute in minecraft:the_end run setblock $((192 + i)) 101 -2 industrialforegoing:$frame" >/dev/null
    i=$((i + 1))
done
ctl wait 6 >/dev/null
i=0
for frame in machine_frame_pity machine_frame_simple machine_frame_advanced machine_frame_supreme; do
    [ "$(block_name $((192 + i)) 101 -2)" = "industrialforegoing:$frame" ] \
        || fail "the placed $frame reads '$(block_name $((192 + i)) 101 -2)'"
    i=$((i + 1))
done
echo "  the four frames place and read back by id"

# An id this package does not register is refused, and the reply says so: a
# `ctl command` exits 0 on a refusal, so the text is what is asserted.
REFUSED=$(ctl give industrialforegoing:not_a_real_item 1 2>&1 || true)
case "$REFUSED" in
    *"unknown item industrialforegoing:not_a_real_item"*) ;;
    *) fail "an unregistered item id was not refused with the game's own message: $REFUSED" ;;
esac
REFUSED=$(ctl setblock 192 101 -6 industrialforegoing:not_a_real_block 2>&1 || true)
case "$REFUSED" in
    *'"ok":true'*) fail "an unregistered block id was accepted: $REFUSED" ;;
esac
[ "$(block_name 192 101 -6)" = "minecraft:air" ] \
    || fail "an unregistered block id changed the world: $(block_name 192 101 -6)"
echo "  an unregistered item and block id are refused"

echo "== S: a machine frame breaks and drops itself =="
# The frame is `Properties.ofFullCopy(IRON_BLOCK)` with `droppingSelf`: in
# survival, with a pickaxe, it must leave its own item — a loot table that does
# not resolve drops nothing (the createaddition lesson).
ensure_survival
ctl command "clear @s" >/dev/null
ctl command "item replace entity @s hotbar.0 with minecraft:iron_pickaxe 1" >/dev/null
ctl wait 6 >/dev/null
ctl select 1 >/dev/null
ctl command "execute in minecraft:the_end run tp @s 191.5 101 -2.5" >/dev/null
ctl wait 8 >/dev/null
FRAME_BREAK=$(ctl break 192 101 -2) || fail "breaking the machine frame failed"
echo "  break: $(echo "$FRAME_BREAK" | jq -c '{block, drops, picked_up, items_left_on_ground}')"
[ "$(echo "$FRAME_BREAK" | jq -r '.drops["industrialforegoing:machine_frame_pity"] // 0')" -ge 1 ] \
    || fail "a broken machine frame dropped nothing: $(echo "$FRAME_BREAK" | jq -c '.drops')"

echo "== U: the 16 lens recolours craft from the lens tag and c:dyes, counts before and after =="
# Survival: the inventory key opens the creative screen in creative mode, which
# has no 2x2 crafting grid.
ensure_survival
ctl wait 4 >/dev/null
python3 "$PORT/tools/recolor.py" "$SOCK" "$CTL" \
    $([ "$SELFTEST" = core ] && echo 2) \
    || fail "the lens recolours did not craft"

echo "== L: a broken machine's item carries its FE and water, and placing it restores them =="
# No sources, so the restored machine cannot run while it is being read.
sources_n 0
say "industrialforegoing progress $SX 101 0 100"
say "industrialforegoing energy $SX 101 0 7000"
say "industrialforegoing water $SX 101 0 5000"
ctl wait 4 >/dev/null
info "$SX" 101 0
expect "the buffer before the break" "$ENERGY" 7000
expect "the tank before the break" "$WATER" 5000
# The drop must be the only copy of the machine: clear the inventory, then break it
# in survival — a creative break destroys a block without dropping it, and the
# iron-block template needs a pickaxe for its drops.
ensure_survival
ctl command "clear @s" >/dev/null
ctl command "item replace entity @s hotbar.0 with minecraft:iron_pickaxe 1" >/dev/null
ctl wait 6 >/dev/null
ctl select 1 >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((SX - 2)).5 101 0.5" >/dev/null
ctl wait 8 >/dev/null
# `ctl break` aims at a visible face itself; the floor under the machine is hidden by it.
BROKEN=$(ctl break "$SX" 101 0) || fail "breaking the machine failed"
echo "  break: $(echo "$BROKEN" | jq -c '{block, drops, picked_up, items_left_on_ground}')"
[ "$(echo "$BROKEN" | jq -r '.block')" = "minecraft:air" ] || fail "the machine did not break"
[ "$(echo "$BROKEN" | jq -r '.drops["industrialforegoing:water_condensator"] // 0')" -ge 1 ] \
    || fail "the broken machine dropped no item: $(echo "$BROKEN" | jq -c '.drops')"
# The item lies where the machine stood: stand on the drop so it is picked up
# (vanilla's pickup radius is about one block).
ctl command "execute in minecraft:the_end run tp @s $SX.5 101 0.5" >/dev/null
ctl wait 20 >/dev/null
HELD=$(ctl inventory | jq -r '.counts["industrialforegoing:water_condensator"] // 0')
[ "$HELD" -ge 1 ] || fail "the dropped machine was not picked up (counts $HELD)"
ctl select industrialforegoing:water_condensator >/dev/null 2>&1 || ctl select 1 >/dev/null
ctl wait 3 >/dev/null
place_held "$SX" 101 0
info "$SX" 101 0
expect "the buffer the item carried" "$ENERGY" 7000
expect "the tank the item carried" "$WATER" 5000
if [ "$SELFTEST" = contents ]; then
    echo "(selftest: asserting 5,001 mB came back)"
    expect "the restored tank" "$WATER" 5001
fi
echo "  the broken machine came back with $ENERGY/$FE_CAP FE and $WATER/$WATER_CAP mB"

echo "== M-Q: the augment slots (titanium:augments) =="

# Stand two blocks west of the machine and aim at its face: a right-click is a
# `use_item_on` there, which is where the addon's seating hook runs.
aim_machine() {
    ctl command "execute in minecraft:the_end run tp @s $((SX - 2)).5 101 0.5" >/dev/null
    ctl wait 6 >/dev/null
    ctl look-at-block "$SX" 101 0 >/dev/null 2>&1 || fail "cannot aim at the machine at $SX"
    # The aim reaches the server a tick after the look: clicking at once would
    # use the previous yaw and miss the block.
    ctl wait 6 >/dev/null
}

# Give one addon, select it, aim at the machine and right-click it. COMPONENTS
# is the item argument's own `[titanium:augments={…}]` or empty for the item's
# declared default.
seat_addon() { # seat_addon ITEM COMPONENTS
    ctl command "give @s $1$2 1" >/dev/null
    ctl wait 8 >/dev/null
    ctl select "$1" >/dev/null 2>&1 || fail "the addon $1 is not in the hotbar"
    aim_machine
    ctl use-item >/dev/null || fail "the right-click with $1 on the machine failed"
    ctl wait 8 >/dev/null
}

# The machine's readout, read back within a couple of ticks: `/industrialforegoing
# info` answers at once, so a short wait is enough and the two reads of a rate
# window stay well inside one 100-tick bar. Sets everything `info` sets.
bar() { # bar X Y Z  -- the saved bar and the server's game time, one light command each
    PROGRESS=$(ctl command "data get block $1 $2 $3 progress" | jq -r '.chat[0] // empty' \
        | sed -n 's/.*block data: \(-\?[0-9][0-9]*\).*/\1/p')
    T=$(ctl command "time query gametime" | jq -r '.chat[0] // empty' \
        | sed -n 's/.*is \([0-9][0-9]*\) tick.*/\1/p')
    [ -n "$PROGRESS" ] && [ -n "$T" ] || fail "the bar read failed (progress '$PROGRESS', ticks '$T')"
}

# The bar's fall over a window, from two fast reads (the saved bar, the server's
# own tick count) rather than two info round trips: the info path took 60-plus
# ticks on a loaded runner (run 51391863444), which crosses a reset at speed 4.
# The window is made at least three ticks long, and the two reads inside a pair
# are at most a tick or two apart, so the rate assertion carries a two-tick
# tolerance - the exact 100 -> 60 case below still pins a ten-tick window.
# Sets BAR_P1, BAR_T1, BAR_FELL and BAR_TICKS.
rate() { # rate LABEL
    say "industrialforegoing progress $SX 101 0 100"
    ctl wait 2 >/dev/null
    bar "$SX" 101 0
    BAR_P1=$PROGRESS
    BAR_T1=$T
    ctl wait 3 >/dev/null
    bar "$SX" 101 0
    BAR_FELL=$((BAR_P1 - PROGRESS))
    BAR_TICKS=$((T - BAR_T1))
    echo "  $1: progress $BAR_P1 -> $PROGRESS over $BAR_TICKS ticks" >&2
    [ "$BAR_TICKS" -ge 3 ] || fail "$1: the two reads are only $BAR_TICKS ticks apart"
}

held() { ctl inventory | jq -r --arg item "$1" '.counts[$item] // 0'; }


# No sources anywhere while the bar's rate is measured: an idle attempt resets a
# finished bar to 100, and a window shorter than the bar cannot reach zero.
sources_n 0
say "industrialforegoing energy $SX 101 0 0"

echo "== M: with no augment the bar falls exactly one a tick =="
info "$SX" 101 0
expect "the speed with an empty slot" "$SPEED" 1
expect "the efficiency with an empty slot" "$EFFICIENCY" "1.00"
expect "the bar's maximum" "$PROGRESS_MAX" 100
rate "empty slot"
[ "$BAR_FELL" -ge $((BAR_TICKS - 2)) ] && [ "$BAR_FELL" -le $((BAR_TICKS + 2)) ] \
    || fail "an empty slot fell $BAR_FELL over $BAR_TICKS ticks, expected one a tick (±2 for the read skew)"

echo "== N: an efficiency addon shortens the bar to 80 and the cooldown to 8 =="
# The parent's own tier 2 (`1 - tier * 0.1` = 0.8), seated into its declared slot.
seat_addon industrialforegoing:efficiency_addon_tier_2 ""
info "$SX" 101 0
expect "the efficiency the seated augment reads" "$EFFICIENCY" "0.80"
expect "the bar's scaled maximum" "$PROGRESS_MAX" 80
expect "the addon the seat took from the hand" "$(held industrialforegoing:efficiency_addon_tier_2)" 0
attempt 2 5000 200
expect "the water of one scaled attempt" "$WATER" 400
expect "the buffer one scaled attempt cost" "$ENERGY" 4000
[ "$PROGRESS" -le 8 ] && [ "$PROGRESS" -ge 1 ] \
    || fail "the scaled cooldown is $PROGRESS, expected 1..8 of 80"
echo "  efficiency 0.80: +$WATER mB for $((5000 - ENERGY)) FE, bar $PROGRESS/$PROGRESS_MAX"

echo "== O: a seated speed addon makes the bar fall four a tick (100 -> 60 in 10) =="
# Speed 4.0 is the ecosystem's tier 3 (mifa's speed_addon_3, the parent's own
# `1 + tier` at tier 3); the parent itself registers tiers 1 and 2 (2.0, 3.0).
sources_n 0
say "industrialforegoing energy $SX 101 0 0"
seat_addon industrialforegoing:speed_addon_tier_2 "[titanium:augments={Speed:4.0f}]"
info "$SX" 101 0
expect "the speed the seated augment reads" "$SPEED" 4
expect "the efficiency the other slot keeps" "$EFFICIENCY" "0.80"
expect "the addon the seat took from the hand" "$(held industrialforegoing:speed_addon_tier_2)" 0
# The brief's assertion, measured: four a tick is a full bar in 25 ticks and
# 100 -> 60 in ten. The readout's own game time makes the window exact.
rate "speed 4"
# Four a tick: at least 3 ticks of window, so the range cannot overlap the
# one-a-tick range (4 * 3 - 8 = 4 is already over the one-a-tick 3 + 2 = 5 at the
# shortest window; longer windows separate further).
if [ "$SELFTEST" = 1 ] || [ "$SELFTEST" = augments ]; then
    echo "(selftest: asserting one a tick)"
    [ "$BAR_FELL" -ge $((BAR_TICKS - 2)) ] && [ "$BAR_FELL" -le $((BAR_TICKS + 2)) ] \
        || fail "speed 4 fell $BAR_FELL over $BAR_TICKS ticks (selftest: one a tick asserted)"
else
    [ "$BAR_FELL" -ge $((4 * BAR_TICKS - 8)) ] && [ "$BAR_FELL" -le $((4 * BAR_TICKS + 8)) ] \
        || fail "speed 4 fell $BAR_FELL over $BAR_TICKS ticks, expected four a tick (±1 a tick for the read skew)"
fi
if [ "$BAR_P1" = 100 ] && [ "$BAR_TICKS" = 10 ]; then
    [ "$PROGRESS" = 60 ] \
        || fail "ten ticks of a full bar at speed 4 gave $PROGRESS, expected 60"
fi

echo "== P: a second speed addon is refused and stays in the hand =="
ctl command "give @s industrialforegoing:speed_addon_tier_1 1" >/dev/null
ctl wait 8 >/dev/null
ctl select industrialforegoing:speed_addon_tier_1 >/dev/null 2>&1 \
    || fail "the second addon is not in the hotbar"
aim_machine
ctl use-item >/dev/null || true
ctl wait 8 >/dev/null
info "$SX" 101 0
expect "the speed after the refused second addon" "$SPEED" 4
expect "the refused addon is still held" "$(held industrialforegoing:speed_addon_tier_1)" 1

echo "== Q: the augments travel on the machine's item =="
ensure_survival
ctl command "clear @s" >/dev/null
ctl command "item replace entity @s hotbar.0 with minecraft:iron_pickaxe 1" >/dev/null
ctl wait 6 >/dev/null
ctl select 1 >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((SX - 2)).5 101 0.5" >/dev/null
ctl wait 8 >/dev/null
BROKEN=$(ctl break "$SX" 101 0) || fail "breaking the machine with its augments failed"
[ "$(echo "$BROKEN" | jq -r '.drops["industrialforegoing:water_condensator"] // 0')" -ge 1 ] \
    || fail "the augmented machine dropped no item: $(echo "$BROKEN" | jq -c '.drops')"
ctl command "execute in minecraft:the_end run tp @s $SX.5 101 0.5" >/dev/null
ctl wait 20 >/dev/null
ctl select industrialforegoing:water_condensator >/dev/null 2>&1 || ctl select 1 >/dev/null
ctl wait 3 >/dev/null
place_held "$SX" 101 0
info "$SX" 101 0
expect "the speed the item carried" "$SPEED" 4
expect "the efficiency the item carried" "$EFFICIENCY" "0.80"
expect "the scaled bar the item carried" "$PROGRESS_MAX" 80
echo "  the broken machine came back with speed $SPEED and efficiency $EFFICIENCY"




# ---------------------------------------------------------------------------
# The latex chain (slice 6): the fluid extractor and the latex processing unit
# ---------------------------------------------------------------------------

LX=240            # the fluid extractor's column (its log is at LX+1)
LXU=244           # the latex processing unit's column (hopper and furnace below)
EXTRACTOR_ID=industrialforegoing:fluid_extractor
UNIT_ID=industrialforegoing:latex_processing_unit

# Its own platform east of the chamber's: stone at y=100, air above, and a cleared
# shaft under LXU for the hopper and the furnace.
latex_arena() {
    ctl command "execute in minecraft:the_end run tp @s $((LX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$LX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the latex arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((LX - 8)) 100 -8 $((LX + 12)) 100 8 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((LX - 8)) 101 -8 $((LX + 12)) 108 8 minecraft:air" >/dev/null
    ctl wait 8
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((LX - 2)).5 101 0.5" >/dev/null
    ctl wait 16
    [ "$(block_name "$LX" 100 0)" = "minecraft:stone" ] || fail "the latex arena floor is not stone"
}

# Place any machine of this package from a `/give`n item, aimed at the floor under it so
# the placer's yaw is what the machine's `subfacing` reads.
place_any() { # place_any X Y Z ITEM
    local x=$1 y=$2 z=$3 item=$4
    ctl command "item replace entity @s hotbar.0 with $item 1" >/dev/null
    ctl wait 6
    ctl select 1 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((x - 2)).5 $y $z.5" >/dev/null
    ctl wait 6
    ctl look-at-block "$x" $((y - 1)) "$z" up >/dev/null 2>&1 || fail "cannot aim at the floor under $x,$y,$z"
    ctl wait 8
    ctl place "$x" "$y" "$z" --item "$item" >/dev/null || fail "the $item did not place at $x,$y,$z"
    ctl wait 6
    [ "$(block_name "$x" "$y" "$z")" = "$item" ] \
        || fail "the $item did not place at $x,$y,$z (got '$(block_name "$x" "$y" "$z")')"
}

# Put `item` in the selected hotbar slot: a break can drop it into the main inventory (or leave it
# on the ground for a few ticks), and `ctl place --item` can only pick a hotbar stack.
hold_item() { # hold_item ITEM
    local item=$1 slot drop dx dy dz
    for attempt in $(seq 1 4); do
        ctl select "$item" >/dev/null 2>&1 && return 0
        slot=$(ctl inventory | jq -r --arg i "$item" '[.main[] | select(.item == $i) | .slot] | first // empty')
        if [ -n "$slot" ]; then
            ctl command "item replace entity @s hotbar.0 from entity @s container.$slot" >/dev/null
            ctl wait 4 >/dev/null
            ctl select 1 >/dev/null
            if [ "$(ctl inventory | jq -r '.held.item // empty')" = "$item" ]; then
                return 0
            fi
        fi
        drop=$(ctl entities 16 item | jq -r --arg i "$item" '[.entities[] | select(.item.item == $i) | .position] | first // empty | @csv')
        if [ -n "$drop" ]; then
            IFS=, read -r dx dy dz <<<"$drop"
            ctl command "execute in minecraft:the_end run tp @s $dx $dy $dz" >/dev/null
        fi
        ctl wait 16 >/dev/null
    done
    return 1
}

# Place a machine **already in the hotbar** at X Y Z (no `/give`): the drop a break leaves is the
# only source of that item, which is what proves it carries the machine's contents.
place_held_any() { # place_held_any X Y Z ITEM
    local x=$1 y=$2 z=$3 item=$4
    hold_item "$item" || fail "the carried $item is not in the inventory"
    ctl command "execute in minecraft:the_end run tp @s $((x - 2)).5 $y $z.5" >/dev/null
    ctl wait 6
    ctl look-at-block "$x" $((y - 1)) "$z" up >/dev/null 2>&1 || fail "cannot aim at the floor under $x,$y,$z"
    ctl wait 6
    ctl place "$x" "$y" "$z" --item "$item" >/dev/null || fail "the carried $item did not place"
    ctl wait 6
    [ "$(block_name "$x" "$y" "$z")" = "$item" ] \
        || fail "the carried $item did not place at $x,$y,$z (got '$(block_name "$x" "$y" "$z")')"
}

# `/industrialforegoing info` of either latex-chain machine, parsed into the L_* variables.
#
# The answer is read from the **game's own log**, whose `[CHAT]` lines are complete and in order;
# the `ctl messages` window can return an earlier readout of the same machine when the reply lands
# a tick or two late (measured: the fresh line at t=3354, the stale one at t=3343 twice). The
# read waits for a line whose game time differs from the previous read's, bounded at 30 ticks.
linfo() { # linfo X Y Z
    # One info command at a time: awaiting its reply before re-sending keeps a slow
    # reply from piling up extra commands, whose answers (generated before an
    # intervening `lsay energy/progress`) would otherwise later pass the t= freshness
    # test and report stale state (run 51688119602 phase AG read 0 FE / 2 mB after
    # `energy 5000` because of queued replies from the previous read's retries).
    local previous=${L_T:--999999} attempt poll
    for attempt in $(seq 1 20); do
        say "industrialforegoing info $1 $2 $3"
        for poll in $(seq 1 12); do
            ctl wait 2 >/dev/null
            sleep 0.2
            chat_newest '(Fluid Extractor|Latex Processing Unit) at' "$previous"
            if [ -n "$CHAT_LINE" ]; then
                L_T=$CHAT_T
                eval "$(python3 "$PORT/tools/parse_latex.py" "$CHAT_LINE")"
                [ "${ok:-0}" = 1 ] || fail "the latex machine's info line did not parse: $CHAT_LINE"
                echo "  $CHAT_LINE" >&2
                return 0
            fi
        done
    done
    fail "no /industrialforegoing info reply for the latex chain"
}

# One `/industrialforegoing` command of a latex-chain machine at its position; every argument
# after the subcommand is passed on (`lsay X Y Z fluid latex 1000`). Taking only `$5` here
# truncated `fluid … latex 1000` to `fluid … latex`, which the dispatcher answered with
# "Unknown or incomplete command" — a harness bug, not the mod's.
lsay() { # lsay X Y Z SUB [ARGS...]
    local x=$1 y=$2 z=$3 sub=$4
    shift 4
    say "industrialforegoing $sub $x $y $z${*:+ $*}"
}

# The newest chat line matching PATTERN, or empty. `ctl messages` returns the chat
# newest first (so its newest match is `head -1`); the game log (`ctl logs`) is
# chronological (so its newest match is `tail -1`).
newest_match() { # newest_match PATTERN
    local line
    line=$(ctl messages 40 | jq -r '.chat[]' | grep -E "$1" | head -1 || true)
    if [ -z "$line" ]; then
        line=$(ctl logs --lines 400 | grep -E '\[CHAT\] ' | sed 's/^.*\[CHAT\] //' \
            | grep -E "$1" | tail -1 || true)
    fi
    printf '%s' "$line"
}
# Wait until the newest matching line differs from PREV (a baseline taken before the
# command was sent), so an older reply still in the chat window is never mistaken for
# the answer to the command just issued.
reply_new() { # reply_new PATTERN PREV
    local line="" attempt
    for attempt in $(seq 1 20); do
        ctl wait 2 >/dev/null
        sleep 0.2
        line=$(newest_match "$1")
        if [ -n "$line" ] && [ "$line" != "$2" ]; then printf '%s' "$line"; return 0; fi
    done
    printf '%s' "$line"
}

echo "== X: the dissolution chamber places, reads back and shows its own recipe table =="
chamber_arena
place_chamber
cbar
expect "the chamber's facing" "$F_FACING" west
expect "a fresh chamber's buffer" "$F_ENERGY" 0
expect "a fresh chamber's input tank" "$F_FIN" 0
expect "a fresh chamber's output tank" "$F_FO" 0
expect "a fresh chamber's bar" "$F_PROGRESS" 0
expect "the recipe a fresh chamber matches" "$F_RECIPE" none
# The machine's own recipe type, read from this package's data: the 26 files it
# carries (the jar's other 23 name an output this slice does not ship).
expect "the chamber recipes decoded" "$F_RECIPES" 26
expect "the chamber recipe files the game kept" "$F_RECIPES_TOTAL" 26
echo "  block $(block_name "$CX" 101 0), facing $F_FACING, recipes $F_RECIPES/$F_RECIPES_TOTAL"

echo "== Y: a mod fluid lives in the declared tank (the measured gap's route) =="
# `native_fluid_insert` takes only water and lava, so the port declares the fluid
# key and writes the entity's own `fluids` compound; the declared tank
# capability must then report the mod fluid back.
csay "fluid latex 2000"
ctl wait 8
cbar
expect "the tank's fluid" "$F_FLUID" "industrialforegoing:latex"
expect "the tank's amount" "$F_FIN" 2000
expect "the fluid the capability reports" "$F_CAPFLUID" "industrialforegoing:latex"
expect "the capability's amount" "$F_CAPMB" 2000
echo "  input $F_FIN mB of $F_FLUID, capability $F_CAPFLUID $F_CAPMB mB"

echo "== Z: the white lens recipe, a full 100-tick operation =="
# The jar's `white_laser_lens`: four glass panes + a white dye, 250 mB of latex, 100
# ticks. From a full buffer: 100 ticks x 90 FE = 9,000 FE, and the game's own clock
# says how long it took. The effects (the product, the tanks, the buffer) are asserted
# through the container capability and the game's own data command: at c666da0 the
# mod readout can answer a pre-merge value (dev N), so its recipe field is printed by
# cbar but not asserted as the proof.
chamber_saved_int() { # chamber_saved_int energy|progress
    ctl command "data get block $CX 101 0 $1" | jq -r '.chat[0] // empty' \
        | sed -n 's/.*block data: \(-\?[0-9][0-9]*\).*/\1/p'
}
chamber_saved_mb() {
    ctl command "data get block $CX 101 0 fluids[0].Amount" | jq -r '.chat[0] // empty' \
        | sed -n 's/.*block data: \(-\?[0-9][0-9]*\).*/\1/p'
}
chamber_saved_fluid() {
    ctl command "data get block $CX 101 0 fluids[0].Fluid" | jq -r '.chat[0] // empty' \
        | sed -n 's/.*block data: "\([^"]*\)".*/\1/p'
}
chamber_saved_out() { # the output tank as <fluid>|<mb>
    local line f m
    line=$(ctl command "data get block $CX 101 0 fluids[1]" | jq -r '.chat[0] // empty')
    f=$(sed -n 's/.*Fluid: "\([^"]*\)".*/\1/p' <<<"$line")
    m=$(sed -n 's/.*Amount: \([0-9][0-9]*\).*/\1/p' <<<"$line")
    printf '%s|%s' "${f:-?}" "${m:-?}"
}
chamber_inputs() {
    ctl container "$CX" 101 0 | jq -r '[.slots[0:8][] | select(. != null)] | length'
}
# The FE a working chamber spends a tick, over a short saved-data window: the read
# is one command per side, so the window stays far inside the 111 ticks a full
# buffer buys, and the two-tick read skew is the tolerance.
chamber_rate() { # chamber_rate LABEL [FE-A-TICK]
    local e1 t1 e2 t2 spent want rate=${2:-90}
    e1=$(chamber_saved_int energy); t1=$(game_time)
    ctl wait 5 >/dev/null
    e2=$(chamber_saved_int energy); t2=$(game_time)
    AC_TICKS=$((t2 - t1))
    [ "$AC_TICKS" -gt 0 ] || fail "$1: the two reads carry the same game time"
    spent=$((e1 - e2)); want=$((rate * AC_TICKS))
    echo "  $1: $e1 -> $e2 FE over $AC_TICKS ticks" >&2
    [ "$spent" -ge $((want - 2 * rate)) ] && [ "$spent" -le $((want + 2 * rate)) ] \
        || fail "$1: $spent FE over $AC_TICKS ticks, expected $rate a tick"
}
LENS_COUNT=1
if [ "$SELFTEST" = chamber ]; then
    echo "(selftest: asserting two lenses came out of the operation)"
    LENS_COUNT=2
fi
empty_inputs
csay "fluid latex 2000"
csay "energy 10000"
csay "progress 0"
feed_lens
# The operation runs its 100-tick bar; poll the authoritative container for the
# product instead of trusting one fixed window (a long `ctl wait` can end early,
# run 51412031011). The 9,000 FE the buffer loses is the 100 ticks at 90 FE a tick.
for try in $(seq 1 60); do
    [ "$(chamber_slot 8)" != empty ] && break
    ctl wait 5 >/dev/null
done
cbar
expect "the product" "$(chamber_slot 8)" "industrialforegoing:white_laser_lens x$LENS_COUNT"
expect "the tank after the run (250 mB)" "$(chamber_saved_mb)" 1750
expect "the buffer after the run (100 x 90 FE)" "$(chamber_saved_int energy)" 1000
expect "the input slots after the run" "$(chamber_inputs)" 0
echo "  9,000 FE and 250 mB latex for $(chamber_slot 8)"

echo "== AA: with the tank empty the same grid does nothing (the fluid gate) =="
csay "fluid latex 0"
csay "energy 10000"
csay "progress 0"
feed_lens
ctl wait 40
cbar
expect "the bar with an empty tank" "$(chamber_saved_int progress)" 0
expect "the buffer with an empty tank" "$(chamber_saved_int energy)" 10000
expect "the product with an empty tank" "$(chamber_slot 8)" "industrialforegoing:white_laser_lens x$LENS_COUNT"
# Filling the tank starts the same grid: the gate was the fluid, not the items. The
# bar then runs the recipe's 100 ticks (a 111-tick buffer), so 9,000 FE are spent.
csay "fluid latex 250"
ctl wait 130
cbar
expect "the buffer after the fluid arrives (100 x 90 FE)" "$(chamber_saved_int energy)" 1000
echo "  no fluid: nothing ran; 250 mB later: $(chamber_slot 8)"

echo "== AB: a hopper under the chamber empties the output =="
ctl command "execute in minecraft:the_end run setblock $CX 100 0 minecraft:hopper[facing=down]" >/dev/null
ctl command "execute in minecraft:the_end run setblock $CX 99 0 minecraft:barrel" >/dev/null
ctl wait 40
BARREL=$(ctl container "$CX" 99 0 | jq -r '[.slots[]? | select(. != null) | .item] | join(",")')
case "$BARREL" in
    *industrialforegoing:white_laser_lens*) ;;
    *) fail "the hopper did not empty the chamber's output into the barrel: '$BARREL'" ;;
esac
expect "the chamber's output after the hopper" "$(chamber_slot 8)" empty
echo "  barrel: $BARREL"
# Put the floor back under the chamber for the frame legs.
ctl command "execute in minecraft:the_end run setblock $CX 100 0 minecraft:stone" >/dev/null
ctl wait 6

echo "== AC: the simple machine frame, the whole 300-tick recipe, at exactly 90 FE a tick =="
# A 300-tick run costs 27,000 FE, three buffers. The rate is measured the way the
# condensator measures its bar (two reads, the game's own clock), then the run is fed
# in windows short enough that the buffer never starves (a 10,000 FE buffer buys 111
# ticks), and the bar must climb from window to window without resetting.
empty_inputs
csay "fluid latex 1000"
csay "progress 0"
feed_simple_frame
cbar_match "industrialforegoing:dissolution_chamber/simple_machine_frame"
expect "the frame bar's length" "$F_LENGTH" 300
csay "energy 10000"
ctl wait 4
chamber_rate "the simple frame"
cbar
AC_LAST=$F_PROGRESS
for window in 1 2 3 4 5 6; do
    csay "energy 10000"
    ctl wait 60
    cbar
    if [ "$F_PROGRESS" -gt 0 ]; then
        [ "$F_PROGRESS" -gt "$AC_LAST" ] \
            || fail "the bar went from $AC_LAST to $F_PROGRESS in window $window: it reset"
        AC_LAST=$F_PROGRESS
    fi
    echo "  window $window: progress $F_PROGRESS/300, $F_ENERGY FE left"
    case "$(chamber_outputs)" in
        *"industrialforegoing:machine_frame_simple x1"*) break ;;
    esac
done
case "$(chamber_outputs)" in
    *"industrialforegoing:machine_frame_simple x1"*) ;;
    *) fail "the simple frame is not in the output: '$(chamber_outputs)'" ;;
esac
# The loop breaks on the **live** container query, which can see the product of an operation
# that completed after the last readout (2026-11-22: window 3 read 289/300 and 1,000 mB, then
# the product was already in the output). One fresh read after the product is the numbers the
# finished operation left.
cbar
expect "the tank after the frame (1,000 - 250 mB)" "$(chamber_saved_mb)" 750
expect "the input slots after the frame" "$(chamber_inputs)" 0
echo "  the 300-tick frame: $(chamber_outputs), 250 mB latex"

echo "== AD: the advanced frame from #c:plastics, #c:gears/diamond and the simple frame =="
# The three ingredient families `mifa`'s own recipes name: `#c:plastics` (the
# carried tag), `#c:gears/diamond` (the gear phase K crafted) and
# `industrialforegoing:machine_frame/advanced`, made here from the frame AC made.
# The rate is measured as in AC (two reads, the game's own clock), then the run is
# finished from a bar one tick short; the output slots are read as a set, because
# AC's simple frame is still in slot 8.
empty_inputs
csay "fluid pink_slime 1000"
feed_advanced_frame
cbar_match "industrialforegoing:dissolution_chamber/advanced_machine_frame"
expect "the advanced bar's length" "$F_LENGTH" 300
csay "energy 10000"
ctl wait 4
chamber_rate "the advanced frame"
csay "progress 299"
ctl wait 6
cbar
case "$(chamber_outputs)" in
    *"industrialforegoing:machine_frame_advanced x1"*) ;;
    *) fail "the advanced frame is not in the output: '$(chamber_outputs)'" ;;
esac
expect "the tank after the advanced frame (1,000 - 500 mB)" "$(chamber_saved_mb)" 500
expect "the input slots after the advanced frame" "$(chamber_inputs)" 0
echo "  #c:plastics + #c:gears/diamond + machine_frame/simple -> $(chamber_outputs), 500 mB pink slime"

echo "== AE: a broken chamber's item carries its buffer and fluid back =="
empty_inputs
ctl command "execute in minecraft:the_end run fill $((CX - 2)) 100 -2 $((CX + 2)) 100 2 minecraft:stone" >/dev/null
ctl wait 6
csay "fluid latex 1500"
csay "energy 4000"
ctl wait 6
cbar
expect "the tank before the break" "$(chamber_saved_mb)" 1500
expect "the buffer before the break" "$(chamber_saved_int energy)" 4000
ensure_survival
ctl command "clear @s" >/dev/null
ctl command "item replace entity @s hotbar.0 with minecraft:iron_pickaxe 1" >/dev/null
ctl wait 6
ctl select 1 >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((CX - 2)).5 101 0.5" >/dev/null
ctl wait 8
CHAMBER_BROKEN=$(ctl break "$CX" 101 0) || fail "breaking the chamber failed"
echo "  break: $(echo "$CHAMBER_BROKEN" | jq -c '{block, drops, picked_up}')"
[ "$(echo "$CHAMBER_BROKEN" | jq -r '.drops["industrialforegoing:dissolution_chamber"] // 0')" -ge 1 ] \
    || fail "the broken chamber dropped no item: $(echo "$CHAMBER_BROKEN" | jq -c '.drops')"
ctl command "execute in minecraft:the_end run tp @s $CX.5 101 0.5" >/dev/null
ctl wait 20
ctl select "$CHAMBER_ID" >/dev/null 2>&1 || ctl select 1 >/dev/null
ctl command "gamemode creative @s" >/dev/null
ctl wait 4
place_held_chamber
cbar
expect "the tank the item carried" "$(chamber_saved_mb)" 1500
expect "the buffer the item carried" "$(chamber_saved_int energy)" 4000
echo "  the chamber came back with $F_ENERGY FE and $F_FIN mB of latex"


echo "== AF: the extractor works on the log behind it, for free without power =="
latex_arena
# The log goes down first: `RangeManager.RangeType.BEHIND` is the block opposite the
# machine's `subfacing`, and the machine faces its placer (west), so the log is east.
ctl command "execute in minecraft:the_end run setblock $((LX + 1)) 101 0 minecraft:oak_log" >/dev/null
ctl wait 4
place_any "$LX" 101 0 "$EXTRACTOR_ID"
linfo "$LX" 101 0
expect "the machine the line describes" "$L_KIND" EXTRACTOR
expect "the facing" "$L_FACING" west
expect "the log it sees" "$L_LOG" minecraft:oak_log
expect "the recipe it answers" "$L_RECIPE" "industrialforegoing:fluid_extractor/oak"
expect "the recipe files its own type carries" "$L_RECIPES" 9
expect "the recipe files the game kept" "$L_RECIPES_TOTAL" 9
expect "a fresh tank" "$L_LATEX" 0
lsay "$LX" 101 0 energy 0
lsay "$LX" 101 0 progress 1
ctl wait 4
linfo "$LX" 101 0
LATEX_FREE=$L_LATEX
if [ "$SELFTEST" = latex ]; then
    echo "(selftest: asserting three mB from an unpowered operation)"
    LATEX_FREE=$((LATEX_FREE + 1))
fi
expect "the latex one unpowered operation gives" "$LATEX_FREE" 2
expect "the buffer it left untouched" "$L_ENERGY" 0
echo "  an oak log: $L_LATEX mB for 0 FE, bar $L_PROGRESS/100"

echo "== AG: with 500 FE an operation gives three times the recipe =="
lsay "$LX" 101 0 energy 5000
lsay "$LX" 101 0 progress 1
ctl wait 4
linfo "$LX" 101 0
expect "the latex after a powered operation (2 + 6 mB)" "$L_LATEX" 8
expect "the buffer after a powered operation (5,000 - 500 FE)" "$L_ENERGY" 4500
[ "$L_PROGRESS" -ge 1 ] && [ "$L_PROGRESS" -le 40 ] \
    || fail "the powered cooldown is $L_PROGRESS, expected 1..40 of 100"
echo "  powered: +6 mB for 500 FE, bar $L_PROGRESS/100"

echo "== AH: a stone block behind it gives nothing (the counterfactual) =="
ctl command "execute in minecraft:the_end run setblock $((LX + 1)) 101 0 minecraft:stone" >/dev/null
ctl wait 4
linfo "$LX" 101 0
expect "the block it sees" "$L_LOG" minecraft:stone
expect "the recipe a stone answers" "$L_RECIPE" none
lsay "$LX" 101 0 energy 5000
lsay "$LX" 101 0 progress 1
ctl wait 6
linfo "$LX" 101 0
expect "the latex stone leaves" "$L_LATEX" 8
expect "the buffer stone leaves" "$L_ENERGY" 5000
# An idle attempt rests the bar at 100 and takes nothing; the read below lands a few
# ticks later, so the bar is somewhere between 80 and 100 rather than exactly 100.
[ "$L_PROGRESS" -ge 80 ] && [ "$L_PROGRESS" -le 100 ] \
    || fail "the bar a machine with no log rests at is $L_PROGRESS, expected 80..100 of 100"
echo "  stone behind it: $L_LATEX mB, $L_ENERGY FE, bar $L_PROGRESS/100"

echo "== AI: the eighth hit consumes the log and bursts 400 mB =="
ctl command "execute in minecraft:the_end run setblock $((LX + 1)) 101 0 minecraft:oak_log" >/dev/null
ctl wait 4
# Park the bar at 100 and the tank at a known amount first: the machine keeps working while
# the harness talks to it, and a finished bar between two commands would spend the roll (and
# a hit) before the assertion. Only the forced `progress 1` may run an operation.
lsay "$LX" 101 0 progress 100
lsay "$LX" 101 0 energy 5000
ctl wait 4
linfo "$LX" 101 0
BURST_BEFORE=$L_LATEX
HITS_BEFORE=$(newest_match "has taken")
lsay "$LX" 101 0 extraction 7
HITS_REPLY=$(reply_new "has taken" "$HITS_BEFORE")
case "$HITS_REPLY" in
    *"has taken 7/8 hits"*) ;;
    *) fail "the hit counter did not take 7: $HITS_REPLY" ;;
esac
lsay "$LX" 101 0 roll 0
lsay "$LX" 101 0 progress 1
ctl wait 6
linfo "$LX" 101 0
expect "the hits after the consuming operation" "$L_HITS" 0
expect "the latex the operation gave (6 + 400 mB)" "$L_LATEX" "$((BURST_BEFORE + 406))"
expect "the buffer after the operation" "$L_ENERGY" 4500
expect "the block the consumed log left" "$(block_name "$((LX + 1))" 101 0)" minecraft:stripped_oak_log
DRAIN_BEFORE=$(newest_match "drained")
lsay "$LX" 101 0 drain 400
DRAIN_LINE=$(reply_new "drained" "$DRAIN_BEFORE")
case "$DRAIN_LINE" in
    *"drained 400 mB of industrialforegoing:latex"*) ;;
    *) fail "the tank refused the drain of the mod fluid it made: $DRAIN_LINE" ;;
esac
linfo "$LX" 101 0
expect "the tank after a 400 mB drain" "$L_LATEX" "$((BURST_BEFORE + 6))"
echo "  the eighth hit: $(block_name "$((LX + 1))" 101 0), $L_LATEX mB left after draining 400"

echo "== AJ: a roll over the break chance moves the counter not at all =="
ctl command "execute in minecraft:the_end run setblock $((LX + 1)) 101 0 minecraft:oak_log" >/dev/null
ctl wait 4
lsay "$LX" 101 0 progress 100
lsay "$LX" 101 0 energy 5000
ctl wait 4
linfo "$LX" 101 0
ROLL_BEFORE=$L_LATEX
lsay "$LX" 101 0 extraction 7
lsay "$LX" 101 0 roll 1
lsay "$LX" 101 0 progress 1
ctl wait 6
linfo "$LX" 101 0
expect "the hits a roll over the chance leaves" "$L_HITS" 7
expect "the block a roll over the chance leaves" "$(block_name "$((LX + 1))" 101 0)" minecraft:oak_log
expect "the latex the operation still gave" "$L_LATEX" "$((ROLL_BEFORE + 6))"
echo "  roll 1.0: no hit, the log stays, $L_LATEX mB"

echo "== AK: the unit takes latex and water, and makes dry rubber =="
place_any "$LXU" 101 0 "$UNIT_ID"
linfo "$LXU" 101 0
expect "the machine the line describes" "$L_KIND" UNIT
expect "a fresh unit's latex tank" "$L_LATEX" 0
expect "a fresh unit's water tank" "$L_WATER" 0
lsay "$LXU" 101 0 fluid latex 1000
ctl wait 4
# Water through the declared tank capability: the pin's insert takes water and lava.
FILL_BEFORE=$(newest_match "accepted")
lsay "$LXU" 101 0 fill water 1000
FILL_REPLY=$(reply_new "accepted" "$FILL_BEFORE")
case "$FILL_REPLY" in
    *"accepted 1000 mB of minecraft:water"*) ;;
    *) fail "the water tank refused the pin's own fill: $FILL_REPLY" ;;
esac
linfo "$LXU" 101 0
expect "the unit's latex tank" "$L_LATEX" 1000
expect "the unit's water tank" "$L_WATER" 1000
expect "the latex the capability reports" "$L_CAP_FLUID" industrialforegoing:latex
# The same fill path with a mod fluid: zero moved, which is why the latex chain's own
# tanks are filled by `/industrialforegoing fluid` (the report's fluid-move answer).
LATEX_FILL_BEFORE=$(newest_match "accepted")
lsay "$LXU" 101 0 fill latex 100
LATEX_FILL=$(reply_new "accepted" "$LATEX_FILL_BEFORE")
case "$LATEX_FILL" in
    *"accepted 0 mB of industrialforegoing:latex"*) ;;
    *) fail "the pin's fill accepted a mod fluid: $LATEX_FILL" ;;
esac
lsay "$LXU" 101 0 energy 10000
ctl wait 130
linfo "$LXU" 101 0
expect "the latex after one operation (1,000 - 750 mB)" "$L_LATEX" 250
expect "the water after one operation (1,000 - 500 mB)" "$L_WATER" 500
expect "the buffer after 100 ticks at 20 FE" "$L_ENERGY" 8000
expect "the bar after the operation" "$L_PROGRESS" 0
expect "the product" "$L_OUTPUT" "industrialforegoing:dryrubber x1"
echo "  $L_OUTPUT from 750 mB latex and 500 mB water, 2,000 FE; the mod fluid refused a fill"

echo "== AL: a hopper feeds a furnace, and the dry rubber smelts into plastic =="
ctl command "execute in minecraft:the_end run setblock $LXU 100 0 minecraft:hopper[facing=down]" >/dev/null
ctl command "execute in minecraft:the_end run setblock $LXU 99 0 minecraft:furnace" >/dev/null
ctl command "item replace block $LXU 99 0 container.1 with minecraft:coal 4" >/dev/null
ctl wait 300
FURNACE=$(ctl container "$LXU" 99 0)
FURNACE_OUT=$(echo "$FURNACE" | jq -r '.slots[2] | if . == null then "empty" else "\(.item) x\(.count)" end')
FURNACE_IN=$(echo "$FURNACE" | jq -r '.slots[0] | if . == null then "empty" else "\(.item) x\(.count)" end')
expect "the furnace's product" "$FURNACE_OUT" "industrialforegoing:plastic x1"
expect "the dry rubber the furnace consumed" "$FURNACE_IN" empty
linfo "$LXU" 101 0
expect "the unit's output after the hopper" "$L_OUTPUT" empty
echo "  the hopper moved the rubber into the furnace, which made $FURNACE_OUT"

echo "== AM: a broken unit carries its latex, water and buffer on its item =="
# Take the hopper and the furnace of the previous leg out first: a hopper under the machine
# would swallow the drop before the player can stand on it.
ctl command "execute in minecraft:the_end run setblock $LXU 100 0 minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_end run setblock $LXU 99 0 minecraft:air" >/dev/null
ctl wait 6
# 400 mB of water is under the machine's 500 mB gate, so it stands idle and spends nothing:
# the numbers read before the break are the numbers the item must carry, exactly.
lsay "$LXU" 101 0 fluid latex 1500
lsay "$LXU" 101 0 fluid water 400
lsay "$LXU" 101 0 energy 4000
ctl wait 6
linfo "$LXU" 101 0
expect "the latex before the break" "$L_LATEX" 1500
expect "the water before the break" "$L_WATER" 400
expect "the buffer before the break" "$L_ENERGY" 4000
ensure_survival
ctl command "clear @s" >/dev/null
ctl command "item replace entity @s hotbar.0 with minecraft:iron_pickaxe 1" >/dev/null
ctl wait 6
ctl select 1 >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((LXU - 2)).5 101 0.5" >/dev/null
ctl wait 8
UNIT_BROKEN=$(ctl break "$LXU" 101 0) || fail "breaking the unit failed"
echo "  break: $(echo "$UNIT_BROKEN" | jq -c '{block, drops, picked_up}')"
[ "$(echo "$UNIT_BROKEN" | jq -r ".drops[\"$UNIT_ID\"] // 0")" -ge 1 ] \
    || fail "the broken unit dropped no item: $(echo "$UNIT_BROKEN" | jq -c '.drops')"
ctl command "execute in minecraft:the_end run tp @s $LXU.5 101 0.5" >/dev/null
ctl wait 20
HELD_UNIT=$(ctl inventory | jq -r '.counts["industrialforegoing:latex_processing_unit"] // 0')
[ "$HELD_UNIT" -ge 1 ] || fail "the broken unit's item was not picked up (counts $HELD_UNIT)"
ctl select "$UNIT_ID" >/dev/null 2>&1 || ctl select 1 >/dev/null
ctl command "gamemode creative @s" >/dev/null
ctl wait 4
place_held_any "$LXU" 101 0 "$UNIT_ID"
linfo "$LXU" 101 0
expect "the latex the item carried" "$L_LATEX" 1500
expect "the water the item carried" "$L_WATER" 400
expect "the buffer the item carried" "$L_ENERGY" 4000
echo "  the unit came back with $L_ENERGY FE, $L_LATEX mB of latex and $L_WATER mB of water"


# ---------------------------------------------------------------------------
# The laser drill and its ore base (slice 7)
# ---------------------------------------------------------------------------

DRX=232            # the ore base's column; the drill sits one block above it
FLX=240            # the fluid laser base's column, east of the ore base's
BASE_ID=industrialforegoing:ore_laser_base
FLUID_BASE_ID=industrialforegoing:fluid_laser_base
DRILL_ID=industrialforegoing:laser_drill
PURPLE_LENS=industrialforegoing:purple_laser_lens
ORANGE_LENS=industrialforegoing:orange_laser_lens
# The Nether column for the fluid type's lava recipe (slice 10): its own dimension, and the
# 5..20 depth band. Far from the End's arenas by dimension, not by coordinate.
NFX=200
# Its own platform east of the latex chain's: stone at y=100 and air above, in the End's void.
# Peaceful: the End's mobs would otherwise reach the player during the leg.
laser_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((DRX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$DRX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the laser arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((DRX - 8)) 100 -8 $((DRX + 12)) 100 8 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((DRX - 8)) 101 -8 $((DRX + 12)) 108 8 minecraft:air" >/dev/null
    ctl wait 8
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((DRX - 2)).5 101 0.5" >/dev/null
    ctl wait 16
    wait_chat_roundtrip || fail "the chat path never answered after the End transfer"
    [ "$(block_name "$DRX" 100 0)" = "minecraft:stone" ] || fail "the laser arena floor is not stone"
}

# The drill above the base, placed **from its item while looking down**: the six-way state's
# `facing` must be `up`, and the base must fall into the working area below it.
place_drill_above() {
    ctl command "item replace entity @s hotbar.0 with $DRILL_ID 1" >/dev/null
    ctl wait 6
    ctl select 1 >/dev/null
    # One east and five up: 4.1 blocks from the face (inside vanilla's reach, or `look-at-block`
    # refuses), about 76 degrees down (far above the 40-degree threshold) whatever the fall has
    # done, and the player does not land on the block being placed (straight above, a run's
    # place landed after the player had come down onto the base and the placement was refused).
    # Re-teleport + re-aim a few times: under hosted load the teleport can lag
    # the aim by a tick, and from the lagged spot the pitch is under the
    # threshold and look-at-block refuses (measured twice hosted, slice 43;
    # the placement assertions below are unchanged).
    local aimed=false
    for _ in $(seq 1 6); do
        ctl command "execute in minecraft:the_end run tp @s $((DRX + 1)).5 106 0.5" >/dev/null
        ctl wait 4
        if ctl look-at-block "$DRX" 101 0 up >/dev/null 2>&1; then aimed=true; break; fi
    done
    [ "$aimed" = true ] || fail "cannot aim at the base's top face"
    ctl wait 2
    ctl place "$DRX" 102 0 --item "$DRILL_ID" >/dev/null || fail "the drill did not place above the base"
    ctl wait 4
    [ "$(block_name "$DRX" 102 0)" = "$DRILL_ID" ] \
        || fail "the drill did not place at $DRX 102 0 (got '$(block_name "$DRX" 102 0)')"
}

# The drill above an arbitrary laser base, placed the same way (looking down, six-way
# `facing: up`), for the fluid base's column.
place_drill_over() { # place_drill_over BASE_X
    local x=$1
    ctl command "item replace entity @s hotbar.0 with $DRILL_ID 1" >/dev/null
    ctl wait 6
    ctl select 1 >/dev/null
    local aimed=false
    for _ in $(seq 1 6); do
        ctl command "execute in minecraft:the_end run tp @s $((x + 1)).5 106 0.5" >/dev/null
        ctl wait 4
        if ctl look-at-block "$x" 101 0 up >/dev/null 2>&1; then aimed=true; break; fi
    done
    [ "$aimed" = true ] || fail "cannot aim at the fluid base's top face"
    ctl wait 2
    ctl place "$x" 102 0 --item "$DRILL_ID" >/dev/null || fail "the drill did not place above the fluid base"
    ctl wait 4
    [ "$(block_name "$x" 102 0)" = "$DRILL_ID" ] \
        || fail "the drill did not place at $x 102 0 (got '$(block_name "$x" 102 0)')"
}

# One `/industrialforegoing` command of a laser machine at its position.
lasay() { # lasay X Y Z SUB [ARGS...]
    local x=$1 y=$2 z=$3 sub=$4
    shift 4
    say "industrialforegoing $sub $x $y $z${*:+ $*}"
}

# The Nether arena (slice 10): stone at y=10, air above, so the base stands at y=11 —
# inside the lava recipe's 5..20 band — in its own dimension. A fresh dimension is its own
# oracle: the same base, lens and depth in the End answer no recipe (phase CJ).
nether_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_nether run tp @s $((NFX - 2)).5 40 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$NFX" 30 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the Nether arena chunk never loaded"
    ctl command "execute in minecraft:the_nether run fill $((NFX - 8)) 10 -6 $((NFX + 8)) 10 6 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_nether run fill $((NFX - 8)) 11 -6 $((NFX + 8)) 20 6 minecraft:air" >/dev/null
    ctl wait 8
    ctl command "execute in minecraft:the_nether run kill @e[type=!player]" >/dev/null
    ctl command "execute in minecraft:the_nether run tp @s $((NFX - 2)).5 11 0.5" >/dev/null
    ctl wait 16
    wait_chat_roundtrip || fail "the chat path never answered after the Nether transfer"
    [ "$(block_name "$NFX" 10 0)" = "minecraft:stone" ] || fail "the Nether arena floor is not stone"
}

# `place_any` in the Nether: the same item-in-hand placement, aiming at the floor under it.
place_nether() { # place_nether X Y Z ITEM
    local x=$1 y=$2 z=$3 item=$4
    ctl command "item replace entity @s hotbar.0 with $item 1" >/dev/null
    ctl wait 6
    ctl select 1 >/dev/null
    ctl command "execute in minecraft:the_nether run tp @s $((x - 2)).5 $y $z.5" >/dev/null
    ctl wait 6
    ctl look-at-block "$x" $((y - 1)) "$z" up >/dev/null 2>&1 || fail "cannot aim at the Nether floor under $x,$y,$z"
    ctl wait 8
    ctl place "$x" "$y" "$z" --item "$item" >/dev/null || fail "the $item did not place at $x,$y,$z in the Nether"
    ctl wait 6
    [ "$(block_name "$x" "$y" "$z")" = "$item" ] \
        || fail "the $item did not place at $x,$y,$z in the Nether (got '$(block_name "$x" "$y" "$z")')"
}

# The drill above the Nether base, from its item looking down (`facing: up`). Two blocks
# above the base's top face, not five: a fresh arena's player falls, and a taller drop put
# the aim out of reach (measured in this slice's probe).
place_drill_over_nether() { # place_drill_over_nether BASE_X
    local x=$1
    ctl command "item replace entity @s hotbar.0 with $DRILL_ID 1" >/dev/null
    ctl wait 6
    ctl select 1 >/dev/null
    ctl command "execute in minecraft:the_nether run tp @s $((x + 1)).5 13 0.5" >/dev/null
    ctl wait 3
    ctl look-at-block "$x" 11 0 up >/dev/null 2>&1 || fail "cannot aim at the Nether base's top face"
    ctl wait 1
    ctl place "$x" 12 0 --item "$DRILL_ID" >/dev/null || fail "the drill did not place above the Nether base"
    ctl wait 4
    [ "$(block_name "$x" 12 0)" = "$DRILL_ID" ] \
        || fail "the drill did not place at $x 12 0 in the Nether (got '$(block_name "$x" 12 0)')"
}

# `/industrialforegoing info` of a laser machine, read from the game's own `[CHAT]` log and
# waiting for a line whose game time differs from the previous read's (the `ctl messages`
# window can return an earlier readout, as slice 6 measured).
laser_info() { # laser_info X Y Z base|drill|fluid
    local x=$1 y=$2 z=$3 kind=$4 pattern line="" best="" best_t=-999999 t cand source attempt
    local before_t=${LASER_T:-0}
    if [ "$kind" = base ]; then
        pattern='Ore Laser Base at .*, biome '
    elif [ "$kind" = fluid ]; then
        pattern='Fluid Laser Base at .*, biome '
    else
        pattern='Laser Drill at .*, target '
    fi
    # A reopened world stops growing `ctl logs`' chat (slice 7's measurement) while the live
    # `ctl messages` window may still hold an older readout. Take the newest line from
    # **both** sources and require its game time to be past the previous read's, so a stale
    # line can never be asserted against. Re-sent every attempt: a chat line is dropped
    # while the client is finishing a dimension transfer (slice 10).
    for attempt in $(seq 1 20); do
        say "industrialforegoing info $x $y $z"
        ctl wait 2 >/dev/null
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 500 | grep "\[CHAT\] $pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "$pattern" | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$before_t" ]; then
            line=$best
            break
        fi
    done
    [ -n "$line" ] || fail "no fresh /industrialforegoing info reply for the laser machine"
    LASER_T=$best_t
    eval "$(python3 "$PORT/tools/parse_laser.py" "$line")"
    [ "${ok:-0}" = 1 ] || fail "the laser machine's info line did not parse: $line"
    echo "  $line" >&2
}

# One slot of the base's container: 0–5 are the lens slots, 6–20 the output slots.
base_slot() { # base_slot N
    ctl container "$DRX" 101 0 | jq -r --argjson n "$1" \
        '.slots[$n] | if . == null then "empty" else "\(.item) x\(.count)" end'
}

echo "== BA: the ore base resolves no ore in the End's own biome, and the drill sees it =="
laser_arena
place_any "$DRX" 101 0 "$BASE_ID"
place_drill_above
laser_info "$DRX" 102 0 drill
expect "the drill's six-way facing (placed while looking down)" "$LD_FACING" up
expect "the base it found in its working area" "$LD_TARGET" "[$DRX, 101, 0]"
expect "a fresh drill's buffer" "$LD_ENERGY" 0
laser_info "$DRX" 101 0 base
expect "the base's depth (its own Y until the GUI changes it)" "$LA_DEPTH" 101
expect "the dimension the filters read" "$LA_DIM" minecraft:the_end
expect "the biome the filters read" "$LA_BIOME" minecraft:the_end
expect "the recipes the base's type carries (ten ours and the add-on's)" "$LA_RULES" 11
expect "the recipe files the game kept" "$LA_FILES" 11
expect "the ore in the End's own biome" "$LA_RECIPE" none
echo "  $LA_RULES/$LA_FILES recipes, no ore in $LA_BIOME; the drill targets $LD_TARGET facing $LD_FACING"

echo "== BB: a mountain biome makes the emerald recipe the only match =="
# A whole box, not one cell: `biome_at` is `LevelReader.getBiome`, which zooms across the
# four cells around the position, so a single changed cell averages back to the End's own.
ctl command "execute in minecraft:the_end run fillbiome $((DRX - 8)) 96 -8 $((DRX + 8)) 112 8 minecraft:jagged_peaks" >/dev/null
ctl wait 6
laser_info "$DRX" 101 0 base
expect "the biome after the fillbiome" "$LA_BIOME" minecraft:jagged_peaks
expect "the recipe the biome unlocks" "$LA_RECIPE" "industrialforegoing:laser_drill_ore/emerald_ore"
expect "its weight with no lens" "$LA_WEIGHT" 1
echo "  $LA_BIOME: $LA_RECIPE, weight $LA_WEIGHT"

echo "== BC: a lime lens in a lens slot adds the catalyst modifier =="
ctl command "item replace block $DRX 101 0 container.0 with industrialforegoing:lime_laser_lens 1" >/dev/null
ctl wait 6
laser_info "$DRX" 101 0 base
expect "the lens slot's item" "$(base_slot 0)" "industrialforegoing:lime_laser_lens x1"
expect "the weight with a matching lens" "$LA_WEIGHT" 9
ctl command "item replace block $DRX 101 0 container.0 with minecraft:air" >/dev/null
ctl wait 6
laser_info "$DRX" 101 0 base
expect "the weight after taking the lens out" "$LA_WEIGHT" 1
echo "  weight 1 -> 9 with a lime lens, back to $LA_WEIGHT after"

echo "== BD: one completed base bar makes the recipe's ore for the drill's 1,000 FE =="
lasay "$DRX" 101 0 progress 99
lasay "$DRX" 102 0 energy 10000
lasay "$DRX" 102 0 progress 1
ctl wait 6
laser_info "$DRX" 102 0 drill
laser_info "$DRX" 101 0 base
CHARGE=$LD_ENERGY
if [ "$SELFTEST" = laser ]; then
    echo "(selftest: asserting one FE more than one charge costs)"
    CHARGE=$((CHARGE + 1))
fi
expect "the ore the base yielded" "$(base_slot 6)" "minecraft:emerald_ore x1"
expect "the drill's buffer after one charge (10,000 - 1,000 FE)" "$CHARGE" 9000
expect "the base's bar after the ore" "$LA_PROGRESS" 0
echo "  $LD_ENERGY FE left, $(base_slot 6), bar $LA_PROGRESS/$LA_MAX"

echo "== BE: the counterfactual — the End's own biome, the same charge, nothing mined =="
ctl command "execute in minecraft:the_end run fillbiome $((DRX - 8)) 96 -8 $((DRX + 8)) 112 8 minecraft:the_end" >/dev/null
ctl wait 6
lasay "$DRX" 101 0 progress 99
lasay "$DRX" 102 0 energy 9000
lasay "$DRX" 102 0 progress 1
ctl wait 6
laser_info "$DRX" 102 0 drill
laser_info "$DRX" 101 0 base
expect "the recipe in the End's own biome" "$LA_RECIPE" none
expect "the output the counterfactual leaves" "$(base_slot 6)" "minecraft:emerald_ore x1"
expect "the buffer the charge still took" "$LD_ENERGY" 8000
echo "  recipe $LA_RECIPE, still $(base_slot 6), $LD_ENERGY FE"

echo "== BF: a drill placed from its item while looking east faces west =="
place_any "$((DRX + 4))" 101 0 "$DRILL_ID"
laser_info "$((DRX + 4))" 101 0 drill
expect "the horizontal six-way facing" "$LD_FACING" west
echo "  placed from the west: facing $LD_FACING"

echo "== BG: the add-on's own laser_drill_ore recipe loads under this package's type =="
# `industrialforegoingsouls` ships no recipe type: its one file is ours to load, and it is
# already in the table (11/11 from the first phase). Its biome filter names its own tag,
# loaded with the pack at this world's open; the base answers it in the deep dark at depth 0.
lasay "$DRX" 102 0 progress 50
lasay "$DRX" 102 0 energy 0
lasay "$DRX" 101 0 depth 0
ctl command "execute in minecraft:the_end run fillbiome $((DRX - 8)) 96 -8 $((DRX + 8)) 112 8 minecraft:deep_dark" >/dev/null
ctl wait 8
echo "  $(ctl command "datapack list" | jq -r '.chat | join(" / ")')"
laser_info "$DRX" 101 0 base
expect "the add-on's recipe in the base's table" "$LA_RULES" 11
expect "the files the game kept" "$LA_FILES" 11
expect "the biome the add-on's filter names" "$LA_BIOME" minecraft:deep_dark
expect "the depth it answers" "$LA_DEPTH" 0
expect "the add-on's recipe, resolved by this package" "$LA_RECIPE" "industrialforegoingsouls:laser_drill_ore/echo_shard"
lasay "$DRX" 101 0 progress 99
lasay "$DRX" 102 0 energy 10000
lasay "$DRX" 102 0 progress 1
ctl wait 6
laser_info "$DRX" 101 0 base
expect "the add-on's ore the base yielded" "$(base_slot 7)" "minecraft:echo_shard x1"
echo "  $LA_RULES/$LA_FILES recipes; the add-on's $LA_RECIPE ran: $(base_slot 7)"

echo "== BH: a broken base drops itself and its slots, and its item keeps the bar =="
lasay "$DRX" 102 0 progress 50
lasay "$DRX" 102 0 energy 0
lasay "$DRX" 101 0 progress 40
lasay "$DRX" 101 0 depth 7
ctl wait 4
ensure_survival
ctl command "clear @s" >/dev/null
ctl command "item replace entity @s hotbar.0 with minecraft:iron_pickaxe 1" >/dev/null
ctl wait 6
ctl select 1 >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((DRX - 2)).5 101 0.5" >/dev/null
ctl wait 8
BASE_BROKEN=$(ctl break "$DRX" 101 0) || fail "breaking the base failed"
echo "  break: $(echo "$BASE_BROKEN" | jq -c '{block, drops, picked_up}')"
for id in "$BASE_ID" minecraft:emerald_ore minecraft:echo_shard; do
    [ "$(echo "$BASE_BROKEN" | jq -r ".drops[\"$id\"] // 0")" -ge 1 ] \
        || fail "the broken base did not drop $id: $(echo "$BASE_BROKEN" | jq -c '.drops')"
done
ctl command "execute in minecraft:the_end run tp @s $DRX.5 101 0.5" >/dev/null
ctl wait 20
HELD_BASE=$(ctl inventory | jq -r ".counts[\"$BASE_ID\"] // 0")
[ "$HELD_BASE" -ge 1 ] || fail "the broken base's item was not picked up (counts $HELD_BASE)"
ctl select "$BASE_ID" >/dev/null 2>&1 || ctl select 1 >/dev/null
ctl command "gamemode creative @s" >/dev/null
ctl wait 4
place_held_any "$DRX" 101 0 "$BASE_ID"
laser_info "$DRX" 101 0 base
expect "the bar the item carried" "$LA_PROGRESS" 40
expect "the depth the item carried" "$LA_DEPTH" 7
expect "the output the item carried (none: the slots dropped themselves)" "$LA_OUTPUT" empty
echo "  the base came back with its bar $LA_PROGRESS/100 and depth $LA_DEPTH; its slots dropped as items"

echo "== BI: the fluid base with no wither answers no recipe, and the charge still costs FE =="
# The jar's ether recipe is the one that names this mod's fluid; its gate is a live wither
# in the base's box, not a biome (its biome filter is empty, the depth band is the whole
# world). The counterfactual is therefore the same box with no wither: no recipe, an empty
# tank, and the drill still pays its 1,000 FE.
ctl command "execute in minecraft:the_end run setblock $FLX 101 0 minecraft:air" >/dev/null
ctl command "execute in minecraft:the_end run setblock $FLX 102 0 minecraft:air" >/dev/null
ctl command "execute in minecraft:the_end run setblock $FLX 103 0 minecraft:air" >/dev/null
ctl wait 6
place_any "$FLX" 101 0 "$FLUID_BASE_ID"
place_drill_over "$FLX"
ctl command "item replace block $FLX 101 0 container.0 with $PURPLE_LENS 1" >/dev/null
lasay "$FLX" 101 0 depth 101
ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
ctl wait 6
lasay "$FLX" 101 0 progress 19
lasay "$FLX" 102 0 energy 10000
lasay "$FLX" 102 0 progress 1
ctl wait 6
laser_info "$FLX" 102 0 drill
laser_info "$FLX" 101 0 fluid
expect "the drill's target (the fluid base under it)" "$LD_TARGET" "[$FLX, 101, 0]"
expect "the recipes the fluid type carries in a standalone package" "$LF_RULES" 2
expect "the recipe files the game kept" "$LF_FILES" 3
expect "the recipe with no wither in the box" "$LF_RECIPE" none
expect "the tank the counterfactual leaves" "$LF_TANK_MB" 0
expect "the capability the counterfactual leaves" "$LF_CAP_MB" 0
expect "the buffer the charge still took (10,000 - 1,000 FE)" "$LD_ENERGY" 9000
echo "  $LF_RULES/$LF_FILES recipes, $LF_RECIPE without a wither, tank $LF_TANK_MB mB, $LD_ENERGY FE"

echo "== BJ: a wither in the box makes the ether recipe, and one bar fills the tank =="
# The jar's gate: a living entity of the named kind with more than 5 health in the box.
# `NoAI` freezes it (no gravity, no AI); `PersistenceRequired` keeps it past the difficulty
# change, and the player is creative, so the End's mobs do not reach her.
ctl command "difficulty easy" >/dev/null
ctl command "execute in minecraft:the_end run summon minecraft:wither $((FLX + 1)) 102 0 {NoAI:1b,Silent:1b,PersistenceRequired:1b}" >/dev/null
ctl wait 8
# The depth band is the other half of the recipe's rarity: the same box and the same wither,
# only `miningDepth` changes, so the recipe readout is the differential. Ether's band is
# -64..256, so a depth of 300 is outside it and 101 is inside.
lasay "$FLX" 101 0 depth 300
laser_info "$FLX" 101 0 fluid
expect "the recipe above the ether band's ceiling (depth 300)" "$LF_RECIPE" none
expect "the depth the readout reports" "$LF_DEPTH" 300
lasay "$FLX" 101 0 depth 101
laser_info "$FLX" 101 0 fluid
expect "the recipe back inside the band (depth 101)" "$LF_RECIPE" "industrialforegoing:laser_drill_fluid/ether"
echo "  depth 300: no recipe; depth 101: the ether recipe"
lasay "$FLX" 101 0 progress 19
lasay "$FLX" 102 0 energy 9000
lasay "$FLX" 102 0 progress 1
ctl wait 6
laser_info "$FLX" 102 0 drill
laser_info "$FLX" 101 0 fluid
ETHER_MB=$LF_TANK_MB
if [ "$SELFTEST" = fluid ]; then
    echo "(selftest: asserting one mB more than one ether operation gives)"
    ETHER_MB=$((ETHER_MB + 1))
fi
expect "the recipe a wither unlocks" "$LF_RECIPE" "industrialforegoing:laser_drill_fluid/ether"
expect "the ether one bar yields" "$ETHER_MB" 10
expect "the tank's fluid" "$LF_TANK_FLUID" "industrialforegoing:ether_gas"
expect "the fluid the declared capability reports" "$LF_CAP_FLUID" "industrialforegoing:ether_gas"
expect "the capability's amount" "$LF_CAP_MB" 10
expect "the buffer after the charge (9,000 - 1,000 FE)" "$LD_ENERGY" 8000
echo "  $LF_RECIPE: $LF_TANK_MB mB, capability $LF_CAP_MB mB, $LD_ENERGY FE"

echo "== BK: a second bar adds ten more mB to the same tank =="
lasay "$FLX" 101 0 progress 19
lasay "$FLX" 102 0 energy 8000
lasay "$FLX" 102 0 progress 1
ctl wait 6
laser_info "$FLX" 101 0 fluid
laser_info "$FLX" 102 0 drill
expect "the tank after two operations" "$LF_TANK_MB" 20
expect "the buffer after two charges" "$LD_ENERGY" 7000
echo "  tank $LF_TANK_MB/32000 mB of $LF_TANK_FLUID"

echo "== BL: the tank drains through the declared capability =="
lasay "$FLX" 101 0 drain 10
ctl wait 6
laser_info "$FLX" 101 0 fluid
expect "the tank after the drain (20 - 10 mB)" "$LF_TANK_MB" 10
expect "the capability after the drain" "$LF_CAP_MB" 10
echo "  drained 10 mB; tank and capability both read $LF_TANK_MB mB"

echo "== BM: the chamber runs the one carried recipe that names ether gas =="
# The pin's tank capability takes water and lava only, so a mod fluid does not move between
# machines; the chamber's own command writes its input tank, as slice 6's unit does. The
# recipe is the jar's `supreme_machine_frame` (135 mB of ether gas, 300 ticks at 90 FE).
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:wither]" >/dev/null
ctl command "difficulty peaceful" >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((CX - 2)).5 101 0.5" >/dev/null
ctl wait 8
empty_inputs
csay "fluid ether_gas 135"
csay "progress 0"
feed 0 industrialforegoing:plastic
feed 1 industrialforegoing:machine_frame_advanced
feed 2 industrialforegoing:plastic
feed 3 minecraft:netherite_ingot
feed 4 minecraft:netherite_ingot
feed 5 minecraft:diamond
feed 6 industrialforegoing:diamond_gear
feed 7 minecraft:diamond
cbar_match "industrialforegoing:dissolution_chamber/supreme_machine_frame"
expect "the fluid the chamber holds" "$(chamber_saved_fluid)" industrialforegoing:ether_gas
expect "the ether the chamber holds" "$(chamber_saved_mb)" 135
csay "energy 10000"
csay "progress 299"
ctl wait 8
cbar
expect "the ether the operation consumed" "$(chamber_saved_mb)" 0
expect "the input slots after the operation" "$(chamber_inputs)" 0
case "$(chamber_outputs)" in
    *"industrialforegoing:machine_frame_supreme x1"*) ;;
    *) fail "the supreme frame is not in the output: '$(chamber_outputs)'" ;;
esac
echo "  135 mB of ether gas and eight items -> $(chamber_outputs)"

echo "== BN: the chamber's only outputFluid recipe — 300 mB of pink slime and a pane give 150 mB of water =="
# A **fresh** chamber at the same position: the one phase AE placed and BM ran is not advanced by
# its own tick any more in this world (measured twice: 219 ticks, bar 0, 10,000 FE unchanged after
# the ether-gas run), while a chamber placed now runs the recipe — the probe under
# `evidence/industrialforegoing/` shows the same sequence from a clean world working. The phase is
# about the recipe, not about that block entity, so it places its own machine; the open question is
# recorded in `notes.md`.
ctl command "execute in minecraft:the_end run setblock $CX 101 0 minecraft:air" >/dev/null
ctl wait 6 >/dev/null
place_any "$CX" 101 0 "$CHAMBER_ID"
ctl command "execute in minecraft:the_end run tp @s $((CX - 2)).5 101 0.5" >/dev/null
ctl wait 8 >/dev/null
csay "fluid pink_slime 300"
feed 0 minecraft:glass_pane
cbar_match "industrialforegoing:dissolution_chamber/pink_slime_ball"
expect "the fluid the chamber holds" "$(chamber_saved_fluid)" industrialforegoing:pink_slime
expect "the pink slime the chamber holds" "$(chamber_saved_mb)" 300
csay "energy 10000"
csay "progress 0"
ctl wait 100 >/dev/null
csay "energy 10000"
ctl wait 110 >/dev/null
cbar
BN_OUT=$(chamber_saved_out)
expect "the pink slime the operation consumed" "$(chamber_saved_mb)" 0
expect "the input slot after the operation" "$(chamber_inputs)" 0
expect "the output tank's fluid" "${BN_OUT%%|*}" minecraft:water
expect "the water the output tank holds (150 mB)" "${BN_OUT##*|}" 150
case "$(chamber_outputs)" in
    *"industrialforegoing:pink_slime x1"*) ;;
    *) fail "the pink slime ball is not in the output: '$(chamber_outputs)'" ;;
esac
echo "  300 mB of pink slime and a pane -> $(chamber_outputs), output tank $F_OF $F_FO mB"


# ---------------------------------------------------------------------------
# The mob slaughter factory and the pink slime set (slice 9)
# ---------------------------------------------------------------------------

SFX=250            # the factory's column, east of the fluid base's
FACTORY_ID=industrialforegoing:mob_slaughter_factory
SLAUGHTER_T=0      # the game time of the last factory readout this run asserted against

# Its own platform east of the laser arena's: stone at y=100, air above, in the End's void.
factory_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((SFX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$SFX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the factory arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((SFX - 6)) 100 -8 $((SFX + 6)) 100 8 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((SFX - 6)) 101 -8 $((SFX + 6)) 108 8 minecraft:air" >/dev/null
    ctl wait 8
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((SFX - 2)).5 101 0.5" >/dev/null
    ctl wait 16
    wait_chat_roundtrip || fail "the chat path never answered after the End transfer"
    [ "$(block_name "$SFX" 100 0)" = "minecraft:stone" ] || fail "the factory arena floor is not stone"
}

# One `/industrialforegoing` command of the factory at its position.
slay() { # slay SUB [ARGS...]
    local sub=$1
    shift
    say "industrialforegoing $sub $SFX 101 0${*:+ $*}"
}

# `/industrialforegoing info` of the factory, from the newest line of the game's own chat (the
# `ctl messages` window can return an earlier readout, measured on 2026-11-22), required to be
# newer than the previous read by its own `t=`.
slaughter_info() {
    local pattern='Mob Slaughter Factory at ' line="" best="" best_t=-999999 t cand source attempt
    for attempt in $(seq 1 20); do
        say "industrialforegoing info $SFX 101 0"
        ctl wait 2 >/dev/null
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 500 | grep "\[CHAT\] $pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "$pattern" | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$SLAUGHTER_T" ]; then
            line=$best
            break
        fi
    done
    SLAUGHTER_T=$best_t
    SLAY_LINE=$line
    [ -n "$SLAY_LINE" ] || fail "no fresh /industrialforegoing info reply for the factory"
    eval "$(python3 "$PORT/tools/parse_slaughter.py" "$SLAY_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the factory info line did not parse: $SLAY_LINE"
    echo "  $SLAY_LINE" >&2
}

# A mob in the factory's working area: the block behind it (west-facing, so east), on the floor.
# `NoAI` freezes it (no AI step, no gravity in the air), `Silent` keeps the log quiet, and
# `PersistenceRequired` keeps it past a difficulty change.
summon_mob() { # summon_mob KIND
    ctl command "execute in minecraft:the_end run summon minecraft:$1 $((SFX + 1)).5 101 0.5 {NoAI:1b,Silent:1b,PersistenceRequired:1b}" >/dev/null
    ctl wait 8 >/dev/null
}

# The two comparisons a bar that is still falling needs (`expect` is exact).
expect_ge() { [ "$2" -ge "$3" ] || fail "$1 is $2, expected at least $3"; }
expect_le() { [ "$2" -le "$3" ] || fail "$1 is $2, expected at most $3"; }

echo "== CA: the mob slaughter factory places, faces its placer, and is empty =="
factory_arena
place_any "$SFX" 101 0 "$FACTORY_ID"
slay progress 100
ctl wait 2 >/dev/null
slaughter_info
expect "the block" "$(block_name "$SFX" 101 0)" "$FACTORY_ID"
expect "the facing" "$S_FACING" west
expect "the buffer" "$S_ENERGY" 0
expect "the meat tank" "$S_MEAT_MB" 0
expect "the pink slime tank" "$S_SLIME_MB" 0
expect "the mobs in its working area" "$S_VICTIMS" 0
expect "the bar's length" "$S_BAR" 100
# The bar counts down every tick, so the readout is never exactly 100: what a fresh machine
# asserts is a bar near full (an attempt rests at 20 only after a kill).
expect_ge "the bar" "$S_PROGRESS" 90
echo "  block $FACTORY_ID, facing $S_FACING, both tanks empty, $S_ENERGY FE, bar $S_PROGRESS/$S_BAR"

echo "== CB: the counterfactual — no mob in the box, nothing killed and nothing spent =="
# The artefact's rule (`SlaughterFactoryTile.work()`): without a mob it answers
# `WorkAction(1f, 0)`, so the attempt costs **no** FE and the bar rests full. (The brief's
# prose said "FE still spent"; the jar says otherwise, and the port follows the jar.)
slay progress 100
slay energy 5000
ctl wait 2 >/dev/null
slay progress 1
ctl wait 6 >/dev/null
slaughter_info
expect "the buffer (an idle attempt takes nothing)" "$S_ENERGY" 5000
expect "the meat tank" "$S_MEAT_MB" 0
expect "the pink slime tank" "$S_SLIME_MB" 0
expect "the mobs in the box" "$S_VICTIMS" 0
expect_ge "the bar after an idle attempt (rests full)" "$S_PROGRESS" 90

echo "== CC: a cow in the box is killed for 10 meat and 200 mB of pink slime =="
slay progress 100
slay energy 5000
summon_mob cow
slaughter_info
expect "the mobs in the box before the attempt" "$S_VICTIMS" 1
slay progress 1
ctl wait 6 >/dev/null
slaughter_info
SLIME_WANT=$S_SLIME_MB
if [ "$SELFTEST" = slaughter ]; then
    echo "(selftest: asserting one mB more of pink slime than a cow gives)"
    SLIME_WANT=$((SLIME_WANT + 1))
fi
expect "the meat a cow gives ((int) health)" "$S_MEAT_MB" 10
expect "the pink slime a cow gives ((int)(health * 20))" "$SLIME_WANT" 200
expect "the meat the declared capability reports" "$S_MEAT_CAP_MB" 10
expect "the pink slime the declared capability reports" "$S_SLIME_CAP_MB" 200
expect "the fluid the pink slime tank holds" "$S_SLIME" industrialforegoing:pink_slime
expect "the fluid the meat tank holds" "$S_MEAT" industrialforegoing:meat
expect "the buffer after the kill (5,000 - 400 FE)" "$S_ENERGY" 4600
expect_le "the bar after a kill (floor(100 * 0.2))" "$S_PROGRESS" 20
expect "the mobs left in the box (the cow is gone)" "$S_VICTIMS" 0
echo "  a cow: $S_MEAT_MB mB of $S_MEAT, $S_SLIME_MB mB of $S_SLIME, $S_ENERGY FE"

echo "== CD: the counterfactual — a mob but no FE: nothing is killed =="
slay progress 100
slay energy 0
summon_mob villager
slaughter_info
expect "the mobs in the box (a villager, not an animal)" "$S_VICTIMS" 1
slay progress 1
ctl wait 6 >/dev/null
slaughter_info
expect "the mobs still in the box (hasEnergy(400) refused)" "$S_VICTIMS" 1
expect "the meat tank (unchanged)" "$S_MEAT_MB" 10
expect "the pink slime tank (unchanged)" "$S_SLIME_MB" 200
expect "the buffer" "$S_ENERGY" 0
expect_ge "the bar after the refused attempt" "$S_PROGRESS" 90

echo "== CE: a villager is killed for 400 meat and 20 mB of pink slime, and both tanks drain =="
slay energy 5000
ctl wait 2 >/dev/null
slay progress 1
ctl wait 6 >/dev/null
slaughter_info
expect "the meat the villager adds ((int) health * 20)" "$S_MEAT_MB" 410
expect "the pink slime the villager adds ((int) health)" "$S_SLIME_MB" 220
expect "the buffer after the second kill" "$S_ENERGY" 4600
expect "the mobs left in the box" "$S_VICTIMS" 0
say "industrialforegoing drain $SFX 101 0 100"
ctl wait 8 >/dev/null
DRAINED=$(ctl messages 14 | jq -r '.chat[]' | grep -m1 'Mob Slaughter Factory at .*drained' || true)
echo "  $DRAINED" >&2
case "$DRAINED" in
    *"drained 100 mB of industrialforegoing:meat and 100 mB of industrialforegoing:pink_slime."*) ;;
    *) fail "both declared tanks refused a real drain: $DRAINED" ;;
esac
slaughter_info
expect "the meat after the drain" "$S_MEAT_MB" 310
expect "the pink slime after the drain" "$S_SLIME_MB" 120
echo "  a villager: $S_MEAT_MB mB of $S_MEAT, $S_SLIME_MB mB of $S_SLIME; both drained through the capability"

echo "== CG: the pink slime block places and drops itself =="
place_any 246 101 0 industrialforegoing:pink_slime_block
expect "the pink slime block" "$(block_name 246 101 0)" industrialforegoing:pink_slime_block
ensure_survival
ctl command "clear @s" >/dev/null
ctl wait 4 >/dev/null
SLIME_BROKEN=$(ctl break 246 101 0) || fail "breaking the pink slime block failed"
echo "  break: $(echo "$SLIME_BROKEN" | jq -c '{block, drops}')"
[ "$(echo "$SLIME_BROKEN" | jq -r '.drops["industrialforegoing:pink_slime_block"] // 0')" -ge 1 ] \
    || fail "the pink slime block did not drop itself: $(echo "$SLIME_BROKEN" | jq -c '.drops')"
ctl command "gamemode creative @s" >/dev/null
ctl wait 4 >/dev/null


echo "== CI: a broken factory's item carries both tanks and its buffer =="
ctl command "execute in minecraft:the_end run tp @s $((SFX - 2)).5 101 0.5" >/dev/null
ctl wait 8 >/dev/null
ensure_survival
ctl command "clear @s" >/dev/null
ctl command "item replace entity @s hotbar.0 with minecraft:iron_pickaxe 1" >/dev/null
ctl wait 6 >/dev/null
ctl select 1 >/dev/null
ctl wait 4 >/dev/null
FACTORY_BROKEN=$(ctl break "$SFX" 101 0) || fail "breaking the factory failed"
echo "  break: $(echo "$FACTORY_BROKEN" | jq -c '{block, drops, picked_up}')"
[ "$(echo "$FACTORY_BROKEN" | jq -r '.drops["industrialforegoing:mob_slaughter_factory"] // 0')" -ge 1 ] \
    || fail "the factory did not drop itself: $(echo "$FACTORY_BROKEN" | jq -c '.drops')"
ctl command "execute in minecraft:the_end run tp @s $SFX.5 101 0.5" >/dev/null
ctl wait 20 >/dev/null
HELD_FACTORY=$(ctl inventory | jq -r '.counts["industrialforegoing:mob_slaughter_factory"] // 0')
[ "$HELD_FACTORY" -ge 1 ] || fail "the broken factory's item was not picked up (counts $HELD_FACTORY)"
ctl command "gamemode creative @s" >/dev/null
ctl select "$FACTORY_ID" >/dev/null 2>&1 || ctl select 1 >/dev/null
ctl wait 4 >/dev/null
place_held_any "$SFX" 101 0 "$FACTORY_ID"
slaughter_info
expect "the meat the item carried" "$S_MEAT_MB" 310
expect "the pink slime the item carried" "$S_SLIME_MB" 120
expect "the buffer the item carried" "$S_ENERGY" 4600
echo "  the factory came back with $S_MEAT_MB mB of $S_MEAT, $S_SLIME_MB mB of $S_SLIME and $S_ENERGY FE"

echo "== CJ: the lava recipe's depth in the End answers no recipe (the dimension arm) =="
# The lava file's rarity is `dimension_filter.whitelist: ["minecraft:the_nether"]` and
# `depth 5..20`; the ether file names every dimension but is gated on a wither in the box
# (BM killed the last one and the difficulty is peaceful). So the same base, the same
# orange lens and the same depth **11**, differing only in the dimension, must answer no
# recipe in the End. This is the shared `laser::Filter`'s dimension branch in game.
ctl command "difficulty peaceful" >/dev/null
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:wither]" >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((FLX - 2)).5 101 0.5" >/dev/null
ctl command "item replace block $FLX 101 0 container.0 with $ORANGE_LENS 1" >/dev/null
lasay "$FLX" 101 0 depth 11
ctl wait 8
laser_info "$FLX" 101 0 fluid
expect "the dimension filter the base reads" "$LF_DIM" minecraft:the_end
expect "the depth inside the lava band" "$LF_DEPTH" 11
expect "the recipe the dimension arm refuses in the End" "$LF_RECIPE" none
expect "the tank the refused arm leaves (BL's 10 mB of ether)" "$LF_TANK_MB" 10
echo "  depth 11 in $LF_DIM: $LF_RECIPE (the lava file needs the Nether)"

echo "== CK: in the Nether at depth 0 the same base answers no recipe and leaves the tank empty =="
# The depth arm, inside the right dimension: the base stands at y=11 (its own depth until a
# GUI/command changes it) but the command sets 0, below the band's floor of 5.
nether_arena
place_nether "$NFX" 11 0 "$FLUID_BASE_ID"
place_drill_over_nether "$NFX"
ctl command "item replace block $NFX 11 0 container.0 with $ORANGE_LENS 1" >/dev/null
lasay "$NFX" 11 0 depth 0
lasay "$NFX" 12 0 energy 0
ctl wait 8
laser_info "$NFX" 11 0 fluid
expect "the dimension the base now stands in" "$LF_DIM" minecraft:the_nether
expect "the depth the counterfactual sets" "$LF_DEPTH" 0
expect "the recipe below the lava band" "$LF_RECIPE" none
expect "the tank the depth counterfactual leaves" "$LF_TANK_MB" 0
expect "the capability it leaves" "$LF_CAP_MB" 0
expect "the recipe files the game keeps in the Nether" "$LF_RULES/$LF_FILES" 2/3
echo "  $LF_DIM depth $LF_DEPTH: $LF_RECIPE, tank $LF_TANK_MB mB"

echo "== CL: at depth 11 in the Nether one bar fills the tank with 100 mB of lava =="
# The positive arm: the same box, same orange lens, depth inside the band, the drill
# charged. `progress 19` + one drill charge is exactly one completed 20-tick bar.
lasay "$NFX" 11 0 depth 11
ctl wait 2
laser_info "$NFX" 11 0 fluid
expect "the depth inside the lava band" "$LF_DEPTH" 11
expect "the recipe the dimension arm admits" "$LF_RECIPE" "industrialforegoing:laser_drill_fluid/lava"
expect "the tank before the operation" "$LF_TANK_MB" 0
lasay "$NFX" 11 0 progress 19
lasay "$NFX" 12 0 energy 10000
lasay "$NFX" 12 0 progress 1
ctl wait 8
laser_info "$NFX" 12 0 drill
laser_info "$NFX" 11 0 fluid
LAVA_MB=$LF_TANK_MB
if [ "$SELFTEST" = nether ]; then
    echo "(selftest: asserting one mB more than one lava operation gives)"
    LAVA_MB=$((LAVA_MB + 1))
fi
expect "the lava one bar yields" "$LAVA_MB" 100
expect "the tank's fluid" "$LF_TANK_FLUID" minecraft:lava
expect "the fluid the declared capability reports" "$LF_CAP_FLUID" minecraft:lava
expect "the capability's amount" "$LF_CAP_MB" 100
expect "the drill's target (the Nether base)" "$LD_TARGET" "[$NFX, 11, 0]"
expect "the buffer after the charge (10,000 - 1,000 FE)" "$LD_ENERGY" 9000
echo "  $LF_RECIPE: tank $LF_TANK_FLUID $LF_TANK_MB/32000 mB, capability $LF_CAP_MB mB, $LD_ENERGY FE"

# ---------------------------------------------------------------------------
# The mob crusher and its essence (slice 11)
# ---------------------------------------------------------------------------

CFX=260            # the crusher's column, east of the slaughter factory's
CRUSHER_ID=industrialforegoing:mob_crusher
CRUSHER_T=0        # the game time of the last crusher readout this run asserted against

# Its own platform east of the slaughter factory's: stone at y=100, air above, in the End's void.
crusher_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((CFX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$CFX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the crusher arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((CFX - 6)) 100 -8 $((CFX + 6)) 100 8 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((CFX - 6)) 101 -8 $((CFX + 6)) 108 8 minecraft:air" >/dev/null
    ctl wait 8
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=minecraft:experience_orb]" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((CFX - 2)).5 101 0.5" >/dev/null
    ctl wait 16
    wait_chat_roundtrip || fail "the chat path never answered after the End transfer"
    [ "$(block_name "$CFX" 100 0)" = "minecraft:stone" ] || fail "the crusher arena floor is not stone"
}

# One `/industrialforegoing` command of the crusher at its position.
crush() { # crush SUB [ARGS...]
    local sub=$1
    shift
    say "industrialforegoing $sub $CFX 101 0${*:+ $*}"
}

# `/industrialforegoing info` of the crusher, from the newest line of both chat sources, required
# to be newer than the previous read by its own `t=`.
crusher_info() {
    local pattern='Mob Crusher at ' line="" best="" best_t=-999999 t cand source attempt
    for attempt in $(seq 1 20); do
        say "industrialforegoing info $CFX 101 0"
        ctl wait 2 >/dev/null
        sleep 0.2
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 600 | grep "\[CHAT\] $pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "$pattern" | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$CRUSHER_T" ]; then
            line=$best
            break
        fi
    done
    CRUSHER_T=$best_t
    CRUSHER_LINE=$line
    [ -n "$CRUSHER_LINE" ] || fail "no fresh /industrialforegoing info reply for the crusher"
    eval "$(python3 "$PORT/tools/parse_crusher.py" "$CRUSHER_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the crusher info line did not parse: $CRUSHER_LINE"
    echo "  $CRUSHER_LINE" >&2
}

# A mob in the crusher's working area: the block behind it (west-facing, so east), on the floor.
summon_victim() { # summon_victim KIND
    ctl command "execute in minecraft:the_end run summon minecraft:$1 $((CFX + 1)).5 101 0.5 {NoAI:1b,Silent:1b,PersistenceRequired:1b}" >/dev/null
    ctl wait 8 >/dev/null
}

# The beef and leather item entities on the arena floor: the differential for the output — a
# `living_drops` that let the world have them would leave them here, and the output would be empty.
crusher_ground_loot() {
    ctl entities 48 item 2>/dev/null | jq -r --argjson x0 $((CFX - 2)) --argjson x1 $((CFX + 4)) '
      [.entities[] | select(.kind == "item")
       | select(.pos != null)
       | select((.item.item // "") | test("minecraft:(beef|leather)$"))
       | select((.pos[0] | floor) >= $x0 and (.pos[0] | floor) <= $x1)
       | select((.pos[2] | floor) >= -4 and (.pos[2] | floor) <= 4)
      ] | length' 2>/dev/null || echo 0
}

echo "== CM: the mob crusher places, faces its placer, and is empty =="
crusher_arena
place_any "$CFX" 101 0 "$CRUSHER_ID"
crush progress 100
ctl wait 2 >/dev/null
crusher_info
expect "the block" "$(block_name "$CFX" 101 0)" "$CRUSHER_ID"
expect "the facing" "$C_FACING" west
expect "the buffer" "$C_ENERGY" 0
expect "the essence tank" "$C_TANK_MB" 0
expect "the tank's fluid (empty)" "$C_TANK" empty
expect "the declared capability's amount" "$C_CAP_MB" 0
expect "the mobs in its working area" "$C_VICTIMS" 0
expect "the output container" "$C_OUTPUT" empty
expect "the last kill's experience" "$C_LAST_XP" 0
expect "the bar's length" "$C_BAR" 100
expect_ge "the bar" "$C_PROGRESS" 80
echo "  block $CRUSHER_ID facing $C_FACING, tank $C_TANK $C_TANK_MB/$C_TANK_CAP mB, output $C_OUTPUT"

echo "== CN: the counterfactual — no mob in the box, nothing killed and nothing spent =="
# `MobCrusherTile.work()` without a victim answers `WorkAction(1f, 0)`: no FE out, the bar full.
crush progress 100
crush energy 5000
ctl wait 2 >/dev/null
crush progress 1
ctl wait 6 >/dev/null
crusher_info
expect "the buffer (an idle attempt takes nothing)" "$C_ENERGY" 5000
expect "the essence tank" "$C_TANK_MB" 0
expect "the mobs in the box" "$C_VICTIMS" 0
expect "the last kill's experience" "$C_LAST_XP" 0
expect_ge "the bar after an idle attempt (rests full)" "$C_PROGRESS" 80

echo "== CO: a cow in the box is killed for 20 mB a point of its experience =="
# The jar's rule is `experience * 20` (`MobCrusherTile.instantKill`), and a cow's experience
# reward is 1-3 points, so one cow adds 20, 40 or 60 mB — the readout's `last xp` is the
# engine's own count, and the tank must be exactly twenty times it. A health-based rule (the
# brief's premise) would read 200 here and fail.
crush progress 100
crush energy 5000
summon_victim cow
crusher_info
expect "the mobs in the box before the attempt" "$C_VICTIMS" 1
crush progress 1
ctl wait 3 >/dev/null
crusher_info
XP=$C_LAST_XP
ESSENCE_WANT=$((XP * 20))
if [ "$SELFTEST" = crusher ]; then
    echo "(selftest: asserting one mB more than the experience gives)"
    ESSENCE_WANT=$((ESSENCE_WANT + 1))
fi
case "$XP" in
    1|2|3) ;;
    *) fail "a cow's experience reward is $XP, expected 1-3 (the vanilla 1 + random(3))" ;;
esac
expect "the essence a cow gives (20 x $XP points)" "$C_TANK_MB" "$ESSENCE_WANT"
expect "the tank's fluid" "$C_TANK" industrialforegoing:essence
expect "the fluid the declared capability reports" "$C_CAP_FLUID" industrialforegoing:essence
expect "the capability's amount" "$C_CAP_MB" "$ESSENCE_WANT"
expect "the buffer after the kill (5,000 - 50 FE)" "$C_ENERGY" 4950
expect_le "the bar after a kill (floor(100 * 0.1))" "$C_PROGRESS" 10
expect "the mobs left in the box (the cow is gone)" "$C_VICTIMS" 0
case "$C_OUTPUT" in
    *"minecraft:beef"*) ;;
    *) fail "the cow's loot did not land in the crusher's output: $C_OUTPUT" ;;
esac
GROUND=$(crusher_ground_loot)
expect "the cow's loot left on the floor (the machine took it)" "$GROUND" 0
echo "  a cow: $XP experience -> $C_TANK_MB mB of $C_TANK, output $C_OUTPUT, $C_ENERGY FE"

echo "== CP: the counterfactual — a mob but no FE: nothing is killed and nothing is added =="
TANK_BEFORE=$C_TANK_MB
crush progress 100
crush energy 0
summon_victim cow
crusher_info
expect "the mobs in the box (a cow)" "$C_VICTIMS" 1
crush progress 1
ctl wait 8 >/dev/null
crusher_info
expect "the mobs still in the box (hasEnergy(50) refused)" "$C_VICTIMS" 1
expect "the essence tank (unchanged)" "$C_TANK_MB" "$TANK_BEFORE"
expect "the buffer" "$C_ENERGY" 0
expect_ge "the bar after the refused attempt" "$C_PROGRESS" 80
echo "  no FE: the cow is still there, tank $C_TANK_MB mB"

echo "== CQ: a hopper under the crusher pulls its 18-slot output =="
# The output is upstream's `SidedInventoryComponent`, output-only but reachable: a hopper below
# the machine must take the cow's loot out of it, which is what makes the container a real
# capability instead of a private list.
ctl command "execute in minecraft:the_end run setblock $CFX 100 0 minecraft:hopper[facing=down]" >/dev/null
ctl command "execute in minecraft:the_end run setblock $CFX 99 0 minecraft:barrel" >/dev/null
ctl wait 60 >/dev/null
BARREL=$(ctl container "$CFX" 99 0 | jq -r '[.slots[]? | select(. != null) | .item] | join(",")')
case "$BARREL" in
    *minecraft:beef*|*minecraft:leather*) ;;
    *) fail "the hopper did not empty the crusher's output into the barrel: '$BARREL'" ;;
esac
crusher_info
expect "the output after the hopper" "$C_OUTPUT" empty
echo "  barrel through the hopper: $BARREL"
# Put the floor back under the crusher for the break leg.
ctl command "execute in minecraft:the_end run setblock $CFX 100 0 minecraft:stone" >/dev/null
ctl wait 6 >/dev/null

echo "== CR: a broken crusher's item carries its tank and buffer =="
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:cow]" >/dev/null
crusher_arena
place_any "$CFX" 101 0 "$CRUSHER_ID"
crush energy 4600
summon_victim cow
crush progress 1
ctl wait 6 >/dev/null
crusher_info
BROKEN_TANK=$C_TANK_MB
BROKEN_XP=$C_LAST_XP
BROKEN_ENERGY=$C_ENERGY
[ "$BROKEN_TANK" -gt 0 ] || fail "the crusher's tank never filled before the break"
expect "the buffer after the kill (4,600 - 50 FE)" "$BROKEN_ENERGY" 4550
ctl command "execute in minecraft:the_end run tp @s $((CFX - 2)).5 101 0.5" >/dev/null
ctl wait 8 >/dev/null
ensure_survival
ctl command "clear @s" >/dev/null
ctl command "item replace entity @s hotbar.0 with minecraft:iron_pickaxe 1" >/dev/null
ctl wait 6 >/dev/null
ctl select 1 >/dev/null
ctl wait 4 >/dev/null
CRUSHER_BROKEN=$(ctl break "$CFX" 101 0) || fail "breaking the crusher failed"
echo "  break: $(echo "$CRUSHER_BROKEN" | jq -c '{block, drops, picked_up}')"
[ "$(echo "$CRUSHER_BROKEN" | jq -r '.drops["industrialforegoing:mob_crusher"] // 0')" -ge 1 ] \
    || fail "the crusher did not drop itself: $(echo "$CRUSHER_BROKEN" | jq -c '.drops')"
ctl command "execute in minecraft:the_end run tp @s $CFX.5 101 0.5" >/dev/null
ctl wait 20 >/dev/null
HELD_CRUSHER=$(ctl inventory | jq -r '.counts["industrialforegoing:mob_crusher"] // 0')
[ "$HELD_CRUSHER" -ge 1 ] || fail "the broken crusher's item was not picked up (counts $HELD_CRUSHER)"
ctl command "gamemode creative @s" >/dev/null
ctl select "$CRUSHER_ID" >/dev/null 2>&1 || ctl select 1 >/dev/null
ctl wait 4 >/dev/null
place_held_any "$CFX" 101 0 "$CRUSHER_ID"
crusher_info
expect "the essence the item carried" "$C_TANK_MB" "$BROKEN_TANK"
expect "the buffer the item carried" "$C_ENERGY" "$BROKEN_ENERGY"
expect "the last kill's experience the item carried" "$C_LAST_XP" "$BROKEN_XP"
echo "  the crusher came back with $C_TANK_MB mB of $C_TANK, $C_ENERGY FE and last xp $C_LAST_XP"

# ---------------------------------------------------------------------------
# The mob duplicator and the Mob Imprisonment Tool (slice 12)
# ---------------------------------------------------------------------------

DX=280            # the duplicator's column, east of the crusher's
DUPLICATOR_ID=industrialforegoing:mob_duplicator
TOOL_ID=industrialforegoing:mob_imprisonment_tool
D_T=0             # the game time of the last duplicator readout this run asserted against

# Its own platform east of the crusher's: stone at y=100, air above, in the End's void. `peaceful`
# keeps the arena free of hostile spawns while the machine's cows are what it counts.
duplicator_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((DX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$DX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the duplicator arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((DX - 6)) 100 -8 $((DX + 6)) 100 8 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((DX - 6)) 101 -8 $((DX + 6)) 108 8 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((DX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the End transfer"
    [ "$(block_name "$DX" 100 0)" = "minecraft:stone" ] || fail "the duplicator arena floor is not stone"
}

# One `/industrialforegoing` command of the duplicator at its position.
dupe() { # dupe SUB [ARGS...]
    local sub=$1
    shift
    say "industrialforegoing $sub $DX 101 0${*:+ $*}"
}

# `/industrialforegoing info` of the duplicator, from the newest line of both chat sources,
# required to be newer than the previous read by its own `t=`.
dupe_info() {
    local pattern='Mob Duplicator at ' line="" best="" best_t=-999999 t cand source attempt
    for attempt in $(seq 1 20); do
        say "industrialforegoing info $DX 101 0"
        ctl wait 2 >/dev/null
        sleep 0.2
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 600 | grep "\[CHAT\] $pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "$pattern" | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$D_T" ]; then
            line=$best
            break
        fi
    done
    D_T=$best_t
    D_LINE=$line
    [ -n "$D_LINE" ] || fail "no fresh /industrialforegoing info reply for the duplicator"
    eval "$(python3 "$PORT/tools/parse_duplicator.py" "$D_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the duplicator info line did not parse: $D_LINE"
    echo "  $D_LINE" >&2
}

# The cows near the player (the machine's platform is a few blocks away).
cow_count() { ctl entities 16 cow | jq '[.entities[] | select(.type == "minecraft:cow")] | length'; }

# One frozen cow on the arena floor at X, for the tool to capture or the machine to ignore.
summon_cow() { # summon_cow X Y Z
    ctl command "execute in minecraft:the_end run summon minecraft:cow $1.5 $2 $3 {NoAI:1b,Silent:1b,PersistenceRequired:1b}" >/dev/null
    ctl wait 4 >/dev/null
}

# Capture the cow `id` with the selected tool, retrying the aim/click: a right-click dropped at a
# tick boundary can miss a mob that has just been summoned (measured on the break leg).
capture_entity() { # capture_entity ID
    local id=$1
    for _ in $(seq 1 5); do
        ctl look-at-entity "$id" >/dev/null 2>&1 || true
        ctl wait 2 >/dev/null
        if ctl interact-entity "$id" >/dev/null 2>&1 && [ "$(cow_count)" -eq 0 ]; then
            return 0
        fi
    done
    return 1
}

echo "== CS: the mob duplicator places, is empty, and reads its tool slot =="
duplicator_arena
place_any "$DX" 101 0 "$DUPLICATOR_ID"
dupe progress 100
ctl wait 2 >/dev/null
dupe_info
expect "the block" "$(block_name "$DX" 101 0)" "$DUPLICATOR_ID"
expect "the buffer" "$D_ENERGY" 0
expect "the essence tank" "$D_TANK_MB" 0
expect "the tool slot" "$D_TOOL" empty
expect "the cost of a cow (no tool yet)" "$D_NEEDS" 0
expect "the nearby cows" "$D_NEARBY" 0
expect "the bar's length" "$D_BAR" 62
expect_ge "the bar" "$D_PROGRESS" 55
echo "  block $DUPLICATOR_ID, tank $D_TANK $D_TANK_MB/$D_TANK_CAP mB, tool $D_TOOL, needs $D_NEEDS, bar $D_PROGRESS/$D_BAR"

echo "== CT: the Mob Imprisonment Tool captures a cow, and the machine reads it =="
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:cow]" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "give @s industrialforegoing:mob_imprisonment_tool 1" >/dev/null
ctl wait 4 >/dev/null
ctl select "$TOOL_ID" >/dev/null 2>&1 || ctl select 1 >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((DX + 1)).5 101 0.5" >/dev/null
ctl wait 3 >/dev/null
summon_cow $((DX + 2)) 101 0.5
COW_ID=$(ctl entities 12 cow | jq -r '.entities[0].id // empty')
[ -n "$COW_ID" ] || fail "the cow to capture was not found"
capture_entity "$COW_ID" || fail "the tool did not capture the cow"
ctl wait 4 >/dev/null
expect "the cows left after the capture" "$(cow_count)" 0
# Put the captured tool in the machine's one input slot through vanilla's own container path:
# the slot is a real `SidedInventoryComponent`, not a private list.
ctl command "item replace block $DX 101 0 container.0 from entity @s hotbar.0" >/dev/null \
    || fail "the captured tool did not enter the duplicator's input slot"
ctl wait 4 >/dev/null
dupe_info
expect "the tool the machine reads" "$D_TOOL" minecraft:cow
expect "the essence a cow costs (health 10 * 12)" "$D_NEEDS" 120
echo "  the machine holds the tool: $D_TOOL, needs $D_NEEDS mB"

echo "== CU: one operation spawns one cow for 5,000 FE and 120 mB =="
# 120 mB is exactly one cow's cost, so `canSpawn` is 1 and `1 + nextInt(1)` is exactly one.
dupe progress 100
ctl wait 2 >/dev/null
dupe energy 50000
ctl wait 2 >/dev/null
dupe essence 120
ctl wait 2 >/dev/null
C_BEFORE=$(cow_count)
dupe progress 1
ctl wait 4 >/dev/null
dupe_info
SPAWNED=$(( $(cow_count) - C_BEFORE ))
if [ "$SELFTEST" = duplicator ]; then
    echo "(selftest: asserting two cows instead of one)"
    SPAWNED_WANT=2
else
    SPAWNED_WANT=1
fi
expect "the cows the operation spawned" "$SPAWNED" "$SPAWNED_WANT"
expect "the buffer after the operation (50,000 - 5,000 FE)" "$D_ENERGY" 45000
expect "the essence after the operation (120 - 120 mB)" "$D_TANK_MB" 0
expect "the tank's fluid" "$D_TANK" empty
expect "the tool still in the slot" "$D_TOOL" minecraft:cow
expect_ge "the nearby cows" "$D_NEARBY" 1
echo "  $SPAWNED cow, $D_ENERGY FE left, tank $D_TANK_MB mB, tool $D_TOOL"

echo "== CV: the counterfactual — 0 essence spawns nothing and spends no FE =="
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:cow]" >/dev/null
ctl wait 4 >/dev/null
dupe progress 100
ctl wait 2 >/dev/null
dupe energy 5000
ctl wait 2 >/dev/null
dupe essence 0
ctl wait 2 >/dev/null
dupe progress 1
ctl wait 4 >/dev/null
dupe_info
expect "the cows with no essence" "$(cow_count)" 0
expect "the buffer (an attempt with an empty tank takes nothing)" "$D_ENERGY" 5000
expect "the essence tank" "$D_TANK_MB" 0
expect_ge "the bar after the refused attempt" "$D_PROGRESS" 55
echo "  no essence: 0 cows, $D_ENERGY FE, tank $D_TANK_MB mB"

echo "== CW: the counterfactual — 33 cows in the area refuse the attempt and keep the charge =="
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:cow]" >/dev/null
# 33 cows in a 1-wide column is above vanilla's cramming limit of 24 a block, which would kill
# the counterfactual's own mobs before the attempt; raise it for this leg and put it back after.
ctl command "gamerule max_entity_cramming 1000" >/dev/null
for _ in $(seq 1 33); do
    ctl command "execute in minecraft:the_end run summon minecraft:cow $((DX)).5 103 0.5 {NoAI:1b,Silent:1b,PersistenceRequired:1b}" >/dev/null
done
ctl wait 8 >/dev/null
dupe progress 100
ctl wait 2 >/dev/null
dupe energy 5000
ctl wait 2 >/dev/null
dupe essence 120
ctl wait 2 >/dev/null
dupe progress 1
ctl wait 4 >/dev/null
dupe_info
expect "the cows in the working area" "$(cow_count)" 33
expect "the nearby count the machine reads" "$D_NEARBY" 33
expect "the buffer (more than 32 refuses before spending)" "$D_ENERGY" 5000
expect "the essence tank (unchanged)" "$D_TANK_MB" 120
echo "  33 cows: nearby $D_NEARBY, no spawn, $D_ENERGY FE and $D_TANK_MB mB held"
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:cow]" >/dev/null
ctl command "gamerule max_entity_cramming 24" >/dev/null
ctl wait 4 >/dev/null

echo "== CX: the tool releases its cow on a block face =="
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:cow]" >/dev/null
ctl command "item replace block $DX 101 0 container.0 with minecraft:air" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "give @s industrialforegoing:mob_imprisonment_tool 1" >/dev/null
ctl wait 4 >/dev/null
ctl select "$TOOL_ID" >/dev/null 2>&1 || ctl select 1 >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((DX + 1)).5 101 0.5" >/dev/null
ctl wait 3 >/dev/null
summon_cow $((DX + 2)) 101 0.5
COW_ID=$(ctl entities 12 cow | jq -r '.entities[0].id // empty')
[ -n "$COW_ID" ] || fail "the cow to release was not found"
capture_entity "$COW_ID" || fail "the second capture failed"
BEGIN=$(cow_count)
ctl command "execute in minecraft:the_end run tp @s $((DX + 2)).5 101 0.5" >/dev/null
ctl wait 4 >/dev/null
ctl interact $((DX + 3)) 100 0 up >/dev/null || fail "the tool did not release on the block"
ctl wait 4 >/dev/null
expect "the cows after the release (one more)" "$(cow_count)" $((BEGIN + 1))
# The component is gone: the same stack, put in the machine's slot, reads empty.
ctl command "item replace block $DX 101 0 container.0 from entity @s hotbar.0" >/dev/null
ctl wait 3 >/dev/null
dupe_info
expect "the released tool's component" "$D_TOOL" empty
echo "  released: cows $BEGIN -> $(cow_count), the tool is empty again"

echo "== CY: a broken duplicator carries its buffer and tank, and its tool drops beside it =="
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:cow]" >/dev/null
ctl command "item replace block $DX 101 0 container.0 with minecraft:air" >/dev/null
ctl command "clear @s" >/dev/null
ctl command "give @s industrialforegoing:mob_imprisonment_tool 1" >/dev/null
ctl wait 4 >/dev/null
ctl select "$TOOL_ID" >/dev/null 2>&1 || ctl select 1 >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((DX + 1)).5 101 0.5" >/dev/null
ctl wait 3 >/dev/null
summon_cow $((DX + 2)) 101 0.5
COW_ID=$(ctl entities 12 cow | jq -r '.entities[0].id // empty')
[ -n "$COW_ID" ] || fail "the cow for the break leg was not found"
capture_entity "$COW_ID" || fail "the break leg's capture failed"
ctl command "item replace block $DX 101 0 container.0 from entity @s hotbar.0" >/dev/null
dupe progress 100
ctl wait 2 >/dev/null
# 4,999 FE keeps the machine from running while the break is set up (an operation needs 5,000),
# so the item still carries the buffer and tank at the moment it drops.
dupe energy 4999
ctl wait 2 >/dev/null
dupe essence 120
ctl wait 4 >/dev/null
dupe_info
BROKEN_ENERGY=$D_ENERGY
BROKEN_TANK=$D_TANK_MB
[ "$BROKEN_TANK" -gt 0 ] || fail "the duplicator's tank never filled before the break"
ctl command "execute in minecraft:the_end run tp @s $((DX - 2)).5 101 0.5" >/dev/null
ctl wait 6 >/dev/null
ensure_survival
ctl command "clear @s" >/dev/null
ctl command "clear @s industrialforegoing:mob_duplicator" >/dev/null
ctl command "item replace entity @s hotbar.0 with minecraft:iron_pickaxe 1" >/dev/null
ctl wait 4 >/dev/null
ctl select 1 >/dev/null
ctl wait 3 >/dev/null
DUPE_BROKEN=$(ctl break "$DX" 101 0) || fail "breaking the duplicator failed"
echo "  break: $(echo "$DUPE_BROKEN" | jq -c '{block, drops, picked_up}')"
[ "$(echo "$DUPE_BROKEN" | jq -r '.drops["industrialforegoing:mob_duplicator"] // 0')" -ge 1 ] \
    || fail "the duplicator did not drop itself: $(echo "$DUPE_BROKEN" | jq -c '.drops')"
[ "$(echo "$DUPE_BROKEN" | jq -r '.drops["industrialforegoing:mob_imprisonment_tool"] // 0')" -ge 1 ] \
    || fail "the tool slot did not drop its tool: $(echo "$DUPE_BROKEN" | jq -c '.drops')"
ctl command "execute in minecraft:the_end run tp @s $DX.5 101 0.5" >/dev/null
ctl wait 20 >/dev/null
HELD_DUPE=$(ctl inventory | jq -r '.counts["industrialforegoing:mob_duplicator"] // 0')
[ "$HELD_DUPE" -eq 1 ] || fail "the broken duplicator's item is not the one in the inventory (count $HELD_DUPE)"
ctl command "gamemode creative @s" >/dev/null
hold_item "$DUPLICATOR_ID" || fail "the broken duplicator's item is not in the hand"
ctl wait 4 >/dev/null
HELD_NBT=$(ctl command "data get entity @s SelectedItem" | jq -r '.chat[0] // empty')
echo "  carried item: $HELD_NBT"
case "$HELD_NBT" in
    *'"minecraft:block_entity_data"'*) ;;
    *) fail "the item carried no block entity data: $HELD_NBT" ;;
esac
CARRIED_ENERGY=$(sed -n 's/.*energy: \(-\?[0-9][0-9]*\).*/\1/p' <<<"$HELD_NBT")
CARRIED_TANK=$(sed -n 's/.*Amount: \(-\?[0-9][0-9]*\).*/\1/p' <<<"$HELD_NBT")
expect "the buffer the item carried" "$CARRIED_ENERGY" "$BROKEN_ENERGY"
expect "the essence the item carried" "$CARRIED_TANK" "$BROKEN_TANK"
echo "  the item carries $CARRIED_ENERGY FE and $CARRIED_TANK mB; the tool dropped beside it"


# ---------------------------------------------------------------------------
# The animal rancher (slice 13)
# ---------------------------------------------------------------------------

AX=300            # the rancher's column, east of the duplicator's
RANCHER_ID=industrialforegoing:animal_rancher
R_T=0             # the game time of the last rancher readout this run asserted against

# Its own platform east of the duplicator's: stone at y=100, air above, in the End's void. The
# machine faces its placer (west), so its working area — `RangeManager(BEHIND).get(0)`, a single
# block, never expanded — is the cell east of it at AX+1.
rancher_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((AX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$AX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the rancher arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((AX - 6)) 100 -8 $((AX + 6)) 100 8 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((AX - 6)) 101 -8 $((AX + 6)) 108 8 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((AX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the End transfer"
    [ "$(block_name "$AX" 100 0)" = "minecraft:stone" ] || fail "the rancher arena floor is not stone"
}

# One `/industrialforegoing` command of the rancher at its position.
ranch() { # ranch SUB [ARGS...]
    local sub=$1
    shift
    say "industrialforegoing $sub $AX 101 0${*:+ $*}"
}

# `/industrialforegoing info` of the rancher, from the newest line of both chat sources, required to
# be newer than the previous read by its own `t=`.
ranch_info() {
    local pattern='Animal Rancher at ' line="" best="" best_t=-999999 t cand source attempt
    for attempt in $(seq 1 20); do
        say "industrialforegoing info $AX 101 0"
        ctl wait 2 >/dev/null
        sleep 0.2
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 600 | grep "\[CHAT\] $pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "$pattern" | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$R_T" ]; then
            line=$best
            break
        fi
    done
    R_T=$best_t
    R_LINE=$line
    [ -n "$R_LINE" ] || fail "no fresh /industrialforegoing info reply for the rancher"
    eval "$(python3 "$PORT/tools/parse_rancher.py" "$R_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the rancher info line did not parse: $R_LINE"
    echo "  $R_LINE" >&2
}

# One frozen animal standing in the working area (the cell east of the machine).
summon_animal() { # summon_animal KIND [NBT...]
    local kind=$1
    shift
    ctl command "execute in minecraft:the_end run summon minecraft:$kind $((AX + 1)).5 101 0.5 {NoAI:1b,Silent:1b,PersistenceRequired:1b${*:+,$*}}" >/dev/null
    ctl wait 4 >/dev/null
}

# Every slot of the machine's declared container cleared: the shearing leg needs it empty, and the
# squid's gate needs it full.
clear_rancher_output() {
    local slot
    for slot in $(seq 0 14); do
        ctl command "item replace block $AX 101 0 container.$slot with minecraft:air" >/dev/null
    done
    ctl wait 2 >/dev/null
}

echo "== CZ: the animal rancher places, faces its placer, and is empty =="
rancher_arena
place_any "$AX" 101 0 "$RANCHER_ID"
ranch progress 100
ctl wait 2 >/dev/null
ranch_info
expect "the block" "$(block_name "$AX" 101 0)" "$RANCHER_ID"
expect "the facing (its working area is the block behind it)" "$R_FACING" west
expect "the buffer" "$R_ENERGY" 0
expect "the tank" "$R_TANK_MB" 0
expect "the animals in the working area" "$R_ANIMALS" 0
expect "the output" "$R_OUTPUT" empty
expect "the bar's length" "$R_BAR" 100
expect_ge "the bar" "$R_PROGRESS" 90
echo "  block $RANCHER_ID facing $R_FACING, tank $R_TANK_MB/$R_TANK_CAP mB, $R_ENERGY FE, bar $R_PROGRESS/$R_BAR"

echo "== DA: a cow in the block behind fills the tank with 1,000 mB of milk for 400 FE =="
# The jar's milking arm: a **fresh bucket** in a fake player's hand (`AnimalRancherTile.work()`),
# `mobInteract`, the milk bucket drained into the 8,000 mB tank. There is no input slot and no
# milk-bucket item — the brief's premise — so the bucket is the machine's own and the product is
# the tank's fluid.
ranch progress 100
ctl wait 2 >/dev/null
ranch energy 5000
ctl wait 2 >/dev/null
summon_animal cow
ranch_info
expect "the milkable animals in the working area" "$R_MILKABLE" 1
ranch progress 2
ctl wait 4 >/dev/null
ranch_info
MILK_WANT=1000
if [ "$SELFTEST" = rancher ]; then
    echo "(selftest: asserting one mB more than one milking gives)"
    MILK_WANT=1001
fi
expect "the milk one milking gives" "$R_TANK_MB" "$MILK_WANT"
expect "the tank's fluid" "$R_TANK" industrialforegoing:milk
expect "the fluid the declared capability reports" "$R_CAP_FLUID" industrialforegoing:milk
expect "the capability's amount" "$R_CAP_MB" "$MILK_WANT"
expect "the buffer after the operation (5,000 - 400 FE)" "$R_ENERGY" 4600
expect_le "the bar after the operation (floor(100 * 0.35))" "$R_PROGRESS" 35
echo "  a cow: $R_TANK_MB mB of $R_TANK, $R_ENERGY FE, bar $R_PROGRESS/$R_BAR"
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:cow]" >/dev/null
ctl wait 4 >/dev/null

echo "== DB: a sheep in the same box gives 1-3 wool of its colour and is left bare =="
# The shearing arm: the pin has no `Shearable`, so the port reads the sheep's `Sheared`/`Color` from
# its saved data, inserts `1 + nextInt(3)` of that colour's wool and writes `Sheared: 1b` back.
# `draws 0 0` pins `nextInt(3)` to 0, so the count is exactly one: the 1-3 range is unit-tested.
clear_rancher_output
ranch progress 100
ranch energy 5000
ctl wait 2 >/dev/null
summon_animal sheep "Color:14b"
ranch_info
expect "the sheep in the working area" "$R_SHEEP" 1
ranch draws 0 0
ctl wait 2 >/dev/null
ranch progress 2
ctl wait 4 >/dev/null
ranch_info
expect "the wool one shearing gives (1 + nextInt(3) = 1)" "$R_OUTPUT" "1x minecraft:red_wool"
expect "the buffer after the shearing (5,000 - 400 FE)" "$R_ENERGY" 4600
expect "the sheep the machine can still shear (it is bare now)" "$R_SHEEP" 0
echo "  a red sheep: $R_OUTPUT, $R_ENERGY FE, sheep left to shear $R_SHEEP"
SHEARED=$(ctl command "data get entity @e[type=minecraft:sheep,limit=1,sort=nearest] Sheared" | jq -r '.chat[0] // empty')
echo "  the sheep's own data: $SHEARED" >&2
case "$SHEARED" in
    *"1b"*) ;;
    *) fail "the sheep was not left sheared: '$SHEARED'" ;;
esac
# The same box again: a bare sheep has no arm, so nothing is produced and no FE is spent.
ranch progress 100
ctl wait 2 >/dev/null
ranch energy 5000
ctl wait 2 >/dev/null
ranch progress 2
ctl wait 4 >/dev/null
ranch_info
expect "the wool after a second attempt at the bare sheep" "$R_OUTPUT" "1x minecraft:red_wool"
expect "the buffer (a bare sheep has no arm)" "$R_ENERGY" 5000
expect_ge "the bar after the refused attempt" "$R_PROGRESS" 90
echo "  the bare sheep again: no wool, no FE, bar $R_PROGRESS/$R_BAR"
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:sheep]" >/dev/null
ctl wait 4 >/dev/null

echo "== DC: the counterfactual — no animal in the box, nothing produced and nothing spent =="
# `work()` answers `WorkAction(1f, 0)` when the loop finds no arm: no FE, the bar back to full.
clear_rancher_output
ranch progress 100
ranch energy 5000
ctl wait 2 >/dev/null
ranch progress 1
ctl wait 6 >/dev/null
ranch_info
expect "the buffer (an idle attempt takes nothing)" "$R_ENERGY" 5000
expect "the animals in the box" "$R_ANIMALS" 0
expect "the output" "$R_OUTPUT" empty
expect_ge "the bar after an idle attempt (rests full)" "$R_PROGRESS" 90
echo "  no animal: $R_ENERGY FE, output $R_OUTPUT, tank $R_TANK_MB mB"

echo "== DD: the counterfactual — an animal but no FE: nothing happens =="
# `if (hasEnergy(400))` wraps the whole loop, so an empty buffer does nothing at all — not even
# shearing a sheep it could not charge for. 399 FE is below the gate.
clear_rancher_output
ranch progress 100
ranch energy 399
ctl wait 2 >/dev/null
summon_animal cow
ranch_info
expect "the milkable animals in the box" "$R_MILKABLE" 1
ranch progress 2
ctl wait 6 >/dev/null
ranch_info
expect "the tank (hasEnergy(400) refused)" "$R_TANK_MB" 1000
expect "the buffer" "$R_ENERGY" 399
expect "the cow still in the box" "$R_MILKABLE" 1
expect_ge "the bar after the refused attempt" "$R_PROGRESS" 90
echo "  399 FE: the cow is still there, tank $R_TANK_MB mB, $R_ENERGY FE"
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:cow]" >/dev/null
ctl wait 4 >/dev/null

echo "== DE: a squid's dye needs a free slot and its four draws =="
# `mob instanceof Squid && !isInventoryFull(output) && nextBoolean() x 4`. The 1/16 gate cannot be
# hit in a bounded run, so `draws 0 1` pins the four booleans and `draws 0 0` pins them failing;
# the container is filled through vanilla's own path to prove the free-slot gate. The 15 fills run
# **before** the squid is summoned: a squid out of water drowns, and the fills are 15 round trips.
clear_rancher_output
for slot in $(seq 0 14); do
    ctl command "item replace block $AX 101 0 container.$slot with minecraft:netherrack 64" >/dev/null
done
ctl wait 4 >/dev/null
# A water source in the working cell keeps the squid (a `WaterAnimal`) alive for the three attempts;
# it is cleared again before the break leg, so nothing flows into the broken machine's cell.
ctl command "execute in minecraft:the_end run setblock $((AX + 1)) 101 0 minecraft:water" >/dev/null
ranch progress 100
ranch energy 5000
ctl wait 2 >/dev/null
summon_animal squid
ranch_info
expect "the squid in the working area" "$R_SQUID" 1
ranch draws 0 1
ctl wait 2 >/dev/null
ranch progress 2
ctl wait 4 >/dev/null
ranch_info
expect "the buffer (a full container refuses the dye)" "$R_ENERGY" 5000
case "$R_OUTPUT" in
    *black_dye*) fail "a full output container still received a dye: $R_OUTPUT" ;;
esac
echo "  a full output: no dye, $R_ENERGY FE"
clear_rancher_output
ranch progress 100
ranch energy 5000
ranch draws 0 0
ctl wait 2 >/dev/null
ranch progress 2
ctl wait 4 >/dev/null
ranch_info
expect "the buffer (four failing draws refuse the dye)" "$R_ENERGY" 5000
expect "the output (no dye)" "$R_OUTPUT" empty
ranch progress 100
ctl wait 2 >/dev/null
ranch energy 5000
ranch draws 0 1
ctl wait 2 >/dev/null
ranch progress 2
ctl wait 4 >/dev/null
ranch_info
expect "the dye one squid gives (four passing draws)" "$R_OUTPUT" "1x minecraft:black_dye"
expect "the buffer after the dye (5,000 - 400 FE)" "$R_ENERGY" 4600
echo "  a squid: $R_OUTPUT, $R_ENERGY FE"
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:squid]" >/dev/null
ctl command "execute in minecraft:the_end run setblock $((AX + 1)) 101 0 minecraft:air" >/dev/null
ctl wait 6 >/dev/null

echo "== DF: the milk tank drains through the declared capability =="
ranch progress 100
ctl wait 2 >/dev/null
ranch milk 1000
ctl wait 2 >/dev/null
ranch drain 1000
ctl wait 8 >/dev/null
DRAIN_LINE=$(ctl messages 14 | jq -r '.chat[]' | grep -m1 'Animal Rancher at .*drained' || true)
echo "  $DRAIN_LINE" >&2
case "$DRAIN_LINE" in
    *"drained 1000 mB of industrialforegoing:milk."*) ;;
    *) fail "the milk tank refused a real drain: $DRAIN_LINE" ;;
esac
ranch_info
expect "the tank after the drain" "$R_TANK_MB" 0
echo "  the tank after the drain is $R_TANK_MB mB, $R_TANK"

echo "== DG: a broken rancher carries its buffer and tank, and its output drops beside it =="
clear_rancher_output
ranch progress 100
ctl wait 2 >/dev/null
ranch energy 4600
ctl wait 2 >/dev/null
ctl command "item replace block $AX 101 0 container.3 with minecraft:red_wool 2" >/dev/null
ctl wait 2 >/dev/null
ranch milk 1000
ctl wait 4 >/dev/null
ranch_info
BROKEN_ENERGY=$R_ENERGY
BROKEN_TANK=$R_TANK_MB
[ "$BROKEN_TANK" -gt 0 ] || fail "the rancher's tank never filled before the break"
ctl command "execute in minecraft:the_end run tp @s $((AX - 2)).5 101 0.5" >/dev/null
ctl wait 6 >/dev/null
ensure_survival
ctl command "clear @s" >/dev/null
ctl command "item replace entity @s hotbar.0 with minecraft:iron_pickaxe 1" >/dev/null
ctl wait 4 >/dev/null
ctl select 1 >/dev/null
ctl wait 3 >/dev/null
RANCHER_BROKEN=$(ctl break "$AX" 101 0) || fail "breaking the rancher failed"
echo "  break: $(echo "$RANCHER_BROKEN" | jq -c '{block, drops, picked_up}')"
[ "$(echo "$RANCHER_BROKEN" | jq -r '.drops["industrialforegoing:animal_rancher"] // 0')" -ge 1 ] \
    || fail "the rancher did not drop itself: $(echo "$RANCHER_BROKEN" | jq -c '.drops')"
[ "$(echo "$RANCHER_BROKEN" | jq -r '.drops["minecraft:red_wool"] // 0')" -ge 2 ] \
    || fail "the output container did not drop its wool: $(echo "$RANCHER_BROKEN" | jq -c '.drops')"
ctl command "execute in minecraft:the_end run tp @s $AX.5 101 0.5" >/dev/null
ctl wait 20 >/dev/null
HELD_RANCHER=$(ctl inventory | jq -r '.counts["industrialforegoing:animal_rancher"] // 0')
[ "$HELD_RANCHER" -ge 1 ] || fail "the broken rancher's item was not picked up (count $HELD_RANCHER)"
ctl command "gamemode creative @s" >/dev/null
hold_item "$RANCHER_ID" || fail "the broken rancher's item is not in the hand"
ctl wait 4 >/dev/null
HELD_RANCHER_NBT=$(ctl command "data get entity @s SelectedItem" | jq -r '.chat[0] // empty')
echo "  carried item: $HELD_RANCHER_NBT"
case "$HELD_RANCHER_NBT" in
    *'"minecraft:block_entity_data"'*) ;;
    *) fail "the item carried no block entity data: $HELD_RANCHER_NBT" ;;
esac
CARRIED_RANCHER_ENERGY=$(sed -n 's/.*energy: \(-\?[0-9][0-9]*\).*/\1/p' <<<"$HELD_RANCHER_NBT")
CARRIED_RANCHER_TANK=$(sed -n 's/.*Amount: \(-\?[0-9][0-9]*\).*/\1/p' <<<"$HELD_RANCHER_NBT")
expect "the buffer the item carried" "$CARRIED_RANCHER_ENERGY" "$BROKEN_ENERGY"
expect "the milk the item carried" "$CARRIED_RANCHER_TANK" "$BROKEN_TANK"
echo "  the item carries $CARRIED_RANCHER_ENERGY FE and $CARRIED_RANCHER_TANK mB of milk"

# ---------------------------------------------------------------------------
# Review round two (0.2.13): the four repairs, asserted in game
# ---------------------------------------------------------------------------

echo "== DH: a broken latex processing unit's item carries no Items =="
# `§9m`: the engine spills a mod container's slots itself, so a carried payload that also held
# `Items` would duplicate every stack when the item is placed back. The unit is the machine this
# leg breaks; the machine needs its own state so the item carries a payload at all.
# The laser arena is laid over the latex one (they share x 232..248), so this leg places its own
# unit on a floor it sets itself — as the chamber's `outputFluid` leg does.
ctl command "execute in minecraft:the_end run setblock $LXU 100 0 minecraft:stone" >/dev/null
ctl command "execute in minecraft:the_end run setblock $LXU 101 0 minecraft:air" >/dev/null
ctl wait 6 >/dev/null
place_any "$LXU" 101 0 "$UNIT_ID"
say "industrialforegoing energy $LXU 101 0 4000"
say "industrialforegoing fluid $LXU 101 0 latex 500"
ctl wait 4 >/dev/null
ctl command "item replace block $LXU 101 0 container.0 with industrialforegoing:dryrubber 2" >/dev/null
ctl command "item replace block $LXU 101 0 container.1 with industrialforegoing:dryrubber 3" >/dev/null
ctl wait 4 >/dev/null
ctl command "execute in minecraft:the_end run tp @s $((LXU - 2)).5 101 0.5" >/dev/null
ctl wait 6 >/dev/null
ensure_survival
ctl command "clear @s" >/dev/null
ctl command "item replace entity @s hotbar.0 with minecraft:iron_pickaxe 1" >/dev/null
ctl wait 6
ctl select 1 >/dev/null
ctl wait 3
UNIT_SPILL=$(ctl break "$LXU" 101 0) || fail "breaking the unit failed"
echo "  break: $(echo "$UNIT_SPILL" | jq -c '{drops, picked_up}')"
[ "$(echo "$UNIT_SPILL" | jq -r ".drops[\"$UNIT_ID\"] // 0")" -ge 1 ] \
    || fail "the unit dropped no item: $(echo "$UNIT_SPILL" | jq -c '.drops')"
[ "$(echo "$UNIT_SPILL" | jq -r '.drops["industrialforegoing:dryrubber"] // 0')" -ge 5 ] \
    || fail "the engine did not spill the unit's slots: $(echo "$UNIT_SPILL" | jq -c '.drops')"
ctl command "execute in minecraft:the_end run tp @s $LXU.5 101 0.5" >/dev/null
ctl wait 20
ctl command "gamemode creative @s" >/dev/null
ctl wait 4
ctl select "$UNIT_ID" >/dev/null 2>&1 || ctl select 1 >/dev/null
ctl wait 4
UNIT_ITEM=$(ctl command "data get entity @s SelectedItem" | jq -r '.chat[0] // empty')
echo "  carried item: $UNIT_ITEM"
case "$UNIT_ITEM" in
    *'"minecraft:block_entity_data"'*) ;;
    *) fail "the item carried no block entity data: $UNIT_ITEM" ;;
esac
case "$UNIT_ITEM" in
    *Items*) fail "the carried payload still holds Items: $UNIT_ITEM" ;;
esac
echo "  the payload carries the machine's own keys and no Items; the five dryrubber dropped"

echo "== DI: a named, damaged stack survives the crusher's output merge =="
# The merge compares whole stacks: a slot takes a product only when item, damage and components
# all match. The plain beef a cow drops must not join the named stack, and the named, damaged
# sword beside it must come through untouched.
crusher_arena
place_any "$CFX" 101 0 "$CRUSHER_ID"
for slot in $(seq 0 17); do
    ctl command "item replace block $CFX 101 0 container.$slot with minecraft:air" >/dev/null
done
ctl wait 4
ctl command "item replace block $CFX 101 0 container.0 with minecraft:beef[minecraft:custom_name='\"Named Beef\"',minecraft:damage=0] 1" >/dev/null
ctl command "item replace block $CFX 101 0 container.5 with minecraft:iron_sword[minecraft:custom_name='\"Named Sword\"',minecraft:damage=17] 1" >/dev/null
ctl wait 6
crush progress 100
crush energy 5000
ctl wait 2 >/dev/null
summon_victim cow
ctl wait 8 >/dev/null
crush progress 1
ctl wait 8 >/dev/null
MERGED=$(ctl command "data get block $CFX 101 0 Items" | jq -r '.chat[0] // empty')
echo "  the container: $MERGED"
[ -n "$MERGED" ] || fail "the crusher's container read back empty"
MERGED_COUNT=$(grep -o 'Slot: [0-9]*b' <<<"$MERGED" | wc -l)
NAMED=0
NAMED_COUNT=0
SWORD=0
SWORD_DAMAGE=0
PLAIN=0
for i in $(seq 0 $((MERGED_COUNT - 1))); do
    ENTRY=$(ctl command "data get block $CFX 101 0 Items[$i]" | jq -r '.chat[0] // empty')
    echo "  Items[$i]: $ENTRY"
    case "$ENTRY" in
        *'"Named Beef"'*)
            NAMED=1
            NAMED_COUNT=$(sed -n 's/.*count: \([0-9][0-9]*\).*/\1/p' <<<"$ENTRY")
            ;;
        *'"Named Sword"'*)
            SWORD=1
            SWORD_DAMAGE=$(sed -n 's/.*"minecraft:damage": \([0-9][0-9]*\).*/\1/p' <<<"$ENTRY")
            ;;
        *'id: "minecraft:beef"'*)
            PLAIN=$((PLAIN + 1))
            ;;
    esac
done
[ "$NAMED" = 1 ] || fail "the named stack lost its name in the merge"
expect "the named stack's count (the plain beef did not join it)" "$NAMED_COUNT" 1
[ "$PLAIN" -ge 1 ] || fail "the cow's beef landed nowhere beside the named stack"
[ "$SWORD" = 1 ] || fail "the damaged named sword left the container"
expect "the damaged named sword's damage" "$SWORD_DAMAGE" 17
echo "  the named stack kept its name and count, the plain beef went beside it, the damaged sword kept 17"

echo "== DJ: a full output container gives the reward back to the world =="
# A reward the instance cannot accept is not silently lost: the leftover goes back to the world.
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:item]" >/dev/null
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:cow]" >/dev/null
# The DI machine still stands here: clear it (and the floor under the new one) before placing.
ctl command "execute in minecraft:the_end run setblock $CFX 101 0 minecraft:air" >/dev/null
ctl command "execute in minecraft:the_end run setblock $CFX 100 0 minecraft:stone" >/dev/null
ctl wait 6 >/dev/null
place_any "$CFX" 101 0 "$CRUSHER_ID"
for slot in $(seq 0 17); do
    ctl command "item replace block $CFX 101 0 container.$slot with minecraft:netherrack 64" >/dev/null
done
ctl wait 6
crush progress 100
crush energy 5000
ctl wait 2 >/dev/null
summon_victim cow
ctl wait 8 >/dev/null
crush progress 1
ctl wait 10 >/dev/null
GROUND_AFTER=$(crusher_ground_loot)
echo "  the cow's loot on the floor: $GROUND_AFTER"
[ "$GROUND_AFTER" -ge 1 ] || fail "a full output container lost the cow's loot"
echo "  the reward the container could not take is on the floor"

echo "== DK: a fluid laser base at an ineligible depth applies no gate damage =="
# Eligibility first: with the base at depth 300 the ether recipe is outside its band, so its entity
# gate is never read and the wither in the box takes no damage.
ctl command "difficulty easy" >/dev/null
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:wither]" >/dev/null
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:item]" >/dev/null
say "industrialforegoing depth $FLX 101 0 300"
ctl wait 4 >/dev/null
ctl command "execute in minecraft:the_end run summon minecraft:wither $((FLX + 1)) 102 0 {NoAI:1b,Silent:1b,PersistenceRequired:1b,Health:100.0f}" >/dev/null
ctl wait 8 >/dev/null
wither_health() {
    ctl command "data get entity @e[type=minecraft:wither,limit=1,sort=nearest] Health" \
        | jq -r '.chat[0] // empty' | sed -n 's/.*data: \([0-9.]*\)f*.*/\1/p'
}
WITHER_BEFORE=$(wither_health)
echo "  the wither's health before: $WITHER_BEFORE"
[ -n "$WITHER_BEFORE" ] || fail "the wither has no readable health"
lasay "$FLX" 101 0 progress 19
lasay "$FLX" 102 0 progress 1
lasay "$FLX" 102 0 energy 10000
ctl wait 8 >/dev/null
WITHER_AFTER=$(wither_health)
echo "  the wither's health after one bar at depth 300: $WITHER_AFTER"
[ -n "$WITHER_AFTER" ] || fail "the wither's health did not read back"
expect "the wither's health (an ineligible recipe's gate takes none)" "$WITHER_AFTER" "$WITHER_BEFORE"
laser_info "$FLX" 101 0 fluid
expect "the recipe at depth 300" "$LF_RECIPE" none
echo "  depth 300: no recipe and no damage; the wither is still at $WITHER_AFTER"
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:wither]" >/dev/null
ctl command "difficulty peaceful" >/dev/null

# ---------------------------------------------------------------------------
# The sewage chain (0.2.14): the sewer and the sewage composter
# ---------------------------------------------------------------------------

SX2=320             # the sewer's column, east of the rancher's
CMPX=322            # the composter's column, beside it
SEWER_ID=industrialforegoing:sewer
COMPOSTER_ID=industrialforegoing:sewage_composter
SW_T=0              # game time of the last sewage readout asserted against

# Its own platform in the End's void, clear of the rancher's and the earlier arenas.
sewage_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((SX2 - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$SX2" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the sewage arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((SX2 - 4)) 100 -4 $((CMPX + 4)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((SX2 - 4)) 101 -4 $((CMPX + 4)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((SX2 - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the End transfer"
    [ "$(block_name "$SX2" 100 0)" = "minecraft:stone" ] || fail "the sewage arena floor is not stone"
}

# One machine command at X Y Z, with the same typed arguments the other machines use.
sway() { # sway X Y Z SUB [ARGS...]
    local x=$1 y=$2 z=$3 sub=$4
    shift 4
    say "industrialforegoing $sub $x $y $z${*:+ $*}"
}

# The newest `/industrialforegoing info` line of either sewage machine, from both chat sources and
# newer than the previous assertion by the line's own game time.
sw_info() { # sw_info X Y Z
    local x=$1 y=$2 z=$3 pattern='\[CHAT\] (Sewer|Sewage Composter) at ' line="" best="" best_t=-999999 t cand source attempt
    for attempt in $(seq 1 90); do
        say "industrialforegoing info $x $y $z"
        ctl wait 2 >/dev/null
        sleep 0.2
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 600 | grep -E "$pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "(Sewer|Sewage Composter) at " | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$SW_T" ]; then
            line=$best
            break
        fi
    done
    SW_T=$best_t
    SW_LINE=$line
    [ -n "$SW_LINE" ] || fail "no fresh /industrialforegoing info reply for a sewage machine"
    eval "$(python3 "$PORT/tools/parse_sewage.py" "$SW_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the sewage info line did not parse: $SW_LINE"
    echo "  $SW_LINE" >&2
}

echo "== DL: the sewer fills its tank from the animal in the block above =="
# `RangeType.TOP` at range 0 is the single block above the machine. The cow stands there with NoAI
# so the count cannot drift; the empty pen is the fail-capable counterfactual.
sewage_arena
place_any "$SX2" 101 0 "$SEWER_ID"
sway "$SX2" 101 0 progress 100
ctl wait 2 >/dev/null
sw_info "$SX2" 101 0
expect "the block" "$SW_MACHINE" "Sewer"
expect "the facing" "$SW_FACING" west
expect "the buffer" "$SW_ENERGY" 0
expect "the tank" "$SW_TANK_MB" 0
expect "the animals in the column above" "$SW_ANIMALS" 0

# Counterfactual: a powered attempt over an empty pen adds nothing and spends nothing.
sway "$SX2" 101 0 energy 5000
sway "$SX2" 101 0 progress 1
ctl wait 5 >/dev/null
sw_info "$SX2" 101 0
expect "the empty pen's sewage" "$SW_TANK_MB" 0
expect "the empty pen's capability amount" "$SW_CAP_MB" 0
expect "the FE an empty pen spends" "$SW_ENERGY" 5000
echo "  an empty pen: 0 mB and 0 FE spent"

# One cow, one forced attempt: 50 mB of sewage and 10 * (1 + 1) FE.
ctl command "execute in minecraft:the_end run summon minecraft:cow $((SX2)).5 102 0.5 {NoAI:1b,Silent:1b,PersistenceRequired:1b}" >/dev/null
ctl wait 6 >/dev/null
sway "$SX2" 101 0 energy 10000
sway "$SX2" 101 0 progress 100
ctl wait 2 >/dev/null
sw_info "$SX2" 101 0
expect "the animals in the column above" "$SW_ANIMALS" 1
sway "$SX2" 101 0 progress 1
ctl wait 5 >/dev/null
sw_info "$SX2" 101 0
SEWAGE_WANT=50
if [ "$SELFTEST" = sewage ]; then
    echo "(selftest: asserting one mB more than one animal gives)"
    SEWAGE_WANT=51
fi
expect "the sewage one cow gives" "$SW_TANK_MB" "$SEWAGE_WANT"
expect "the tank's fluid" "$SW_TANK" industrialforegoing:sewage
expect "the capability's fluid" "$SW_CAP_FLUID" industrialforegoing:sewage
expect "the capability's amount" "$SW_CAP_MB" "$SEWAGE_WANT"
expect "the FE the attempt spends (10 * (1 + 1))" "$SW_ENERGY" 9980
echo "  one cow: $SW_TANK_MB/$SW_TANK_CAP mB, capability $SW_CAP_FLUID $SW_CAP_MB mB, 20 FE"

echo "== DM: the composter turns 1,000 mB of sewage into one fertilizer =="
# The fill path is the block entity's own `fluids` compound (a mod fluid has no insert path), and
# the declared capability is the oracle. 100 ticks at 40 FE a tick make one fertilizer.
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:cow]" >/dev/null
place_any "$CMPX" 101 0 "$COMPOSTER_ID"
sway "$CMPX" 101 0 energy 10000
sway "$CMPX" 101 0 sewage 1000
sway "$CMPX" 101 0 progress 0
ctl wait 4 >/dev/null
sw_info "$CMPX" 101 0
expect "the block" "$SW_MACHINE" "Sewage Composter"
expect "the tank" "$SW_TANK_MB" 1000
expect "the capability's amount" "$SW_CAP_MB" 1000
expect "the output before the run" "$SW_OUTPUT" empty
DM_T0=$SW_T
# The setter and the first readout are separate commands: on a loaded box the bar may already have
# risen a few ticks before the readout, so assert the exact 40 FE/tick over the ticks that remain,
# from this readout's own buffer and progress — not a hardcoded end buffer that races the harness.
DM_E0=$SW_ENERGY
DM_P0=$SW_PROGRESS
DM_DUE=$(( (100 - DM_P0) * 40 ))
ctl wait 130 >/dev/null
sw_info "$CMPX" 101 0
DM_TICKS=$((SW_T - DM_T0))
[ "$DM_TICKS" -ge 100 ] || fail "the operation took $DM_TICKS ticks, expected at least 100"
expect "the FE the remaining $((100 - DM_P0)) ticks take (40 a tick)" "$SW_ENERGY" "$((DM_E0 - DM_DUE))"
expect "the tank after one operation" "$SW_TANK_MB" 0
expect "the capability's amount after one operation" "$SW_CAP_MB" 0
expect "the output" "$SW_OUTPUT" "1x industrialforegoing:fertilizer"
expect "the bar after the run" "$SW_PROGRESS" 0
echo "  $DM_TICKS ticks, 4,000 FE and 1,000 mB for $(echo "$SW_OUTPUT" | tr -d "'")"

echo "== DN: the plant fertilizer bonemeals the crop behind it for one fertilizer and 1,000 FE =="
PF_ID=industrialforegoing:plant_fertilizer
PFX=324
PFX2=327
PF_T=0

pf_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((PFX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$PFX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the plant fertilizer arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((PFX - 4)) 100 -4 $((PFX2 + 4)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((PFX - 4)) 101 -4 $((PFX2 + 4)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((PFX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the End transfer"
    [ "$(block_name "$PFX" 100 0)" = "minecraft:stone" ] || fail "the plant fertilizer arena floor is not stone"
}

# One machine command at X Y Z with the same typed arguments the other machines use.
pfay() { # pfay X Y Z SUB [ARGS...]
    local x=$1 y=$2 z=$3 sub=$4
    shift 4
    say "industrialforegoing $sub $x $y $z${*:+ $*}"
}

# The newest `/industrialforegoing info` line of this machine, newer than the last assertion.
pf_info() { # pf_info X Y Z
    local x=$1 y=$2 z=$3 pattern='\[CHAT\] Plant Fertilizer at ' line="" best="" best_t=-999999 t cand source attempt
    for attempt in $(seq 1 90); do
        say "industrialforegoing info $x $y $z"
        ctl wait 2 >/dev/null
        sleep 0.2
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 600 | grep -E "$pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Plant Fertilizer at " | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$PF_T" ]; then
            line=$best
            break
        fi
    done
    PF_T=$best_t
    PF_LINE=$line
    [ -n "$PF_LINE" ] || fail "no fresh /industrialforegoing info reply for a plant fertilizer"
    eval "$(python3 "$PORT/tools/parse_plantfert.py" "$PF_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the plant fertilizer info line did not parse: $PF_LINE"
    echo "  $PF_LINE" >&2
}

# `data get block <pos> age` is refused at this pin for a block without a block entity
# ("The target block is not a block entity"), so the crop's age comes from `ctl block`'s own state
# string (`minecraft:cocoa[age=0,facing=west]`). The machine's item count still uses `data get`,
# since a mod block entity does answer it.
crop_age() { # crop_age X Y Z
    local state
    state=$(ctl block "$1" "$2" "$3" | jq -r '.state // empty')
    sed -n 's/.*age=\([0-9][0-9]*\).*/\1/p' <<<"$state"
}

item_count() { # item_count X Y Z SLOT
    local raw
    raw=$(ctl command "data get block $1 $2 $3 Items[$4].count" | jq -r '.chat[0] // empty')
    # The reply is "X, Y, Z has the following block data: N" — the count is after the prefix.
    sed -n 's/.*block data: \([0-9][0-9]*\).*/\1/p' <<<"$raw"
}

pf_arena
place_any "$PFX" 101 0 "$PF_ID"
place_any "$PFX2" 101 0 "$PF_ID"
pf_info "$PFX" 101 0
expect "the block" "$(block_name "$PFX" 101 0)" "$PF_ID"
expect "the facing" "$PF_FACING" west
expect "the pointed block" "$PF_PX" "$((PFX + 1))"
expect "the input" "$PF_INPUT" empty
ctl command "execute in minecraft:the_end run setblock $((PFX+1)) 101 0 minecraft:cocoa[age=0,facing=west]" >/dev/null
ctl command "execute in minecraft:the_end run setblock $((PFX2+1)) 101 0 minecraft:cocoa[age=0,facing=west]" >/dev/null
ctl wait 4 >/dev/null
expect "the crop's age before" "$(crop_age $((PFX+1)) 101 0)" 0
expect "the counterfactual crop's age before" "$(crop_age $((PFX2+1)) 101 0)" 0

# Counterfactual: an equally powered box with no fertilizer leaves its crop untouched.
pfay "$PFX2" 101 0 energy 10000
pfay "$PFX2" 101 0 progress 50
pfay "$PFX" 101 0 progress 50
ctl wait 6 >/dev/null
pf_info "$PFX2" 101 0
expect "the no-fertilizer input" "$PF_INPUT" empty
expect "the no-fertilizer crop's age" "$(crop_age $((PFX2+1)) 101 0)" 0
expect "the no-fertilizer FE" "$PF_ENERGY" 10000
echo "  no fertilizer: the crop stays at age 0 and the buffer keeps 10000 FE"

# One fertilizer, one forced bar: age 0 -> 1, one consumed, 1,000 FE spent.
ctl command "item replace block $PFX 101 0 container.0 with industrialforegoing:fertilizer 1" >/dev/null
ctl wait 4 >/dev/null
expect "the input before the attempt" "$(item_count "$PFX" 101 0 0)" 1
pfay "$PFX" 101 0 energy 10000
pfay "$PFX" 101 0 progress 1
ctl wait 6 >/dev/null
# Read the machine first: its own line carries the bar and the pointed crop's age in one snapshot,
# before the bar falls further. Then assert the two vanilla `data get` reads the brief names.
pf_info "$PFX" 101 0
WANT_AGE=1
if [ "$SELFTEST" = plantfert ]; then
    echo "(selftest: asserting the crop advanced two ages, not one)"
    WANT_AGE=2
fi
expect "the crop's age in the machine readout" "$PF_CROP_AGE" "$WANT_AGE"
expect "the FE one operation spends (PlantFertilizerConfig.powerPerOperation)" "$PF_ENERGY" 9000
# The bar keeps falling while the readouts are fetched, so assert the branch, not a frozen tick:
# 1..12 is floor(50 x 0.25) counting down; 25 or 50 would be the finished/idle branches.
[ "$PF_PROGRESS" -ge 1 ] && [ "$PF_PROGRESS" -le 12 ] \
    || fail "the cooldown after a crop that can grow again is $PF_PROGRESS, expected 1..12"
PF_AGE=$(crop_age $((PFX+1)) 101 0)
expect "the crop's exact age step" "$PF_AGE" "$WANT_AGE"
# `data get … Items[0].count` has no entry once the stack is gone, so read the input back from the
# machine's own parsed `info` line: `empty` is exactly a count of zero.
pf_info "$PFX" 101 0
expect "the fertilizer consumed" "$PF_INPUT" empty
echo "  one fertilizer: crop age 0 -> $PF_AGE, input 1 -> consumed, 1000 FE, floor(50*0.25) bar"

echo "== DO: the plant gatherer harvests the mature crop behind it for 400 FE =="
PG_ID=industrialforegoing:plant_gatherer
PGX=330
PGX2=333
PG_T=0

pg_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((PGX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$PGX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the plant gatherer arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((PGX - 4)) 100 -4 $((PGX2 + 4)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((PGX - 4)) 101 -4 $((PGX2 + 4)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((PGX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the End transfer"
    [ "$(block_name "$PGX" 100 0)" = "minecraft:stone" ] || fail "the plant gatherer arena floor is not stone"
}

pgay() { # pgay X Y Z SUB [ARGS...]
    local x=$1 y=$2 z=$3 sub=$4
    shift 4
    say "industrialforegoing $sub $x $y $z${*:+ $*}"
}

pg_info() { # pg_info X Y Z
    local x=$1 y=$2 z=$3 pattern='\[CHAT\] Plant Gatherer at ' line="" best="" best_t=-999999 t cand source attempt
    for attempt in $(seq 1 90); do
        say "industrialforegoing info $x $y $z"
        ctl wait 2 >/dev/null
        sleep 0.2
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 600 | grep -E "$pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Plant Gatherer at " | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$PG_T" ]; then
            line=$best
            break
        fi
    done
    PG_T=$best_t
    PG_LINE=$line
    [ -n "$PG_LINE" ] || fail "no fresh /industrialforegoing info reply for a plant gatherer"
    eval "$(python3 "$PORT/tools/parse_plantgather.py" "$PG_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the plant gatherer info line did not parse: $PG_LINE"
    echo "  $PG_LINE" >&2
}

# `data get block <pos> Items` is the game's own container view; the machine's block entity answers
# it (a plain crop cell does not, which is why the crop's state comes from `ctl block`).
pg_items() { # pg_items X Y Z
    ctl command "data get block $1 $2 $3 Items" | jq -r '.chat[0] // empty'
}

pg_arena
place_any "$PGX" 101 0 "$PG_ID"
place_any "$PGX2" 101 0 "$PG_ID"
pg_info "$PGX" 101 0
expect "the block" "$(block_name "$PGX" 101 0)" "$PG_ID"
expect "the facing" "$PG_FACING" west
expect "the pointed block" "$PG_PX" "$((PGX + 1))"
expect "the output before" "$PG_OUTPUT" empty

# A mature `CropBlock` (wheat at its last age) behind the first machine; an immature one behind the
# second. The second is the fail-capable counterfactual: an immature crop is not a recollectable.
ctl command "execute in minecraft:the_end run setblock $((PGX + 1)) 101 0 minecraft:wheat[age=7]" >/dev/null
ctl command "execute in minecraft:the_end run setblock $((PGX2 + 1)) 101 0 minecraft:wheat[age=2]" >/dev/null
ctl wait 4 >/dev/null
expect "the mature crop's age before" "$(crop_age $((PGX + 1)) 101 0)" 7
expect "the immature crop's age before" "$(crop_age $((PGX2 + 1)) 101 0)" 2

# Counterfactual first: force one bar on the immature box. Nothing is harvested, nothing is spent.
pgay "$PGX2" 101 0 energy 10000
pgay "$PGX2" 101 0 progress 1
ctl wait 6 >/dev/null
pg_info "$PGX2" 101 0
expect "the immature crop's age after" "$(crop_age $((PGX2 + 1)) 101 0)" 2
expect "the immature machine's FE" "$PG_ENERGY" 10000
expect "the immature machine's output" "$PG_OUTPUT" empty
echo "  immature crop behind the other box: output empty, 10000 FE untouched"

# One forced bar on the mature box: one harvest, the crop's own drops in the output, 400 FE spent.
# Prime both fields with the world frozen so no tick can spend the FE or fall the bar between the
# two writes; the single stepped tick is the one harvest. The bar is then read in that same tick,
# because the 12-tick cooldown expires while `pg_info` retries (it read 35/40 = the idle 40 bar).
ctl command "tick freeze" >/dev/null
pgay "$PGX" 101 0 energy 10000
pgay "$PGX" 101 0 progress 1
ctl command "tick step 1" >/dev/null
pg_info "$PGX" 101 0
ctl command "tick unfreeze" >/dev/null
expect "the FE one harvest spends (PlantGathererConfig.powerPerOperation)" "$PG_ENERGY" 9600
[ "$PG_PROGRESS" -ge 1 ] && [ "$PG_PROGRESS" -le 12 ] \
    || fail "the cooldown after a harvest is $PG_PROGRESS, expected 1..12 (floor(40*0.3))"
PG_ITEMS=$(pg_items "$PGX" 101 0)
echo "  Items: $PG_ITEMS"
PG_IDS=$(echo "$PG_ITEMS" | grep -o 'id: "[^"]*"' | sed 's/id: //' | tr '\n' ' ')
expect "the harvested ids" "$PG_IDS" '"minecraft:wheat" "minecraft:wheat_seeds" '
WANT_WHEAT=1
if [ "$SELFTEST" = plantgather ]; then
    echo "(selftest: asserting two wheat came out, not one)"
    WANT_WHEAT=2
fi
# The wheat itself is one per the crop loot table; its seeds are a binomial roll
# (extra 3, p 0.5714286) the game re-rolls each run, so the exact count there is
# the table's own 1..3 range rather than a number the game does not promise.
expect "the exact harvested wheat count" \
    "$(python3 "$PORT/tools/parse_plantgather.py" --count "$PG_ITEMS" minecraft:wheat)" \
    "$WANT_WHEAT"
PG_SEEDS=$(python3 "$PORT/tools/parse_plantgather.py" --count "$PG_ITEMS" minecraft:wheat_seeds)
[ "$PG_SEEDS" -ge 1 ] && [ "$PG_SEEDS" -le 3 ] \
    || fail "the wheat seed count is $PG_SEEDS, expected the loot table's 1..3"
# `data get block <crop> age` is refused for a block without a block entity, so the post-harvest
# state comes from `ctl block`: the recollectable removed the crop, leaving air and no `age`.
PG_STATE=$(ctl block "$((PGX + 1))" 101 0 | jq -r '.state // .name // empty')
echo "  the harvested cell: $PG_STATE"
case "$PG_STATE" in
    *age=*) fail "the harvested crop still has an age: $PG_STATE" ;;
esac
[ "$(block_name "$((PGX + 1))" 101 0)" = "minecraft:air" ] \
    || fail "the harvested cell is not air: $(block_name "$((PGX + 1))" 101 0)"
echo "  one harvest: wheat x1 and seeds x1 in the output, crop removed, 400 FE, floor(40*0.3) bar"

echo "== DP: the plant sower plants one seed two blocks above, for 1000 FE =="
PS_ID=industrialforegoing:plant_sower
PSX=340
PSX2=343
PS_T=0

ps_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((PSX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$PSX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the plant sower arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((PSX - 4)) 100 -4 $((PSX2 + 4)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((PSX - 4)) 101 -4 $((PSX2 + 4)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((PSX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the sower arena transfer"
    [ "$(block_name "$PSX" 100 0)" = "minecraft:stone" ] || fail "the plant sower arena floor is not stone"
}

psay() { # psay X Y Z SUB [ARGS...]
    local x=$1 y=$2 z=$3 sub=$4
    shift 4
    say "industrialforegoing $sub $x $y $z${*:+ $*}"
}

ps_info() { # ps_info X Y Z
    local x=$1 y=$2 z=$3 pattern='\[CHAT\] Plant Sower at ' line="" best="" best_t=-999999 t cand source attempt
    for attempt in $(seq 1 90); do
        say "industrialforegoing info $x $y $z"
        ctl wait 2 >/dev/null
        sleep 0.2
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 600 | grep -E "$pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Plant Sower at " | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$PS_T" ]; then
            line=$best
            break
        fi
    done
    PS_T=$best_t
    PS_LINE=$line
    [ -n "$PS_LINE" ] || fail "no fresh /industrialforegoing info reply for a plant sower"
    eval "$(python3 "$PORT/tools/parse_plantsower.py" "$PS_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the plant sower info line did not parse: $PS_LINE"
    echo "  $PS_LINE" >&2
}

# One-shot readout while the world is frozen (the generator phases' pattern):
# game time does not advance, so the newest line is the reply to the command
# just sent. The powered-miss leg below needs it: from progress 1 the miss
# fires next tick and a second miss follows ~17 ticks later, inside one slow
# unfrozen info roundtrip under campaign load (measured FE 9960, not 9980).
ps_info_frozen() { # ps_info_frozen X Y Z
    local x=$1 y=$2 z=$3 cand="" best="" best_t=-999999 t source
    say "industrialforegoing info $x $y $z"
    sleep 1
    for source in logs messages; do
        if [ "$source" = logs ]; then
            cand=$(ctl logs --lines 600 | grep -E '\[CHAT\] Plant Sower at ' | tail -1 | sed 's/^.*\[CHAT\] //' || true)
        else
            cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Plant Sower at " | head -1 || true)
        fi
        [ -n "$cand" ] || continue
        t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
        [ -n "$t" ] || continue
        if [ "$t" -ge "$best_t" ]; then
            best=$cand
            best_t=$t
        fi
    done
    PS_T=$best_t
    PS_LINE=$best
    [ -n "$PS_LINE" ] || fail "no /industrialforegoing info reply for a plant sower while frozen"
    eval "$(python3 "$PORT/tools/parse_plantsower.py" "$PS_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the plant sower info line did not parse: $PS_LINE"
    echo "  $PS_LINE" >&2
}

ps_state() { # ps_state X Y Z
    ctl block "$1" "$2" "$3" | jq -r '.state // .name // empty'
}

ps_arena
place_any "$PSX" 101 0 "$PS_ID"
place_any "$PSX2" 101 0 "$PS_ID"
ps_info "$PSX" 101 0
expect "the plant sower block" "$(block_name "$PSX" 101 0)" "$PS_ID"
expect "the plant sower facing" "$PS_FACING" west
# `RangeType.TOP_UP` at range 0: the target is two blocks up, the soil one up.
expect "the pointed cell" "$PS_PY" "$((101 + 2))"
ctl command "execute in minecraft:the_end run setblock $PSX 102 0 minecraft:farmland" >/dev/null
ctl command "execute in minecraft:the_end run setblock $PSX2 102 0 minecraft:farmland" >/dev/null
# Vanilla farmland with no crop above and no water within four blocks turns back
# to dirt on a random tick; the setup below takes long enough (a few seconds of
# slow ctl round trips) that run 51041189452 lost the soil before the first
# assertion. One water source between the two sowers hydrates both farmlands
# so the soil is deterministic; it cannot reach the seed cells two blocks up.
ctl command "execute in minecraft:the_end run setblock $((PSX + 1)) 102 0 minecraft:water" >/dev/null
ctl wait 4 >/dev/null
ctl command "item replace block $PSX 101 0 container.0 with minecraft:wheat_seeds 1" >/dev/null
ctl wait 4 >/dev/null
expect "the seed before" "$(item_count "$PSX" 101 0 0)" 1
expect "the cell before planting" "$(ps_state "$PSX" 103 0)" minecraft:air
expect "the soil before planting" "$(block_name "$PSX" 102 0)" minecraft:farmland

psay "$PSX" 101 0 energy 10000
psay "$PSX" 101 0 progress 1
# The plant's cooldown is only floor(40 * 0.2) = 8 ticks, shorter than the slow
# `ctl block` / `data get` reads that follow: read the exact FE first, with a
# two-tick wait so only the one forced attempt can have run (the next attempt
# would be a powered miss and would spend the extra 20 FE).
ctl wait 2 >/dev/null
ps_info "$PSX" 101 0
expect "the FE one sowing spends (PlantSowerConfig.powerPerOperation)" "$PS_ENERGY" 9000
[ "$PS_PROGRESS" -ge 1 ] && [ "$PS_PROGRESS" -le 8 ] \
    || fail "the cooldown after a sowing is $PS_PROGRESS, expected 1..8 (floor(40*0.2))"
expect "the input in the readout" "$PS_INPUT" empty
WANT_CROP=minecraft:wheat[age=0]
if [ "$SELFTEST" = plantsower ]; then
    echo "(selftest: asserting an age-1 wheat was planted, not age-0)"
    WANT_CROP=minecraft:wheat[age=1]
fi
expect "the planted cell state (wheat default state)" "$(ps_state "$PSX" 103 0)" "$WANT_CROP"
expect "the soil after planting" "$(block_name "$PSX" 102 0)" minecraft:farmland
expect "the input consumed" "$(python3 "$PORT/tools/parse_plantsower.py" --count "$(ctl command "data get block $PSX 101 0 Items" | jq -r '.chat[0] // empty')" minecraft:wheat_seeds)" 0
echo "  one seed: wheat[age=0] two blocks up, the seed consumed, 1000 FE, floor(40*0.2) bar"

# The artefact's powered miss: `WorkAction(0.4, powerPerOperation / 50)` spends 20 FE even with
# an empty input, and leaves the soil and the cell as they were (brief's "FE untouched" applies
# only to the uncharged-buffer case below).
ctl command "tick freeze" >/dev/null
psay "$PSX2" 101 0 energy 10000
psay "$PSX2" 101 0 progress 1
ctl command "tick step 1" >/dev/null
ps_info_frozen "$PSX2" 101 0
expect "the FE a powered miss spends (powerPerOperation / 50)" "$PS_ENERGY" 9980
expect "the powered miss input" "$PS_INPUT" empty
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
expect "the empty input leaves the cell air" "$(ps_state "$PSX2" 103 0)" minecraft:air
expect "the empty input leaves the soil farmland" "$(block_name "$PSX2" 102 0)" minecraft:farmland
echo "  empty input with power: cell and soil untouched, 20 FE spent, floor(40*0.4) bar"

# The uncharged buffer: `WorkAction(1, 0)` — nothing planted and no FE spent.
ctl command "tick freeze" >/dev/null
psay "$PSX2" 101 0 energy 0
psay "$PSX2" 101 0 progress 1
ctl command "tick step 1" >/dev/null
ps_info_frozen "$PSX2" 101 0
expect "the uncharged buffer spends nothing" "$PS_ENERGY" 0
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
expect "the unpowered cell stays air" "$(ps_state "$PSX2" 103 0)" minecraft:air
expect "the unpowered soil stays farmland" "$(block_name "$PSX2" 102 0)" minecraft:farmland
echo "  empty input with no power: farmland and FE untouched"

echo "== DQ: the fluid placer writes one bucket for 1000 FE, an empty tank writes nothing =="
FP_ID=industrialforegoing:fluid_placer
FPX=350
FPX2=353
FP_T=0

fp_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FPX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$FPX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the fluid placer arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((FPX - 4)) 100 -4 $((FPX2 + 4)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((FPX - 4)) 101 -4 $((FPX2 + 4)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FPX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the fluid placer arena transfer"
    [ "$(block_name "$FPX" 100 0)" = "minecraft:stone" ] || fail "the fluid placer arena floor is not stone"
}

fpsay() { # fpsay X Y Z SUB [ARGS...]
    local x=$1 y=$2 z=$3 sub=$4
    shift 4
    say "industrialforegoing $sub $x $y $z${*:+ $*}"
}

fp_info() { # fp_info X Y Z
    local x=$1 y=$2 z=$3 pattern='\[CHAT\] Fluid Placer at ' line="" best="" best_t=-999999 t cand source attempt
    for attempt in $(seq 1 90); do
        say "industrialforegoing info $x $y $z"
        ctl wait 2 >/dev/null
        sleep 0.2
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 600 | grep -E "$pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Fluid Placer at " | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$FP_T" ]; then
            line=$best
            break
        fi
    done
    FP_T=$best_t
    FP_LINE=$line
    [ -n "$FP_LINE" ] || fail "no fresh /industrialforegoing info reply for a fluid placer"
    eval "$(python3 "$PORT/tools/parse_fluidplacer.py" "$FP_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the fluid placer info line did not parse: $FP_LINE"
    echo "  $FP_LINE" >&2
}

fp_state() { # fp_state X Y Z
    ctl block "$1" "$2" "$3" | jq -r '.state // .name // empty'
}

fp_arena
place_any "$FPX" 101 0 "$FP_ID"
place_any "$FPX2" 101 0 "$FP_ID"
fp_info "$FPX" 101 0
expect "the fluid placer block" "$(block_name "$FPX" 101 0)" "$FP_ID"
expect "the fluid placer facing" "$FP_FACING" west
expect "the pointed cell" "$FP_PX" "$((FPX + 1))"
expect "the pointed cell before" "$(fp_state "$((FPX + 1))" 101 0)" minecraft:air

fpsay "$FPX" 101 0 fluid water 2000
fpsay "$FPX" 101 0 energy 10000
fpsay "$FPX" 101 0 progress 1
ctl wait 2 >/dev/null
# The cooldown is floor(100 * 1) = 100 ticks, far longer than the read chain; read the exact FE
# and tank first, then the cell, so a later attempt cannot muddy the numbers.
fp_info "$FPX" 101 0
expect "the FE one placement spends (FluidPlacerConfig.powerPerOperation)" "$FP_ENERGY" 9000
expect "the mB one placement drains (FluidType.BUCKET_VOLUME)" "$FP_MB" 1000
[ "$FP_PROGRESS" -ge 1 ] && [ "$FP_PROGRESS" -le 100 ] \
    || fail "the cooldown after a placement is $FP_PROGRESS, expected 1..100"
WANT_FLUID=minecraft:water
if [ "$SELFTEST" = fluidplacer ]; then
    echo "(selftest: asserting lava was placed, not water)"
    WANT_FLUID=minecraft:lava
fi
expect "the fluid written at the pointed cell" "$(block_name "$((FPX + 1))" 101 0)" "$WANT_FLUID"
echo "  one bucket: water at the pointed cell, tank 2000 -> 1000 mB, 1000 FE, floor(100 * 1) bar"

# The empty tank: `WorkAction(1, 0)` — the cell stays air and the buffer and tank keep their values.
fpsay "$FPX2" 101 0 fluid water 0
fpsay "$FPX2" 101 0 energy 10000
fpsay "$FPX2" 101 0 progress 1
ctl wait 2 >/dev/null
expect "the empty tank leaves the cell air" "$(fp_state "$((FPX2 + 1))" 101 0)" minecraft:air
fp_info "$FPX2" 101 0
expect "the empty tank spends no FE" "$FP_ENERGY" 10000
expect "the empty tank stays empty" "$FP_MB" 0
echo "  empty tank: cell stays air, FE and tank untouched"

echo "== DR: the block placer places one block for 1000 FE, an empty input writes nothing =="
BP_ID=industrialforegoing:block_placer
BPX=360
BPX2=363
BP_T=0

bp_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((BPX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$BPX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the block placer arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((BPX - 4)) 100 -4 $((BPX2 + 4)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((BPX - 4)) 101 -4 $((BPX2 + 4)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((BPX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the block placer arena transfer"
    [ "$(block_name "$BPX" 100 0)" = "minecraft:stone" ] || fail "the block placer arena floor is not stone"
}

bpsay() { # bpsay X Y Z SUB [ARGS...]
    local x=$1 y=$2 z=$3 sub=$4
    shift 4
    say "industrialforegoing $sub $x $y $z${*:+ $*}"
}

bp_info() { # bp_info X Y Z
    local x=$1 y=$2 z=$3 pattern='\[CHAT\] Block Placer at ' line="" best="" best_t=-999999 t cand source attempt
    for attempt in $(seq 1 90); do
        say "industrialforegoing info $x $y $z"
        ctl wait 2 >/dev/null
        sleep 0.2
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 600 | grep -E "$pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Block Placer at " | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$BP_T" ]; then
            line=$best
            break
        fi
    done
    BP_T=$best_t
    BP_LINE=$line
    [ -n "$BP_LINE" ] || fail "no fresh /industrialforegoing info reply for a block placer"
    eval "$(python3 "$PORT/tools/parse_blockplacer.py" "$BP_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the block placer info line did not parse: $BP_LINE"
    echo "  $BP_LINE" >&2
}

bp_arena
place_any "$BPX" 101 0 "$BP_ID"
place_any "$BPX2" 101 0 "$BP_ID"
bp_info "$BPX" 101 0
expect "the block placer block" "$(block_name "$BPX" 101 0)" "$BP_ID"
expect "the block placer facing" "$BP_FACING" west
expect "the pointed cell" "$BP_PX" "$((BPX + 1))"
expect "the pointed cell before" "$(block_name "$((BPX + 1))" 101 0)" minecraft:air

# `SidedInventoryComponent("input", …, 3 * 6, 0)`: 18 slots; put one stone in slot 0 through the
# command path (the pin's `item replace block … container.0`), then force one bar.
ctl command "execute in minecraft:the_end run item replace block $BPX 101 0 container.0 with minecraft:stone 1" >/dev/null
ctl wait 4 >/dev/null
bp_info "$BPX" 101 0
expect "the input before" "$BP_INPUT" "1x minecraft:stone"
bpsay "$BPX" 101 0 energy 10000
bpsay "$BPX" 101 0 progress 1
ctl wait 2 >/dev/null
# The 100-tick cooldown is far longer than the read chain; read the FE first, then the cell.
bp_info "$BPX" 101 0
expect "the FE one placement spends (BlockPlacerConfig.powerPerOperation)" "$BP_ENERGY" 9000
[ "$BP_PROGRESS" -ge 1 ] && [ "$BP_PROGRESS" -le 100 ] \
    || fail "the cooldown after a placement is $BP_PROGRESS, expected 1..100"
expect "the input consumed" "$BP_INPUT" empty
WANT_BLOCK=minecraft:stone
if [ "$SELFTEST" = blockplacer ]; then
    echo "(selftest: asserting dirt was placed, not stone)"
    WANT_BLOCK=minecraft:dirt
fi
expect "the block written at the pointed cell" "$(block_name "$((BPX + 1))" 101 0)" "$WANT_BLOCK"
echo "  one block: stone at the pointed cell, the input consumed, 1000 FE, floor(100 * 1) bar"

# The empty input: `WorkAction(1, 0)` — the cell stays air and the buffer keeps its charge.
bpsay "$BPX2" 101 0 energy 10000
bpsay "$BPX2" 101 0 progress 1
ctl wait 2 >/dev/null
expect "the empty input leaves the cell air" "$(block_name "$((BPX2 + 1))" 101 0)" minecraft:air
bp_info "$BPX2" 101 0
expect "the empty input spends no FE" "$BP_ENERGY" 10000
expect "the empty input stays empty" "$BP_INPUT" empty
echo "  empty input: cell stays air, FE and input untouched"

echo "== DS: the block breaker breaks one block for 1000 FE, an empty cell leaves everything untouched =="
BB_ID=industrialforegoing:block_breaker
BBX=370
BBX2=373
BB_T=0

bb_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((BBX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$BBX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the block breaker arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((BBX - 4)) 100 -4 $((BBX2 + 4)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((BBX - 4)) 101 -4 $((BBX2 + 4)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((BBX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the block breaker arena transfer"
    [ "$(block_name "$BBX" 100 0)" = "minecraft:stone" ] || fail "the block breaker arena floor is not stone"
}

bbsay() { # bbsay X Y Z SUB [ARGS...]
    local x=$1 y=$2 z=$3 sub=$4
    shift 4
    say "industrialforegoing $sub $x $y $z${*:+ $*}"
}

bb_info() { # bb_info X Y Z
    local x=$1 y=$2 z=$3 pattern='\[CHAT\] Block Breaker at ' line="" best="" best_t=-999999 t cand source attempt
    for attempt in $(seq 1 90); do
        say "industrialforegoing info $x $y $z"
        ctl wait 2 >/dev/null
        sleep 0.2
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 600 | grep -E "$pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Block Breaker at " | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$BB_T" ]; then
            line=$best
            break
        fi
    done
    BB_T=$best_t
    BB_LINE=$line
    [ -n "$BB_LINE" ] || fail "no fresh /industrialforegoing info reply for a block breaker"
    eval "$(python3 "$PORT/tools/parse_blockbreaker.py" "$BB_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the block breaker info line did not parse: $BB_LINE"
    echo "  $BB_LINE" >&2
}

bb_items() { # bb_items X Y Z
    ctl command "data get block $1 $2 $3 Items" | jq -r '.chat[0] // empty'
}

bb_arena
place_any "$BBX" 101 0 "$BB_ID"
place_any "$BBX2" 101 0 "$BB_ID"
bb_info "$BBX" 101 0
expect "the block breaker block" "$(block_name "$BBX" 101 0)" "$BB_ID"
expect "the block breaker facing" "$BB_FACING" west
expect "the pointed cell" "$BB_PX" "$((BBX + 1))"
expect "the output before" "$BB_OUTPUT" empty

# The artefact's `RangeType.BEHIND` works the cell opposite `facing`: stone, one block above the floor.
ctl command "execute in minecraft:the_end run setblock $((BBX + 1)) 101 0 minecraft:stone" >/dev/null
ctl wait 3 >/dev/null
expect "the pointed cell before" "$(block_name "$((BBX + 1))" 101 0)" minecraft:stone

bbsay "$BBX" 101 0 energy 10000
bbsay "$BBX" 101 0 progress 1
ctl wait 2 >/dev/null
# The 100-tick cooldown is far longer than the read chain; read the FE first, then the cell.
bb_info "$BBX" 101 0
expect "the FE one break spends (BlockBreakerConfig.powerPerOperation)" "$BB_ENERGY" 9000
[ "$BB_PROGRESS" -ge 1 ] && [ "$BB_PROGRESS" -le 100 ] \
    || fail "the cooldown after a break is $BB_PROGRESS, expected 1..100"
expect "the broken cell" "$(block_name "$((BBX + 1))" 101 0)" minecraft:air
BB_ITEMS=$(bb_items "$BBX" 101 0)
echo "  Items: $BB_ITEMS"
BB_SLOT0=$(python3 "$PORT/tools/parse_blockbreaker.py" --slot0 "$BB_ITEMS")
BB_SLOT0_ID=${BB_SLOT0%%|*}
BB_SLOT0_COUNT=${BB_SLOT0##*|}
WANT_DROP=minecraft:stone
if [ "$SELFTEST" = blockbreaker ]; then
    echo "(selftest: asserting dirt was routed into container.0, not stone)"
    WANT_DROP=minecraft:dirt
fi
expect "the drop id in container.0" "$BB_SLOT0_ID" "$WANT_DROP"
expect "the drop count in container.0" "$BB_SLOT0_COUNT" 1
echo "  one block: air at the pointed cell, one $WANT_DROP in container.0, 1000 FE, floor(100 * 1) bar"

# The empty cell: `WorkAction(1, 0)` — the buffer, the cell and the output keep their values.
bbsay "$BBX2" 101 0 energy 10000
bbsay "$BBX2" 101 0 progress 1
ctl wait 2 >/dev/null
expect "the empty cell stays air" "$(block_name "$((BBX2 + 1))" 101 0)" minecraft:air
bb_info "$BBX2" 101 0
expect "the empty cell spends no FE" "$BB_ENERGY" 10000
expect "the empty cell keeps the output empty" "$BB_OUTPUT" empty
echo "  empty cell: cell air, FE and output untouched"

echo "== DT: the fluid collector clears a source and fills its tank for 1000 FE, an empty cell stays untouched =="
FC_ID=industrialforegoing:fluid_collector
FCX=380
FCX2=384
FC_T=0

fc_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FCX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$FCX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the fluid collector arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((FCX - 4)) 100 -4 $((FCX2 + 4)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((FCX - 4)) 101 -4 $((FCX2 + 4)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    # A one-cell stone basin around each pointed cell: the water source cannot flow away before
    # the machine clears it, and the cleared cell stays air instead of being refilled by a flow.
    local bx
    for bx in $((FCX + 1)) $((FCX2 + 1)); do
        ctl command "execute in minecraft:the_end run fill $bx 101 -1 $((bx + 1)) 101 1 minecraft:stone" >/dev/null
        ctl command "execute in minecraft:the_end run setblock $bx 101 0 minecraft:air" >/dev/null
    done
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FCX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the fluid collector arena transfer"
    [ "$(block_name "$FCX" 100 0)" = "minecraft:stone" ] || fail "the fluid collector arena floor is not stone"
}

fcsay() { # fcsay X Y Z SUB [ARGS...]
    local x=$1 y=$2 z=$3 sub=$4
    shift 4
    say "industrialforegoing $sub $x $y $z${*:+ $*}"
}

fc_info() { # fc_info X Y Z
    local x=$1 y=$2 z=$3 pattern='\[CHAT\] Fluid Collector at ' line="" best="" best_t=-999999 t cand source attempt
    for attempt in $(seq 1 90); do
        say "industrialforegoing info $x $y $z"
        ctl wait 2 >/dev/null
        sleep 0.2
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 600 | grep -E "$pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Fluid Collector at " | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$FC_T" ]; then
            line=$best
            break
        fi
    done
    FC_T=$best_t
    FC_LINE=$line
    [ -n "$FC_LINE" ] || fail "no fresh /industrialforegoing info reply for a fluid collector"
    eval "$(python3 "$PORT/tools/parse_fluidcollector.py" "$FC_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the fluid collector info line did not parse: $FC_LINE"
    echo "  $FC_LINE" >&2
}

fc_arena
place_any "$FCX" 101 0 "$FC_ID"
place_any "$FCX2" 101 0 "$FC_ID"
fc_info "$FCX" 101 0
expect "the fluid collector block" "$(block_name "$FCX" 101 0)" "$FC_ID"
expect "the fluid collector facing" "$FC_FACING" west
expect "the pointed cell" "$FC_PX" "$((FCX + 1))"
expect "the tank before" "$FC_MB" 0

# `RangeType.BEHIND` works the cell opposite `facing`: a water source in the basin. The machine
# clears it, forces one bucket into its declared tank and spends exactly 1,000 FE.
ctl command "execute in minecraft:the_end run setblock $((FCX + 1)) 101 0 minecraft:water" >/dev/null
ctl wait 3 >/dev/null
expect "the pointed cell before" "$(block_name "$((FCX + 1))" 101 0)" minecraft:water
fcsay "$FCX" 101 0 energy 10000
fcsay "$FCX" 101 0 progress 1
ctl wait 2 >/dev/null
# The 100-tick cooldown is far longer than the read chain; read the FE and tank first, then the cell.
fc_info "$FCX" 101 0
expect "the FE one collection spends (FluidCollectorConfig.powerPerOperation)" "$FC_ENERGY" 9000
expect "the mB one collection forces (FluidType.BUCKET_VOLUME)" "$FC_MB" 1000
expect "the tank capacity" "$FC_TANK" 16000
[ "$FC_PROGRESS" -ge 1 ] && [ "$FC_PROGRESS" -le 100 ] \
    || fail "the cooldown after a collection is $FC_PROGRESS, expected 1..100"
WANT_FC_FLUID=minecraft:water
if [ "$SELFTEST" = fluidcollector ]; then
    echo "(selftest: asserting lava was collected, not water)"
    WANT_FC_FLUID=minecraft:lava
fi
expect "the fluid id in the tank" "$FC_FLUID" "$WANT_FC_FLUID"
expect "the cleared cell" "$(block_name "$((FCX + 1))" 101 0)" minecraft:air
FC_FLUIDS=$(ctl command "data get block $FCX 101 0 fluids" | jq -r '.chat[0] // empty')
echo "  fluids: $FC_FLUIDS"
FC_SAVED=$(python3 "$PORT/tools/parse_fluidcollector.py" --tank "$FC_FLUIDS")
FC_SAVED_FLUID=${FC_SAVED%%|*}
FC_SAVED_MB=${FC_SAVED##*|}
expect "the block entity's saved fluid" "$FC_SAVED_FLUID" minecraft:water
expect "the block entity's saved mB" "$FC_SAVED_MB" 1000
echo "  one bucket: cell cleared to air, water 1000/16000 mB in the declared tank, 1000 FE, floor(100 * 1) bar"

# The empty cell: `WorkAction(1, 0)` — the cell stays air and the buffer and tank keep their values.
fcsay "$FCX2" 101 0 energy 10000
fcsay "$FCX2" 101 0 progress 1
ctl wait 2 >/dev/null
expect "the empty cell stays air" "$(block_name "$((FCX2 + 1))" 101 0)" minecraft:air
fc_info "$FCX2" 101 0
expect "the empty cell spends no FE" "$FC_ENERGY" 10000
expect "the empty cell keeps the tank empty" "$FC_MB" 0
echo "  empty cell: cell air, FE and tank untouched"

echo "== DU: the fluid sieving machine turns one sand and 100 mB of meat into the declared dust at 40 FE a tick, an empty tank stays untouched =="
FS_ID=industrialforegoing:fluid_sieving_machine
FSX=388
FSX2=392
FS_T=0

fs_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FSX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$FSX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the fluid sieving arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((FSX - 4)) 100 -4 $((FSX2 + 4)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((FSX - 4)) 101 -4 $((FSX2 + 4)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FSX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the fluid sieving arena transfer"
    [ "$(block_name "$FSX" 100 0)" = "minecraft:stone" ] || fail "the fluid sieving arena floor is not stone"
}

fsay() { # fsay X Y Z SUB [ARGS...]
    local x=$1 y=$2 z=$3 sub=$4
    shift 4
    say "industrialforegoing $sub $x $y $z${*:+ $*}"
}

fs_info() { # fs_info X Y Z
    local x=$1 y=$2 z=$3 pattern='\[CHAT\] Fluid Sieving Machine at ' line="" best="" best_t=-999999 t cand source attempt
    for attempt in $(seq 1 90); do
        say "industrialforegoing info $x $y $z"
        ctl wait 2 >/dev/null
        sleep 0.2
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 600 | grep -E "$pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Fluid Sieving Machine at " | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$FS_T" ]; then
            line=$best
            break
        fi
    done
    FS_T=$best_t
    FS_LINE=$line
    [ -n "$FS_LINE" ] || fail "no fresh /industrialforegoing info reply for a fluid sieving machine"
    eval "$(python3 "$PORT/tools/parse_fluidsieving.py" "$FS_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the fluid sieving machine info line did not parse: $FS_LINE"
    echo "  $FS_LINE" >&2
}

fs_arena
place_any "$FSX" 101 0 "$FS_ID"
place_any "$FSX2" 101 0 "$FS_ID"
fs_info "$FSX" 101 0
expect "the fluid sieving machine block" "$(block_name "$FSX" 101 0)" "$FS_ID"
expect "the four-way facing" "$FS_FACING" west
expect "the tank before" "$FS_MB" 0
expect "the output before" "$FS_OUTPUT" empty
expect "the sand before" "$FS_SAND" 0

# `canIncrease()` needs at least 100 mB, a sand slot and output room; each working tick costs
# FluidSievingMachineConfig.powerPerTick = 40 FE on a bar rising to maxProgress = 100.
fsay "$FSX" 101 0 fluid fermented_ore_meat 8000
ctl command "execute in minecraft:the_end run item replace block $FSX 101 0 container.1 with minecraft:sand 1" >/dev/null
ctl wait 2 >/dev/null
fs_info "$FSX" 101 0
expect "the seeded fluid" "$FS_FLUID" industrialforegoing:fermented_ore_meat
expect "the seeded tank" "$FS_MB" 8000
expect "the sand slot" "$FS_SAND" 1

# Force exactly one completion: one tick's 40 FE and progress 99 → the bar reaches 100, onFinish
# runs once, and with the sand spent and the buffer empty no further tick can work.
# Prime both fields with the world frozen so no tick can spend the FE or wipe the bar
# between the two writes; then step exactly one tick, which is the one completion.
ctl command "tick freeze" >/dev/null
fsay "$FSX" 101 0 energy 40
fsay "$FSX" 101 0 progress 99
ctl command "tick step 1" >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
fs_info "$FSX" 101 0
expect "the FE one working tick spends (FluidSievingMachineConfig.powerPerTick)" "$FS_ENERGY" 0
expect "the drain one operation forces (onFinish drainForced 100)" "$FS_MB" 7900
expect "the sand consumed by onFinish" "$FS_SAND" 0
[ "$FS_PROGRESS" -ge 0 ] && [ "$FS_PROGRESS" -le 100 ] \
    || fail "the restarted bar is $FS_PROGRESS, expected 0..100"
expect "the parsed output readout" "$FS_OUTPUT" minecraft:redstone
WANT_FS_DUST="minecraft:redstone|1"
if [ "$SELFTEST" = fluidsieving ]; then
    echo "(selftest: asserting dirt was sieved, not the declared redstone dust)"
    WANT_FS_DUST="minecraft:dirt|1"
fi
FS_ITEMS=$(ctl command "data get block $FSX 101 0 Items" | jq -r '.chat[0] // empty')
echo "  Items: $FS_ITEMS"
FS_SLOT0=$(python3 "$PORT/tools/parse_fluidsieving.py" --slot0 "$FS_ITEMS")
expect "container.0 holds the artefact's declared dust" "$FS_SLOT0" "$WANT_FS_DUST"
echo "  one operation: sand 1 -> 0, tank 8000 -> 7900 mB, buffer 40 -> 0 FE, container.0 = minecraft:redstone x1"

# Counterfactual: the same seeded sand and bar with an empty tank cannot work — nothing is spent,
# nothing is inserted and the bar rests at 0.
ctl command "execute in minecraft:the_end run item replace block $FSX2 101 0 container.1 with minecraft:sand 1" >/dev/null
fsay "$FSX2" 101 0 energy 10000
fsay "$FSX2" 101 0 progress 99
ctl wait 2 >/dev/null
fs_info "$FSX2" 101 0
expect "the empty tank spends no FE" "$FS_ENERGY" 10000
expect "the empty tank keeps the tank empty" "$FS_MB" 0
expect "the empty tank keeps the sand" "$FS_SAND" 1
expect "the empty tank inserts no dust" "$FS_OUTPUT" empty
echo "  empty tank: FE, tank, sand and output untouched"

echo "== DV: the washing factory turns one raw material and 100 mB of meat into 100 mB of raw ore meat at 60 FE a tick; an empty input leaves both tanks and the buffer untouched =="
WF_ID=industrialforegoing:washing_factory
WFX=404
WFX2=408
WF_T=0

wf_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((WFX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$WFX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the washing factory arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((WFX - 4)) 100 -4 $((WFX2 + 4)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((WFX - 4)) 101 -4 $((WFX2 + 4)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((WFX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the washing factory arena transfer"
    [ "$(block_name "$WFX" 100 0)" = "minecraft:stone" ] || fail "the washing factory arena floor is not stone"
}

wfay() { # wfay X Y Z SUB [ARGS...]
    local x=$1 y=$2 z=$3 sub=$4
    shift 4
    say "industrialforegoing $sub $x $y $z${*:+ $*}"
}

wf_info() { # wf_info X Y Z
    local x=$1 y=$2 z=$3 pattern='\[CHAT\] Washing Factory at ' line="" best="" best_t=-999999 t cand source attempt
    for attempt in $(seq 1 90); do
        say "industrialforegoing info $x $y $z"
        ctl wait 2 >/dev/null
        sleep 0.2
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 600 | grep -E "$pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Washing Factory at " | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$WF_T" ]; then
            line=$best
            break
        fi
    done
    WF_T=$best_t
    WF_LINE=$line
    [ -n "$WF_LINE" ] || fail "no fresh /industrialforegoing info reply for a washing factory"
    eval "$(python3 "$PORT/tools/parse_washing.py" "$WF_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the washing factory info line did not parse: $WF_LINE"
    echo "  $WF_LINE" >&2
}

wf_arena
place_any "$WFX" 101 0 "$WF_ID"
place_any "$WFX2" 101 0 "$WF_ID"
wf_info "$WFX" 101 0
expect "the washing factory block" "$(block_name "$WFX" 101 0)" "$WF_ID"
expect "the four-way facing" "$WF_FACING" west
expect "the input tank before" "$WF_INPUT_MB" 0
expect "the output tank before" "$WF_OUTPUT_MB" 0
expect "the input slot before" "$WF_INPUT_ITEM" empty

# `canIncrease()` needs a raw-material slot, at least 100 mB of `meat` and room for another 100 mB
# of output; every working tick costs WashingFactoryConfig.powerPerTick = 60 FE on a bar that rises
# to maxProgress = 100. The declared raw-material tag this package carries is c:raw_materials/iron.
wfay "$WFX" 101 0 fluid meat 8000
ctl command "execute in minecraft:the_end run item replace block $WFX 101 0 container.0 with minecraft:raw_iron 1" >/dev/null
ctl wait 2 >/dev/null
wf_info "$WFX" 101 0
expect "the seeded input tank" "$WF_INPUT_MB" 8000
expect "the seeded raw material" "$WF_INPUT_ITEM" minecraft:raw_iron

# Force exactly one completion: one tick's 60 FE and progress 99 -> the bar reaches 100, onFinish
# runs once, and with the buffer empty and the item spent no further tick can work.
# Prime both fields with the world frozen so no tick can spend the FE or wipe the bar
# between the two writes; then step exactly one tick, which is the one completion.
ctl command "tick freeze" >/dev/null
wfay "$WFX" 101 0 energy 60
wfay "$WFX" 101 0 progress 99
ctl command "tick step 1" >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
wf_info "$WFX" 101 0
expect "the FE one working tick spends (powerPerTick)" "$WF_ENERGY" 0
expect "the drain one operation forces (onFinish drainForced 100)" "$WF_INPUT_MB" 7900
expect "the insert one operation makes (onFinish fillForced 100)" "$WF_OUTPUT_MB" 100
expect "the raw material consumed by onFinish" "$WF_INPUT_ITEM" empty
[ "$WF_PROGRESS" -ge 0 ] && [ "$WF_PROGRESS" -le 100 ] \
    || fail "the restarted bar is $WF_PROGRESS, expected 0..100"

WF_FLUIDS=$(ctl command "data get block $WFX 101 0 fluids" | jq -r '.chat[0] // empty')
echo "  fluids: $WF_FLUIDS"
eval "$(python3 "$PORT/tools/parse_washing.py" --tanks "$WF_FLUIDS")"
expect "the saved input tank fell by the artefact's 100 mB" "$IN" "industrialforegoing:meat|7900"
WANT_WF_OUT="industrialforegoing:raw_ore_meat|100"
if [ "$SELFTEST" = washing ]; then
    echo "(selftest: asserting lava came out, not the artefact's declared raw ore meat)"
    WANT_WF_OUT="industrialforegoing:lava|100"
fi
expect "the saved output tank holds the artefact's declared fluid and amount" "$OUT" "$WANT_WF_OUT"
echo "  one operation: raw iron 1 -> 0, meat 8000 -> 7900 mB, raw_ore_meat 0 -> 100 mB, buffer 60 -> 0 FE"

# Counterfactual: the same seeded tanks and bar with an empty input slot cannot work at all.
wfay "$WFX2" 101 0 fluid meat 8000
wfay "$WFX2" 101 0 energy 10000
wfay "$WFX2" 101 0 progress 99
ctl wait 2 >/dev/null
wf_info "$WFX2" 101 0
expect "the empty input spends no FE" "$WF_ENERGY" 10000
expect "the empty input keeps the meat tank" "$WF_INPUT_MB" 8000
expect "the empty input keeps the output tank empty" "$WF_OUTPUT_MB" 0
expect "the empty input keeps the slot empty" "$WF_INPUT_ITEM" empty
echo "  empty input: FE, both tanks and the slot untouched"

echo "== DW: the fermentation station turns a sealed 4,000 mB tank of raw ore meat into 8,000 mB of fermented ore meat at 40 FE a tick; an empty input leaves the buffer and all three tanks untouched =="
FM_ID=industrialforegoing:fermentation_station
FMX=420
FMX2=424
FM_T=0

fm_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FMX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$FMX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the fermentation arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((FMX - 4)) 100 -4 $((FMX2 + 4)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((FMX - 4)) 101 -4 $((FMX2 + 4)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FMX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the fermentation arena transfer"
    [ "$(block_name "$FMX" 100 0)" = "minecraft:stone" ] || fail "the fermentation arena floor is not stone"
}

fmay() { # fmay X Y Z SUB [ARGS...]
    local x=$1 y=$2 z=$3 sub=$4
    shift 4
    say "industrialforegoing $sub $x $y $z${*:+ $*}"
}

fm_info() { # fm_info X Y Z
    local x=$1 y=$2 z=$3 pattern='\[CHAT\] Fermentation Station at ' line="" best="" best_t=-999999 t cand source attempt
    for attempt in $(seq 1 90); do
        say "industrialforegoing info $x $y $z"
        ctl wait 2 >/dev/null
        sleep 0.2
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 600 | grep -E "$pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Fermentation Station at " | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$FM_T" ]; then
            line=$best
            break
        fi
    done
    FM_T=$best_t
    FM_LINE=$line
    [ -n "$FM_LINE" ] || fail "no fresh /industrialforegoing info reply for a fermentation station"
    eval "$(python3 "$PORT/tools/parse_fermentation.py" "$FM_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the fermentation station info line did not parse: $FM_LINE"
    echo "  $FM_LINE" >&2
}

fm_arena
place_any "$FMX" 101 0 "$FM_ID"
place_any "$FMX2" 101 0 "$FM_ID"
fm_info "$FMX" 101 0
expect "the fermentation station block" "$(block_name "$FMX" 101 0)" "$FM_ID"
expect "the four-way facing" "$FM_FACING" west
expect "the input tank before" "$FM_INPUT_MB" 0
expect "the output tank before" "$FM_OUTPUT_MB" 0
expect "the catalyst tank before" "$FM_CATALYST_MB" 0
expect "the default production X_2" "$FM_PRODUCTION" 0
expect "the default FULL seal" "$FM_SEAL" 0

# `FermentationStationTile.canIncrease()` needs the input sealed: the FULL seal wants the whole
# 4,000 mB tank. Every working tick costs FermentationStationConfig.powerPerTick = 40 FE on a bar
# rising to ticksFor2XProduction = 100. onFinish drains the sealed 4,000 mB and forces 2 x that
# into the declared fermented_ore_meat tank, with no catalyst for X_2.
fmay "$FMX" 101 0 fluid raw_ore_meat 4000
ctl wait 2 >/dev/null
fm_info "$FMX" 101 0
expect "the seeded input tank" "$FM_INPUT_MB" 4000

# Force exactly one completion: one tick's 40 FE and progress 99 -> the bar reaches 100, onFinish
# runs once, and with the buffer empty and the input drained no further tick can work.
# Prime both fields with the world frozen so no tick can spend the FE or wipe the bar
# between the two writes; then step exactly one tick, which is the one completion.
ctl command "tick freeze" >/dev/null
fmay "$FMX" 101 0 energy 40
fmay "$FMX" 101 0 progress 99
ctl command "tick step 1" >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
fm_info "$FMX" 101 0
expect "the FE one working tick spends (powerPerTick)" "$FM_ENERGY" 0
expect "the input drained by onFinish (FULL seal = 4000 mB)" "$FM_INPUT_MB" 0
expect "the output inserted by onFinish (amount 2 x 4000 mB)" "$FM_OUTPUT_MB" 8000
expect "the catalyst untouched by X_2" "$FM_CATALYST_MB" 0
[ "$FM_PROGRESS" -ge 0 ] && [ "$FM_PROGRESS" -le 100 ] \
    || fail "the restarted bar is $FM_PROGRESS, expected 0..100"

FM_FLUIDS=$(ctl command "data get block $FMX 101 0 fluids" | jq -r '.chat[0] // empty')
echo "  fluids: $FM_FLUIDS"
eval "$(python3 "$PORT/tools/parse_fermentation.py" --tanks "$FM_FLUIDS")"
expect "the saved input tank fell by the artefact's field" "$IN" "industrialforegoing:raw_ore_meat|0"
WANT_FM_OUT="industrialforegoing:fermented_ore_meat|8000"
if [ "$SELFTEST" = fermentation ]; then
    echo "(selftest: asserting lava came out, not the artefact's declared fermented ore meat)"
    WANT_FM_OUT="industrialforegoing:lava|8000"
fi
expect "the saved output tank holds the artefact's declared fluid and amount" "$OUT" "$WANT_FM_OUT"
echo "  one operation: raw_ore_meat 4000 -> 0 mB, fermented_ore_meat 0 -> 8000 mB, buffer 40 -> 0 FE"

# Counterfactual: an empty input cannot seal, so the bar resets and nothing is spent or inserted.
fmay "$FMX2" 101 0 energy 10000
fmay "$FMX2" 101 0 progress 99
ctl wait 2 >/dev/null
fm_info "$FMX2" 101 0
expect "the empty input spends no FE" "$FM_ENERGY" 10000
expect "the empty input keeps the input tank empty" "$FM_INPUT_MB" 0
expect "the empty input keeps the output tank empty" "$FM_OUTPUT_MB" 0
expect "the empty input keeps the catalyst tank empty" "$FM_CATALYST_MB" 0
echo "  empty input: FE and all three tanks untouched"

echo "== DX: the magma mycelial generator drains the artefacts 250 mB of lava field at burn start and raises its buffer by exactly its rate (50 FE/t plain, 100 FE/t with one redstone dust it consumes); an empty tank leaves the buffer and tank untouched =="
MG_ID=industrialforegoing:mycelial_magma
MGX=430
MGX2=434
MG_T=0

mg_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((MGX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$MGX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the magma arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((MGX - 4)) 100 -4 $((MGX2 + 4)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((MGX - 4)) 101 -4 $((MGX2 + 4)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((MGX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the magma arena transfer"
    [ "$(block_name "$MGX" 100 0)" = "minecraft:stone" ] || fail "the magma arena floor is not stone"
}

mgay() { # mgay X Y Z SUB [ARGS...]
    local x=$1 y=$2 z=$3 sub=$4
    shift 4
    say "industrialforegoing $sub $x $y $z${*:+ $*}"
}

mg_info() { # mg_info X Y Z
    local x=$1 y=$2 z=$3 pattern='\[CHAT\] Magma Generator at ' line="" best="" best_t=-999999 t cand source attempt
    for attempt in $(seq 1 90); do
        say "industrialforegoing info $x $y $z"
        ctl wait 2 >/dev/null
        sleep 0.2
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 600 | grep -E "$pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Magma Generator at " | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$MG_T" ]; then
            line=$best
            break
        fi
    done
    MG_T=$best_t
    MG_LINE=$line
    [ -n "$MG_LINE" ] || fail "no fresh /industrialforegoing info reply for a magma generator"
    eval "$(python3 "$PORT/tools/parse_magma.py" "$MG_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the magma generator info line did not parse: $MG_LINE"
    echo "  $MG_LINE" >&2
}

# One-shot readout while the world is frozen: game time does not advance, so the newest line is
# the reply to the command just sent (read back after a real-time wait for the chat round trip).
mg_info_frozen() { # mg_info_frozen X Y Z
    local x=$1 y=$2 z=$3 cand="" best="" best_t=-999999 t source
    say "industrialforegoing info $x $y $z"
    sleep 1
    for source in logs messages; do
        if [ "$source" = logs ]; then
            cand=$(ctl logs --lines 600 | grep -E '\[CHAT\] Magma Generator at ' | tail -1 | sed 's/^.*\[CHAT\] //' || true)
        else
            cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Magma Generator at " | head -1 || true)
        fi
        [ -n "$cand" ] || continue
        t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
        [ -n "$t" ] || continue
        if [ "$t" -ge "$best_t" ]; then
            best=$cand
            best_t=$t
        fi
    done
    MG_T=$best_t
    MG_LINE=$best
    [ -n "$MG_LINE" ] || fail "no /industrialforegoing info reply for a magma generator while frozen"
    eval "$(python3 "$PORT/tools/parse_magma.py" "$MG_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the magma generator info line did not parse: $MG_LINE"
    echo "  $MG_LINE" >&2
}

mg_arena
place_any "$MGX" 101 0 "$MG_ID"
place_any "$MGX2" 101 0 "$MG_ID"
mg_info "$MGX" 101 0
expect "the magma generator block" "$(block_name "$MGX" 101 0)" "$MG_ID"
expect "the four-way facing" "$MG_FACING" west
expect "the buffer before" "$MG_ENERGY" 0
expect "the lava tank before" "$MG_LAVA_MB" 0
expect "the bar before" "$MG_PROGRESS" 0
expect "the bar length before" "$MG_BAR" 100
expect "the rate before (powerGeneration initial)" "$MG_RATE" 10
expect "the redstone slot before" "$MG_INPUT" empty

# MagmaGeneratorType at ce2852db: canStart needs 250 mB of lava; getTimeAndPowerGeneration drains
# 250 mB (drainForced) and, with no redstone in the slot, burns 2*250 ticks at 50 FE/t. The fuel
# is taken when the bar starts, so prime the bar full under tick freeze (progress 100 of max 100),
# step exactly one tick, and read back frozen: the buffer keeps rising while unfrozen, the tank
# does not fall again until the next burn starts 499 ticks later.
ctl command "tick freeze" >/dev/null
mgay "$MGX" 101 0 fluid lava 1000
mgay "$MGX" 101 0 energy 0
mgay "$MGX" 101 0 progress 100
ctl command "tick step 1" >/dev/null
WANT_MG_ENERGY=50
if [ "$SELFTEST" = mycelial ]; then
    echo "(selftest: asserting the buffer rose by 51 FE, not the artefacts 50 FE/t rate)"
    WANT_MG_ENERGY=51
fi
mg_info_frozen "$MGX" 101 0
expect "the buffer one generating tick raises (rate without redstone)" "$MG_ENERGY" "$WANT_MG_ENERGY"
expect "the lava one burn start drains (the artefacts 250 mB field)" "$MG_LAVA_MB" 750
expect "the bar after the start tick" "$MG_PROGRESS" 499
expect "the bar length of the burn" "$MG_BAR" 500
expect "the rate of the plain burn" "$MG_RATE" 50
expect "the slot stays empty without redstone" "$MG_INPUT" empty
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
MG_FLUIDS=$(ctl command "data get block $MGX 101 0 fluids" | jq -r '.chat[0] // empty')
echo "  fluids: $MG_FLUIDS"
eval "$(python3 "$PORT/tools/parse_magma.py" --tanks "$MG_FLUIDS")"
expect "the saved tank fell by the artefact field" "$IN" "minecraft:lava|750"
echo "  one operation: lava 1000 -> 750 mB, buffer 0 -> 50 FE, progress 499/500"

# With one redstone dust in the slot the next start takes the dust and burns at 100 FE/t.
ctl command "tick freeze" >/dev/null
ctl command "item replace block $MGX 101 0 container.0 with minecraft:redstone 1" >/dev/null
mgay "$MGX" 101 0 energy 0
mgay "$MGX" 101 0 progress 500
ctl command "tick step 1" >/dev/null
mg_info_frozen "$MGX" 101 0
expect "the buffer one redstone tick raises" "$MG_ENERGY" 100
expect "the lava the redstone burn drains" "$MG_LAVA_MB" 500
expect "the rate of the redstone burn" "$MG_RATE" 100
expect "the bar after the redstone start tick" "$MG_PROGRESS" 499
expect "the redstone dust is consumed at burn start" "$MG_INPUT" empty
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
MG_FLUIDS=$(ctl command "data get block $MGX 101 0 fluids" | jq -r '.chat[0] // empty')
echo "  fluids: $MG_FLUIDS"
eval "$(python3 "$PORT/tools/parse_magma.py" --tanks "$MG_FLUIDS")"
expect "the saved tank after the redstone burn start" "$IN" "minecraft:lava|500"
echo "  with redstone: lava 750 -> 500 mB, buffer 0 -> 100 FE, dust consumed"

# Counterfactual: an empty tank cannot start, so a primed full bar fails to the fallback rate 80
# and neither the buffer nor the tank moves. Prime progress to the bar's current length (100, or
# 0 after an earlier failed start) so the start attempt fires either way.
mg_info "$MGX2" 101 0
expect "the empty box buffer before" "$MG_ENERGY" 0
expect "the empty box tank before" "$MG_LAVA_MB" 0
MG_BAR0=$MG_BAR
ctl command "tick freeze" >/dev/null
mgay "$MGX2" 101 0 energy 5000
mgay "$MGX2" 101 0 progress "$MG_BAR0"
ctl command "tick step 1" >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
mg_info "$MGX2" 101 0
expect "the empty tank keeps the buffer" "$MG_ENERGY" 5000
expect "the empty tank stays empty" "$MG_LAVA_MB" 0
expect "the failed start leaves the fallback rate" "$MG_RATE" 80
expect "the redstone slot stays empty" "$MG_INPUT" empty
echo "  empty input: buffer and tank untouched, fallback rate 80 FE/t"

echo "== DY: the furnace mycelial generator consumes one fuel item at burn start (keeping any crafting remainder) and raises its buffer by exactly 80 FE a tick for that item's burn time; a non-fuel or empty slot leaves the buffer and slot untouched =="
FG_ID=industrialforegoing:mycelial_furnace
FGX=440
FGX2=444
FGX3=448
FG_T=0

fg_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FGX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$FGX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the furnace arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((FGX - 4)) 100 -4 $((FGX3 + 4)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((FGX - 4)) 101 -4 $((FGX3 + 4)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FGX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the furnace arena transfer"
    [ "$(block_name "$FGX" 100 0)" = "minecraft:stone" ] || fail "the furnace arena floor is not stone"
}

fgay() { # fgay X Y Z SUB [ARGS...]
    local x=$1 y=$2 z=$3 sub=$4
    shift 4
    say "industrialforegoing $sub $x $y $z${*:+ $*}"
}

fg_info() { # fg_info X Y Z
    local x=$1 y=$2 z=$3 pattern='\[CHAT\] Furnace Generator at ' line="" best="" best_t=-999999 t cand source attempt
    for attempt in $(seq 1 90); do
        say "industrialforegoing info $x $y $z"
        ctl wait 2 >/dev/null
        sleep 0.2
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 600 | grep -E "$pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Furnace Generator at " | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$FG_T" ]; then
            line=$best
            break
        fi
    done
    FG_T=$best_t
    FG_LINE=$line
    [ -n "$FG_LINE" ] || fail "no fresh /industrialforegoing info reply for a furnace generator"
    eval "$(python3 "$PORT/tools/parse_furnace.py" "$FG_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the furnace generator info line did not parse: $FG_LINE"
    echo "  $FG_LINE" >&2
}

# One-shot readout while the world is frozen: game time does not advance, so the newest line is
# the reply to the command just sent (read back after a real-time wait for the chat round trip).
fg_info_frozen() { # fg_info_frozen X Y Z
    local x=$1 y=$2 z=$3 cand="" best="" best_t=-999999 t source
    say "industrialforegoing info $x $y $z"
    sleep 1
    for source in logs messages; do
        if [ "$source" = logs ]; then
            cand=$(ctl logs --lines 600 | grep -E '\[CHAT\] Furnace Generator at ' | tail -1 | sed 's/^.*\[CHAT\] //' || true)
        else
            cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Furnace Generator at " | head -1 || true)
        fi
        [ -n "$cand" ] || continue
        t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
        [ -n "$t" ] || continue
        if [ "$t" -ge "$best_t" ]; then
            best=$cand
            best_t=$t
        fi
    done
    FG_T=$best_t
    FG_LINE=$best
    [ -n "$FG_LINE" ] || fail "no /industrialforegoing info reply for a furnace generator while frozen"
    eval "$(python3 "$PORT/tools/parse_furnace.py" "$FG_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the furnace generator info line did not parse: $FG_LINE"
    echo "  $FG_LINE" >&2
}

fg_arena
place_any "$FGX" 101 0 "$FG_ID"
place_any "$FGX2" 101 0 "$FG_ID"
place_any "$FGX3" 101 0 "$FG_ID"
fg_info "$FGX" 101 0
expect "the furnace generator block" "$(block_name "$FGX" 101 0)" "$FG_ID"
expect "the four-way facing" "$FG_FACING" west
expect "the buffer before" "$FG_ENERGY" 0
expect "the bar before" "$FG_PROGRESS" 0
expect "the bar length before" "$FG_BAR" 100
expect "the rate before (powerGeneration initial)" "$FG_RATE" 10
expect "the fuel slot before" "$FG_INPUT" empty

# FurnaceGeneratorType at ce2852db: the slot predicate is a positive smelting burn time;
# getTimeAndPowerGeneration returns Pair.of(burnTime, 80) and shrinks one fuel item. Coal
# burns 1600 ticks, so prime the bar full under tick freeze (progress 100 of max 100), seed
# two coal, step exactly one tick, and read back frozen: the slot fell by one, the buffer
# rose by exactly 80 FE and the bar reads burn-time minus one.
ctl command "tick freeze" >/dev/null
ctl command "item replace block $FGX 101 0 container.0 with minecraft:coal 2" >/dev/null
fgay "$FGX" 101 0 energy 0
fgay "$FGX" 101 0 progress 100
ctl command "tick step 1" >/dev/null
WANT_FG_ENERGY=80
if [ "$SELFTEST" = mycelial ] || [ "$SELFTEST" = furnace ]; then
    echo "(selftest: asserting the buffer rose by 81 FE, not the artefacts 80 FE/t rate)"
    WANT_FG_ENERGY=81
fi
fg_info_frozen "$FGX" 101 0
expect "the buffer one generating tick raises (the artefacts 80 FE/t rate)" "$FG_ENERGY" "$WANT_FG_ENERGY"
expect "the bar after the start tick reads burn-time minus one" "$FG_PROGRESS" 1599
expect "the bar length is one coal's burn time" "$FG_BAR" 1600
expect "the rate of the coal burn" "$FG_RATE" 80
expect "the fuel slot still holds coal" "$FG_INPUT" "minecraft:coal"
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
FG_ITEMS=$(ctl command "data get block $FGX 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $FG_ITEMS"
expect "the saved slot fell by one coal" "$(python3 "$PORT/tools/parse_furnace.py" --slot0 "$FG_ITEMS")" "minecraft:coal|1"
echo "  one operation: coal 2 -> 1, buffer 0 -> 80 FE, progress 1599/1600"

# Counterfactual: a non-fuel item cannot start a burn, so a primed full bar fails to the
# fallback rate 80 and neither the buffer nor the slot moves.
fg_info "$FGX2" 101 0
expect "the non-fuel box buffer before" "$FG_ENERGY" 0
expect "the non-fuel box slot before" "$FG_INPUT" empty
ctl command "tick freeze" >/dev/null
ctl command "item replace block $FGX2 101 0 container.0 with minecraft:stone 3" >/dev/null
fgay "$FGX2" 101 0 energy 5000
fgay "$FGX2" 101 0 progress 100
ctl command "tick step 1" >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
fg_info "$FGX2" 101 0
expect "the non-fuel slot keeps the buffer" "$FG_ENERGY" 5000
expect "the non-fuel slot keeps its item" "$FG_INPUT" "minecraft:stone"
expect "the failed start leaves the fallback rate" "$FG_RATE" 80
FG_ITEMS=$(ctl command "data get block $FGX2 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $FG_ITEMS"
expect "the saved non-fuel slot is untouched" "$(python3 "$PORT/tools/parse_furnace.py" --slot0 "$FG_ITEMS")" "minecraft:stone|3"
echo "  non-fuel slot: buffer and slot untouched, fallback rate 80 FE/t"

# Counterfactual: an empty slot cannot start either.
fg_info "$FGX3" 101 0
expect "the empty box buffer before" "$FG_ENERGY" 0
expect "the empty box slot before" "$FG_INPUT" empty
FG_BAR0=$FG_BAR
ctl command "tick freeze" >/dev/null
fgay "$FGX3" 101 0 energy 5000
fgay "$FGX3" 101 0 progress "$FG_BAR0"
ctl command "tick step 1" >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
fg_info "$FGX3" 101 0
expect "the empty slot keeps the buffer" "$FG_ENERGY" 5000
expect "the empty slot stays empty" "$FG_INPUT" empty
expect "the failed start leaves the fallback rate" "$FG_RATE" 80
echo "  empty slot: buffer and slot untouched, fallback rate 80 FE/t"

echo "== DZ: the ender mycelial generator consumes one fuel item at burn start and raises its buffer by exactly its two-row rate (40 FE/t for an ender pearl, 80 FE/t for an ender eye) for that item's burn ticks; a non-fuel or empty slot leaves the buffer and slot untouched =="
EG_ID=industrialforegoing:mycelial_ender
EGX=452
EGX2=456
EGX3=460
EG_T=0

eg_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((EGX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$EGX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the ender arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((EGX - 4)) 100 -4 $((EGX3 + 4)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((EGX - 4)) 101 -4 $((EGX3 + 4)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((EGX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the ender arena transfer"
    [ "$(block_name "$EGX" 100 0)" = "minecraft:stone" ] || fail "the ender arena floor is not stone"
}

egay() { # egay X Y Z SUB [ARGS...]
    local x=$1 y=$2 z=$3 sub=$4
    shift 4
    say "industrialforegoing $sub $x $y $z${*:+ $*}"
}

eg_info() { # eg_info X Y Z
    local x=$1 y=$2 z=$3 pattern='\[CHAT\] Ender Generator at ' line="" best="" best_t=-999999 t cand source attempt
    for attempt in $(seq 1 90); do
        say "industrialforegoing info $x $y $z"
        ctl wait 2 >/dev/null
        sleep 0.2
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 600 | grep -E "$pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Ender Generator at " | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$EG_T" ]; then
            line=$best
            break
        fi
    done
    EG_T=$best_t
    EG_LINE=$line
    [ -n "$EG_LINE" ] || fail "no fresh /industrialforegoing info reply for a ender generator"
    eval "$(python3 "$PORT/tools/parse_ender.py" "$EG_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the ender generator info line did not parse: $EG_LINE"
    echo "  $EG_LINE" >&2
}

# One-shot readout while the world is frozen: game time does not advance, so the newest line is
# the reply to the command just sent (read back after a real-time wait for the chat round trip).
eg_info_frozen() { # eg_info_frozen X Y Z
    local x=$1 y=$2 z=$3 cand="" best="" best_t=-999999 t source
    say "industrialforegoing info $x $y $z"
    sleep 1
    for source in logs messages; do
        if [ "$source" = logs ]; then
            cand=$(ctl logs --lines 600 | grep -E '\[CHAT\] Ender Generator at ' | tail -1 | sed 's/^.*\[CHAT\] //' || true)
        else
            cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Ender Generator at " | head -1 || true)
        fi
        [ -n "$cand" ] || continue
        t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
        [ -n "$t" ] || continue
        if [ "$t" -ge "$best_t" ]; then
            best=$cand
            best_t=$t
        fi
    done
    EG_T=$best_t
    EG_LINE=$best
    [ -n "$EG_LINE" ] || fail "no /industrialforegoing info reply for a ender generator while frozen"
    eval "$(python3 "$PORT/tools/parse_ender.py" "$EG_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the ender generator info line did not parse: $EG_LINE"
    echo "  $EG_LINE" >&2
}

eg_arena
place_any "$EGX" 101 0 "$EG_ID"
place_any "$EGX2" 101 0 "$EG_ID"
place_any "$EGX3" 101 0 "$EG_ID"
eg_info "$EGX" 101 0
expect "the ender generator block" "$(block_name "$EGX" 101 0)" "$EG_ID"
expect "the four-way facing" "$EG_FACING" west
expect "the buffer before" "$EG_ENERGY" 0
expect "the bar before" "$EG_PROGRESS" 0
expect "the bar length before" "$EG_BAR" 100
expect "the rate before (powerGeneration initial)" "$EG_RATE" 10
expect "the fuel slot before" "$EG_INPUT" empty

# EnderGeneratorType at ce2852db: the slot predicate is exact item identity (pearl or eye);
# getTimeAndPowerGeneration shrinks one fuel item and returns calculate's pair — a pearl is
# 1600 ticks at 40 FE/t, an eye 3200 at 80. Prime the bar full under tick freeze (progress
# 100 of max 100), seed two pearls, step exactly one tick, and read back frozen: the slot
# fell by one, the buffer rose by exactly 40 FE and the bar reads 1599/1600.
ctl command "tick freeze" >/dev/null
ctl command "item replace block $EGX 101 0 container.0 with minecraft:ender_pearl 2" >/dev/null
egay "$EGX" 101 0 energy 0
egay "$EGX" 101 0 progress 100
ctl command "tick step 1" >/dev/null
WANT_EG_ENERGY=40
if [ "$SELFTEST" = ender ]; then
    echo "(selftest: asserting the buffer rose by 41 FE, not the artefacts 40 FE/t pearl rate)"
    WANT_EG_ENERGY=41
fi
eg_info_frozen "$EGX" 101 0
expect "the buffer one generating tick raises (the artefacts 40 FE/t pearl rate)" "$EG_ENERGY" "$WANT_EG_ENERGY"
expect "the bar after the start tick reads burn-time minus one" "$EG_PROGRESS" 1599
expect "the bar length is one pearl's burn ticks" "$EG_BAR" 1600
expect "the rate of the pearl burn" "$EG_RATE" 40
expect "the fuel slot still holds an ender pearl" "$EG_INPUT" "minecraft:ender_pearl"
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
EG_ITEMS=$(ctl command "data get block $EGX 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $EG_ITEMS"
expect "the saved slot fell by one ender pearl" "$(python3 "$PORT/tools/parse_ender.py" --slot0 "$EG_ITEMS")" "minecraft:ender_pearl|1"
echo "  one operation: ender pearl 2 -> 1, buffer 0 -> 40 FE, progress 1599/1600"

# Counterfactual: a non-fuel item cannot start a burn, so a primed full bar fails to the
# fallback rate 80 and neither the buffer nor the slot moves.
eg_info "$EGX2" 101 0
expect "the non-fuel box buffer before" "$EG_ENERGY" 0
expect "the non-fuel box slot before" "$EG_INPUT" empty
ctl command "tick freeze" >/dev/null
ctl command "item replace block $EGX2 101 0 container.0 with minecraft:stone 3" >/dev/null
egay "$EGX2" 101 0 energy 5000
egay "$EGX2" 101 0 progress 100
ctl command "tick step 1" >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
eg_info "$EGX2" 101 0
expect "the non-fuel slot keeps the buffer" "$EG_ENERGY" 5000
expect "the non-fuel slot keeps its item" "$EG_INPUT" "minecraft:stone"
expect "the failed start leaves the fallback rate" "$EG_RATE" 80
EG_ITEMS=$(ctl command "data get block $EGX2 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $EG_ITEMS"
expect "the saved non-fuel slot is untouched" "$(python3 "$PORT/tools/parse_furnace.py" --slot0 "$EG_ITEMS")" "minecraft:stone|3"
echo "  non-fuel slot: buffer and slot untouched, fallback rate 80 FE/t"

# Counterfactual: an empty slot cannot start either.
eg_info "$EGX3" 101 0
expect "the empty box buffer before" "$EG_ENERGY" 0
expect "the empty box slot before" "$EG_INPUT" empty
EG_BAR0=$EG_BAR
ctl command "tick freeze" >/dev/null
egay "$EGX3" 101 0 energy 5000
egay "$EGX3" 101 0 progress "$EG_BAR0"
ctl command "tick step 1" >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
eg_info "$EGX3" 101 0
expect "the empty slot keeps the buffer" "$EG_ENERGY" 5000
expect "the empty slot stays empty" "$EG_INPUT" empty
expect "the failed start leaves the fallback rate" "$EG_RATE" 80
echo "  empty slot: buffer and slot untouched, fallback rate 80 FE/t"

echo "== EA: the explosive mycelial generator consumes one fuel item at burn start and raises its buffer by exactly its two-row rate (160 FE/t for gunpowder and for TNT) for that item's burn ticks; a non-fuel or empty slot leaves the buffer and slot untouched =="
EX_ID=industrialforegoing:mycelial_explosive
EXX=464
EXX2=468
EXX3=472
EX_T=0

ex_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((EXX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$EXX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the explosive arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((EXX - 4)) 100 -4 $((EXX3 + 4)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((EXX - 4)) 101 -4 $((EXX3 + 4)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((EXX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the explosive arena transfer"
    [ "$(block_name "$EXX" 100 0)" = "minecraft:stone" ] || fail "the explosive arena floor is not stone"
}

exay() { # exay X Y Z SUB [ARGS...]
    local x=$1 y=$2 z=$3 sub=$4
    shift 4
    say "industrialforegoing $sub $x $y $z${*:+ $*}"
}

ex_info() { # ex_info X Y Z
    local x=$1 y=$2 z=$3 pattern='\[CHAT\] Explosive Generator at ' line="" best="" best_t=-999999 t cand source attempt
    for attempt in $(seq 1 90); do
        say "industrialforegoing info $x $y $z"
        ctl wait 2 >/dev/null
        sleep 0.2
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 600 | grep -E "$pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Explosive Generator at " | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$EX_T" ]; then
            line=$best
            break
        fi
    done
    EX_T=$best_t
    EX_LINE=$line
    [ -n "$EX_LINE" ] || fail "no fresh /industrialforegoing info reply for an explosive generator"
    eval "$(python3 "$PORT/tools/parse_explosive.py" "$EX_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the explosive generator info line did not parse: $EX_LINE"
    echo "  $EX_LINE" >&2
}

# One-shot readout while the world is frozen: game time does not advance, so the newest line is
# the reply to the command just sent (read back after a real-time wait for the chat round trip).
ex_info_frozen() { # ex_info_frozen X Y Z
    local x=$1 y=$2 z=$3 cand="" best="" best_t=-999999 t source
    say "industrialforegoing info $x $y $z"
    sleep 1
    for source in logs messages; do
        if [ "$source" = logs ]; then
            cand=$(ctl logs --lines 600 | grep -E '\[CHAT\] Explosive Generator at ' | tail -1 | sed 's/^.*\[CHAT\] //' || true)
        else
            cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Explosive Generator at " | head -1 || true)
        fi
        [ -n "$cand" ] || continue
        t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
        [ -n "$t" ] || continue
        if [ "$t" -ge "$best_t" ]; then
            best=$cand
            best_t=$t
        fi
    done
    EX_T=$best_t
    EX_LINE=$best
    [ -n "$EX_LINE" ] || fail "no /industrialforegoing info reply for an explosive generator while frozen"
    eval "$(python3 "$PORT/tools/parse_explosive.py" "$EX_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the explosive generator info line did not parse: $EX_LINE"
    echo "  $EX_LINE" >&2
}

ex_arena
place_any "$EXX" 101 0 "$EX_ID"
place_any "$EXX2" 101 0 "$EX_ID"
place_any "$EXX3" 101 0 "$EX_ID"
ex_info "$EXX" 101 0
expect "the explosive generator block" "$(block_name "$EXX" 101 0)" "$EX_ID"
expect "the four-way facing" "$EX_FACING" west
expect "the buffer before" "$EX_ENERGY" 0
expect "the bar before" "$EX_PROGRESS" 0
expect "the bar length before" "$EX_BAR" 100
expect "the rate before (powerGeneration initial)" "$EX_RATE" 10
expect "the fuel slot before" "$EX_INPUT" empty

# ExplosiveGeneratorType at ce2852db: the slot predicate is exact item identity (gunpowder or TNT);
# getTimeAndPowerGeneration shrinks one fuel item and returns calculate's pair — gunpowder is
# 400 ticks at 160 FE/t, TNT 3200 at 160. Prime the bar full under tick freeze (progress
# 100 of max 100), seed two gunpowder, step exactly one tick, and read back frozen: the slot
# fell by one, the buffer rose by exactly 160 FE and the bar reads 399/400.
ctl command "tick freeze" >/dev/null
ctl command "item replace block $EXX 101 0 container.0 with minecraft:gunpowder 2" >/dev/null
exay "$EXX" 101 0 energy 0
exay "$EXX" 101 0 progress 100
ctl command "tick step 1" >/dev/null
WANT_EX_ENERGY=160
if [ "$SELFTEST" = explosive ]; then
    echo "(selftest: asserting the buffer rose by 161 FE, not the artefacts 160 FE/t gunpowder rate)"
    WANT_EX_ENERGY=161
fi
ex_info_frozen "$EXX" 101 0
expect "the buffer one generating tick raises (the artefacts 160 FE/t gunpowder rate)" "$EX_ENERGY" "$WANT_EX_ENERGY"
expect "the bar after the start tick reads burn-time minus one" "$EX_PROGRESS" 399
expect "the bar length is one gunpowder burn's ticks" "$EX_BAR" 400
expect "the rate of the gunpowder burn" "$EX_RATE" 160
expect "the fuel slot still holds gunpowder" "$EX_INPUT" "minecraft:gunpowder"
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
EX_ITEMS=$(ctl command "data get block $EXX 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $EX_ITEMS"
expect "the saved slot fell by one gunpowder" "$(python3 "$PORT/tools/parse_explosive.py" --slot0 "$EX_ITEMS")" "minecraft:gunpowder|1"
echo "  one operation: gunpowder 2 -> 1, buffer 0 -> 160 FE, progress 399/400"

# Counterfactual: a non-fuel item cannot start a burn, so a primed full bar fails to the
# fallback rate 80 and neither the buffer nor the slot moves.
ex_info "$EXX2" 101 0
expect "the non-fuel box buffer before" "$EX_ENERGY" 0
expect "the non-fuel box slot before" "$EX_INPUT" empty
ctl command "tick freeze" >/dev/null
ctl command "item replace block $EXX2 101 0 container.0 with minecraft:stone 3" >/dev/null
exay "$EXX2" 101 0 energy 5000
exay "$EXX2" 101 0 progress 100
ctl command "tick step 1" >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
ex_info "$EXX2" 101 0
expect "the non-fuel slot keeps the buffer" "$EX_ENERGY" 5000
expect "the non-fuel slot keeps its item" "$EX_INPUT" "minecraft:stone"
expect "the failed start leaves the fallback rate" "$EX_RATE" 80
EX_ITEMS=$(ctl command "data get block $EXX2 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $EX_ITEMS"
expect "the saved non-fuel slot is untouched" "$(python3 "$PORT/tools/parse_explosive.py" --slot0 "$EX_ITEMS")" "minecraft:stone|3"
echo "  non-fuel slot: buffer and slot untouched, fallback rate 80 FE/t"

# Counterfactual: an empty slot cannot start either.
ex_info "$EXX3" 101 0
expect "the empty box buffer before" "$EX_ENERGY" 0
expect "the empty box slot before" "$EX_INPUT" empty
EX_BAR0=$EX_BAR
ctl command "tick freeze" >/dev/null
exay "$EXX3" 101 0 energy 5000
exay "$EXX3" 101 0 progress "$EX_BAR0"
ctl command "tick step 1" >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
ex_info "$EXX3" 101 0
expect "the empty slot keeps the buffer" "$EX_ENERGY" 5000
expect "the empty slot stays empty" "$EX_INPUT" empty
expect "the failed start leaves the fallback rate" "$EX_RATE" 80
echo "  empty slot: buffer and slot untouched, fallback rate 80 FE/t"

echo "== EB: the frosty mycelial generator consumes one fuel item at burn start and raises its buffer by exactly its six-row rate (5 FE/t for a snowball) for that item's burn ticks; a non-fuel or empty slot leaves the buffer and slot untouched =="
FR_ID=industrialforegoing:mycelial_frosty
FRX=476
FRX2=480
FRX3=484
FR_T=0

fr_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FRX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$FRX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the frosty arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((FRX - 4)) 100 -4 $((FRX3 + 4)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((FRX - 4)) 101 -4 $((FRX3 + 4)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FRX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the frosty arena transfer"
    [ "$(block_name "$FRX" 100 0)" = "minecraft:stone" ] || fail "the frosty arena floor is not stone"
}

fray() { # fray X Y Z SUB [ARGS...]
    local x=$1 y=$2 z=$3 sub=$4
    shift 4
    say "industrialforegoing $sub $x $y $z${*:+ $*}"
}

fr_info() { # fr_info X Y Z
    local x=$1 y=$2 z=$3 pattern='\[CHAT\] Frosty Generator at ' line="" best="" best_t=-999999 t cand source attempt
    for attempt in $(seq 1 90); do
        say "industrialforegoing info $x $y $z"
        ctl wait 2 >/dev/null
        sleep 0.2
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 600 | grep -E "$pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Frosty Generator at " | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$FR_T" ]; then
            line=$best
            break
        fi
    done
    FR_T=$best_t
    FR_LINE=$line
    [ -n "$FR_LINE" ] || fail "no fresh /industrialforegoing info reply for a frosty generator"
    eval "$(python3 "$PORT/tools/parse_frosty.py" "$FR_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the frosty generator info line did not parse: $FR_LINE"
    echo "  $FR_LINE" >&2
}

# One-shot readout while the world is frozen: game time does not advance, so the newest line is
# the reply to the command just sent (read back after a real-time wait for the chat round trip).
fr_info_frozen() { # fr_info_frozen X Y Z
    local x=$1 y=$2 z=$3 cand="" best="" best_t=-999999 t source
    say "industrialforegoing info $x $y $z"
    sleep 1
    for source in logs messages; do
        if [ "$source" = logs ]; then
            cand=$(ctl logs --lines 600 | grep -E '\[CHAT\] Frosty Generator at ' | tail -1 | sed 's/^.*\[CHAT\] //' || true)
        else
            cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Frosty Generator at " | head -1 || true)
        fi
        [ -n "$cand" ] || continue
        t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
        [ -n "$t" ] || continue
        if [ "$t" -ge "$best_t" ]; then
            best=$cand
            best_t=$t
        fi
    done
    FR_T=$best_t
    FR_LINE=$best
    [ -n "$FR_LINE" ] || fail "no /industrialforegoing info reply for a frosty generator while frozen"
    eval "$(python3 "$PORT/tools/parse_frosty.py" "$FR_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the frosty generator info line did not parse: $FR_LINE"
    echo "  $FR_LINE" >&2
}

fr_arena
place_any "$FRX" 101 0 "$FR_ID"
place_any "$FRX2" 101 0 "$FR_ID"
place_any "$FRX3" 101 0 "$FR_ID"
fr_info "$FRX" 101 0
expect "the frosty generator block" "$(block_name "$FRX" 101 0)" "$FR_ID"
expect "the four-way facing" "$FR_FACING" west
expect "the buffer before" "$FR_ENERGY" 0
expect "the bar before" "$FR_PROGRESS" 0
expect "the bar length before" "$FR_BAR" 100
expect "the rate before (powerGeneration initial)" "$FR_RATE" 10
expect "the fuel slot before" "$FR_INPUT" empty

# FrostyGeneratorType at ce2852db: the slot predicate is calculate > 0 over six exact items;
# getTimeAndPowerGeneration shrinks one fuel item and returns calculate's pair — a snowball is
# 400 ticks at 5 FE/t, ice/packed ice 400 at 40, blue ice 3600 at 40, a snow block 400 at 20,
# snow 500 at 2. Prime the bar full under tick freeze (progress 100 of max 100), seed two
# snowballs, step exactly one tick, and read back frozen: the slot fell by one, the buffer
# rose by exactly 5 FE and the bar reads 399/400.
ctl command "tick freeze" >/dev/null
ctl command "item replace block $FRX 101 0 container.0 with minecraft:snowball 2" >/dev/null
fray "$FRX" 101 0 energy 0
fray "$FRX" 101 0 progress 100
ctl command "tick step 1" >/dev/null
WANT_FR_ENERGY=5
if [ "$SELFTEST" = frosty ]; then
    echo "(selftest: asserting the buffer rose by 6 FE, not the artefacts 5 FE/t snowball rate)"
    WANT_FR_ENERGY=6
fi
fr_info_frozen "$FRX" 101 0
expect "the buffer one generating tick raises (the artefacts 5 FE/t snowball rate)" "$FR_ENERGY" "$WANT_FR_ENERGY"
expect "the bar after the start tick reads burn-time minus one" "$FR_PROGRESS" 399
expect "the bar length is one snowball burn's ticks" "$FR_BAR" 400
expect "the rate of the snowball burn" "$FR_RATE" 5
expect "the fuel slot still holds a snowball" "$FR_INPUT" "minecraft:snowball"
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
FR_ITEMS=$(ctl command "data get block $FRX 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $FR_ITEMS"
expect "the saved slot fell by one snowball" "$(python3 "$PORT/tools/parse_frosty.py" --slot0 "$FR_ITEMS")" "minecraft:snowball|1"
echo "  one operation: snowball 2 -> 1, buffer 0 -> 5 FE, progress 399/400"

# Counterfactual: a non-fuel item cannot start a burn, so a primed full bar fails to the
# fallback rate 80 and neither the buffer nor the slot moves.
fr_info "$FRX2" 101 0
expect "the non-fuel box buffer before" "$FR_ENERGY" 0
expect "the non-fuel box slot before" "$FR_INPUT" empty
ctl command "tick freeze" >/dev/null
ctl command "item replace block $FRX2 101 0 container.0 with minecraft:stone 3" >/dev/null
fray "$FRX2" 101 0 energy 5000
fray "$FRX2" 101 0 progress 100
ctl command "tick step 1" >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
fr_info "$FRX2" 101 0
expect "the non-fuel slot keeps the buffer" "$FR_ENERGY" 5000
expect "the non-fuel slot keeps its item" "$FR_INPUT" "minecraft:stone"
expect "the failed start leaves the fallback rate" "$FR_RATE" 80
FR_ITEMS=$(ctl command "data get block $FRX2 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $FR_ITEMS"
expect "the saved non-fuel slot is untouched" "$(python3 "$PORT/tools/parse_frosty.py" --slot0 "$FR_ITEMS")" "minecraft:stone|3"
echo "  non-fuel slot: buffer and slot untouched, fallback rate 80 FE/t"

# Counterfactual: an empty slot cannot start either.
fr_info "$FRX3" 101 0
expect "the empty box buffer before" "$FR_ENERGY" 0
expect "the empty box slot before" "$FR_INPUT" empty
FR_BAR0=$FR_BAR
ctl command "tick freeze" >/dev/null
fray "$FRX3" 101 0 energy 5000
fray "$FRX3" 101 0 progress "$FR_BAR0"
ctl command "tick step 1" >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
fr_info "$FRX3" 101 0
expect "the empty slot keeps the buffer" "$FR_ENERGY" 5000
expect "the empty slot stays empty" "$FR_INPUT" empty
expect "the failed start leaves the fallback rate" "$FR_RATE" 80
echo "  empty slot: buffer and slot untouched, fallback rate 80 FE/t"



echo "== EC: the halitosis mycelial generator consumes one fuel item at burn start and raises its buffer by exactly its one-row rate (40 FE/t for dragon_breath) for that item's burn ticks; a non-fuel or empty slot leaves the buffer and slot untouched =="
HA_ID=industrialforegoing:mycelial_halitosis
HAX=492
HAX2=496
HAX3=500
HA_T=0

ha_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((HAX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$HAX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the halitosis arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((HAX - 4)) 100 -4 $((HAX3 + 4)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((HAX - 4)) 101 -4 $((HAX3 + 4)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((HAX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the halitosis arena transfer"
    [ "$(block_name "$HAX" 100 0)" = "minecraft:stone" ] || fail "the halitosis arena floor is not stone"
}

fray() { # fray X Y Z SUB [ARGS...]
    local x=$1 y=$2 z=$3 sub=$4
    shift 4
    say "industrialforegoing $sub $x $y $z${*:+ $*}"
}

ha_info() { # ha_info X Y Z
    local x=$1 y=$2 z=$3 pattern='\[CHAT\] Halitosis Generator at ' line="" best="" best_t=-999999 t cand source attempt
    for attempt in $(seq 1 90); do
        say "industrialforegoing info $x $y $z"
        ctl wait 2 >/dev/null
        sleep 0.2
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 600 | grep -E "$pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Halitosis Generator at " | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$HA_T" ]; then
            line=$best
            break
        fi
    done
    HA_T=$best_t
    HA_LINE=$line
    [ -n "$HA_LINE" ] || fail "no fresh /industrialforegoing info reply for a halitosis generator"
    eval "$(python3 "$PORT/tools/parse_halitosis.py" "$HA_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the halitosis generator info line did not parse: $HA_LINE"
    echo "  $HA_LINE" >&2
}

# One-shot readout while the world is frozen: game time does not advance, so the newest line is
# the reply to the command just sent (read back after a real-time wait for the chat round trip).
ha_info_frozen() { # ha_info_frozen X Y Z
    local x=$1 y=$2 z=$3 cand="" best="" best_t=-999999 t source
    say "industrialforegoing info $x $y $z"
    sleep 1
    for source in logs messages; do
        if [ "$source" = logs ]; then
            cand=$(ctl logs --lines 600 | grep -E '\[CHAT\] Halitosis Generator at ' | tail -1 | sed 's/^.*\[CHAT\] //' || true)
        else
            cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Halitosis Generator at " | head -1 || true)
        fi
        [ -n "$cand" ] || continue
        t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
        [ -n "$t" ] || continue
        if [ "$t" -ge "$best_t" ]; then
            best=$cand
            best_t=$t
        fi
    done
    HA_T=$best_t
    HA_LINE=$best
    [ -n "$HA_LINE" ] || fail "no /industrialforegoing info reply for a halitosis generator while frozen"
    eval "$(python3 "$PORT/tools/parse_halitosis.py" "$HA_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the halitosis generator info line did not parse: $HA_LINE"
    echo "  $HA_LINE" >&2
}

ha_arena
place_any "$HAX" 101 0 "$HA_ID"
place_any "$HAX2" 101 0 "$HA_ID"
place_any "$HAX3" 101 0 "$HA_ID"
ha_info "$HAX" 101 0
expect "the halitosis generator block" "$(block_name "$HAX" 101 0)" "$HA_ID"
expect "the four-way facing" "$HA_FACING" west
expect "the buffer before" "$HA_ENERGY" 0
expect "the bar before" "$HA_PROGRESS" 0
expect "the bar length before" "$HA_BAR" 100
expect "the rate before (powerGeneration initial)" "$HA_RATE" 10
expect "the fuel slot before" "$HA_INPUT" empty

# HalitosisGeneratorType at ce2852db: the slot predicate is the exact dragon_breath item;
# getTimeAndPowerGeneration shrinks one fuel item and returns calculate's pair — a dragon_breath is
# 12000 ticks at 40 FE/t (Pair.of(10 * 60 * 20, 40)). Prime the bar full under tick freeze
# (progress 100 of max 100), seed two dragon breath, step exactly one tick, and read back
# frozen: the slot fell by one, the buffer rose by exactly 40 FE and the bar reads 11999/12000.
ctl command "tick freeze" >/dev/null
ctl command "item replace block $HAX 101 0 container.0 with minecraft:dragon_breath 2" >/dev/null
fray "$HAX" 101 0 energy 0
fray "$HAX" 101 0 progress 100
ctl command "tick step 1" >/dev/null
WANT_HA_ENERGY=40
if [ "$SELFTEST" = halitosis ]; then
    echo "(selftest: asserting the buffer rose by 41 FE, not the artefacts 40 FE/t dragon_breath rate)"
    WANT_HA_ENERGY=41
fi
ha_info_frozen "$HAX" 101 0
expect "the buffer one generating tick raises (the artefacts 40 FE/t dragon_breath rate)" "$HA_ENERGY" "$WANT_HA_ENERGY"
expect "the bar after the start tick reads burn-time minus one" "$HA_PROGRESS" 11999
expect "the bar length is one dragon breath burn's ticks" "$HA_BAR" 12000
expect "the rate of the dragon breath burn" "$HA_RATE" 40
expect "the fuel slot still holds a dragon breath" "$HA_INPUT" "minecraft:dragon_breath"
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
HA_ITEMS=$(ctl command "data get block $HAX 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $HA_ITEMS"
expect "the saved slot fell by one dragon breath" "$(python3 "$PORT/tools/parse_halitosis.py" --slot0 "$HA_ITEMS")" "minecraft:dragon_breath|1"
echo "  one operation: dragon_breath 2 -> 1, buffer 0 -> 40 FE, progress 11999/12000"

# Counterfactual: a non-fuel item cannot start a burn, so a primed full bar fails to the
# fallback rate 80 and neither the buffer nor the slot moves.
ha_info "$HAX2" 101 0
expect "the non-fuel box buffer before" "$HA_ENERGY" 0
expect "the non-fuel box slot before" "$HA_INPUT" empty
ctl command "tick freeze" >/dev/null
ctl command "item replace block $HAX2 101 0 container.0 with minecraft:stone 3" >/dev/null
fray "$HAX2" 101 0 energy 5000
fray "$HAX2" 101 0 progress 100
ctl command "tick step 1" >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
ha_info "$HAX2" 101 0
expect "the non-fuel slot keeps the buffer" "$HA_ENERGY" 5000
expect "the non-fuel slot keeps its item" "$HA_INPUT" "minecraft:stone"
expect "the failed start leaves the fallback rate" "$HA_RATE" 80
HA_ITEMS=$(ctl command "data get block $HAX2 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $HA_ITEMS"
expect "the saved non-fuel slot is untouched" "$(python3 "$PORT/tools/parse_halitosis.py" --slot0 "$HA_ITEMS")" "minecraft:stone|3"
echo "  non-fuel slot: buffer and slot untouched, fallback rate 80 FE/t"

# Counterfactual: an empty slot cannot start either.
ha_info "$HAX3" 101 0
expect "the empty box buffer before" "$HA_ENERGY" 0
expect "the empty box slot before" "$HA_INPUT" empty
HA_BAR0=$HA_BAR
ctl command "tick freeze" >/dev/null
fray "$HAX3" 101 0 energy 5000
fray "$HAX3" 101 0 progress "$HA_BAR0"
ctl command "tick step 1" >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
ha_info "$HAX3" 101 0
expect "the empty slot keeps the buffer" "$HA_ENERGY" 5000
expect "the empty slot stays empty" "$HA_INPUT" empty
expect "the failed start leaves the fallback rate" "$HA_RATE" 80
echo "  empty slot: buffer and slot untouched, fallback rate 80 FE/t"
echo "== ED: the pink mycelial generator consumes one fuel item at burn start and raises its buffer by exactly its one-row rate (135 FE/t for pink_dye) for that item's burn ticks; a non-fuel or empty slot leaves the buffer and slot untouched =="
PK_ID=industrialforegoing:mycelial_pink
PKX=504
PKX2=508
PKX3=512
PK_T=0

pk_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((PKX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$PKX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the pink arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((PKX - 4)) 100 -4 $((PKX3 + 4)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((PKX - 4)) 101 -4 $((PKX3 + 4)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((PKX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the pink arena transfer"
    [ "$(block_name "$PKX" 100 0)" = "minecraft:stone" ] || fail "the pink arena floor is not stone"
}

fray() { # fray X Y Z SUB [ARGS...]
    local x=$1 y=$2 z=$3 sub=$4
    shift 4
    say "industrialforegoing $sub $x $y $z${*:+ $*}"
}

pk_info() { # pk_info X Y Z
    local x=$1 y=$2 z=$3 pattern='\[CHAT\] Pink Generator at ' line="" best="" best_t=-999999 t cand source attempt
    for attempt in $(seq 1 90); do
        say "industrialforegoing info $x $y $z"
        ctl wait 2 >/dev/null
        sleep 0.2
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 600 | grep -E "$pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Pink Generator at " | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$PK_T" ]; then
            line=$best
            break
        fi
    done
    PK_T=$best_t
    PK_LINE=$line
    [ -n "$PK_LINE" ] || fail "no fresh /industrialforegoing info reply for a pink generator"
    eval "$(python3 "$PORT/tools/parse_pink.py" "$PK_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the pink generator info line did not parse: $PK_LINE"
    echo "  $PK_LINE" >&2
}

# One-shot readout while the world is frozen: game time does not advance, so the newest line is
# the reply to the command just sent (read back after a real-time wait for the chat round trip).
pk_info_frozen() { # pk_info_frozen X Y Z
    local x=$1 y=$2 z=$3 cand="" best="" best_t=-999999 t source
    say "industrialforegoing info $x $y $z"
    sleep 1
    for source in logs messages; do
        if [ "$source" = logs ]; then
            cand=$(ctl logs --lines 600 | grep -E '\[CHAT\] Pink Generator at ' | tail -1 | sed 's/^.*\[CHAT\] //' || true)
        else
            cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Pink Generator at " | head -1 || true)
        fi
        [ -n "$cand" ] || continue
        t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
        [ -n "$t" ] || continue
        if [ "$t" -ge "$best_t" ]; then
            best=$cand
            best_t=$t
        fi
    done
    PK_T=$best_t
    PK_LINE=$best
    [ -n "$PK_LINE" ] || fail "no /industrialforegoing info reply for a pink generator while frozen"
    eval "$(python3 "$PORT/tools/parse_pink.py" "$PK_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the pink generator info line did not parse: $PK_LINE"
    echo "  $PK_LINE" >&2
}

pk_arena
place_any "$PKX" 101 0 "$PK_ID"
place_any "$PKX2" 101 0 "$PK_ID"
place_any "$PKX3" 101 0 "$PK_ID"
pk_info "$PKX" 101 0
expect "the pink generator block" "$(block_name "$PKX" 101 0)" "$PK_ID"
expect "the four-way facing" "$PK_FACING" west
expect "the buffer before" "$PK_ENERGY" 0
expect "the bar before" "$PK_PROGRESS" 0
expect "the bar length before" "$PK_BAR" 100
expect "the rate before (powerGeneration initial)" "$PK_RATE" 10
expect "the fuel slot before" "$PK_INPUT" empty

# PinkGeneratorType at ce2852db: the slot predicate is the registry-path substring (path contains "pink");
# getTimeAndPowerGeneration shrinks one fuel item and returns calculate's pair — a pink_dye is
# 69 ticks at 135 FE/t (Pair.of(69, 135)). Prime the bar full under tick freeze
# (progress 100 of max 100), seed two pink dye, step exactly one tick, and read back
# frozen: the slot fell by one, the buffer rose by exactly 135 FE and the bar reads 68/69.
ctl command "tick freeze" >/dev/null
ctl command "item replace block $PKX 101 0 container.0 with minecraft:pink_dye 2" >/dev/null
fray "$PKX" 101 0 energy 0
fray "$PKX" 101 0 progress 100
ctl command "tick step 1" >/dev/null
WANT_PK_ENERGY=135
if [ "$SELFTEST" = pink ]; then
    echo "(selftest: asserting the buffer rose by 136 FE, not the artefacts 135 FE/t pink_dye rate)"
    WANT_PK_ENERGY=136
fi
pk_info_frozen "$PKX" 101 0
expect "the buffer one generating tick raises (the artefacts 135 FE/t pink_dye rate)" "$PK_ENERGY" "$WANT_PK_ENERGY"
expect "the bar after the start tick reads burn-time minus one" "$PK_PROGRESS" 68
expect "the bar length is one pink dye burn's ticks" "$PK_BAR" 69
expect "the rate of the pink dye burn" "$PK_RATE" 135
expect "the fuel slot still holds a pink dye" "$PK_INPUT" "minecraft:pink_dye"
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
PK_ITEMS=$(ctl command "data get block $PKX 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $PK_ITEMS"
expect "the saved slot fell by one pink dye" "$(python3 "$PORT/tools/parse_pink.py" --slot0 "$PK_ITEMS")" "minecraft:pink_dye|1"
echo "  one operation: pink_dye 2 -> 1, buffer 0 -> 135 FE, progress 68/69"

# Counterfactual: a non-fuel item cannot start a burn, so a primed full bar fails to the
# fallback rate 80 and neither the buffer nor the slot moves.
pk_info "$PKX2" 101 0
expect "the non-fuel box buffer before" "$PK_ENERGY" 0
expect "the non-fuel box slot before" "$PK_INPUT" empty
ctl command "tick freeze" >/dev/null
ctl command "item replace block $PKX2 101 0 container.0 with minecraft:stone 3" >/dev/null
fray "$PKX2" 101 0 energy 5000
fray "$PKX2" 101 0 progress 100
ctl command "tick step 1" >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
pk_info "$PKX2" 101 0
expect "the non-fuel slot keeps the buffer" "$PK_ENERGY" 5000
expect "the non-fuel slot keeps its item" "$PK_INPUT" "minecraft:stone"
expect "the failed start leaves the fallback rate" "$PK_RATE" 80
PK_ITEMS=$(ctl command "data get block $PKX2 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $PK_ITEMS"
expect "the saved non-fuel slot is untouched" "$(python3 "$PORT/tools/parse_pink.py" --slot0 "$PK_ITEMS")" "minecraft:stone|3"
echo "  non-fuel slot: buffer and slot untouched, fallback rate 80 FE/t"

# Counterfactual: an empty slot cannot start either.
pk_info "$PKX3" 101 0
expect "the empty box buffer before" "$PK_ENERGY" 0
expect "the empty box slot before" "$PK_INPUT" empty
PK_BAR0=$PK_BAR
ctl command "tick freeze" >/dev/null
fray "$PKX3" 101 0 energy 5000
fray "$PKX3" 101 0 progress "$PK_BAR0"
ctl command "tick step 1" >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
pk_info "$PKX3" 101 0
expect "the empty slot keeps the buffer" "$PK_ENERGY" 5000
expect "the empty slot stays empty" "$PK_INPUT" empty
expect "the failed start leaves the fallback rate" "$PK_RATE" 80
echo "  empty slot: buffer and slot untouched, fallback rate 80 FE/t"

echo "== EE: the netherstar mycelial generator consumes one fuel item at burn start and raises its buffer by exactly its one-row rate (4000 FE/t for a nether star) for that item's burn ticks; a non-fuel or empty slot leaves the buffer and slot untouched =="
NS_ID=industrialforegoing:mycelial_netherstar
NSX=516
NSX2=520
NSX3=524
NS_T=0

ns_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((NSX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$NSX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the netherstar arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((NSX - 4)) 100 -4 $((NSX3 + 4)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((NSX - 4)) 101 -4 $((NSX3 + 4)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((NSX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the netherstar arena transfer"
    [ "$(block_name "$NSX" 100 0)" = "minecraft:stone" ] || fail "the netherstar arena floor is not stone"
}

fray() { # fray X Y Z SUB [ARGS...]
    local x=$1 y=$2 z=$3 sub=$4
    shift 4
    say "industrialforegoing $sub $x $y $z${*:+ $*}"
}

ns_info() { # ns_info X Y Z
    local x=$1 y=$2 z=$3 pattern='\[CHAT\] Netherstar Generator at ' line="" best="" best_t=-999999 t cand source attempt
    for attempt in $(seq 1 90); do
        say "industrialforegoing info $x $y $z"
        ctl wait 2 >/dev/null
        sleep 0.2
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 600 | grep -E "$pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Netherstar Generator at " | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$NS_T" ]; then
            line=$best
            break
        fi
    done
    NS_T=$best_t
    NS_LINE=$line
    [ -n "$NS_LINE" ] || fail "no fresh /industrialforegoing info reply for a netherstar generator"
    eval "$(python3 "$PORT/tools/parse_netherstar.py" "$NS_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the netherstar generator info line did not parse: $NS_LINE"
    echo "  $NS_LINE" >&2
}

# One-shot readout while the world is frozen: game time does not advance, so the newest line is
# the reply to the command just sent (read back after a real-time wait for the chat round trip).
ns_info_frozen() { # ns_info_frozen X Y Z
    local x=$1 y=$2 z=$3 cand="" best="" best_t=-999999 t source
    say "industrialforegoing info $x $y $z"
    sleep 1
    for source in logs messages; do
        if [ "$source" = logs ]; then
            cand=$(ctl logs --lines 600 | grep -E '\[CHAT\] Netherstar Generator at ' | tail -1 | sed 's/^.*\[CHAT\] //' || true)
        else
            cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Netherstar Generator at " | head -1 || true)
        fi
        [ -n "$cand" ] || continue
        t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
        [ -n "$t" ] || continue
        if [ "$t" -ge "$best_t" ]; then
            best=$cand
            best_t=$t
        fi
    done
    NS_T=$best_t
    NS_LINE=$best
    [ -n "$NS_LINE" ] || fail "no /industrialforegoing info reply for a netherstar generator while frozen"
    eval "$(python3 "$PORT/tools/parse_netherstar.py" "$NS_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the netherstar generator info line did not parse: $NS_LINE"
    echo "  $NS_LINE" >&2
}

ns_arena
place_any "$NSX" 101 0 "$NS_ID"
place_any "$NSX2" 101 0 "$NS_ID"
place_any "$NSX3" 101 0 "$NS_ID"
ns_info "$NSX" 101 0
expect "the netherstar generator block" "$(block_name "$NSX" 101 0)" "$NS_ID"
expect "the four-way facing" "$NS_FACING" west
expect "the buffer before" "$NS_ENERGY" 0
expect "the bar before" "$NS_PROGRESS" 0
expect "the bar length before" "$NS_BAR" 100
expect "the rate before (powerGeneration initial)" "$NS_RATE" 10
expect "the fuel slot before" "$NS_INPUT" empty

# NetherStarGeneratorType at ce2852db: the slot predicate is the single exact item
# Items.NETHER_STAR; getTimeAndPowerGeneration shrinks one fuel item and returns calculate's
# pair — a nether star is 2400 ticks at 4000 FE/t (Pair.of(2 * 60 * 20, 4000)). Prime the bar
# full under tick freeze (progress 100 of max 100), seed two nether stars, step exactly one
# tick, and read back frozen: the slot fell by one, the buffer rose by exactly 4000 FE and
# the bar reads 2399/2400.
ctl command "tick freeze" >/dev/null
ctl command "item replace block $NSX 101 0 container.0 with minecraft:nether_star 2" >/dev/null
fray "$NSX" 101 0 energy 0
fray "$NSX" 101 0 progress 100
ctl command "tick step 1" >/dev/null
WANT_NS_ENERGY=4000
if [ "$SELFTEST" = netherstar ]; then
    echo "(selftest: asserting the buffer rose by 4001 FE, not the artefacts 4000 FE/t nether_star rate)"
    WANT_NS_ENERGY=4001
fi
ns_info_frozen "$NSX" 101 0
expect "the buffer one generating tick raises (the artefacts 4000 FE/t nether_star rate)" "$NS_ENERGY" "$WANT_NS_ENERGY"
expect "the bar after the start tick reads burn-time minus one" "$NS_PROGRESS" 2399
expect "the bar length is one nether star burn's ticks" "$NS_BAR" 2400
expect "the rate of the nether star burn" "$NS_RATE" 4000
expect "the fuel slot still holds a nether star" "$NS_INPUT" "minecraft:nether_star"
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
NS_ITEMS=$(ctl command "data get block $NSX 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $NS_ITEMS"
expect "the saved slot fell by one nether star" "$(python3 "$PORT/tools/parse_netherstar.py" --slot0 "$NS_ITEMS")" "minecraft:nether_star|1"
echo "  one operation: nether_star 2 -> 1, buffer 0 -> 4000 FE, progress 2399/2400"

# Counterfactual: a non-fuel item cannot start a burn, so a primed full bar fails to the
# fallback rate 80 and neither the buffer nor the slot moves.
ns_info "$NSX2" 101 0
expect "the non-fuel box buffer before" "$NS_ENERGY" 0
expect "the non-fuel box slot before" "$NS_INPUT" empty
ctl command "tick freeze" >/dev/null
ctl command "item replace block $NSX2 101 0 container.0 with minecraft:stone 3" >/dev/null
fray "$NSX2" 101 0 energy 5000
fray "$NSX2" 101 0 progress 100
ctl command "tick step 1" >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
ns_info "$NSX2" 101 0
expect "the non-fuel slot keeps the buffer" "$NS_ENERGY" 5000
expect "the non-fuel slot keeps its item" "$NS_INPUT" "minecraft:stone"
expect "the failed start leaves the fallback rate" "$NS_RATE" 80
NS_ITEMS=$(ctl command "data get block $NSX2 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $NS_ITEMS"
expect "the saved non-fuel slot is untouched" "$(python3 "$PORT/tools/parse_netherstar.py" --slot0 "$NS_ITEMS")" "minecraft:stone|3"
echo "  non-fuel slot: buffer and slot untouched, fallback rate 80 FE/t"

# Counterfactual: an empty slot cannot start either.
ns_info "$NSX3" 101 0
expect "the empty box buffer before" "$NS_ENERGY" 0
expect "the empty box slot before" "$NS_INPUT" empty
NS_BAR0=$NS_BAR
ctl command "tick freeze" >/dev/null
fray "$NSX3" 101 0 energy 5000
fray "$NSX3" 101 0 progress "$NS_BAR0"
ctl command "tick step 1" >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
ns_info "$NSX3" 101 0
expect "the empty slot keeps the buffer" "$NS_ENERGY" 5000
expect "the empty slot stays empty" "$NS_INPUT" empty
expect "the failed start leaves the fallback rate" "$NS_RATE" 80
echo "  empty slot: buffer and slot untouched, fallback rate 80 FE/t"

echo "== FF: the death mycelial generator consumes one fuel item at burn start and raises its buffer by exactly its one-row rate (20 FE/t for a rotten flesh) for that item's burn ticks; a non-fuel or empty slot leaves the buffer and slot untouched =="
DT_ID=industrialforegoing:mycelial_death
DTX=528
DTX2=532
DTX3=536
DT_T=0

dt_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((DTX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$DTX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the death arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((DTX - 4)) 100 -4 $((DTX3 + 4)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((DTX - 4)) 101 -4 $((DTX3 + 4)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((DTX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the death arena transfer"
    [ "$(block_name "$DTX" 100 0)" = "minecraft:stone" ] || fail "the death arena floor is not stone"
}

fray() { # fray X Y Z SUB [ARGS...]
    local x=$1 y=$2 z=$3 sub=$4
    shift 4
    say "industrialforegoing $sub $x $y $z${*:+ $*}"
}

dt_info() { # dt_info X Y Z
    local x=$1 y=$2 z=$3 pattern='\[CHAT\] Death Generator at ' line="" best="" best_t=-999999 t cand source attempt
    for attempt in $(seq 1 90); do
        say "industrialforegoing info $x $y $z"
        ctl wait 2 >/dev/null
        sleep 0.2
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 600 | grep -E "$pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Death Generator at " | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$DT_T" ]; then
            line=$best
            break
        fi
    done
    DT_T=$best_t
    DT_LINE=$line
    [ -n "$DT_LINE" ] || fail "no fresh /industrialforegoing info reply for a death generator"
    eval "$(python3 "$PORT/tools/parse_death.py" "$DT_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the death generator info line did not parse: $DT_LINE"
    echo "  $DT_LINE" >&2
}

# One-shot readout while the world is frozen: game time does not advance, so the newest line is
# the reply to the command just sent (read back after a real-time wait for the chat round trip).
dt_info_frozen() { # dt_info_frozen X Y Z
    local x=$1 y=$2 z=$3 cand="" best="" best_t=-999999 t source
    say "industrialforegoing info $x $y $z"
    sleep 1
    for source in logs messages; do
        if [ "$source" = logs ]; then
            cand=$(ctl logs --lines 600 | grep -E '\[CHAT\] Death Generator at ' | tail -1 | sed 's/^.*\[CHAT\] //' || true)
        else
            cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Death Generator at " | head -1 || true)
        fi
        [ -n "$cand" ] || continue
        t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
        [ -n "$t" ] || continue
        if [ "$t" -ge "$best_t" ]; then
            best=$cand
            best_t=$t
        fi
    done
    DT_T=$best_t
    DT_LINE=$best
    [ -n "$DT_LINE" ] || fail "no /industrialforegoing info reply for a death generator while frozen"
    eval "$(python3 "$PORT/tools/parse_death.py" "$DT_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the death generator info line did not parse: $DT_LINE"
    echo "  $DT_LINE" >&2
}

dt_arena
place_any "$DTX" 101 0 "$DT_ID"
place_any "$DTX2" 101 0 "$DT_ID"
place_any "$DTX3" 101 0 "$DT_ID"
dt_info "$DTX" 101 0
expect "the death generator block" "$(block_name "$DTX" 101 0)" "$DT_ID"
expect "the four-way facing" "$DT_FACING" west
expect "the buffer before" "$DT_ENERGY" 0
expect "the bar before" "$DT_PROGRESS" 0
expect "the bar length before" "$DT_BAR" 100
expect "the rate before (powerGeneration initial)" "$DT_RATE" 10
expect "the fuel slot before" "$DT_INPUT" empty

# DeathGeneratorType at ce2852db: the slot predicate is calculate > 0 over
# four exact items; getTimeAndPowerGeneration shrinks one fuel item and returns calculate's
# pair — every death fuel is 200 ticks at 20 FE/t (Pair.of(10 * 20, 20)). Prime the bar
# full under tick freeze (progress 100 of max 100), seed two rotten flesh, step exactly one
# tick, and read back frozen: the slot fell by one, the buffer rose by exactly 20 FE and
# the bar reads 199/200.
ctl command "tick freeze" >/dev/null
ctl command "item replace block $DTX 101 0 container.0 with minecraft:rotten_flesh 2" >/dev/null
fray "$DTX" 101 0 energy 0
fray "$DTX" 101 0 progress 100
ctl command "tick step 1" >/dev/null
WANT_DT_ENERGY=20
if [ "$SELFTEST" = death ]; then
    echo "(selftest: asserting the buffer rose by 21 FE, not the artefacts 20 FE/t rotten_flesh rate)"
    WANT_DT_ENERGY=21
fi
dt_info_frozen "$DTX" 101 0
expect "the buffer one generating tick raises (the artefacts 20 FE/t rotten_flesh rate)" "$DT_ENERGY" "$WANT_DT_ENERGY"
expect "the bar after the start tick reads burn-time minus one" "$DT_PROGRESS" 199
expect "the bar length is one rotten flesh burn's ticks" "$DT_BAR" 200
expect "the rate of the rotten flesh burn" "$DT_RATE" 20
expect "the fuel slot still holds a rotten flesh" "$DT_INPUT" "minecraft:rotten_flesh"
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
DT_ITEMS=$(ctl command "data get block $DTX 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $DT_ITEMS"
expect "the saved slot fell by one rotten flesh" "$(python3 "$PORT/tools/parse_death.py" --slot0 "$DT_ITEMS")" "minecraft:rotten_flesh|1"
echo "  one operation: rotten_flesh 2 -> 1, buffer 0 -> 20 FE, progress 199/200"

# Counterfactual: a non-fuel item cannot start a burn, so a primed full bar fails to the
# fallback rate 80 and neither the buffer nor the slot moves.
dt_info "$DTX2" 101 0
expect "the non-fuel box buffer before" "$DT_ENERGY" 0
expect "the non-fuel box slot before" "$DT_INPUT" empty
ctl command "tick freeze" >/dev/null
ctl command "item replace block $DTX2 101 0 container.0 with minecraft:stone 3" >/dev/null
fray "$DTX2" 101 0 energy 5000
fray "$DTX2" 101 0 progress 100
ctl command "tick step 1" >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
dt_info "$DTX2" 101 0
expect "the non-fuel slot keeps the buffer" "$DT_ENERGY" 5000
expect "the non-fuel slot keeps its item" "$DT_INPUT" "minecraft:stone"
expect "the failed start leaves the fallback rate" "$DT_RATE" 80
DT_ITEMS=$(ctl command "data get block $DTX2 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $DT_ITEMS"
expect "the saved non-fuel slot is untouched" "$(python3 "$PORT/tools/parse_death.py" --slot0 "$DT_ITEMS")" "minecraft:stone|3"
echo "  non-fuel slot: buffer and slot untouched, fallback rate 80 FE/t"

# Counterfactual: an empty slot cannot start either.
dt_info "$DTX3" 101 0
expect "the empty box buffer before" "$DT_ENERGY" 0
expect "the empty box slot before" "$DT_INPUT" empty
DT_BAR0=$DT_BAR
ctl command "tick freeze" >/dev/null
fray "$DTX3" 101 0 energy 5000
fray "$DTX3" 101 0 progress "$DT_BAR0"
ctl command "tick step 1" >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
dt_info "$DTX3" 101 0
expect "the empty slot keeps the buffer" "$DT_ENERGY" 5000
expect "the empty slot stays empty" "$DT_INPUT" empty
expect "the failed start leaves the fallback rate" "$DT_RATE" 80
echo "  empty slot: buffer and slot untouched, fallback rate 80 FE/t"

echo "== FG: the rocket mycelial generator consumes one fuel item at burn start and raises its buffer by exactly its plain-rocket rate (60 FE/t for a default Fireworks(1, [])) for that item's burn ticks; a non-fuel or empty slot leaves the buffer and slot untouched =="
FW_ID=industrialforegoing:mycelial_rocket
FWX=540
FWX2=544
FWX3=548
FW_T=0

fw_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FWX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$FWX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the rocket arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((FWX - 4)) 100 -4 $((FWX3 + 4)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((FWX - 4)) 101 -4 $((FWX3 + 4)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FWX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the rocket arena transfer"
    [ "$(block_name "$FWX" 100 0)" = "minecraft:stone" ] || fail "the rocket arena floor is not stone"
}

fw_info() { # fw_info X Y Z
    local x=$1 y=$2 z=$3 pattern='\[CHAT\] Rocket Generator at ' line="" best="" best_t=-999999 t cand source attempt
    for attempt in $(seq 1 90); do
        say "industrialforegoing info $x $y $z"
        ctl wait 2 >/dev/null
        sleep 0.2
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 600 | grep -E "$pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Rocket Generator at " | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$FW_T" ]; then
            line=$best
            break
        fi
    done
    FW_T=$best_t
    FW_LINE=$line
    [ -n "$FW_LINE" ] || fail "no fresh /industrialforegoing info reply for a rocket generator"
    eval "$(python3 "$PORT/tools/parse_firework.py" "$FW_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the rocket generator info line did not parse: $FW_LINE"
    echo "  $FW_LINE" >&2
}

# One-shot readout while the world is frozen: game time does not advance, so the newest line is
# the reply to the command just sent (read back after a real-time wait for the chat round trip).
fw_info_frozen() { # fw_info_frozen X Y Z
    local x=$1 y=$2 z=$3 cand="" best="" best_t=-999999 t source
    say "industrialforegoing info $x $y $z"
    sleep 1
    for source in logs messages; do
        if [ "$source" = logs ]; then
            cand=$(ctl logs --lines 600 | grep -E '\[CHAT\] Rocket Generator at ' | tail -1 | sed 's/^.*\[CHAT\] //' || true)
        else
            cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Rocket Generator at " | head -1 || true)
        fi
        [ -n "$cand" ] || continue
        t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
        [ -n "$t" ] || continue
        if [ "$t" -ge "$best_t" ]; then
            best=$cand
            best_t=$t
        fi
    done
    FW_T=$best_t
    FW_LINE=$best
    [ -n "$FW_LINE" ] || fail "no /industrialforegoing info reply for a rocket generator while frozen"
    eval "$(python3 "$PORT/tools/parse_firework.py" "$FW_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the rocket generator info line did not parse: $FW_LINE"
    echo "  $FW_LINE" >&2
}

fw_arena
place_any "$FWX" 101 0 "$FW_ID"
place_any "$FWX2" 101 0 "$FW_ID"
place_any "$FWX3" 101 0 "$FW_ID"
fw_info "$FWX" 101 0
expect "the rocket generator block" "$(block_name "$FWX" 101 0)" "$FW_ID"
expect "the four-way facing" "$FW_FACING" west
expect "the buffer before" "$FW_ENERGY" 0
expect "the bar before" "$FW_PROGRESS" 0
expect "the bar length before" "$FW_BAR" 100
expect "the rate before (powerGeneration initial)" "$FW_RATE" 10
expect "the fuel slot before" "$FW_INPUT" empty

# FireworkGeneratorType at ce2852db: the slot predicate is a rocket item with a
# present fireworks component; getTimeAndPowerGeneration shrinks one rocket and
# returns calculate's pair — a plain default rocket (Fireworks(1, []), the
# prototype an uncomponented stack inherits) is Pair.of(80, 60). Prime the bar
# full under tick freeze (progress 100 of max 100), seed two plain rockets, step
# exactly one tick, and read back frozen: the slot fell by one, the buffer rose
# by exactly 60 FE and the bar reads 79/80.
ctl command "tick freeze" >/dev/null
ctl command "item replace block $FWX 101 0 container.0 with minecraft:firework_rocket 2" >/dev/null
fray "$FWX" 101 0 energy 0
fray "$FWX" 101 0 progress 100
ctl command "tick step 1" >/dev/null
WANT_FW_ENERGY=60
if [ "$SELFTEST" = firework ]; then
    echo "(selftest: asserting the buffer rose by 61 FE, not the artefacts 60 FE/t plain-rocket rate)"
    WANT_FW_ENERGY=61
fi
fw_info_frozen "$FWX" 101 0
expect "the buffer one generating tick raises (the artefacts 60 FE/t plain-rocket rate)" "$FW_ENERGY" "$WANT_FW_ENERGY"
expect "the bar after the start tick reads burn-time minus one" "$FW_PROGRESS" 79
expect "the bar length is one plain rocket burn's ticks" "$FW_BAR" 80
expect "the rate of the plain rocket burn" "$FW_RATE" 60
expect "the fuel slot still holds a firework rocket" "$FW_INPUT" "minecraft:firework_rocket"
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
FW_ITEMS=$(ctl command "data get block $FWX 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $FW_ITEMS"
expect "the saved slot fell by one firework rocket" "$(python3 "$PORT/tools/parse_firework.py" --slot0 "$FW_ITEMS")" "minecraft:firework_rocket|1"
echo "  one operation: firework_rocket 2 -> 1, buffer 0 -> 60 FE, progress 79/80"

# Counterfactual: a non-fuel item cannot start a burn, so a primed full bar fails to the
# fallback rate 80 and neither the buffer nor the slot moves.
fw_info "$FWX2" 101 0
expect "the non-fuel box buffer before" "$FW_ENERGY" 0
expect "the non-fuel box slot before" "$FW_INPUT" empty
ctl command "tick freeze" >/dev/null
ctl command "item replace block $FWX2 101 0 container.0 with minecraft:stone 3" >/dev/null
fray "$FWX2" 101 0 energy 5000
fray "$FWX2" 101 0 progress 100
ctl command "tick step 1" >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
fw_info "$FWX2" 101 0
expect "the non-fuel slot keeps the buffer" "$FW_ENERGY" 5000
expect "the non-fuel slot keeps its item" "$FW_INPUT" "minecraft:stone"
expect "the failed start leaves the fallback rate" "$FW_RATE" 80
FW_ITEMS=$(ctl command "data get block $FWX2 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $FW_ITEMS"
expect "the saved non-fuel slot is untouched" "$(python3 "$PORT/tools/parse_firework.py" --slot0 "$FW_ITEMS")" "minecraft:stone|3"
echo "  non-fuel slot: buffer and slot untouched, fallback rate 80 FE/t"

# Counterfactual: an empty slot cannot start either.
fw_info "$FWX3" 101 0
expect "the empty box buffer before" "$FW_ENERGY" 0
expect "the empty box slot before" "$FW_INPUT" empty
FW_BAR0=$FW_BAR
ctl command "tick freeze" >/dev/null
fray "$FWX3" 101 0 energy 5000
fray "$FWX3" 101 0 progress "$FW_BAR0"
ctl command "tick step 1" >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
fw_info "$FWX3" 101 0
expect "the empty slot keeps the buffer" "$FW_ENERGY" 5000
expect "the empty slot stays empty" "$FW_INPUT" empty
expect "the failed start leaves the fallback rate" "$FW_RATE" 80
echo "  empty slot: buffer and slot untouched, fallback rate 80 FE/t"

echo "== FH: the crimed mycelial generator consumes one fuel item at burn start and raises its buffer by exactly its crimson-fungus rate (20 FE/t for the seven flora fuels) for that item's burn ticks; a non-fuel or empty slot leaves the buffer and slot untouched =="
CM_ID=industrialforegoing:mycelial_crimed
CMX=552
CMX2=556
CMX3=560
CM_T=0

cm_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((CMX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$CMX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the crimed arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((CMX - 4)) 100 -4 $((CMX3 + 4)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((CMX - 4)) 101 -4 $((CMX3 + 4)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((CMX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the crimed arena transfer"
    [ "$(block_name "$CMX" 100 0)" = "minecraft:stone" ] || fail "the crimed arena floor is not stone"
}

cm_info() { # cm_info X Y Z
    local x=$1 y=$2 z=$3 pattern='\[CHAT\] Crimed Generator at ' line="" best="" best_t=-999999 t cand source attempt
    for attempt in $(seq 1 90); do
        say "industrialforegoing info $x $y $z"
        ctl wait 2 >/dev/null
        sleep 0.2
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 600 | grep -E "$pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Crimed Generator at " | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$CM_T" ]; then
            line=$best
            break
        fi
    done
    CM_T=$best_t
    CM_LINE=$line
    [ -n "$CM_LINE" ] || fail "no fresh /industrialforegoing info reply for a crimed generator"
    eval "$(python3 "$PORT/tools/parse_crimed.py" "$CM_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the crimed generator info line did not parse: $CM_LINE"
    echo "  $CM_LINE" >&2
}

# One-shot readout while the world is frozen: game time does not advance, so the newest line is
# the reply to the command just sent (read back after a real-time wait for the chat round trip).
cm_info_frozen() { # cm_info_frozen X Y Z
    local x=$1 y=$2 z=$3 cand="" best="" best_t=-999999 t source
    say "industrialforegoing info $x $y $z"
    sleep 1
    for source in logs messages; do
        if [ "$source" = logs ]; then
            cand=$(ctl logs --lines 600 | grep -E '\[CHAT\] Crimed Generator at ' | tail -1 | sed 's/^.*\[CHAT\] //' || true)
        else
            cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Crimed Generator at " | head -1 || true)
        fi
        [ -n "$cand" ] || continue
        t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
        [ -n "$t" ] || continue
        if [ "$t" -ge "$best_t" ]; then
            best=$cand
            best_t=$t
        fi
    done
    CM_T=$best_t
    CM_LINE=$best
    [ -n "$CM_LINE" ] || fail "no /industrialforegoing info reply for a crimed generator while frozen"
    eval "$(python3 "$PORT/tools/parse_crimed.py" "$CM_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the crimed generator info line did not parse: $CM_LINE"
    echo "  $CM_LINE" >&2
}

cm_arena
place_any "$CMX" 101 0 "$CM_ID"
place_any "$CMX2" 101 0 "$CM_ID"
place_any "$CMX3" 101 0 "$CM_ID"
cm_info "$CMX" 101 0
expect "the crimed generator block" "$(block_name "$CMX" 101 0)" "$CM_ID"
expect "the four-way facing" "$CM_FACING" west
expect "the buffer before" "$CM_ENERGY" 0
expect "the bar before" "$CM_PROGRESS" 0
expect "the bar length before" "$CM_BAR" 100
expect "the rate before (powerGeneration initial)" "$CM_RATE" 10
expect "the fuel slot before" "$CM_INPUT" empty

# CrimedGeneratorType at ce2852db: the slot predicate is calculate > 0 over ten
# exact nether-flora items in three rows; getTimeAndPowerGeneration shrinks one
# item (no crafting-remainder branch) and returns calculate's pair — crimson
# fungus is Pair.of(10 * 20, 20). Prime the bar full under tick freeze
# (progress 100 of max 100), seed two crimson fungus, step exactly one tick, and
# read back frozen: the slot fell by one, the buffer rose by exactly 20 FE and
# the bar reads 199/200.
ctl command "tick freeze" >/dev/null
ctl command "item replace block $CMX 101 0 container.0 with minecraft:crimson_fungus 2" >/dev/null
fray "$CMX" 101 0 energy 0
fray "$CMX" 101 0 progress 100
ctl command "tick step 1" >/dev/null
WANT_CM_ENERGY=20
if [ "$SELFTEST" = crimed ]; then
    echo "(selftest: asserting the buffer rose by 21 FE, not the artefacts 20 FE/t crimson-fungus rate)"
    WANT_CM_ENERGY=21
fi
cm_info_frozen "$CMX" 101 0
expect "the buffer one generating tick raises (the artefacts 20 FE/t crimson-fungus rate)" "$CM_ENERGY" "$WANT_CM_ENERGY"
expect "the bar after the start tick reads burn-time minus one" "$CM_PROGRESS" 199
expect "the bar length is one crimson fungus burn's ticks" "$CM_BAR" 200
expect "the rate of the crimson fungus burn" "$CM_RATE" 20
expect "the fuel slot still holds crimson fungus" "$CM_INPUT" "minecraft:crimson_fungus"
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
CM_ITEMS=$(ctl command "data get block $CMX 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $CM_ITEMS"
expect "the saved slot fell by one crimson fungus" "$(python3 "$PORT/tools/parse_crimed.py" --slot0 "$CM_ITEMS")" "minecraft:crimson_fungus|1"
echo "  one operation: crimson_fungus 2 -> 1, buffer 0 -> 20 FE, progress 199/200"

# Counterfactual: a non-fuel item cannot start a burn, so a primed full bar fails to the
# fallback rate 80 and neither the buffer nor the slot moves.
cm_info "$CMX2" 101 0
expect "the non-fuel box buffer before" "$CM_ENERGY" 0
expect "the non-fuel box slot before" "$CM_INPUT" empty
ctl command "tick freeze" >/dev/null
ctl command "item replace block $CMX2 101 0 container.0 with minecraft:stone 3" >/dev/null
fray "$CMX2" 101 0 energy 5000
fray "$CMX2" 101 0 progress 100
ctl command "tick step 1" >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
cm_info "$CMX2" 101 0
expect "the non-fuel slot keeps the buffer" "$CM_ENERGY" 5000
expect "the non-fuel slot keeps its item" "$CM_INPUT" "minecraft:stone"
expect "the failed start leaves the fallback rate" "$CM_RATE" 80
CM_ITEMS=$(ctl command "data get block $CMX2 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $CM_ITEMS"
expect "the saved non-fuel slot is untouched" "$(python3 "$PORT/tools/parse_crimed.py" --slot0 "$CM_ITEMS")" "minecraft:stone|3"
echo "  non-fuel slot: buffer and slot untouched, fallback rate 80 FE/t"

# Counterfactual: an empty slot cannot start either.
cm_info "$CMX3" 101 0
expect "the empty box buffer before" "$CM_ENERGY" 0
expect "the empty box slot before" "$CM_INPUT" empty
CM_BAR0=$CM_BAR
ctl command "tick freeze" >/dev/null
fray "$CMX3" 101 0 energy 5000
fray "$CMX3" 101 0 progress "$CM_BAR0"
ctl command "tick step 1" >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
cm_info "$CMX3" 101 0
expect "the empty slot keeps the buffer" "$CM_ENERGY" 5000
expect "the empty slot stays empty" "$CM_INPUT" empty
expect "the failed start leaves the fallback rate" "$CM_RATE" 80
echo "  empty slot: buffer and slot untouched, fallback rate 80 FE/t"

echo "== FI: the meatallurgic mycelial generator drains the artefacts 250 mB of meat and consumes one ingot at burn start and raises its buffer by exactly its rate (200 FE/t for Pair.of(20 * 20, 200)); a non-ingot, an empty slot or an empty tank leaves the buffer, tank and slot untouched =="
MT_ID=industrialforegoing:mycelial_meatallurgic
MTX=568
MTX2=572
MTX3=576
MTX4=580
MT_T=0

mt_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((MTX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$MTX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the meatallurgic arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((MTX - 4)) 100 -4 $((MTX4 + 4)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((MTX - 4)) 101 -4 $((MTX4 + 4)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((MTX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the meatallurgic arena transfer"
    [ "$(block_name "$MTX" 100 0)" = "minecraft:stone" ] || fail "the meatallurgic arena floor is not stone"
}

mt_info() { # mt_info X Y Z
    local x=$1 y=$2 z=$3 pattern='\[CHAT\] Meatallurgic Generator at ' line="" best="" best_t=-999999 t cand source attempt
    for attempt in $(seq 1 90); do
        say "industrialforegoing info $x $y $z"
        ctl wait 2 >/dev/null
        sleep 0.2
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 600 | grep -E "$pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Meatallurgic Generator at " | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$MT_T" ]; then
            line=$best
            break
        fi
    done
    MT_T=$best_t
    MT_LINE=$line
    [ -n "$MT_LINE" ] || fail "no fresh /industrialforegoing info reply for a meatallurgic generator"
    eval "$(python3 "$PORT/tools/parse_meatallurgic.py" "$MT_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the meatallurgic generator info line did not parse: $MT_LINE"
    echo "  $MT_LINE" >&2
}

# One-shot readout while the world is frozen: game time does not advance, so the newest line is
# the reply to the command just sent (read back after a real-time wait for the chat round trip).
mt_info_frozen() { # mt_info_frozen X Y Z
    local x=$1 y=$2 z=$3 cand="" best="" best_t=-999999 t source
    say "industrialforegoing info $x $y $z"
    sleep 1
    for source in logs messages; do
        if [ "$source" = logs ]; then
            cand=$(ctl logs --lines 600 | grep -E '\[CHAT\] Meatallurgic Generator at ' | tail -1 | sed 's/^.*\[CHAT\] //' || true)
        else
            cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Meatallurgic Generator at " | head -1 || true)
        fi
        [ -n "$cand" ] || continue
        t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
        [ -n "$t" ] || continue
        if [ "$t" -ge "$best_t" ]; then
            best=$cand
            best_t=$t
        fi
    done
    MT_T=$best_t
    MT_LINE=$best
    [ -n "$MT_LINE" ] || fail "no /industrialforegoing info reply for a meatallurgic generator while frozen"
    eval "$(python3 "$PORT/tools/parse_meatallurgic.py" "$MT_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the meatallurgic generator info line did not parse: $MT_LINE"
    echo "  $MT_LINE" >&2
}

mt_arena
place_any "$MTX" 101 0 "$MT_ID"
place_any "$MTX2" 101 0 "$MT_ID"
place_any "$MTX3" 101 0 "$MT_ID"
place_any "$MTX4" 101 0 "$MT_ID"
mt_info "$MTX" 101 0
expect "the meatallurgic generator block" "$(block_name "$MTX" 101 0)" "$MT_ID"
expect "the four-way facing" "$MT_FACING" west
expect "the buffer before" "$MT_ENERGY" 0
expect "the meat tank before" "$MT_MEAT_MB" 0
expect "the bar before" "$MT_PROGRESS" 0
expect "the bar length before" "$MT_BAR" 100
expect "the rate before (powerGeneration initial)" "$MT_RATE" 10
expect "the ingot slot before" "$MT_INPUT" empty

# MeatallurgicGeneratorType at ce2852db: canStart needs 250 mB of meat and a stacked
# c:ingots slot item; getTimeAndPowerGeneration drains 250 mB (drainForced), shrinks
# one item (no crafting-remainder branch) and returns Pair.of(20 * 20, 200). Prime
# the bar full under tick freeze (progress 100 of max 100), seed two iron ingots and
# 1,000 mB of meat, step exactly one tick, and read back frozen: the slot fell by one,
# the tank fell by 250 mB, the buffer rose by exactly 200 FE and the bar reads 399/400.
ctl command "tick freeze" >/dev/null
ctl command "item replace block $MTX 101 0 container.0 with minecraft:iron_ingot 2" >/dev/null
fray "$MTX" 101 0 fluid meat 1000
fray "$MTX" 101 0 energy 0
fray "$MTX" 101 0 progress 100
ctl command "tick step 1" >/dev/null
WANT_MT_ENERGY=200
if [ "$SELFTEST" = meatallurgic ]; then
    echo "(selftest: asserting the buffer rose by 201 FE, not the artefacts 200 FE/t meat-plus-ingot rate)"
    WANT_MT_ENERGY=201
fi
mt_info_frozen "$MTX" 101 0
expect "the buffer one generating tick raises (the artefacts 200 FE/t meat-plus-ingot rate)" "$MT_ENERGY" "$WANT_MT_ENERGY"
expect "the meat one burn start drains (the artefacts 250 mB field)" "$MT_MEAT_MB" 750
expect "the bar after the start tick reads burn-time minus one" "$MT_PROGRESS" 399
expect "the bar length is the meatallurgic burn's ticks" "$MT_BAR" 400
expect "the rate of the meatallurgic burn" "$MT_RATE" 200
expect "the ingot slot still holds iron ingot" "$MT_INPUT" "minecraft:iron_ingot"
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
MT_ITEMS=$(ctl command "data get block $MTX 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $MT_ITEMS"
expect "the saved slot fell by one iron ingot" "$(python3 "$PORT/tools/parse_meatallurgic.py" --slot0 "$MT_ITEMS")" "minecraft:iron_ingot|1"
MT_FLUIDS=$(ctl command "data get block $MTX 101 0 fluids" | jq -r '.chat[0] // empty')
echo "  fluids: $MT_FLUIDS"
eval "$(python3 "$PORT/tools/parse_meatallurgic.py" --tanks "$MT_FLUIDS")"
expect "the saved tank fell by the artefact field" "$IN" "industrialforegoing:meat|750"
echo "  one operation: iron_ingot 2 -> 1, meat 1000 -> 750 mB, buffer 0 -> 200 FE, progress 399/400"

# Counterfactual: a non-ingot item cannot start a burn even with meat in the tank, so a
# primed full bar fails to the fallback rate 80 and neither the buffer, the tank nor
# the slot moves (upstream's literal guard would drain and shrink a bypassed item —
# the enforced-predicate deviation stated in notes.md).
mt_info "$MTX2" 101 0
expect "the non-fuel box buffer before" "$MT_ENERGY" 0
expect "the non-fuel box tank before" "$MT_MEAT_MB" 0
expect "the non-fuel box slot before" "$MT_INPUT" empty
ctl command "tick freeze" >/dev/null
ctl command "item replace block $MTX2 101 0 container.0 with minecraft:stone 3" >/dev/null
fray "$MTX2" 101 0 fluid meat 1000
fray "$MTX2" 101 0 energy 5000
fray "$MTX2" 101 0 progress 100
ctl command "tick step 1" >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
mt_info "$MTX2" 101 0
expect "the non-fuel slot keeps the buffer" "$MT_ENERGY" 5000
expect "the non-fuel slot keeps the meat" "$MT_MEAT_MB" 1000
expect "the non-fuel slot keeps its item" "$MT_INPUT" "minecraft:stone"
expect "the failed start leaves the fallback rate" "$MT_RATE" 80
MT_ITEMS=$(ctl command "data get block $MTX2 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $MT_ITEMS"
expect "the saved non-fuel slot is untouched" "$(python3 "$PORT/tools/parse_meatallurgic.py" --slot0 "$MT_ITEMS")" "minecraft:stone|3"
echo "  non-fuel slot: buffer, tank and slot untouched, fallback rate 80 FE/t"

# Counterfactual: an empty slot cannot start either, even with meat in the tank.
mt_info "$MTX3" 101 0
expect "the empty-slot box buffer before" "$MT_ENERGY" 0
expect "the empty-slot box slot before" "$MT_INPUT" empty
MT_BAR0=$MT_BAR
ctl command "tick freeze" >/dev/null
fray "$MTX3" 101 0 fluid meat 1000
fray "$MTX3" 101 0 energy 5000
fray "$MTX3" 101 0 progress "$MT_BAR0"
ctl command "tick step 1" >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
mt_info "$MTX3" 101 0
expect "the empty slot keeps the buffer" "$MT_ENERGY" 5000
expect "the empty slot keeps the meat" "$MT_MEAT_MB" 1000
expect "the empty slot stays empty" "$MT_INPUT" empty
expect "the failed start leaves the fallback rate" "$MT_RATE" 80
echo "  empty slot: buffer and tank untouched, fallback rate 80 FE/t"

# Counterfactual: an ingot cannot start a burn on an empty tank either — both inputs
# are required, so neither the ingot nor the buffer moves.
mt_info "$MTX4" 101 0
expect "the empty-tank box buffer before" "$MT_ENERGY" 0
expect "the empty-tank box tank before" "$MT_MEAT_MB" 0
expect "the empty-tank box slot before" "$MT_INPUT" empty
ctl command "tick freeze" >/dev/null
ctl command "item replace block $MTX4 101 0 container.0 with minecraft:iron_ingot 2" >/dev/null
fray "$MTX4" 101 0 energy 5000
fray "$MTX4" 101 0 progress 100
ctl command "tick step 1" >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
mt_info "$MTX4" 101 0
expect "the empty tank keeps the buffer" "$MT_ENERGY" 5000
expect "the empty tank stays empty" "$MT_MEAT_MB" 0
expect "the ingot slot keeps its items" "$MT_INPUT" "minecraft:iron_ingot"
expect "the failed start leaves the fallback rate" "$MT_RATE" 80
MT_ITEMS=$(ctl command "data get block $MTX4 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $MT_ITEMS"
expect "the saved ingot slot is untouched" "$(python3 "$PORT/tools/parse_meatallurgic.py" --slot0 "$MT_ITEMS")" "minecraft:iron_ingot|2"
echo "  empty tank: buffer and slot untouched, fallback rate 80 FE/t"

echo "== FJ: the culinary mycelial generator consumes one food item at burn start and raises its buffer by exactly its computed cooked-beef rate (1024 FE/t for Pair.of(8 * 160, (int) (12.8 * 80))); a non-food or empty slot leaves the buffer and slot untouched =="
CU_ID=industrialforegoing:mycelial_culinary
CUX=584
CUX2=588
CUX3=592
CU_T=0

cu_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((CUX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$CUX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the culinary arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((CUX - 4)) 100 -4 $((CUX3 + 4)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((CUX - 4)) 101 -4 $((CUX3 + 4)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((CUX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the culinary arena transfer"
    [ "$(block_name "$CUX" 100 0)" = "minecraft:stone" ] || fail "the culinary arena floor is not stone"
}

cu_info() { # cu_info X Y Z
    local x=$1 y=$2 z=$3 pattern='\[CHAT\] Culinary Generator at ' line="" best="" best_t=-999999 t cand source attempt
    for attempt in $(seq 1 90); do
        say "industrialforegoing info $x $y $z"
        ctl wait 2 >/dev/null
        sleep 0.2
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 600 | grep -E "$pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Culinary Generator at " | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$CU_T" ]; then
            line=$best
            break
        fi
    done
    CU_T=$best_t
    CU_LINE=$line
    [ -n "$CU_LINE" ] || fail "no fresh /industrialforegoing info reply for a culinary generator"
    eval "$(python3 "$PORT/tools/parse_culinary.py" "$CU_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the culinary generator info line did not parse: $CU_LINE"
    echo "  $CU_LINE" >&2
}

# One-shot readout while the world is frozen: game time does not advance, so the newest line is
# the reply to the command just sent (read back after a real-time wait for the chat round trip).
cu_info_frozen() { # cu_info_frozen X Y Z
    local x=$1 y=$2 z=$3 cand="" best="" best_t=-999999 t source
    say "industrialforegoing info $x $y $z"
    sleep 1
    for source in logs messages; do
        if [ "$source" = logs ]; then
            cand=$(ctl logs --lines 600 | grep -E '\[CHAT\] Culinary Generator at ' | tail -1 | sed 's/^.*\[CHAT\] //' || true)
        else
            cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Culinary Generator at " | head -1 || true)
        fi
        [ -n "$cand" ] || continue
        t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
        [ -n "$t" ] || continue
        if [ "$t" -ge "$best_t" ]; then
            best=$cand
            best_t=$t
        fi
    done
    CU_T=$best_t
    CU_LINE=$best
    [ -n "$CU_LINE" ] || fail "no /industrialforegoing info reply for a culinary generator while frozen"
    eval "$(python3 "$PORT/tools/parse_culinary.py" "$CU_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the culinary generator info line did not parse: $CU_LINE"
    echo "  $CU_LINE" >&2
}

cu_arena
place_any "$CUX" 101 0 "$CU_ID"
place_any "$CUX2" 101 0 "$CU_ID"
place_any "$CUX3" 101 0 "$CU_ID"
cu_info "$CUX" 101 0
expect "the culinary generator block" "$(block_name "$CUX" 101 0)" "$CU_ID"
expect "the four-way facing" "$CU_FACING" west
expect "the buffer before" "$CU_ENERGY" 0
expect "the bar before" "$CU_PROGRESS" 0
expect "the bar length before" "$CU_BAR" 100
expect "the rate before (powerGeneration initial)" "$CU_RATE" 10
expect "the fuel slot before" "$CU_INPUT" empty

# CulinaryGeneratorType at ce2852db: the slot predicate is effective food-component
# presence; getTimeAndPowerGeneration shrinks one item (no crafting-remainder
# branch) and returns calculate's computed pair — cooked beef is
# Pair.of(8 * 160, (int) (12.8 * 80)) = Pair.of(1280, 1024). Prime the bar full
# under tick freeze (progress 100 of max 100), seed two cooked beef, step exactly
# one tick, and read back frozen: the slot fell by one, the buffer rose by exactly
# 1024 FE and the bar reads 1279/1280.
ctl command "tick freeze" >/dev/null
ctl command "item replace block $CUX 101 0 container.0 with minecraft:cooked_beef 2" >/dev/null
fray "$CUX" 101 0 energy 0
fray "$CUX" 101 0 progress 100
ctl command "tick step 1" >/dev/null
WANT_CU_ENERGY=1024
if [ "$SELFTEST" = culinary ]; then
    echo "(selftest: asserting the buffer rose by 1025 FE, not the artefacts 1024 FE/t cooked-beef rate)"
    WANT_CU_ENERGY=1025
fi
cu_info_frozen "$CUX" 101 0
expect "the buffer one generating tick raises (the artefacts 1024 FE/t cooked-beef rate)" "$CU_ENERGY" "$WANT_CU_ENERGY"
expect "the bar after the start tick reads burn-time minus one" "$CU_PROGRESS" 1279
expect "the bar length is one cooked beef burn's ticks" "$CU_BAR" 1280
expect "the rate of the cooked beef burn" "$CU_RATE" 1024
expect "the fuel slot still holds cooked beef" "$CU_INPUT" "minecraft:cooked_beef"
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
CU_ITEMS=$(ctl command "data get block $CUX 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $CU_ITEMS"
expect "the saved slot fell by one cooked beef" "$(python3 "$PORT/tools/parse_culinary.py" --slot0 "$CU_ITEMS")" "minecraft:cooked_beef|1"
echo "  one operation: cooked_beef 2 -> 1, buffer 0 -> 1024 FE, progress 1279/1280"

# Counterfactual: a non-food item cannot start a burn, so a primed full bar fails to the
# fallback rate 80 and neither the buffer nor the slot moves.
cu_info "$CUX2" 101 0
expect "the non-fuel box buffer before" "$CU_ENERGY" 0
expect "the non-fuel box slot before" "$CU_INPUT" empty
ctl command "tick freeze" >/dev/null
ctl command "item replace block $CUX2 101 0 container.0 with minecraft:stone 3" >/dev/null
fray "$CUX2" 101 0 energy 5000
fray "$CUX2" 101 0 progress 100
ctl command "tick step 1" >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
cu_info "$CUX2" 101 0
expect "the non-fuel slot keeps the buffer" "$CU_ENERGY" 5000
expect "the non-fuel slot keeps its item" "$CU_INPUT" "minecraft:stone"
expect "the failed start leaves the fallback rate" "$CU_RATE" 80
CU_ITEMS=$(ctl command "data get block $CUX2 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $CU_ITEMS"
expect "the saved non-fuel slot is untouched" "$(python3 "$PORT/tools/parse_culinary.py" --slot0 "$CU_ITEMS")" "minecraft:stone|3"
echo "  non-fuel slot: buffer and slot untouched, fallback rate 80 FE/t"

# Counterfactual: an empty slot cannot start either.
cu_info "$CUX3" 101 0
expect "the empty box buffer before" "$CU_ENERGY" 0
expect "the empty box slot before" "$CU_INPUT" empty
CU_BAR0=$CU_BAR
ctl command "tick freeze" >/dev/null
fray "$CUX3" 101 0 energy 5000
fray "$CUX3" 101 0 progress "$CU_BAR0"
ctl command "tick step 1" >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
cu_info "$CUX3" 101 0
expect "the empty slot keeps the buffer" "$CU_ENERGY" 5000
expect "the empty slot stays empty" "$CU_INPUT" empty
expect "the failed start leaves the fallback rate" "$CU_RATE" 80
echo "  empty slot: buffer and slot untouched, fallback rate 80 FE/t"

echo "== FK: the potion mycelial generator defers a brewed potion honestly (blocked(potion_effects_readback): buffer, slot and bar untouched at the fallback rate 80, readout names the block), burns a plain bottle exactly (80 ticks at 10 FE/t, glass-bottle remainder) and a custom-effects-only potion exactly (680 ticks at 90 FE/t; one-stack leaves a glass bottle, a pair shrinks by one); a non-potion or empty slot leaves the buffer and slot untouched =="
PO_ID=industrialforegoing:mycelial_potion
POX=596
POX2=600
POX3=604
POX4=608
PO_T=0
# The brewed potion seeded below carries potion_contents
# {potion:"minecraft:strong_strength"}: at this pin no surface resolves a brewed
# id to its effects, so 0.2.42 defers it (blocked(potion_effects_readback)) instead
# of burning the old embedded-table pair Pair.of(1880, 40).
PO_SEED='minecraft:potion[minecraft:potion_contents={potion:"minecraft:strong_strength"}]'
# The custom-effects-only potion: no brewed id, one custom effect (speed,
# 600 ticks, amplifier 2) read from the stack's own component at runtime, so
# calculate gives Pair.of(80 + 600, (int) (pow(1 + 2, 2) * 10)) = Pair.of(680, 90).
PO_CUSTOM_SEED='minecraft:potion[minecraft:potion_contents={custom_effects:[{id:"minecraft:speed",duration:600,amplifier:2}]}]'

po_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((POX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$POX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the potion arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((POX - 4)) 100 -4 $((POX4 + 4)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((POX - 4)) 101 -4 $((POX4 + 4)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((POX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the potion arena transfer"
    [ "$(block_name "$POX" 100 0)" = "minecraft:stone" ] || fail "the potion arena floor is not stone"
}

po_info() { # po_info X Y Z
    local x=$1 y=$2 z=$3 pattern='\[CHAT\] Potion Generator at ' line="" best="" best_t=-999999 t cand source attempt
    for attempt in $(seq 1 90); do
        say "industrialforegoing info $x $y $z"
        ctl wait 2 >/dev/null
        sleep 0.2
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 600 | grep -E "$pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Potion Generator at " | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$PO_T" ]; then
            line=$best
            break
        fi
    done
    PO_T=$best_t
    PO_LINE=$line
    [ -n "$PO_LINE" ] || fail "no fresh /industrialforegoing info reply for a potion generator"
    eval "$(python3 "$PORT/tools/parse_potion.py" "$PO_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the potion generator info line did not parse: $PO_LINE"
    echo "  $PO_LINE" >&2
}

# One-shot readout while the world is frozen: game time does not advance, so the newest line is
# the reply to the command just sent (read back after a real-time wait for the chat round trip).
po_info_frozen() { # po_info_frozen X Y Z
    local x=$1 y=$2 z=$3 cand="" best="" best_t=-999999 t source
    say "industrialforegoing info $x $y $z"
    sleep 1
    for source in logs messages; do
        if [ "$source" = logs ]; then
            cand=$(ctl logs --lines 600 | grep -E '\[CHAT\] Potion Generator at ' | tail -1 | sed 's/^.*\[CHAT\] //' || true)
        else
            cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Potion Generator at " | head -1 || true)
        fi
        [ -n "$cand" ] || continue
        t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
        [ -n "$t" ] || continue
        if [ "$t" -ge "$best_t" ]; then
            best=$cand
            best_t=$t
        fi
    done
    PO_T=$best_t
    PO_LINE=$best
    [ -n "$PO_LINE" ] || fail "no /industrialforegoing info reply for a potion generator while frozen"
    eval "$(python3 "$PORT/tools/parse_potion.py" "$PO_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the potion generator info line did not parse: $PO_LINE"
    echo "  $PO_LINE" >&2
}

po_arena
place_any "$POX" 101 0 "$PO_ID"
place_any "$POX2" 101 0 "$PO_ID"
place_any "$POX3" 101 0 "$PO_ID"
place_any "$POX4" 101 0 "$PO_ID"
po_info "$POX" 101 0
expect "the potion generator block" "$(block_name "$POX" 101 0)" "$PO_ID"
expect "the four-way facing" "$PO_FACING" west
expect "the buffer before" "$PO_ENERGY" 0
expect "the bar before" "$PO_PROGRESS" 0
expect "the bar length before" "$PO_BAR" 100
expect "the rate before (powerGeneration initial)" "$PO_RATE" 10
expect "the fuel slot before" "$PO_INPUT" empty
expect "no brewed potion is deferred before seeding" "$PO_BREWED" none

# PotionGeneratorType at ce2852db: the slot predicate is the potion item class;
# getTimeAndPowerGeneration takes the potion at burn start and returns
# calculate's pair over getAllEffects (brewed + custom). At this pin no host
# surface resolves a brewed potion id to its effects and no data file carries
# them (blocked(potion_effects_readback)), so a brewed stack is deferred:
# prime the bar full under tick freeze (progress 100 of max 100), seed one
# brewed potion, step exactly one tick, and read back frozen: the buffer is
# untouched, the failed start leaves progress 0/0 at the fallback rate 80, the
# slot still holds the potion, and the readout names the block. Never a faked
# zero-sum burn.
ctl command "tick freeze" >/dev/null
ctl command "item replace block $POX 101 0 container.0 with $PO_SEED 1" >/dev/null
fray "$POX" 101 0 energy 0
fray "$POX" 101 0 progress 100
ctl command "tick step 1" >/dev/null
WANT_PO_ENERGY=0
if [ "$SELFTEST" = potion ]; then
    echo "(selftest: asserting the artefacts 40 FE/t strong-strength rate the deferred build no longer burns)"
    WANT_PO_ENERGY=40
fi
po_info_frozen "$POX" 101 0
expect "the deferred brewed potion leaves the buffer untouched" "$PO_ENERGY" "$WANT_PO_ENERGY"
expect "the failed start collapses the bar" "$PO_PROGRESS" 0
expect "the failed start leaves a zero-length bar" "$PO_BAR" 0
expect "the failed start leaves the fallback rate" "$PO_RATE" 80
expect "the brewed potion is reported deferred in the readout" "$PO_BREWED" "blocked(potion_effects_readback)"
expect "the fuel slot still holds the brewed potion" "$PO_INPUT" "minecraft:potion"
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
PO_ITEMS=$(ctl command "data get block $POX 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $PO_ITEMS"
expect "the saved brewed potion is untouched" "$(python3 "$PORT/tools/parse_potion.py" --slot0 "$PO_ITEMS")" "minecraft:potion|1"
echo "  brewed deferral: strong_strength potion x1 untouched, buffer 0 FE, progress 0/0, rate 80 FE/t, brewed blocked(potion_effects_readback)"

# The expressible plain bottle: no brewed id and no custom effects, so
# calculate is the empty-contents row Pair.of(80, 10) at every exponent.
# Reset POX fresh, seed one plain potion, prime and step one tick: the
# one-stack leaves a glass bottle, the buffer rises by exactly 10 FE and
# the bar reads 79/80.
ctl command "execute in minecraft:the_end run setblock $POX 101 0 minecraft:air" >/dev/null
ctl wait 4 >/dev/null
place_any "$POX" 101 0 "$PO_ID"
po_info "$POX" 101 0
expect "the reset box buffer before" "$PO_ENERGY" 0
expect "the reset box slot before" "$PO_INPUT" empty
expect "the reset box brewed before" "$PO_BREWED" none
ctl command "tick freeze" >/dev/null
ctl command "item replace block $POX 101 0 container.0 with minecraft:potion 1" >/dev/null
fray "$POX" 101 0 energy 0
fray "$POX" 101 0 progress 100
ctl command "tick step 1" >/dev/null
po_info_frozen "$POX" 101 0
expect "the plain bottle buffer one tick raises" "$PO_ENERGY" 10
expect "the plain bottle bar after the start tick" "$PO_PROGRESS" 79
expect "the plain bottle bar length" "$PO_BAR" 80
expect "the plain bottle rate" "$PO_RATE" 10
expect "the plain bottle brewed field" "$PO_BREWED" none
expect "the fuel slot holds the remainder bottle" "$PO_INPUT" "minecraft:glass_bottle"
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
PO_ITEMS=$(ctl command "data get block $POX 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $PO_ITEMS"
expect "the saved plain one-stack was replaced by one glass bottle" "$(python3 "$PORT/tools/parse_potion.py" --slot0 "$PO_ITEMS")" "minecraft:glass_bottle|1"
echo "  plain operation: potion x1 -> glass_bottle x1 (remainder), buffer 0 -> 10 FE, progress 79/80"

# The expressible custom-effects potion: custom_effects only (speed 600
# ticks, amplifier 2) read from the stack's own component at runtime, so
# calculate is Pair.of(680, 90). One-stack leaves a glass bottle.
po_info "$POX2" 101 0
expect "the custom box buffer before" "$PO_ENERGY" 0
expect "the custom box slot before" "$PO_INPUT" empty
expect "the custom box brewed before" "$PO_BREWED" none
ctl command "tick freeze" >/dev/null
ctl command "item replace block $POX2 101 0 container.0 with $PO_CUSTOM_SEED 1" >/dev/null
fray "$POX2" 101 0 energy 0
fray "$POX2" 101 0 progress 100
ctl command "tick step 1" >/dev/null
po_info_frozen "$POX2" 101 0
expect "the custom potion buffer one tick raises" "$PO_ENERGY" 90
expect "the custom potion bar after the start tick" "$PO_PROGRESS" 679
expect "the custom potion bar length" "$PO_BAR" 680
expect "the custom potion rate" "$PO_RATE" 90
expect "the custom potion brewed field" "$PO_BREWED" none
expect "the custom fuel slot holds the remainder bottle" "$PO_INPUT" "minecraft:glass_bottle"
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
PO_ITEMS=$(ctl command "data get block $POX2 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $PO_ITEMS"
expect "the saved custom one-stack was replaced by one glass bottle" "$(python3 "$PORT/tools/parse_potion.py" --slot0 "$PO_ITEMS")" "minecraft:glass_bottle|1"
echo "  custom operation: custom-effects potion x1 -> glass_bottle x1 (remainder), buffer 0 -> 90 FE, progress 679/680"

# The deeper-stack branch: reset POX2 fresh, seed two plain potions past
# the slot's stack limit, prime and step one tick — the slot shrinks by one
# and keeps the potion, at the plain pair. (A custom-effects pair seeded the
# same way does not start a burn at this pin — measured 0/0 at fallback 80
# in run 49698393857 — and count 2 above the max stack of 1 is unreachable
# in normal play, so the branch is proven on the plain pair instead.)
ctl command "execute in minecraft:the_end run setblock $POX2 101 0 minecraft:air" >/dev/null
ctl wait 4 >/dev/null
place_any "$POX2" 101 0 "$PO_ID"
po_info "$POX2" 101 0
expect "the paired box buffer before" "$PO_ENERGY" 0
expect "the paired box slot before" "$PO_INPUT" empty
expect "the paired box brewed before" "$PO_BREWED" none
ctl command "tick freeze" >/dev/null
# `item replace` refuses a count above the potion's max stack size of 1 (the
# first attempt seeded nothing here); the pair is merged in as saved NBT under
# the freeze instead, which the probe measured at count 2.
ctl command "data merge block $POX2 101 0 {Items:[{Slot:0b,count:2,id:\"minecraft:potion\"}]}" >/dev/null
PO_SEEDED=$(ctl command "data get block $POX2 101 0 Items" | jq -r '.chat[0] // empty')
echo "  seeded pair items: $PO_SEEDED"
fray "$POX2" 101 0 energy 0
fray "$POX2" 101 0 progress 100
ctl command "tick step 1" >/dev/null
po_info_frozen "$POX2" 101 0
expect "the paired box buffer one tick raises (the plain 10 FE/t rate)" "$PO_ENERGY" 10
expect "the paired box bar after the start tick reads burn-time minus one" "$PO_PROGRESS" 79
expect "the paired box bar length" "$PO_BAR" 80
expect "the paired box rate" "$PO_RATE" 10
expect "the paired box brewed field" "$PO_BREWED" none
expect "the paired box slot still holds the potion" "$PO_INPUT" "minecraft:potion"
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
PO_ITEMS=$(ctl command "data get block $POX2 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $PO_ITEMS"
expect "the saved pair shrank by one potion" "$(python3 "$PORT/tools/parse_potion.py" --slot0 "$PO_ITEMS")" "minecraft:potion|1"
echo "  paired operation: plain potion 2 -> 1 (shrink branch), buffer 0 -> 10 FE, progress 79/80"

# Counterfactual: a non-potion item cannot start a burn, so a primed full bar
# fails to the fallback rate 80 and neither the buffer nor the slot moves.
po_info "$POX3" 101 0
expect "the non-fuel box buffer before" "$PO_ENERGY" 0
expect "the non-fuel box slot before" "$PO_INPUT" empty
ctl command "tick freeze" >/dev/null
ctl command "item replace block $POX3 101 0 container.0 with minecraft:stone 3" >/dev/null
fray "$POX3" 101 0 energy 5000
fray "$POX3" 101 0 progress 100
ctl command "tick step 1" >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
po_info "$POX3" 101 0
expect "the non-fuel slot keeps the buffer" "$PO_ENERGY" 5000
expect "the non-fuel slot keeps its item" "$PO_INPUT" "minecraft:stone"
expect "the failed start leaves the fallback rate" "$PO_RATE" 80
PO_ITEMS=$(ctl command "data get block $POX3 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $PO_ITEMS"
expect "the saved non-fuel slot is untouched" "$(python3 "$PORT/tools/parse_potion.py" --slot0 "$PO_ITEMS")" "minecraft:stone|3"
echo "  non-fuel slot: buffer and slot untouched, fallback rate 80 FE/t"

# Counterfactual: an empty slot cannot start either.
po_info "$POX4" 101 0
expect "the empty box buffer before" "$PO_ENERGY" 0
expect "the empty box slot before" "$PO_INPUT" empty
PO_BAR0=$PO_BAR
ctl command "tick freeze" >/dev/null
fray "$POX4" 101 0 energy 5000
fray "$POX4" 101 0 progress "$PO_BAR0"
ctl command "tick step 1" >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
po_info "$POX4" 101 0
expect "the empty slot keeps the buffer" "$PO_ENERGY" 5000
expect "the empty slot stays empty" "$PO_INPUT" empty
expect "the failed start leaves the fallback rate" "$PO_RATE" 80
echo "  empty slot: buffer and slot untouched, fallback rate 80 FE/t"

echo "== FL: the disenchantment mycelial generator empties its enchanted fuel slot at burn start, leaves the disenchanted plain item in its output slot, and raises its buffer by exactly its computed sharpness rate (160 FE/t for Pair.of((14 - 10) * 80, (int) (160 * (5 / 5)))); a non-enchanted or empty fuel slot leaves both slots and the buffer untouched =="
DE_ID=industrialforegoing:mycelial_disenchantment
DEX=612
DEX2=616
DEX3=620
DEX4=624
DEX5=628
DE_T=0
# The Sharpness V sword seeded below: weight 10, max level 5, so
# DisenchantmentGeneratorType.calculate gives Pair.of((14 - 10) * 80,
# (int) (160 * (5 / 5))) = Pair.of(320, 160).
DE_SEED='minecraft:diamond_sword[minecraft:enchantments={"minecraft:sharpness":5}]'
DE_BOOK_SEED='minecraft:enchanted_book[minecraft:stored_enchantments={"minecraft:sharpness":5}]'

de_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((DEX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$DEX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the disenchantment arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((DEX - 4)) 100 -4 $((DEX5 + 4)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((DEX - 4)) 101 -4 $((DEX5 + 4)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((DEX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the disenchantment arena transfer"
    [ "$(block_name "$DEX" 100 0)" = "minecraft:stone" ] || fail "the disenchantment arena floor is not stone"
}

de_info() { # de_info X Y Z
    local x=$1 y=$2 z=$3 pattern='\[CHAT\] Disenchantment Generator at ' line="" best="" best_t=-999999 t cand source attempt
    for attempt in $(seq 1 90); do
        say "industrialforegoing info $x $y $z"
        ctl wait 2 >/dev/null
        sleep 0.2
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 600 | grep -E "$pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Disenchantment Generator at " | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$DE_T" ]; then
            line=$best
            break
        fi
    done
    DE_T=$best_t
    DE_LINE=$line
    [ -n "$DE_LINE" ] || fail "no fresh /industrialforegoing info reply for a disenchantment generator"
    eval "$(python3 "$PORT/tools/parse_disenchant.py" "$DE_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the disenchantment generator info line did not parse: $DE_LINE"
    echo "  $DE_LINE" >&2
}

# One-shot readout while the world is frozen: game time does not advance, so the newest line is
# the reply to the command just sent (read back after a real-time wait for the chat round trip).
de_info_frozen() { # de_info_frozen X Y Z
    local x=$1 y=$2 z=$3 cand="" best="" best_t=-999999 t source
    say "industrialforegoing info $x $y $z"
    sleep 1
    for source in logs messages; do
        if [ "$source" = logs ]; then
            cand=$(ctl logs --lines 600 | grep -E '\[CHAT\] Disenchantment Generator at ' | tail -1 | sed 's/^.*\[CHAT\] //' || true)
        else
            cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Disenchantment Generator at " | head -1 || true)
        fi
        [ -n "$cand" ] || continue
        t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
        [ -n "$t" ] || continue
        if [ "$t" -ge "$best_t" ]; then
            best=$cand
            best_t=$t
        fi
    done
    DE_T=$best_t
    DE_LINE=$best
    [ -n "$DE_LINE" ] || fail "no /industrialforegoing info reply for a disenchantment generator while frozen"
    eval "$(python3 "$PORT/tools/parse_disenchant.py" "$DE_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the disenchantment generator info line did not parse: $DE_LINE"
    echo "  $DE_LINE" >&2
}

de_arena
place_any "$DEX" 101 0 "$DE_ID"
place_any "$DEX2" 101 0 "$DE_ID"
place_any "$DEX3" 101 0 "$DE_ID"
place_any "$DEX4" 101 0 "$DE_ID"
place_any "$DEX5" 101 0 "$DE_ID"
de_info "$DEX" 101 0
expect "the disenchantment generator block" "$(block_name "$DEX" 101 0)" "$DE_ID"
expect "the four-way facing" "$DE_FACING" west
expect "the buffer before" "$DE_ENERGY" 0
expect "the bar before" "$DE_PROGRESS" 0
expect "the bar length before" "$DE_BAR" 100
expect "the rate before (powerGeneration initial)" "$DE_RATE" 10
expect "the fuel slot before" "$DE_INPUT" empty
expect "the output slot before" "$DE_OUTPUT" empty

# DisenchantmentGeneratorType at ce2852db: slot 0's predicate is enchanted-or-
# book and canStart requires slot 1 empty; getTimeAndPowerGeneration empties
# slot 0 whole, puts a fresh plain stack of the fuel item in slot 1 and
# returns calculate's computed pair — Sharpness V is Pair.of(320, 160).
# Prime the bar full under tick freeze (progress 100 of max 100), seed one
# Sharpness V sword in slot 0, step exactly one tick, and read back frozen:
# slot 0 empty, slot 1 the plain sword, the buffer rose by exactly 160 FE and
# the bar reads 319/320.
ctl command "tick freeze" >/dev/null
ctl command "item replace block $DEX 101 0 container.0 with $DE_SEED 1" >/dev/null
fray "$DEX" 101 0 energy 0
fray "$DEX" 101 0 progress 100
ctl command "tick step 1" >/dev/null
WANT_DE_ENERGY=160
if [ "$SELFTEST" = disenchantment ]; then
    echo "(selftest: asserting the buffer rose by 161 FE, not the artefacts 160 FE/t sharpness rate)"
    WANT_DE_ENERGY=161
fi
de_info_frozen "$DEX" 101 0
expect "the buffer one generating tick raises (the artefacts 160 FE/t sharpness rate)" "$DE_ENERGY" "$WANT_DE_ENERGY"
expect "the bar after the start tick reads burn-time minus one" "$DE_PROGRESS" 319
expect "the bar length is one sharpness burn's ticks" "$DE_BAR" 320
expect "the rate of the sharpness burn" "$DE_RATE" 160
expect "the fuel slot emptied at burn start" "$DE_INPUT" empty
expect "the output slot holds the disenchanted sword" "$DE_OUTPUT" "minecraft:diamond_sword"
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
DE_ITEMS=$(ctl command "data get block $DEX 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $DE_ITEMS"
expect "the saved fuel slot is empty" "$(python3 "$PORT/tools/parse_disenchant.py" --slot0 "$DE_ITEMS")" "none|0"
expect "the saved output slot holds one plain sword" "$(python3 "$PORT/tools/parse_disenchant.py" --slot1 "$DE_ITEMS")" "minecraft:diamond_sword|1"
echo "  one operation: sharpness sword x1 -> slot0 empty, slot1 plain sword x1, buffer 0 -> 160 FE, progress 319/320"

# The deeper-stack branch: seed two of the same sword past the slot's stack
# limit (`item replace` refuses count 2; measured on the potion tier), prime
# and step one tick — slot 0 is emptied whole at the same computed pair.
de_info "$DEX2" 101 0
expect "the paired box buffer before" "$DE_ENERGY" 0
expect "the paired box fuel slot before" "$DE_INPUT" empty
expect "the paired box output slot before" "$DE_OUTPUT" empty
ctl command "tick freeze" >/dev/null
ctl command "data merge block $DEX2 101 0 {Items:[{Slot:0b,count:2,id:\"minecraft:diamond_sword\",components:{\"minecraft:enchantments\":{\"minecraft:sharpness\":5}}}]}" >/dev/null
DE_SEEDED=$(ctl command "data get block $DEX2 101 0 Items" | jq -r '.chat[0] // empty')
echo "  seeded pair items: $DE_SEEDED"
fray "$DEX2" 101 0 energy 0
fray "$DEX2" 101 0 progress 100
ctl command "tick step 1" >/dev/null
de_info_frozen "$DEX2" 101 0
expect "the paired box buffer one tick raises (the artefacts 160 FE/t rate)" "$DE_ENERGY" 160
expect "the paired box bar after the start tick reads burn-time minus one" "$DE_PROGRESS" 319
expect "the paired box bar length" "$DE_BAR" 320
expect "the paired box rate" "$DE_RATE" 160
expect "the paired box fuel slot emptied whole" "$DE_INPUT" empty
expect "the paired box output slot holds the plain sword" "$DE_OUTPUT" "minecraft:diamond_sword"
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
DE_ITEMS=$(ctl command "data get block $DEX2 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $DE_ITEMS"
expect "the saved paired fuel slot is empty" "$(python3 "$PORT/tools/parse_disenchant.py" --slot0 "$DE_ITEMS")" "none|0"
expect "the saved paired output slot holds one plain sword" "$(python3 "$PORT/tools/parse_disenchant.py" --slot1 "$DE_ITEMS")" "minecraft:diamond_sword|1"
echo "  paired operation: sharpness sword x2 -> slot0 empty, slot1 plain sword x1, buffer 0 -> 160 FE, progress 319/320"

# Counterfactual: a plain (unenchanted) item cannot start a burn, so a primed
# full bar fails to the fallback rate 80 and neither slot nor the buffer moves.
de_info "$DEX3" 101 0
expect "the non-fuel box buffer before" "$DE_ENERGY" 0
expect "the non-fuel box fuel slot before" "$DE_INPUT" empty
ctl command "tick freeze" >/dev/null
ctl command "item replace block $DEX3 101 0 container.0 with minecraft:diamond_sword 1" >/dev/null
fray "$DEX3" 101 0 energy 5000
fray "$DEX3" 101 0 progress 100
ctl command "tick step 1" >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
de_info "$DEX3" 101 0
expect "the non-fuel slot keeps the buffer" "$DE_ENERGY" 5000
expect "the non-fuel slot keeps its item" "$DE_INPUT" "minecraft:diamond_sword"
expect "the non-fuel output slot stays empty" "$DE_OUTPUT" empty
expect "the failed start leaves the fallback rate" "$DE_RATE" 80
DE_ITEMS=$(ctl command "data get block $DEX3 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $DE_ITEMS"
expect "the saved non-fuel slot is untouched" "$(python3 "$PORT/tools/parse_disenchant.py" --slot0 "$DE_ITEMS")" "minecraft:diamond_sword|1"
expect "the saved output slot is still empty" "$(python3 "$PORT/tools/parse_disenchant.py" --slot1 "$DE_ITEMS")" "none|0"
echo "  non-fuel slot: buffer and both slots untouched, fallback rate 80 FE/t"

# Counterfactual: an empty fuel slot cannot start either.
de_info "$DEX4" 101 0
expect "the empty box buffer before" "$DE_ENERGY" 0
expect "the empty box fuel slot before" "$DE_INPUT" empty
DE_BAR0=$DE_BAR
ctl command "tick freeze" >/dev/null
fray "$DEX4" 101 0 energy 5000
fray "$DEX4" 101 0 progress "$DE_BAR0"
ctl command "tick step 1" >/dev/null
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
de_info "$DEX4" 101 0
expect "the empty slot keeps the buffer" "$DE_ENERGY" 5000
expect "the empty fuel slot stays empty" "$DE_INPUT" empty
expect "the empty output slot stays empty" "$DE_OUTPUT" empty
expect "the failed start leaves the fallback rate" "$DE_RATE" 80
echo "  empty slot: buffer and both slots untouched, fallback rate 80 FE/t"

# The book branch: an enchanted book burns from its stored enchantments and
# leaves a plain book in the output slot at the same computed pair.
de_info "$DEX5" 101 0
expect "the book box buffer before" "$DE_ENERGY" 0
expect "the book box fuel slot before" "$DE_INPUT" empty
ctl command "tick freeze" >/dev/null
ctl command "item replace block $DEX5 101 0 container.0 with $DE_BOOK_SEED 1" >/dev/null
fray "$DEX5" 101 0 energy 0
fray "$DEX5" 101 0 progress 100
ctl command "tick step 1" >/dev/null
de_info_frozen "$DEX5" 101 0
expect "the book box buffer one tick raises (the artefacts 160 FE/t rate)" "$DE_ENERGY" 160
expect "the book box bar after the start tick reads burn-time minus one" "$DE_PROGRESS" 319
expect "the book box rate" "$DE_RATE" 160
expect "the book box fuel slot emptied" "$DE_INPUT" empty
expect "the book box output slot holds a plain book" "$DE_OUTPUT" "minecraft:book"
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
DE_ITEMS=$(ctl command "data get block $DEX5 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $DE_ITEMS"
expect "the saved book output slot holds one plain book" "$(python3 "$PORT/tools/parse_disenchant.py" --slot1 "$DE_ITEMS")" "minecraft:book|1"
echo "  book operation: stored sharpness book x1 -> slot0 empty, slot1 plain book x1, buffer 0 -> 160 FE, progress 319/320"

echo "== FM: the death mycelial generator's onTick aura hurts every living entity in its ±3 box by 0.5 generic damage every fifth tick while burning; an entity outside the box is untouched =="
FMX=636

fm_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FMX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$FMX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the death-aura arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((FMX - 4)) 100 -4 $((FMX + 12)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((FMX - 4)) 101 -4 $((FMX + 12)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FMX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the death-aura arena transfer"
    [ "$(block_name "$FMX" 100 0)" = "minecraft:stone" ] || fail "the death-aura arena floor is not stone"
}

fm_cow_health() { # nearest cow to the player, %g-normalized
    ctl command "data get entity @e[type=minecraft:cow,limit=1,sort=nearest] Health" \
        | jq -r '.chat[0] // empty' | sed -n 's/.*data: \([0-9.]*\)f*.*/\1/p' | awk '{printf "%g", $1}'
}

fm_arena
place_any "$FMX" 101 0 "$DT_ID"
dt_info "$FMX" 101 0
expect "the death-aura generator block" "$(block_name "$FMX" 101 0)" "$DT_ID"
expect "the death-aura four-way facing" "$DT_FACING" west
# One NoAI cow inside the ±3 box (x=637.5), one outside it (x=642.5; the box ends at 640).
ctl command "execute in minecraft:the_end run summon minecraft:cow 637.5 101 0.5 {NoAI:1b,Silent:1b,PersistenceRequired:1b}" >/dev/null
ctl command "execute in minecraft:the_end run summon minecraft:cow 642.5 101 0.5 {NoAI:1b,Silent:1b,PersistenceRequired:1b}" >/dev/null
ctl wait 8 >/dev/null
ctl command "execute in minecraft:the_end run tp @s 637.5 101 0.5" >/dev/null
FM_INSIDE_BEFORE=$(fm_cow_health)
ctl command "execute in minecraft:the_end run tp @s 642.5 101 0.5" >/dev/null
FM_OUTSIDE_BEFORE=$(fm_cow_health)
echo "  cow health before: inside $FM_INSIDE_BEFORE, outside $FM_OUTSIDE_BEFORE"
expect "the inside cow health before" "$FM_INSIDE_BEFORE" 10
expect "the outside cow health before" "$FM_OUTSIDE_BEFORE" 10
# Prime a rotten-flesh burn under tick freeze, move the player out of the box,
# then step exactly five ticks: five consecutive game times hold exactly one
# multiple of five, so the aura fires exactly once (0.5 damage) while the bar
# runs 199 -> 195 and the buffer rises by 5 x 20 FE.
ctl command "tick freeze" >/dev/null
ctl command "item replace block $FMX 101 0 container.0 with minecraft:rotten_flesh 2" >/dev/null
fray "$FMX" 101 0 energy 0
fray "$FMX" 101 0 progress 100
ctl command "execute in minecraft:the_end run tp @s 650.5 101 0.5" >/dev/null
for _ in 1 2 3 4 5; do ctl command "tick step 1" >/dev/null; done
dt_info_frozen "$FMX" 101 0
expect "the aura box buffer after five stepped ticks (5 x 20 FE)" "$DT_ENERGY" 100
expect "the aura box bar after five stepped ticks" "$DT_PROGRESS" 195
expect "the aura box bar length" "$DT_BAR" 200
expect "the aura box rate" "$DT_RATE" 20
WANT_FM_INSIDE=9.5
if [ "$SELFTEST" = deathaura ]; then
    echo "(selftest: asserting the inside cow lost 1.0 health, not the artefacts 0.5 aura)"
    WANT_FM_INSIDE=9
fi
ctl command "execute in minecraft:the_end run tp @s 637.5 101 0.5" >/dev/null
FM_INSIDE=$(fm_cow_health)
ctl command "execute in minecraft:the_end run tp @s 642.5 101 0.5" >/dev/null
FM_OUTSIDE=$(fm_cow_health)
echo "  cow health after: inside $FM_INSIDE, outside $FM_OUTSIDE"
expect "the inside cow health after five stepped ticks (one aura application of 0.5)" "$FM_INSIDE" "$WANT_FM_INSIDE"
expect "the outside cow health (outside the ±3 box, untouched)" "$FM_OUTSIDE" 10
ctl command "tick unfreeze" >/dev/null
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:cow]" >/dev/null
echo "  aura: inside cow $FM_INSIDE_BEFORE -> $FM_INSIDE, outside cow $FM_OUTSIDE_BEFORE -> $FM_OUTSIDE, buffer 100 FE, progress 195/200"

echo "== FN: the frosty mycelial generator's onTick aura applies slowness (10 ticks, amplifier 4) to every living entity in its ±3 box every fifth tick while burning; an entity outside the box keeps no active effect =="
FNX=652

fn_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FNX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$FNX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the frosty-aura arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((FNX - 4)) 100 -4 $((FNX + 12)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((FNX - 4)) 101 -4 $((FNX + 12)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FNX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the frosty-aura arena transfer"
    [ "$(block_name "$FNX" 100 0)" = "minecraft:stone" ] || fail "the frosty-aura arena floor is not stone"
}

fn_cow_effects() { # nearest cow to the player: raw active_effects data reply
    ctl command "data get entity @e[type=minecraft:cow,limit=1,sort=nearest] active_effects" \
        | jq -r '.chat[0] // empty'
}

fn_effect_token() { # $1 = raw active_effects reply -> minecraft:slowness | none
    case "$1" in
        *minecraft:slowness*) echo "minecraft:slowness" ;;
        *) echo "none" ;;
    esac
}

fn_arena
place_any "$FNX" 101 0 "$FR_ID"
fr_info "$FNX" 101 0
expect "the frosty-aura generator block" "$(block_name "$FNX" 101 0)" "$FR_ID"
expect "the frosty-aura four-way facing" "$FR_FACING" west
# One NoAI cow inside the ±3 box (x=653.5), one outside it (x=658.5; the box ends at 656).
ctl command "execute in minecraft:the_end run summon minecraft:cow 653.5 101 0.5 {NoAI:1b,Silent:1b,PersistenceRequired:1b}" >/dev/null
ctl command "execute in minecraft:the_end run summon minecraft:cow 658.5 101 0.5 {NoAI:1b,Silent:1b,PersistenceRequired:1b}" >/dev/null
ctl wait 8 >/dev/null
ctl command "execute in minecraft:the_end run tp @s 653.5 101 0.5" >/dev/null
FN_INSIDE_BEFORE_RAW=$(fn_cow_effects)
FN_INSIDE_BEFORE=$(fn_effect_token "$FN_INSIDE_BEFORE_RAW")
ctl command "execute in minecraft:the_end run tp @s 658.5 101 0.5" >/dev/null
FN_OUTSIDE_BEFORE_RAW=$(fn_cow_effects)
FN_OUTSIDE_BEFORE=$(fn_effect_token "$FN_OUTSIDE_BEFORE_RAW")
echo "  cow active effects before: inside $FN_INSIDE_BEFORE, outside $FN_OUTSIDE_BEFORE"
echo "  inside cow active_effects before: $FN_INSIDE_BEFORE_RAW"
expect "the inside cow active effect before" "$FN_INSIDE_BEFORE" none
expect "the outside cow active effect before" "$FN_OUTSIDE_BEFORE" none
# Prime a snowball burn under tick freeze, move the player out of the box,
# then step exactly five ticks: five consecutive game times hold exactly one
# multiple of five, so the aura fires exactly once (slowness 10t amp 4) while
# the bar runs 399 -> 395 and the buffer rises by 5 x 5 FE.
ctl command "tick freeze" >/dev/null
ctl command "item replace block $FNX 101 0 container.0 with minecraft:snowball 2" >/dev/null
fray "$FNX" 101 0 energy 0
fray "$FNX" 101 0 progress 100
ctl command "execute in minecraft:the_end run tp @s 664.5 101 0.5" >/dev/null
for _ in 1 2 3 4 5; do ctl command "tick step 1" >/dev/null; done
fr_info_frozen "$FNX" 101 0
expect "the frosty-aura box buffer after five stepped ticks (5 x 5 FE)" "$FR_ENERGY" 25
expect "the frosty-aura box bar after five stepped ticks" "$FR_PROGRESS" 395
expect "the frosty-aura box bar length" "$FR_BAR" 400
expect "the frosty-aura box rate" "$FR_RATE" 5
WANT_FN_INSIDE=minecraft:slowness
if [ "$SELFTEST" = frostyaura ]; then
    echo "(selftest: asserting the inside cow reads no active effect, not the artefacts slowness aura)"
    WANT_FN_INSIDE=none
fi
ctl command "execute in minecraft:the_end run tp @s 653.5 101 0.5" >/dev/null
FN_INSIDE_RAW=$(fn_cow_effects)
FN_INSIDE=$(fn_effect_token "$FN_INSIDE_RAW")
FN_INSIDE_AMP=$(sed -n 's/.*amplifier: *\([0-9-]*\)b\?.*/\1/p' <<<"$FN_INSIDE_RAW" | head -1)
ctl command "execute in minecraft:the_end run tp @s 658.5 101 0.5" >/dev/null
FN_OUTSIDE_RAW=$(fn_cow_effects)
FN_OUTSIDE=$(fn_effect_token "$FN_OUTSIDE_RAW")
echo "  cow active effects after: inside $FN_INSIDE, outside $FN_OUTSIDE"
echo "  inside cow active_effects after: $FN_INSIDE_RAW"
echo "  outside cow active_effects after: $FN_OUTSIDE_RAW"
expect "the inside cow active effect after five stepped ticks (one slowness application)" "$FN_INSIDE" "$WANT_FN_INSIDE"
expect "the inside cow slowness amplifier" "$FN_INSIDE_AMP" 4
expect "the outside cow active effect (outside the ±3 box, untouched)" "$FN_OUTSIDE" none
ctl command "tick unfreeze" >/dev/null
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:cow]" >/dev/null
echo "  frosty aura: inside cow $FN_INSIDE_BEFORE -> $FN_INSIDE (amplifier $FN_INSIDE_AMP), outside cow $FN_OUTSIDE_BEFORE -> $FN_OUTSIDE, buffer 25 FE, progress 395/400"

echo "== FO: the netherstar mycelial generator's onTick aura applies wither (10 ticks, amplifier 2) to every living entity in its ±3 box every fifth tick while burning; an entity outside the box keeps no active effect =="
FOX=668

fo_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FOX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$FOX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the netherstar-aura arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((FOX - 4)) 100 -4 $((FOX + 12)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((FOX - 4)) 101 -4 $((FOX + 12)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FOX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the netherstar-aura arena transfer"
    [ "$(block_name "$FOX" 100 0)" = "minecraft:stone" ] || fail "the netherstar-aura arena floor is not stone"
}

fo_cow_effects() { # nearest cow to the player: raw active_effects data reply
    ctl command "data get entity @e[type=minecraft:cow,limit=1,sort=nearest] active_effects" \
        | jq -r '.chat[0] // empty'
}

fo_effect_token() { # $1 = raw active_effects reply -> minecraft:wither | none
    case "$1" in
        *minecraft:wither*) echo "minecraft:wither" ;;
        *) echo "none" ;;
    esac
}

fo_arena
place_any "$FOX" 101 0 "$NS_ID"
ns_info "$FOX" 101 0
expect "the netherstar-aura generator block" "$(block_name "$FOX" 101 0)" "$NS_ID"
expect "the netherstar-aura four-way facing" "$NS_FACING" west
# One NoAI cow inside the ±3 box (x=669.5), one outside it (x=674.5; the box ends at 672).
ctl command "execute in minecraft:the_end run summon minecraft:cow 669.5 101 0.5 {NoAI:1b,Silent:1b,PersistenceRequired:1b}" >/dev/null
ctl command "execute in minecraft:the_end run summon minecraft:cow 674.5 101 0.5 {NoAI:1b,Silent:1b,PersistenceRequired:1b}" >/dev/null
ctl wait 8 >/dev/null
ctl command "execute in minecraft:the_end run tp @s 669.5 101 0.5" >/dev/null
FO_INSIDE_BEFORE_RAW=$(fo_cow_effects)
FO_INSIDE_BEFORE=$(fo_effect_token "$FO_INSIDE_BEFORE_RAW")
ctl command "execute in minecraft:the_end run tp @s 674.5 101 0.5" >/dev/null
FO_OUTSIDE_BEFORE_RAW=$(fo_cow_effects)
FO_OUTSIDE_BEFORE=$(fo_effect_token "$FO_OUTSIDE_BEFORE_RAW")
echo "  cow active effects before: inside $FO_INSIDE_BEFORE, outside $FO_OUTSIDE_BEFORE"
echo "  inside cow active_effects before: $FO_INSIDE_BEFORE_RAW"
expect "the inside cow active effect before" "$FO_INSIDE_BEFORE" none
expect "the outside cow active effect before" "$FO_OUTSIDE_BEFORE" none
# Prime a nether-star burn under tick freeze, move the player out of the box,
# then step exactly five ticks: five consecutive game times hold exactly one
# multiple of five, so the aura fires exactly once (wither 10t amp 2) while
# the bar runs 2400 -> 2395 and the buffer rises by 5 x 4000 FE.
ctl command "tick freeze" >/dev/null
ctl command "item replace block $FOX 101 0 container.0 with minecraft:nether_star 2" >/dev/null
fray "$FOX" 101 0 energy 0
fray "$FOX" 101 0 progress 100
ctl command "execute in minecraft:the_end run tp @s 680.5 101 0.5" >/dev/null
for _ in 1 2 3 4 5; do ctl command "tick step 1" >/dev/null; done
ns_info_frozen "$FOX" 101 0
expect "the netherstar-aura box buffer after five stepped ticks (5 x 4000 FE)" "$NS_ENERGY" 20000
expect "the netherstar-aura box bar after five stepped ticks" "$NS_PROGRESS" 2395
expect "the netherstar-aura box bar length" "$NS_BAR" 2400
expect "the netherstar-aura box rate" "$NS_RATE" 4000
WANT_FO_INSIDE=minecraft:wither
if [ "$SELFTEST" = witheaura ]; then
    echo "(selftest: asserting the inside cow reads no active effect, not the artefacts wither aura)"
    WANT_FO_INSIDE=none
fi
ctl command "execute in minecraft:the_end run tp @s 669.5 101 0.5" >/dev/null
FO_INSIDE_RAW=$(fo_cow_effects)
FO_INSIDE=$(fo_effect_token "$FO_INSIDE_RAW")
FO_INSIDE_AMP=$(sed -n 's/.*amplifier: *\([0-9-]*\)b\?.*/\1/p' <<<"$FO_INSIDE_RAW" | head -1)
ctl command "execute in minecraft:the_end run tp @s 674.5 101 0.5" >/dev/null
FO_OUTSIDE_RAW=$(fo_cow_effects)
FO_OUTSIDE=$(fo_effect_token "$FO_OUTSIDE_RAW")
echo "  cow active effects after: inside $FO_INSIDE, outside $FO_OUTSIDE"
echo "  inside cow active_effects after: $FO_INSIDE_RAW"
echo "  outside cow active_effects after: $FO_OUTSIDE_RAW"
expect "the inside cow active effect after five stepped ticks (one wither application)" "$FO_INSIDE" "$WANT_FO_INSIDE"
expect "the inside cow wither amplifier" "$FO_INSIDE_AMP" 2
expect "the outside cow active effect (outside the ±3 box, untouched)" "$FO_OUTSIDE" none
# Vision (owner ruling 2026-11-25): one frame of the aura scene in this same
# default leg, exported by the hosted run and read-open against the data
# readback above. The camera stands east of the generator looking west (yaw
# 90); `look` sets the view directly because `look-at-block` refuses under a
# tick freeze (measured run 49902226751), so the generator and the withered
# inside cow are framed without depending on a post-teleport position sync.
SHOT_DIR=${SHOT_DIR:-$SCRATCH/shots}
mkdir -p "$SHOT_DIR"
ctl command "execute in minecraft:the_end run tp @s $((FOX + 3)).5 101 0.5" >/dev/null
ctl look 90 0 >/dev/null
if ctl screenshot "$SHOT_DIR/netherstar-aura.png" >/dev/null 2>&1; then
    echo "  frame: $SHOT_DIR/netherstar-aura.png"
else
    echo "  frame capture failed: ctl screenshot refused under --offscreen"
fi
ctl command "tick unfreeze" >/dev/null
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:cow]" >/dev/null
echo "  netherstar aura: inside cow $FO_INSIDE_BEFORE -> $FO_INSIDE (amplifier $FO_INSIDE_AMP), outside cow $FO_OUTSIDE_BEFORE -> $FO_OUTSIDE, buffer 20000 FE, progress 2395/2400"

echo "== FP: the rocket mycelial generator's onTick aura applies levitation (10 ticks, amplifier 2) to every living entity in its ±3 box every fifth tick while burning; an entity outside the box keeps no active effect =="
FPX=684

fp_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FPX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$FPX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the rocket-aura arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((FPX - 4)) 100 -4 $((FPX + 12)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((FPX - 4)) 101 -4 $((FPX + 12)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FPX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the rocket-aura arena transfer"
    [ "$(block_name "$FPX" 100 0)" = "minecraft:stone" ] || fail "the rocket-aura arena floor is not stone"
}

fp_cow_effects() { # nearest cow to the player: raw active_effects data reply
    ctl command "data get entity @e[type=minecraft:cow,limit=1,sort=nearest] active_effects" \
        | jq -r '.chat[0] // empty'
}

fp_effect_token() { # $1 = raw active_effects reply -> minecraft:levitation | none
    case "$1" in
        *minecraft:levitation*) echo "minecraft:levitation" ;;
        *) echo "none" ;;
    esac
}

fp_arena
place_any "$FPX" 101 0 "$FW_ID"
fw_info "$FPX" 101 0
expect "the rocket-aura generator block" "$(block_name "$FPX" 101 0)" "$FW_ID"
expect "the rocket-aura four-way facing" "$FW_FACING" west
# One NoAI cow inside the ±3 box (x=685.5), one outside it (x=690.5; the box ends at 688).
ctl command "execute in minecraft:the_end run summon minecraft:cow 685.5 101 0.5 {NoAI:1b,Silent:1b,PersistenceRequired:1b}" >/dev/null
ctl command "execute in minecraft:the_end run summon minecraft:cow 690.5 101 0.5 {NoAI:1b,Silent:1b,PersistenceRequired:1b}" >/dev/null
ctl wait 8 >/dev/null
ctl command "execute in minecraft:the_end run tp @s 685.5 101 0.5" >/dev/null
FP_INSIDE_BEFORE_RAW=$(fp_cow_effects)
FP_INSIDE_BEFORE=$(fp_effect_token "$FP_INSIDE_BEFORE_RAW")
ctl command "execute in minecraft:the_end run tp @s 690.5 101 0.5" >/dev/null
FP_OUTSIDE_BEFORE_RAW=$(fp_cow_effects)
FP_OUTSIDE_BEFORE=$(fp_effect_token "$FP_OUTSIDE_BEFORE_RAW")
echo "  cow active effects before: inside $FP_INSIDE_BEFORE, outside $FP_OUTSIDE_BEFORE"
echo "  inside cow active_effects before: $FP_INSIDE_BEFORE_RAW"
expect "the inside cow active effect before" "$FP_INSIDE_BEFORE" none
expect "the outside cow active effect before" "$FP_OUTSIDE_BEFORE" none
# Prime a plain-rocket burn under tick freeze, move the player out of the box,
# then step exactly five ticks: five consecutive game times hold exactly one
# multiple of five, so the aura fires exactly once (levitation 10t amp 2) while
# the bar runs 80 -> 75 and the buffer rises by 5 x 60 FE.
ctl command "tick freeze" >/dev/null
ctl command "item replace block $FPX 101 0 container.0 with minecraft:firework_rocket 2" >/dev/null
fray "$FPX" 101 0 energy 0
fray "$FPX" 101 0 progress 100
ctl command "execute in minecraft:the_end run tp @s $((FPX + 12)).5 101 0.5" >/dev/null
for _ in 1 2 3 4 5; do ctl command "tick step 1" >/dev/null; done
fw_info_frozen "$FPX" 101 0
expect "the rocket-aura box buffer after five stepped ticks (5 x 60 FE)" "$FW_ENERGY" 300
expect "the rocket-aura box bar after five stepped ticks" "$FW_PROGRESS" 75
expect "the rocket-aura box bar length" "$FW_BAR" 80
expect "the rocket-aura box rate" "$FW_RATE" 60
WANT_FP_INSIDE=minecraft:levitation
if [ "$SELFTEST" = levitationaura ]; then
    echo "(selftest: asserting the inside cow reads no active effect, not the artefacts levitation aura)"
    WANT_FP_INSIDE=none
fi
ctl command "execute in minecraft:the_end run tp @s 685.5 101 0.5" >/dev/null
FP_INSIDE_RAW=$(fp_cow_effects)
FP_INSIDE=$(fp_effect_token "$FP_INSIDE_RAW")
FP_INSIDE_AMP=$(sed -n 's/.*amplifier: *\([0-9-]*\)b\?.*/\1/p' <<<"$FP_INSIDE_RAW" | head -1)
ctl command "execute in minecraft:the_end run tp @s 690.5 101 0.5" >/dev/null
FP_OUTSIDE_RAW=$(fp_cow_effects)
FP_OUTSIDE=$(fp_effect_token "$FP_OUTSIDE_RAW")
echo "  cow active effects after: inside $FP_INSIDE, outside $FP_OUTSIDE"
echo "  inside cow active_effects after: $FP_INSIDE_RAW"
echo "  outside cow active_effects after: $FP_OUTSIDE_RAW"
expect "the inside cow active effect after five stepped ticks (one levitation application)" "$FP_INSIDE" "$WANT_FP_INSIDE"
expect "the inside cow levitation amplifier" "$FP_INSIDE_AMP" 2
expect "the outside cow active effect (outside the ±3 box, untouched)" "$FP_OUTSIDE" none
# Vision (owner ruling 2026-11-25): one frame of the aura scene in this same
# default leg, exported by the hosted run and read-open against the data
# readback above. The camera stands east of the generator looking west (yaw 90).
SHOT_DIR=${SHOT_DIR:-$SCRATCH/shots}
mkdir -p "$SHOT_DIR"
ctl command "execute in minecraft:the_end run tp @s $((FPX + 3)).5 101 0.5" >/dev/null
ctl look 90 0 >/dev/null
if ctl screenshot "$SHOT_DIR/rocket-aura.png" >/dev/null 2>&1; then
    echo "  frame: $SHOT_DIR/rocket-aura.png"
else
    echo "  frame capture failed: ctl screenshot refused under --offscreen"
fi
ctl command "tick unfreeze" >/dev/null
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:cow]" >/dev/null
echo "  rocket aura: inside cow $FP_INSIDE_BEFORE -> $FP_INSIDE (amplifier $FP_INSIDE_AMP), outside cow $FP_OUTSIDE_BEFORE -> $FP_OUTSIDE, buffer 300 FE, progress 75/80"

echo "== FQ: the explosive mycelial generator's onTick 50% explosion hurts entities and spares blocks every fifth tick while burning; with the roll pinned to explode, a cow 5.5 blocks out loses health and the glass beside the generator survives =="
FQX=700
FQ_ID=industrialforegoing:mycelial_explosive

fq_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FQX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$FQX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the explosion arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((FQX - 4)) 100 -4 $((FQX + 12)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((FQX - 4)) 101 -4 $((FQX + 12)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FQX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the explosion arena transfer"
    [ "$(block_name "$FQX" 100 0)" = "minecraft:stone" ] || fail "the explosion arena floor is not stone"
}

fq_cow_health() { # nearest cow to the player, %g-normalized
    ctl command "data get entity @e[type=minecraft:cow,limit=1,sort=nearest] Health" \
        | jq -r '.chat[0] // empty' | sed -n 's/.*data: \([0-9.]*\)f*.*/\1/p' | awk '{printf "%g", $1}'
}

fq_arena
place_any "$FQX" 101 0 "$FQ_ID"
ex_info "$FQX" 101 0
expect "the explosion generator block" "$(block_name "$FQX" 101 0)" "$FQ_ID"
expect "the explosion four-way facing" "$EX_FACING" west
# A glass witness beside the generator: the blast reaches it, but upstream's
# calculator answers shouldBlockExplode false, so it must survive.
ctl command "execute in minecraft:the_end run setblock $((FQX + 1)) 101 1 minecraft:glass" >/dev/null
ctl wait 4 >/dev/null
expect "the witness block before the blast" "$(block_name $((FQX + 1)) 101 1)" minecraft:glass
# One NoAI cow 5.5 blocks out: inside the blast's 6-block entity reach, far
# enough from the centre that the damage is not lethal.
ctl command "execute in minecraft:the_end run summon minecraft:cow 705.5 101 0.5 {NoAI:1b,Silent:1b,PersistenceRequired:1b}" >/dev/null
ctl wait 8 >/dev/null
ctl command "execute in minecraft:the_end run tp @s 705.5 101 0.5" >/dev/null
FQ_HEALTH_BEFORE=$(fq_cow_health)
echo "  cow health before: $FQ_HEALTH_BEFORE"
expect "the cow's health before the blast" "$FQ_HEALTH_BEFORE" 10
# Prime a gunpowder burn under tick freeze, pin the 50 % roll, move the player
# out, then step exactly five ticks: one multiple of five, so the roll happens
# exactly once, while the bar runs 400 -> 395 and the buffer rises by 5 x 160 FE.
ctl command "tick freeze" >/dev/null
ctl command "item replace block $FQX 101 0 container.0 with minecraft:gunpowder 2" >/dev/null
exay "$FQX" 101 0 energy 0
exay "$FQX" 101 0 progress 100
FQ_PIN=0
if [ "$SELFTEST" = explosion ]; then
    echo "(selftest: pinning the roll to the non-exploding branch, so the cow-damage assertion must fail)"
    FQ_PIN=1
fi
exay "$FQX" 101 0 roll "$FQ_PIN"
ctl command "execute in minecraft:the_end run tp @s $((FQX + 12)).5 101 0.5" >/dev/null
for _ in 1 2 3 4 5; do ctl command "tick step 1" >/dev/null; done
ex_info_frozen "$FQX" 101 0
expect "the explosion box buffer after five stepped ticks (5 x 160 FE)" "$EX_ENERGY" 800
expect "the explosion box bar after five stepped ticks" "$EX_PROGRESS" 395
expect "the explosion box bar length" "$EX_BAR" 400
expect "the explosion box rate" "$EX_RATE" 160
expect "the witness glass beside the generator survives the blast" "$(block_name $((FQX + 1)) 101 1)" minecraft:glass
expect "the generator itself survives the blast" "$(block_name "$FQX" 101 0)" "$FQ_ID"
ctl command "execute in minecraft:the_end run tp @s 705.5 101 0.5" >/dev/null
FQ_HEALTH_AFTER=$(fq_cow_health)
echo "  cow health after: $FQ_HEALTH_AFTER"
[ -n "$FQ_HEALTH_AFTER" ] || fail "the cow is gone after the blast: no health to read"
if ! awk -v before="$FQ_HEALTH_BEFORE" -v after="$FQ_HEALTH_AFTER" 'BEGIN { exit !(after < before) }'; then
    fail "the explosion did not hurt the cow: health $FQ_HEALTH_BEFORE -> $FQ_HEALTH_AFTER"
fi
# Vision (owner ruling 2026-11-25): one frame of the explosion scene in this same
# default leg. The camera stands east of the generator looking west (yaw 90).
SHOT_DIR=${SHOT_DIR:-$SCRATCH/shots}
mkdir -p "$SHOT_DIR"
ctl command "execute in minecraft:the_end run tp @s $((FQX + 3)).5 101 0.5" >/dev/null
ctl look 90 0 >/dev/null
if ctl screenshot "$SHOT_DIR/explosive-explosion.png" >/dev/null 2>&1; then
    echo "  frame: $SHOT_DIR/explosive-explosion.png"
else
    echo "  frame capture failed: ctl screenshot refused under --offscreen"
fi
ctl command "tick unfreeze" >/dev/null
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:cow]" >/dev/null
echo "  explosion: cow health $FQ_HEALTH_BEFORE -> $FQ_HEALTH_AFTER, witness glass intact, buffer 800 FE, progress 395/400"

echo "== FR: a mycelial generator beside a FE consumer pushes its whole buffer into it every tick; with the neighbour gone the same tick keeps the FE =="
FRX=730
FR_ID=industrialforegoing:mycelial_explosive
FR_C_ID=industrialforegoing:water_condensator
FR_CX=$((FRX - 1))

fr_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FRX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$FRX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the push arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((FRX - 4)) 100 -4 $((FRX + 12)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((FRX - 4)) 101 -4 $((FRX + 12)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FRX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the push arena transfer"
    [ "$(block_name "$FRX" 100 0)" = "minecraft:stone" ] || fail "the push arena floor is not stone"
}

# The condensator's own readout while the world is frozen (parse_info.py's fields), the
# newest line for this exact position from both the log and the live window.
fr_cond_frozen() { # X Y Z
    local x=$1 y=$2 z=$3 cand="" best="" best_t=-999999 t source
    say "industrialforegoing info $x $y $z"
    sleep 1
    for source in logs messages; do
        if [ "$source" = logs ]; then
            cand=$(ctl logs --lines 600 | grep -E "\[CHAT\] Water Condensator at \[$x, $y, $z\]" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
        else
            cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Water Condensator at \[$x, $y, $z\]" | head -1 || true)
        fi
        [ -n "$cand" ] || continue
        t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
        [ -n "$t" ] || continue
        if [ "$t" -ge "$best_t" ]; then
            best=$cand
            best_t=$t
        fi
    done
    FR_C_LINE=$best
    [ -n "$FR_C_LINE" ] || fail "no /industrialforegoing info reply for the condensator while frozen"
    eval "$(python3 "$PORT/tools/parse_info.py" "$FR_C_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the condensator info line did not parse: $FR_C_LINE"
    FR_C_ENERGY=$ENERGY
    echo "  $FR_C_LINE" >&2
}

fr_arena
place_any "$FRX" 101 0 "$FR_ID"
place_any "$FR_CX" 101 0 "$FR_C_ID"
expect "the push generator block" "$(block_name "$FRX" 101 0)" "$FR_ID"
expect "the push consumer block" "$(block_name "$FR_CX" 101 0)" "$FR_C_ID"
ctl command "tick freeze" >/dev/null
ctl command "item replace block $FRX 101 0 container.0 with minecraft:gunpowder 2" >/dev/null
exay "$FRX" 101 0 energy 0
exay "$FRX" 101 0 progress 100
exay "$FR_CX" 101 0 energy 0
exay "$FR_CX" 101 0 progress 100
ex_info_frozen "$FRX" 101 0
expect "the push box buffer before" "$EX_ENERGY" 0
fr_cond_frozen "$FR_CX" 101 0
expect "the consumer buffer before" "$FR_C_ENERGY" 0
# Pin the explosion onTick's next due roll to the non-exploding branch: this phase is
# about the push, and a blast would move the two buffers it asserts.
exay "$FRX" 101 0 roll 1
ctl command "tick step 1" >/dev/null
ex_info_frozen "$FRX" 101 0
expect "the push box buffer after one tick (all of it pushed)" "$EX_ENERGY" 0
expect "the push box bar after one tick" "$EX_PROGRESS" 399
expect "the push box rate" "$EX_RATE" 160
fr_cond_frozen "$FR_CX" 101 0
FR_WANT=160
if [ "$SELFTEST" = push ]; then
    echo "(selftest: asserting the neighbour rose by 161 FE, not the 160 FE one gunpowder tick generates)"
    FR_WANT=161
fi
expect "the neighbour's buffer after one pushed tick" "$FR_C_ENERGY" "$FR_WANT"
# Vision (owner ruling 2026-11-25): one frame of the push scene in this same default leg.
SHOT_DIR=${SHOT_DIR:-$SCRATCH/shots}
mkdir -p "$SHOT_DIR"
ctl command "execute in minecraft:the_end run tp @s $((FRX + 3)).5 101 0.5" >/dev/null
ctl look 90 0 >/dev/null
if ctl screenshot "$SHOT_DIR/generator-push.png" >/dev/null 2>&1; then
    echo "  frame: $SHOT_DIR/generator-push.png"
else
    echo "  frame capture failed: ctl screenshot refused under --offscreen"
fi
# The differential: the same burning generator with no neighbour keeps what it makes.
ctl command "execute in minecraft:the_end run setblock $FR_CX 101 0 minecraft:air" >/dev/null
ctl wait 2 >/dev/null
exay "$FRX" 101 0 roll 1
ctl command "tick step 1" >/dev/null
ex_info_frozen "$FRX" 101 0
expect "the buffer kept when no neighbour takes it" "$EX_ENERGY" 160
ctl command "tick unfreeze" >/dev/null
echo "  push: neighbour 0 -> $FR_C_ENERGY FE while the generator stayed at 0; with the neighbour removed the next tick kept 160 FE"


echo "== FS: the mycelial reactor's network needs one running instance of every shipped generator type; fourteen of fifteen leave it unlatched at 0 FE, the fifteenth latches it and one bar tick makes exactly 25,000,000 FE =="
FSX=760
FS_R_ID=industrialforegoing:mycelial_reactor
# The fifteen types this package ships, in IMycelialGeneratorType.TYPES order minus slimey.
FS_GENS=(mycelial_furnace mycelial_culinary mycelial_potion mycelial_disenchantment mycelial_ender mycelial_explosive mycelial_frosty mycelial_halitosis mycelial_magma mycelial_pink mycelial_netherstar mycelial_death mycelial_rocket mycelial_crimed mycelial_meatallurgic)
# Generators stand two blocks apart west-to-east, three blocks east of the reactor: no
# neighbour push reaches the reactor's buffer and no aim is blocked by the placed row.
FS_GX=$((FSX + 3))

fs_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FSX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$FSX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the reactor arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((FSX - 4)) 100 -4 $((FS_GX + 34)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((FSX - 4)) 101 -4 $((FS_GX + 34)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FSX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the reactor arena transfer"
    [ "$(block_name "$FSX" 100 0)" = "minecraft:stone" ] || fail "the reactor arena floor is not stone"
}

# A long burn and an empty buffer: the generator keeps recording itself for the whole phase.
# The machine's own setters are used (not /data merge block): they write through the same
# block-entity view its tick reads, as every earlier generator phase does.
fs_prime() { # fs_prime X
    say "industrialforegoing energy $1 101 0 0"
    say "industrialforegoing progress $1 101 0 1000"
}

fs_info_frozen() { # fs_info_frozen X Y Z
    local x=$1 y=$2 z=$3 cand="" best="" best_t=-999999 t source
    say "industrialforegoing info $x $y $z"
    sleep 1
    for source in logs messages; do
        if [ "$source" = logs ]; then
            cand=$(ctl logs --lines 600 | grep -E "\[CHAT\] Mycelial Reactor at \[$x, $y, $z\]" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
        else
            cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Mycelial Reactor at \[$x, $y, $z\]" | head -1 || true)
        fi
        [ -n "$cand" ] || continue
        t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
        [ -n "$t" ] || continue
        if [ "$t" -ge "$best_t" ]; then
            best=$cand
            best_t=$t
        fi
    done
    FS_LINE=$best
    [ -n "$FS_LINE" ] || fail "no /industrialforegoing info reply for the mycelial reactor while frozen"
    eval "$(python3 "$PORT/tools/parse_reactor.py" "$FS_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the mycelial reactor info line did not parse: $FS_LINE"
    echo "  $FS_LINE" >&2
}

# Step one tick at a time until the reactor's latched answer is true (the network scan runs at
# the level tick, so at most one five-tick window plus one tick).
fs_latch() {
    local i
    for i in $(seq 1 12); do
        fs_info_frozen "$FSX" 101 0
        if [ "$FS_WORKED" = true ]; then return 0; fi
        ctl command "tick step 1" >/dev/null
    done
    fs_info_frozen "$FSX" 101 0
    [ "$FS_WORKED" = true ] || fail "the reactor never latched with every shipped generator type running"
}

# Step single ticks until the readout's running count reaches `want` (the generator
# registration cadence is every fifth tick; twelve single ticks cover two windows).
fs_running_reaches() { # fs_running_reaches N
    local want=$1 i
    for i in $(seq 1 12); do
        fs_info_frozen "$FSX" 101 0
        [ "$FS_RUNNING" -ge "$want" ] && return 0
        ctl command "tick step 1" >/dev/null
    done
    fs_info_frozen "$FSX" 101 0
    [ "$FS_RUNNING" -ge "$want" ] || fail "the reactor's running network never reached $want (read $FS_RUNNING, noted $FS_NOTED, newest $FS_NEWEST)"
}

fs_arena
# East to west: the player stands two blocks west of each target, always on free floor.
for i in $(seq 14 -1 0); do
    place_any "$((FS_GX + 2 * i))" 101 0 "industrialforegoing:${FS_GENS[$i]}"
done
place_any "$FSX" 101 0 "$FS_R_ID"
expect "the reactor block" "$(block_name "$FSX" 101 0)" "$FS_R_ID"
ctl command "execute in minecraft:the_end run tp @s $((FSX - 2)).5 101 0.5" >/dev/null
ctl command "tick freeze" >/dev/null
# Fourteen of the fifteen types run: the reactor must stay unlatched and make nothing.
for i in $(seq 0 13); do fs_prime "$((FS_GX + 2 * i))"; done
# The explosive generator's blast roll is pinned off: this phase asserts the network, not a blast.
exay "$((FS_GX + 2 * 5))" 101 0 roll 1
# Step one tick at a time: a batched `tick step 8` may advance the level clock
# only at the batch's end, hiding the % 5 registration boundary from the ticks.
for _ in $(seq 1 8); do
    ctl command "tick step 1" >/dev/null
done
# Prove a primed generator's own bar burns under these steps before blaming the network.
FS_PROBE=$(ctl command "data get block $((FS_GX)) 101 0 progress" | jq -r '.chat[0] // empty')
echo "  furnace progress after the steps: $FS_PROBE"
FS_PROGRESS=$(sed -n 's/.*: \([0-9][0-9]*\)$/\1/p' <<<"$FS_PROBE")
[ -n "$FS_PROGRESS" ] || fail "no furnace bar readback: $FS_PROBE"
[ "$FS_PROGRESS" -lt 1000 ] || fail "the primed furnace generator did not tick under the reactor's steps (bar $FS_PROGRESS)"
fs_running_reaches 14
expect "the reactor's running network with fourteen generators" "$FS_RUNNING" 14
expect "the reactor did not latch with fourteen generators" "$FS_WORKED" false
expect "the reactor's buffer with fourteen generators" "$FS_ENERGY" 0
# The fifteenth type joins: the network is complete and the next bar tick makes its 25,000,000.
fs_prime "$((FS_GX + 2 * 14))"
fs_running_reaches 15
fs_latch
expect "the reactor's running network with every shipped generator" "$FS_RUNNING" 15
# Step single ticks until the reactor makes its first production (run 51713750351:
# a batched `tick step 2` advanced the clock by two but left the bar at 100/100
# and the buffer at 0, i.e. only one block-entity tick landed). The poll stops on
# the first producing tick, so the bar and buffer are the numbers that tick left.
for _ in $(seq 1 12); do
    ctl command "tick step 1" >/dev/null
    fs_info_frozen "$FSX" 101 0
    [ "$FS_ENERGY" -gt 0 ] && break
done
FS_WANT=25000000
if [ "$SELFTEST" = reactor ]; then
    echo "(selftest: asserting the reactor made 25,000,001 FE, not the 25,000,000 one bar tick makes)"
    FS_WANT=25000001
fi
expect "the reactor's bar after one producing tick" "$FS_PROGRESS" 4
expect "the reactor's buffer after one producing tick" "$FS_ENERGY" "$FS_WANT"
# Vision (owner ruling 2026-11-25): one frame of the reactor row in this same default leg.
SHOT_DIR=${SHOT_DIR:-$SCRATCH/shots}
mkdir -p "$SHOT_DIR"
ctl command "execute in minecraft:the_end run tp @s $((FSX - 3)).5 101 0.5" >/dev/null
ctl look 90 0 >/dev/null
if ctl screenshot "$SHOT_DIR/mycelial-reactor.png" >/dev/null 2>&1; then
    echo "  frame: $SHOT_DIR/mycelial-reactor.png"
else
    echo "  frame capture failed: ctl screenshot refused under --offscreen"
fi
ctl command "tick unfreeze" >/dev/null
echo "  reactor: fourteen generator types left it unlatched at 0 FE; the fifteenth latched it and one bar tick made 25,000,000 FE"


echo "== FT: the bio reactor turns tagged inputs into biofuel, its amount growing with the filled slots; an unlisted input and a waterless input do nothing =="
FTX=820
FT_ID=industrialforegoing:bioreactor

ft_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FTX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$FTX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the bio reactor arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((FTX - 4)) 100 -4 $((FTX + 12)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((FTX - 4)) 101 -4 $((FTX + 12)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FTX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the bio reactor arena transfer"
    [ "$(block_name "$FTX" 100 0)" = "minecraft:stone" ] || fail "the bio reactor arena floor is not stone"
}

ftay() { # ftay SUB [ARGS...]
    local sub=$1
    shift
    say "industrialforegoing $sub $FTX 101 0${*:+ $*}"
}

ft_info_frozen() {
    local cand="" best="" best_t=-999999 t source
    say "industrialforegoing info $FTX 101 0"
    sleep 1
    for source in logs messages; do
        if [ "$source" = logs ]; then
            cand=$(ctl logs --lines 600 | grep -E "\[CHAT\] Bio Reactor at \[$FTX, 101, 0\]" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
        else
            cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Bio Reactor at \[$FTX, 101, 0\]" | head -1 || true)
        fi
        [ -n "$cand" ] || continue
        t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
        [ -n "$t" ] || continue
        if [ "$t" -ge "$best_t" ]; then
            best=$cand
            best_t=$t
        fi
    done
    FT_LINE=$best
    [ -n "$FT_LINE" ] || fail "no /industrialforegoing info reply for the bio reactor while frozen"
    eval "$(python3 "$PORT/tools/parse_bioreactor.py" "$FT_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the bio reactor info line did not parse: $FT_LINE"
    echo "  $FT_LINE" >&2
}

ft_slot() { # ft_slot N ITEM COUNT
    ctl command "execute in minecraft:the_end run item replace block $FTX 101 0 container.$1 with $2 $3" >/dev/null
}

ft_arena
place_any "$FTX" 101 0 "$FT_ID"
expect "the bio reactor block" "$(block_name "$FTX" 101 0)" "$FT_ID"
ctl command "tick freeze" >/dev/null
# Two filled slots: the completed bar makes ((2 - 1) * 40 + 93) * 2 + 2 = 268 mB for 400 FE.
ft_slot 0 minecraft:sweet_berries 1
ft_slot 1 minecraft:sweet_berries 1
ftay energy 400
ftay water 4000
ftay progress 1
ctl command "tick step 1" >/dev/null
ft_info_frozen
expect "the bio reactor buffer after one operation" "$FT_ENERGY" 0
expect "the water after one two-slot operation" "$FT_WATER" 3732
FT_WANT=268
if [ "$SELFTEST" = bioreactor ]; then
    echo "(selftest: asserting the bio reactor made 267 mB, not the 268 mB two slots make)"
    FT_WANT=267
fi
expect "the biofuel after one two-slot operation" "$FT_BIOFUEL" "$FT_WANT"
expect "the bar after one operation" "$FT_PROGRESS" 100
expect "the slots the operation consumed" "$FT_INPUT" none
# The control: an unlisted item fills a slot but is not an input, so the completed bar does nothing.
ft_slot 0 minecraft:stone 1
ftay energy 400
ftay water 1000
ftay progress 1
ctl command "tick step 1" >/dev/null
ft_info_frozen
expect "the buffer with an unlisted input" "$FT_ENERGY" 400
expect "the water with an unlisted input" "$FT_WATER" 1000
expect "the biofuel with an unlisted input" "$FT_BIOFUEL" "$FT_WANT"
# The display counts non-empty slots (upstream's getEfficiency), so the stone shows as one;
# the no-op above is what proves the tag predicate rejected it.
expect "the non-empty slots with an unlisted input" "$FT_FILLED" 1
expect "the unlisted input is not consumed" "$FT_INPUT" minecraft:stone
# The second control: a listed input with no water is not consumed either.
ft_slot 0 minecraft:sweet_berries 1
ftay water 0
ftay energy 400
ftay progress 1
ctl command "tick step 1" >/dev/null
ft_info_frozen
expect "the buffer with no water" "$FT_ENERGY" 400
expect "the biofuel with no water" "$FT_BIOFUEL" "$FT_WANT"
expect "the listed input is not consumed without water" "$FT_INPUT" minecraft:sweet_berries
# One slot: the formula's baseline 95 mB, and the slot is consumed.
ftay water 95
ftay energy 400
ftay progress 1
ctl command "tick step 1" >/dev/null
ft_info_frozen
expect "the biofuel after a one-slot operation" "$FT_BIOFUEL" "$((FT_WANT + 95))"
expect "the water after a one-slot operation" "$FT_WATER" 0
expect "the slot the one-slot operation consumed" "$FT_INPUT" none
# Vision (owner ruling 2026-11-25): one frame of the bio reactor in this same default leg.
SHOT_DIR=${SHOT_DIR:-$SCRATCH/shots}
mkdir -p "$SHOT_DIR"
ctl command "execute in minecraft:the_end run tp @s $((FTX - 3)).5 101 0.5" >/dev/null
ctl look 90 0 >/dev/null
if ctl screenshot "$SHOT_DIR/bio-reactor.png" >/dev/null 2>&1; then
    echo "  frame: $SHOT_DIR/bio-reactor.png"
else
    echo "  frame capture failed: ctl screenshot refused under --offscreen"
fi
ctl command "tick unfreeze" >/dev/null
echo "  bio reactor: two tagged inputs made 268 mB of biofuel for 400 FE; an unlisted input and a waterless input each did nothing; one slot made 95"


echo "== FU: the biofuel generator burns one mB of biofuel for 640 FE over four ticks; an empty tank does nothing =="
FUX=880
FU_ID=industrialforegoing:biofuel_generator

fu_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FUX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$FUX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the biofuel generator arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((FUX - 4)) 100 -4 $((FUX + 12)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((FUX - 4)) 101 -4 $((FUX + 12)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FUX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the biofuel generator arena transfer"
    [ "$(block_name "$FUX" 100 0)" = "minecraft:stone" ] || fail "the biofuel generator arena floor is not stone"
}

fuay() { # fuay SUB [ARGS...]
    local sub=$1
    shift
    say "industrialforegoing $sub $FUX 101 0${*:+ $*}"
}

fu_info_frozen() {
    local cand="" best="" best_t=-999999 t source
    say "industrialforegoing info $FUX 101 0"
    sleep 1
    for source in logs messages; do
        if [ "$source" = logs ]; then
            cand=$(ctl logs --lines 600 | grep -E "\[CHAT\] Biofuel Generator at \[$FUX, 101, 0\]" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
        else
            cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Biofuel Generator at \[$FUX, 101, 0\]" | head -1 || true)
        fi
        [ -n "$cand" ] || continue
        t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
        [ -n "$t" ] || continue
        if [ "$t" -ge "$best_t" ]; then
            best=$cand
            best_t=$t
        fi
    done
    FU_LINE=$best
    [ -n "$FU_LINE" ] || fail "no /industrialforegoing info reply for the biofuel generator while frozen"
    eval "$(python3 "$PORT/tools/parse_biofuel.py" "$FU_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the biofuel generator info line did not parse: $FU_LINE"
    echo "  $FU_LINE" >&2
}

fu_arena
place_any "$FUX" 101 0 "$FU_ID"
expect "the biofuel generator block" "$(block_name "$FUX" 101 0)" "$FU_ID"
ctl command "tick freeze" >/dev/null
# The control: a dry tank burns nothing, so two stepped ticks leave the buffer and bar untouched.
ctl command "tick step 2" >/dev/null
fu_info_frozen
expect "the buffer with an empty tank" "$FU_ENERGY" 0
expect "the bar with an empty tank" "$FU_PROGRESS" 0
expect "the bar length with an empty tank" "$FU_BAR" 100
# One mB: one reset tick, then four generating ticks at 160 FE/t.
fuay biofuel 1
for _ in $(seq 1 5); do
    ctl command "tick step 1" >/dev/null
done
fu_info_frozen
FU_WANT=640
if [ "$SELFTEST" = biofuel ]; then
    echo "(selftest: asserting the biofuel generator made 641 FE, not the 640 FE one mB makes)"
    FU_WANT=641
fi
expect "the buffer after one mB" "$FU_ENERGY" "$FU_WANT"
expect "the tank after one mB" "$FU_TANK" 0
expect "the bar after one mB" "$FU_PROGRESS" 0
expect "the bar length after one mB" "$FU_BAR" 4
# The dry machine makes nothing more.
ctl command "tick step 2" >/dev/null
fu_info_frozen
expect "the buffer after two dry steps" "$FU_ENERGY" "$FU_WANT"
# Vision (owner ruling 2026-11-25): one frame of the generator in this same default leg.
SHOT_DIR=${SHOT_DIR:-$SCRATCH/shots}
mkdir -p "$SHOT_DIR"
ctl command "execute in minecraft:the_end run tp @s $((FUX - 3)).5 101 0.5" >/dev/null
ctl look 90 0 >/dev/null
if ctl screenshot "$SHOT_DIR/biofuel-generator.png" >/dev/null 2>&1; then
    echo "  frame: $SHOT_DIR/biofuel-generator.png"
else
    echo "  frame capture failed: ctl screenshot refused under --offscreen"
fi
ctl command "tick unfreeze" >/dev/null
echo "  biofuel generator: one mB made 640 FE over four ticks; a dry tank made nothing"


echo "== FV: the pitiful generator burns any furnace fuel: one coal raises its buffer by exactly 30 FE a tick for its smelting burn time, a full buffer still burns (not smart), 1,000 FE a tick is what a neighbour can pull, and an empty or non-fuel slot does nothing =="
FVX=940
FVX2=944
FVX3=948
FV_CX=$((FVX - 1))
FV_ID=industrialforegoing:pitiful_generator
FV_C_ID=industrialforegoing:water_condensator

fv_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FVX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$FVX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the pitiful generator arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((FVX - 4)) 100 -4 $((FVX + 12)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((FVX - 4)) 101 -4 $((FVX + 12)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FVX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the pitiful generator arena transfer"
    [ "$(block_name "$FVX" 100 0)" = "minecraft:stone" ] || fail "the pitiful generator arena floor is not stone"
}

fvay() { # fvay X Y Z SUB [ARGS...]
    local x=$1 y=$2 z=$3 sub=$4
    shift 4
    say "industrialforegoing $sub $x $y $z${*:+ $*}"
}

fv_info_frozen() { # fv_info_frozen X Y Z
    local x=$1 y=$2 z=$3 cand="" best="" best_t=-999999 t source
    say "industrialforegoing info $x $y $z"
    sleep 1
    for source in logs messages; do
        if [ "$source" = logs ]; then
            cand=$(ctl logs --lines 600 | grep -E "\[CHAT\] Pitiful Generator at \[$x, $y, $z\]" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
        else
            cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Pitiful Generator at \[$x, $y, $z\]" | head -1 || true)
        fi
        [ -n "$cand" ] || continue
        t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
        [ -n "$t" ] || continue
        if [ "$t" -ge "$best_t" ]; then
            best=$cand
            best_t=$t
        fi
    done
    FV_LINE=$best
    [ -n "$FV_LINE" ] || fail "no /industrialforegoing info reply for a pitiful generator while frozen"
    eval "$(python3 "$PORT/tools/parse_pitiful.py" "$FV_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the pitiful generator info line did not parse: $FV_LINE"
    echo "  $FV_LINE" >&2
}

fv_cond_frozen() { # fv_cond_frozen X Y Z
    local x=$1 y=$2 z=$3 cand="" best="" best_t=-999999 t source
    say "industrialforegoing info $x $y $z"
    sleep 1
    for source in logs messages; do
        if [ "$source" = logs ]; then
            cand=$(ctl logs --lines 600 | grep -E "\[CHAT\] Water Condensator at \[$x, $y, $z\]" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
        else
            cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Water Condensator at \[$x, $y, $z\]" | head -1 || true)
        fi
        [ -n "$cand" ] || continue
        t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
        [ -n "$t" ] || continue
        if [ "$t" -ge "$best_t" ]; then
            best=$cand
            best_t=$t
        fi
    done
    local line=$best
    [ -n "$line" ] || fail "no /industrialforegoing info reply for the condensator while frozen"
    eval "$(python3 "$PORT/tools/parse_info.py" "$line")"
    [ "${ok:-0}" = 1 ] || fail "the condensator info line did not parse: $line"
    FV_C_ENERGY=$ENERGY
    echo "  $line" >&2
}

fv_arena
place_any "$FVX" 101 0 "$FV_ID"
place_any "$FVX2" 101 0 "$FV_ID"
place_any "$FVX3" 101 0 "$FV_ID"
expect "the pitiful generator block" "$(block_name "$FVX" 101 0)" "$FV_ID"
ctl command "tick freeze" >/dev/null
fv_info_frozen "$FVX" 101 0
expect "the four-way facing" "$FV_FACING" west
expect "the buffer before" "$FV_ENERGY" 0
expect "the bar before" "$FV_PROGRESS" 0
expect "the bar length before" "$FV_BAR" 100
expect "the rate before (the config constant)" "$FV_RATE" 30
expect "the fuel slot before" "$FV_INPUT" empty

# PitifulGeneratorTile at ce2852db: the slot takes any positive smelting burn time and
# consumeFuel returns it (keeping a crafting remainder). Coal burns 1600 ticks; prime the bar
# full, seed two coal, step one tick: the slot fell by one, the buffer rose by exactly 30 FE
# and the bar reads 1599/1600.
ctl command "item replace block $FVX 101 0 container.0 with minecraft:coal 2" >/dev/null
fvay "$FVX" 101 0 energy 0
fvay "$FVX" 101 0 progress 100
ctl command "tick step 1" >/dev/null
WANT_FV_ENERGY=30
if [ "$SELFTEST" = pitiful ]; then
    echo "(selftest: asserting the buffer rose by 31 FE, not the artefacts 30 FE/t rate)"
    WANT_FV_ENERGY=31
fi
fv_info_frozen "$FVX" 101 0
expect "the buffer one generating tick raises (the artefacts 30 FE/t rate)" "$FV_ENERGY" "$WANT_FV_ENERGY"
expect "the bar after the start tick reads burn-time minus one" "$FV_PROGRESS" 1599
expect "the bar length is one coal's burn time" "$FV_BAR" 1600
expect "the rate of the coal burn" "$FV_RATE" 30
expect "the fuel slot still holds coal" "$FV_INPUT" "minecraft:coal"
ctl command "tick unfreeze" >/dev/null
ctl wait 2 >/dev/null
FV_ITEMS=$(ctl command "data get block $FVX 101 0 Items" | jq -r '.chat[0] // empty')
echo "  items: $FV_ITEMS"
expect "the saved slot fell by one coal" "$(python3 "$PORT/tools/parse_pitiful.py" --slot0 "$FV_ITEMS")" "minecraft:coal|1"
echo "  one operation: coal 2 -> 1, buffer 0 -> 30 FE, progress 1599/1600"

# isSmart() is false: there is no buffer-room gate, so at a full buffer the same primed bar still
# consumes the coal and runs its burn; the FE is clamped away.
ctl command "tick freeze" >/dev/null
fvay "$FVX" 101 0 energy 100000
fvay "$FVX" 101 0 progress 1600
ctl command "tick step 1" >/dev/null
fv_info_frozen "$FVX" 101 0
expect "the full buffer stays at its capacity" "$FV_ENERGY" 100000
expect "the full buffer still burns the bar" "$FV_PROGRESS" 1599
expect "the full buffer still consumes the coal" "$FV_INPUT" empty
# Park the bar so the push legs below are not disturbed by generation.
fvay "$FVX" 101 0 progress 0
ctl command "tick unfreeze" >/dev/null

# Extracting: BigEnergyHandler(…, 0, 1000, …) is the buffer's extract limit, and
# GeneratorTile pushes to every neighbouring energy machine every tick. A Water Condensator
# beside it takes at most 1,000 FE in one tick out of a 5,000 FE buffer.
place_any "$FV_CX" 101 0 "$FV_C_ID"
ctl wait 2 >/dev/null
ctl command "tick freeze" >/dev/null
fvay "$FVX" 101 0 energy 5000
fvay "$FV_CX" 101 0 energy 0
fvay "$FV_CX" 101 0 progress 100
ctl command "tick step 1" >/dev/null
fv_info_frozen "$FVX" 101 0
fv_cond_frozen "$FV_CX" 101 0
expect "the neighbour pulled the 1,000 FE extract limit" "$FV_C_ENERGY" 1000
expect "the generator kept the rest" "$FV_ENERGY" 4000
# The differential: with the neighbour gone the same tick keeps the FE.
ctl command "execute in minecraft:the_end run setblock $FV_CX 101 0 minecraft:air" >/dev/null
ctl wait 2 >/dev/null
ctl command "tick step 1" >/dev/null
fv_info_frozen "$FVX" 101 0
expect "the buffer kept when no neighbour takes it" "$FV_ENERGY" 4000

# Counterfactual: a non-fuel item cannot start a burn, so a primed full bar collapses and
# neither the buffer nor the slot moves.
fvay "$FVX2" 101 0 energy 5000
fvay "$FVX2" 101 0 progress 100
ctl command "item replace block $FVX2 101 0 container.0 with minecraft:stone 3" >/dev/null
ctl command "tick step 1" >/dev/null
fv_info_frozen "$FVX2" 101 0
expect "the non-fuel slot keeps the buffer" "$FV_ENERGY" 5000
expect "the non-fuel slot keeps its item" "$FV_INPUT" "minecraft:stone"

# Counterfactual: an empty slot cannot start either.
fvay "$FVX3" 101 0 energy 5000
fvay "$FVX3" 101 0 progress 100
ctl command "tick step 1" >/dev/null
fv_info_frozen "$FVX3" 101 0
expect "the empty slot keeps the buffer" "$FV_ENERGY" 5000
expect "the empty slot stays empty" "$FV_INPUT" empty
expect "the failed start collapses the bar" "$FV_BAR" 0
# Vision (owner ruling 2026-11-25): one frame of the generator in this same default leg.
SHOT_DIR=${SHOT_DIR:-$SCRATCH/shots}
mkdir -p "$SHOT_DIR"
ctl command "execute in minecraft:the_end run tp @s $((FVX - 3)).5 101 0.5" >/dev/null
ctl look 90 0 >/dev/null
if ctl screenshot "$SHOT_DIR/pitiful-generator.png" >/dev/null 2>&1; then
    echo "  frame: $SHOT_DIR/pitiful-generator.png"
else
    echo "  frame capture failed: ctl screenshot refused under --offscreen"
fi
ctl command "tick unfreeze" >/dev/null
echo "  pitiful generator: one coal made 30 FE over one tick of its 1,600, a full buffer still burned it, and a neighbour pulled exactly 1,000 FE"



echo "== FW: the resourceful furnace smelts on one shared 100-tick bar at 40 FE a tick, running the level's own smelting recipes into its three output slots, filling its essence tank by 20 mB a point of experience, and doing nothing on an empty input =="
RF_ID=industrialforegoing:resourceful_furnace
RFX=960
RFX2=964
RFX3=968
RFX4=972
RF_T=0

rf_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((RFX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$RFX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the resourceful furnace arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((RFX - 4)) 100 -4 $((RFX4 + 4)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((RFX - 4)) 101 -4 $((RFX4 + 4)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((RFX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the resourceful furnace arena transfer"
    [ "$(block_name "$RFX" 100 0)" = "minecraft:stone" ] || fail "the resourceful furnace arena floor is not stone"
}

rfay() { # rfay X Y Z SUB [ARGS...]
    local x=$1 y=$2 z=$3 sub=$4
    shift 4
    say "industrialforegoing $sub $x $y $z${*:+ $*}"
}

rf_info_frozen() { # rf_info_frozen X Y Z
    local x=$1 y=$2 z=$3 cand="" best="" best_t=-999999 t source
    say "industrialforegoing info $x $y $z"
    sleep 1
    for source in logs messages; do
        if [ "$source" = logs ]; then
            cand=$(ctl logs --lines 600 | grep -E "\[CHAT\] Resourceful Furnace at \[$x, $y, $z\]" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
        else
            cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Resourceful Furnace at \[$x, $y, $z\]" | head -1 || true)
        fi
        [ -n "$cand" ] || continue
        t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
        [ -n "$t" ] || continue
        if [ "$t" -ge "$best_t" ]; then
            best=$cand
            best_t=$t
        fi
    done
    RF_LINE=$best
    [ -n "$RF_LINE" ] || fail "no /industrialforegoing info reply for a resourceful furnace while frozen"
    eval "$(python3 "$PORT/tools/parse_resourceful.py" "$RF_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the resourceful furnace info line did not parse: $RF_LINE"
    echo "  $RF_LINE" >&2
}

rf_arena
place_any "$RFX" 101 0 "$RF_ID"
place_any "$RFX2" 101 0 "$RF_ID"
place_any "$RFX3" 101 0 "$RF_ID"
place_any "$RFX4" 101 0 "$RF_ID"
expect "the resourceful furnace block" "$(block_name "$RFX" 101 0)" "$RF_ID"
ctl command "tick freeze" >/dev/null
rf_info_frozen "$RFX" 101 0
expect "the four-way facing" "$RF_FACING" west
expect "the buffer before" "$RF_ENERGY" 0
expect "the bar before" "$RF_PROGRESS" 0
expect "the bar length before" "$RF_BAR" 100
expect "the essence before" "$RF_ESSENCE" 0
expect "the input 0 before" "$RF_INPUT0" "empty|0"

# ResourcefulFurnaceTile at ce2852db: one shared bar at 40 FE a tick; a completion smelts every
# input slot whose product fits. Iron ore smelts to one iron ingot with 0.7 experience (the
# game's own data/minecraft/recipe/iron_ingot_from_smelting_iron_ore.json), so the tank gains
# (int)(0.7 * 20) = 14 mB.
ctl command "item replace block $RFX 101 0 container.0 with minecraft:iron_ore 1" >/dev/null
rfay "$RFX" 101 0 energy 10000
rfay "$RFX" 101 0 progress 99
ctl command "tick step 1" >/dev/null
WANT_RF_INGOT="minecraft:iron_ingot|1"
if [ "$SELFTEST" = resourceful ]; then
    echo "(selftest: asserting two iron ingots, not the one smelt gives)"
    WANT_RF_INGOT="minecraft:iron_ingot|2"
fi
rf_info_frozen "$RFX" 101 0
expect "the FE one working tick spends (powerPerTick)" "$RF_ENERGY" 9960
expect "the product smelted into the first output slot" "$RF_OUTPUT0" "$WANT_RF_INGOT"
expect "the input slot consumed" "$RF_INPUT0" "empty|0"
expect "the essence the 0.7 experience makes" "$RF_ESSENCE" 14
expect "the tank the declared capability reports" "$RF_CAP_MB" 14
expect "the capability names the essence" "$RF_CAP" industrialforegoing:essence
echo "  one operation: iron ore 1 -> 0, essence 0 -> 14 mB, buffer 10000 -> 9960 FE"

# Counterfactual: the same primed bar with an empty input cannot work at all.
rfay "$RFX2" 101 0 energy 10000
rfay "$RFX2" 101 0 progress 99
ctl command "tick step 1" >/dev/null
rf_info_frozen "$RFX2" 101 0
expect "the empty input spends no FE" "$RF_ENERGY" 10000
expect "the empty input keeps the tank empty" "$RF_ESSENCE" 0
expect "the empty input keeps the output empty" "$RF_OUTPUT0" "empty|0"
expect "the failed bar collapses" "$RF_PROGRESS" 0

# Three input slots share the bar: one completion smelts all three (gold ore is 1.0
# experience, so 20 mB), and still costs one tick's 40 FE.
ctl command "item replace block $RFX3 101 0 container.0 with minecraft:iron_ore 1" >/dev/null
ctl command "item replace block $RFX3 101 0 container.1 with minecraft:gold_ore 1" >/dev/null
ctl command "item replace block $RFX3 101 0 container.2 with minecraft:iron_ore 1" >/dev/null
rfay "$RFX3" 101 0 energy 10000
rfay "$RFX3" 101 0 progress 99
ctl command "tick step 1" >/dev/null
rf_info_frozen "$RFX3" 101 0
expect "one tick's FE for three smelts" "$RF_ENERGY" 9960
expect "the three smelts' essence (14 + 20 + 14)" "$RF_ESSENCE" 48
expect "the first output (two iron merge)" "$RF_OUTPUT0" "minecraft:iron_ingot|2"
expect "the second output" "$RF_OUTPUT1" "minecraft:gold_ingot|1"
expect "the third output stays empty" "$RF_OUTPUT2" "empty|0"
expect "the iron input consumed" "$RF_INPUT0" "empty|0"
expect "the gold input consumed" "$RF_INPUT1" "empty|0"

# A product that fits nowhere keeps its input: all three output slots full of iron.
ctl command "item replace block $RFX4 101 0 container.0 with minecraft:iron_ore 1" >/dev/null
for slot in 3 4 5; do
    ctl command "item replace block $RFX4 101 0 container.$slot with minecraft:iron_ingot 64" >/dev/null
done
rfay "$RFX4" 101 0 energy 10000
rfay "$RFX4" 101 0 progress 99
ctl command "tick step 1" >/dev/null
rf_info_frozen "$RFX4" 101 0
expect "a full output keeps the input" "$RF_INPUT0" "minecraft:iron_ore|1"
expect "a full output spends no FE" "$RF_ENERGY" 10000
expect "a full output keeps the tank" "$RF_ESSENCE" 0

# The essence tank is a declared capability, not a private counter: the harness drains it.
say "industrialforegoing drain $RFX 101 0 10"
ctl wait 2 >/dev/null
rf_info_frozen "$RFX" 101 0
expect "the tank after draining 10 mB" "$RF_ESSENCE" 4
expect "the capability agrees" "$RF_CAP_MB" 4

# Vision (owner ruling 2026-11-25): one frame of the furnace in this same default leg.
SHOT_DIR=${SHOT_DIR:-$SCRATCH/shots}
mkdir -p "$SHOT_DIR"
ctl command "execute in minecraft:the_end run tp @s $((RFX - 3)).5 101 0.5" >/dev/null
ctl look 90 0 >/dev/null
if ctl screenshot "$SHOT_DIR/resourceful-furnace.png" >/dev/null 2>&1; then
    echo "  frame: $SHOT_DIR/resourceful-furnace.png"
else
    echo "  frame capture failed: ctl screenshot refused under --offscreen"
fi
ctl command "tick unfreeze" >/dev/null
echo "  resourceful furnace: one iron ore made one iron ingot and 14 mB of essence for 40 FE, three ores smelted on one tick, an empty input and a full output did nothing"

echo "== FX: the sludge refiner completes only with 500 mB of sludge, draws one item from the sludge tag, drains exactly 500 mB into a 15-slot output, and spends its 40 FE a tick =="
SL_ID=industrialforegoing:sludge_refiner
SLX=984
SLX2=988
SLX3=992
SLX4=996
SL_T=0

sl_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((SLX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$SLX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the sludge refiner arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((SLX - 4)) 100 -4 $((SLX4 + 4)) 100 4 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((SLX - 4)) 101 -4 $((SLX4 + 4)) 110 4 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((SLX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the sludge refiner arena transfer"
    [ "$(block_name "$SLX" 100 0)" = "minecraft:stone" ] || fail "the sludge refiner arena floor is not stone"
}

slcmd() { # slcmd X Y Z SUB [ARGS...]
    local x=$1 y=$2 z=$3 sub=$4
    shift 4
    say "industrialforegoing $sub $x $y $z${*:+ $*}"
}

sl_info_frozen() { # sl_info_frozen X Y Z
    local x=$1 y=$2 z=$3 cand="" best="" best_t=-999999 t source
    say "industrialforegoing info $x $y $z"
    sleep 1
    for source in logs messages; do
        if [ "$source" = logs ]; then
            cand=$(ctl logs --lines 600 | grep -E "\[CHAT\] Sludge Refiner at \[$x, $y, $z\]" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
        else
            cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "Sludge Refiner at \[$x, $y, $z\]" | head -1 || true)
        fi
        [ -n "$cand" ] || continue
        t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
        [ -n "$t" ] || continue
        # Strictly newer: while the tick is frozen every readout shares one t=,
        # and the complete, ordered log line is the newest state (the live chat
        # window can lag behind it). `-ge` let a stale window line win.
        if [ "$t" -gt "$best_t" ]; then
            best=$cand
            best_t=$t
        fi
    done
    SL_LINE=$best
    [ -n "$SL_LINE" ] || fail "no /industrialforegoing info reply for a sludge refiner while frozen"
    eval "$(python3 "$PORT/tools/parse_sludge.py" "$SL_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the sludge refiner info line did not parse: $SL_LINE"
    echo "  $SL_LINE" >&2
}

sl_arena
place_any "$SLX" 101 0 "$SL_ID"
place_any "$SLX2" 101 0 "$SL_ID"
place_any "$SLX3" 101 0 "$SL_ID"
place_any "$SLX4" 101 0 "$SL_ID"
expect "the sludge refiner block" "$(block_name "$SLX" 101 0)" "$SL_ID"
ctl command "tick freeze" >/dev/null
sl_info_frozen "$SLX" 101 0
expect "the four-way facing" "$SL_FACING" west
expect "the buffer before" "$SL_ENERGY" 0
expect "the bar before" "$SL_PROGRESS" 0
expect "the bar length before" "$SL_BAR" 100
expect "the tank before" "$SL_SLUDGE" 0
expect "the output 0 before" "$SL_OUTPUT0" "empty|0"
expect "the output 14 before" "$SL_OUTPUT14" "empty|0"

# SludgeRefinerTile at ce2852db: canIncrease() is 500 mB of sludge; onFinish draws one
# item from industrialforegoing:sludge (IndustrialTags.Items.SLUDGE_OUTPUT) with the
# level's random, inserts it only when the 15-slot output has room for one, and then
# drainForced(500). The harness pins the draw: index 0 is the tag's first member.
slcmd "$SLX" 101 0 sludge 500
slcmd "$SLX" 101 0 pick 0
slcmd "$SLX" 101 0 energy 10000
slcmd "$SLX" 101 0 progress 99
sl_info_frozen "$SLX" 101 0
expect "the seeded tank" "$SL_SLUDGE" 500
expect "the tank the declared capability reports" "$SL_CAP" industrialforegoing:sludge
expect "the capability's amount" "$SL_CAP_MB" 500
ctl command "tick step 1" >/dev/null
WANT_SL_SLUDGE=0
if [ "$SELFTEST" = sludge ]; then
    echo "(selftest: asserting 1 mB left, not the operation's 0)"
    WANT_SL_SLUDGE=1
fi
sl_info_frozen "$SLX" 101 0
expect "the FE one working tick spends (powerPerTick)" "$SL_ENERGY" 9960
expect "the 500 mB an operation drains" "$SL_SLUDGE" "$WANT_SL_SLUDGE"
expect "the tag's first entry in the first output" "$SL_OUTPUT0" "minecraft:dirt|1"
echo "  one operation: sludge 500 -> 0 mB, output dirt x1, buffer 10000 -> 9960 FE"

# 499 mB is one short of canIncrease(): the bar cannot work, collapses, and takes no FE.
slcmd "$SLX2" 101 0 sludge 499
slcmd "$SLX2" 101 0 pick 0
slcmd "$SLX2" 101 0 energy 10000
slcmd "$SLX2" 101 0 progress 99
ctl command "tick step 1" >/dev/null
sl_info_frozen "$SLX2" 101 0
expect "499 mB keeps the buffer" "$SL_ENERGY" 10000
expect "499 mB keeps the tank" "$SL_SLUDGE" 499
expect "499 mB makes nothing" "$SL_OUTPUT0" "empty|0"
expect "the failed bar collapses" "$SL_PROGRESS" 0

# A full 15-slot output: the bar works (the tank gate holds) and spends its 40 FE, but the
# drawn item fits nowhere, so nothing is drained and nothing is inserted.
for slot in $(seq 0 14); do
    ctl command "item replace block $SLX3 101 0 container.$slot with minecraft:dirt 64" >/dev/null
done
slcmd "$SLX3" 101 0 sludge 500
slcmd "$SLX3" 101 0 pick 0
slcmd "$SLX3" 101 0 energy 10000
slcmd "$SLX3" 101 0 progress 99
ctl command "tick step 1" >/dev/null
sl_info_frozen "$SLX3" 101 0
expect "a full output drains nothing" "$SL_SLUDGE" 500
expect "a full output still spends the tick's FE" "$SL_ENERGY" 9960
expect "the full first slot is untouched" "$SL_OUTPUT0" "minecraft:dirt|64"

# The tag is the pool: a second pinned index draws a different member (red sand, index 4).
slcmd "$SLX4" 101 0 sludge 500
slcmd "$SLX4" 101 0 pick 4
slcmd "$SLX4" 101 0 energy 10000
slcmd "$SLX4" 101 0 progress 99
ctl command "tick step 1" >/dev/null
sl_info_frozen "$SLX4" 101 0
expect "the tag's fifth entry" "$SL_OUTPUT0" "minecraft:red_sand|1"
expect "and its 500 mB drained" "$SL_SLUDGE" 0

# Vision (owner ruling 2026-11-25): one frame of the refiner in this same default leg.
SHOT_DIR=${SHOT_DIR:-$SCRATCH/shots}
mkdir -p "$SHOT_DIR"
ctl command "execute in minecraft:the_end run tp @s $((SLX - 3)).5 101 0.5" >/dev/null
ctl look 90 0 >/dev/null
if ctl screenshot "$SHOT_DIR/sludge-refiner.png" >/dev/null 2>&1; then
    echo "  frame: $SHOT_DIR/sludge-refiner.png"
else
    echo "  frame capture failed: ctl screenshot refused under --offscreen"
fi
ctl command "tick unfreeze" >/dev/null
echo "  sludge refiner: 500 mB made one tag item for 40 FE, 499 mB made nothing, a full output drained nothing but still spent the tick's FE, and a pinned second index drew another tag entry"


# ---------------------------------------------------------------------------
# The animal baby separator (slice 56)
# ---------------------------------------------------------------------------

BX=1040           # the separator's column, east of the sludge refiner's
SEPARATOR_ID=industrialforegoing:animal_baby_separator
SP_T=0            # the game time of the last separator readout this run asserted against

# Its own platform east of the sludge refiner's: stone at y=100, air above, in the End's void. The
# machine faces its placer (west), so its working area - `RangeManager(BEHIND).get(0)`, a single
# block - is the cell east at BX+1, and the cell it moves an animal into is the one west at BX-1.
separator_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((BX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$BX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the separator arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((BX - 6)) 100 -8 $((BX + 6)) 100 8 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((BX - 6)) 101 -8 $((BX + 6)) 108 8 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((BX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the separator arena transfer"
    [ "$(block_name "$BX" 100 0)" = "minecraft:stone" ] || fail "the separator arena floor is not stone"
}

# One `/industrialforegoing` command of the separator at its position.
sep() { # sep SUB [ARGS...]
    local sub=$1
    shift
    say "industrialforegoing $sub $BX 101 0${*:+ $*}"
}

# `/industrialforegoing info` of the separator, from the newest line of both chat sources, required
# to be newer than the previous read by its own `t=`.
sep_info() {
    local pattern='Animal Baby Separator at ' line="" best="" best_t=-999999 t cand source attempt
    for attempt in $(seq 1 20); do
        say "industrialforegoing info $BX 101 0"
        ctl wait 2 >/dev/null
        sleep 0.2
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 600 | grep "\[CHAT\] $pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "$pattern" | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$SP_T" ]; then
            line=$best
            break
        fi
    done
    SP_T=$best_t
    SP_LINE=$line
    [ -n "$SP_LINE" ] || fail "no fresh /industrialforegoing info reply for the separator"
    eval "$(python3 "$PORT/tools/parse_separator.py" "$SP_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the separator info line did not parse: $SP_LINE"
    echo "  $SP_LINE" >&2
}

# One frozen cow in a cell: AGE 0 is an adult, -24000 a baby (AgeableMob's Age).
summon_cow() { # summon_cow X AGE
    ctl command "execute in minecraft:the_end run summon minecraft:cow $1.5 101 0.5 {NoAI:1b,Silent:1b,PersistenceRequired:1b,Age:$2}" >/dev/null
    ctl wait 4 >/dev/null
}

# How many cows stand in the column of block X, and how many of them the ctl reports as
# babies (`entities_value` writes each mob's `pos` and `baby`).
cows_in() { # cows_in X
    ctl entities 24 cow 2>/dev/null | jq --argjson x "$1" '
        [.entities[] | select(.type == "minecraft:cow")
         | select((.pos[0] | floor) == $x)] | length'
}

cows_baby_in() { # cows_baby_in X
    ctl entities 24 cow 2>/dev/null | jq --argjson x "$1" '
        [.entities[] | select(.type == "minecraft:cow") | select(.baby == true)
         | select((.pos[0] | floor) == $x)] | length'
}

echo "== GA: the animal baby separator places, faces its placer, and is empty =="
separator_arena
place_any "$BX" 101 0 "$SEPARATOR_ID"
sep progress 100
ctl wait 2 >/dev/null
sep_info
expect "the block" "$(block_name "$BX" 101 0)" "$SEPARATOR_ID"
expect "the facing (its working area is the block behind it)" "$SP_FACING" west
expect "the buffer" "$SP_ENERGY" 0
expect "the animals in the working area" "$SP_ANIMALS" 0
expect "the mode" "$SP_MOVING" babies
expect "the bar's length" "$SP_BAR" 100
echo "  block $SEPARATOR_ID facing $SP_FACING, $SP_ENERGY FE, moving $SP_MOVING, bar $SP_PROGRESS/$SP_BAR"

echo "== GB: with FE, one completion moves the baby out and leaves the adult =="
# `work()`: the animals behind filtered by `!isBaby() == !movingAdults` (babies by default),
# the first moved to the block in front for 400 FE, `WorkAction(0.25f, …)`.
sep progress 100
sep energy 10000
ctl wait 2 >/dev/null
summon_cow $((BX + 1)) 0
summon_cow $((BX + 1)) -24000
sep_info
expect "the animals in the working area" "$SP_ANIMALS" 2
expect "the babies in the working area" "$SP_BABIES" 1
expect "the adults in the working area" "$SP_ADULTS" 1
sep progress 2
ctl wait 4 >/dev/null
sep_info
SP_WANT_BABIES=0
if [ "$SELFTEST" = baby ]; then
    echo "(selftest: asserting the baby stayed in the working area)"
    SP_WANT_BABIES=1
fi
expect "the babies left in the working area" "$SP_BABIES" 0
expect "the adult still in the working area" "$SP_ADULTS" 1
expect "the ctl's baby count in the working area" "$(cows_baby_in $((BX + 1)))" "$SP_WANT_BABIES"
expect "the cow in the cell it moves into" "$(cows_in $((BX - 1)))" 1
expect "the buffer after the move (10,000 - 400 FE)" "$SP_ENERGY" 9600
expect_le "the bar after the move (floor(100 * 0.25))" "$SP_PROGRESS" 25
echo "  the baby moved: $SP_ENERGY FE, bar $SP_PROGRESS/$SP_BAR, $SP_BABIES baby and $SP_ADULTS adult left behind"

echo "== GC: the control - no FE moves nobody =="
# `hasEnergy(powerPerOperation)` wraps the whole attempt: an empty buffer moves no animal.
sep energy 0
summon_cow $((BX + 1)) -24000
sep progress 2
ctl wait 4 >/dev/null
sep_info
expect "the animals in the working area" "$SP_ANIMALS" 2
expect "the babies in the working area" "$SP_BABIES" 1
expect "the cow in the cell it moves into (unchanged)" "$(cows_in $((BX - 1)))" 1
expect "the buffer" "$SP_ENERGY" 0
expect_ge "the bar after the refused attempt" "$SP_PROGRESS" 90
echo "  no FE: $SP_ANIMALS animals still behind, $SP_ENERGY FE, bar $SP_PROGRESS/$SP_BAR"

echo "== GD: the mode toggle moves the adult and keeps the baby =="
# The saved `movingAdults` boolean: upstream toggles it in its GUI, this port through `/mode`.
# The cell in front is emptied first so its count is exactly what this attempt moved there.
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:cow,x=$((BX - 1)),dx=1,y=101,dy=1,z=0,dz=1]" >/dev/null
ctl wait 4 >/dev/null
sep mode 1
sep energy 10000
sep progress 2
ctl wait 4 >/dev/null
sep_info
expect "the mode" "$SP_MOVING" adults
expect "the adults left in the working area" "$SP_ADULTS" 0
expect "the baby still in the working area" "$SP_BABIES" 1
expect "the cow in the cell it moves into" "$(cows_in $((BX - 1)))" 1
expect "the buffer after the move" "$SP_ENERGY" 9600
echo "  adults mode: $SP_ADULTS adult and $SP_BABIES baby behind, $SP_ENERGY FE"

# Vision (owner ruling 2026-11-25): one frame of the separator in this same default leg.
SHOT_DIR=${SHOT_DIR:-$SCRATCH/shots}
mkdir -p "$SHOT_DIR"
ctl command "execute in minecraft:the_end run tp @s $((BX - 3)).5 101 0.5" >/dev/null
ctl look 90 0 >/dev/null
if ctl screenshot "$SHOT_DIR/baby-separator.png" >/dev/null 2>&1; then
    echo "  frame: $SHOT_DIR/baby-separator.png"
else
    echo "  frame capture failed: ctl screenshot refused under --offscreen"
fi
echo "  animal baby separator: a baby behind it was moved to the front block for 400 FE on a 25-tick rest, an adult was left, no FE moved nobody, and the mode toggle moved the adult instead"


# ---------------------------------------------------------------------------
# The animal feeder (slice 58)
# ---------------------------------------------------------------------------

FX=1200           # the feeder's column, east of the separator's
FEEDER_ID=industrialforegoing:animal_feeder
FD_T=0            # the game time of the last feeder readout this run asserted against

# Its own platform east of the separator's: stone at y=100, air above, in the End's void. The
# machine faces its placer (west), so its working area - `RangeManager(BEHIND).get(0)`, a single
# block - is the cell east at FX+1.
feeder_arena() {
    ctl command "difficulty peaceful" >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FX - 2)).5 104 0.5" >/dev/null
    local loaded=false
    for _ in $(seq 1 120); do
        ctl wait 5 >/dev/null
        if [ "$(ctl block "$FX" 100 0 | jq -r '.loaded // false')" = true ]; then
            loaded=true
            break
        fi
    done
    [ "$loaded" = true ] || fail "the feeder arena chunk never loaded"
    ctl command "execute in minecraft:the_end run fill $((FX - 6)) 100 -8 $((FX + 6)) 100 8 minecraft:stone" >/dev/null
    ctl command "execute in minecraft:the_end run fill $((FX - 6)) 101 -8 $((FX + 6)) 108 8 minecraft:air" >/dev/null
    ctl command "execute in minecraft:the_end run kill @e[type=!player]" >/dev/null
    ctl wait 8 >/dev/null
    ctl command "execute in minecraft:the_end run tp @s $((FX - 2)).5 101 0.5" >/dev/null
    ctl wait 16 >/dev/null
    wait_chat_roundtrip || fail "the chat path never answered after the feeder arena transfer"
    [ "$(block_name "$FX" 100 0)" = "minecraft:stone" ] || fail "the feeder arena floor is not stone"
}

# One `/industrialforegoing` command of the feeder at its position.
fd() { # fd SUB [ARGS...]
    local sub=$1
    shift
    say "industrialforegoing $sub $FX 101 0${*:+ $*}"
}

# `/industrialforegoing info` of the feeder, from the newest line of both chat sources, required
# to be newer than the previous read by its own `t=`.
fd_info() {
    local pattern='Animal Feeder at ' line="" best="" best_t=-999999 t cand source attempt
    for attempt in $(seq 1 20); do
        say "industrialforegoing info $FX 101 0"
        ctl wait 2 >/dev/null
        sleep 0.2
        for source in logs messages; do
            if [ "$source" = logs ]; then
                cand=$(ctl logs --lines 600 | grep "\[CHAT\] $pattern" | tail -1 | sed 's/^.*\[CHAT\] //' || true)
            else
                cand=$(ctl messages 80 | jq -r '.chat[]' | grep -E "$pattern" | head -1 || true)
            fi
            [ -n "$cand" ] || continue
            t=$(sed -n 's/.* t=\(-\?[0-9][0-9]*\)$/\1/p' <<<"$cand")
            [ -n "$t" ] || continue
            if [ "$t" -gt "$best_t" ]; then
                best=$cand
                best_t=$t
            fi
        done
        if [ -n "$best" ] && [ "$best_t" -gt "$FD_T" ]; then
            line=$best
            break
        fi
    done
    FD_T=$best_t
    FD_LINE=$line
    [ -n "$FD_LINE" ] || fail "no fresh /industrialforegoing info reply for the feeder"
    eval "$(python3 "$PORT/tools/parse_feeder.py" "$FD_LINE")"
    [ "${ok:-0}" = 1 ] || fail "the feeder info line did not parse: $FD_LINE"
    echo "  $FD_LINE" >&2
}

# One frozen cow in the pen with a tag: NoAI keeps it from breeding the love timer away, so the
# timer stays readable after the machine sets it.
summon_pen_cow() { # summon_pen_cow TAG
    ctl command "execute in minecraft:the_end run summon minecraft:cow $((FX + 1)).5 101 0.5 {NoAI:1b,Silent:1b,PersistenceRequired:1b,Age:0,Tags:[\"$1\"]}" >/dev/null
    ctl wait 2 >/dev/null
}

# The cow's saved love timer (`InLove`), 0 when the key is absent.
pen_cow_in_love() { # pen_cow_in_love TAG
    local value
    value=$(ctl command "data get entity @e[type=minecraft:cow,tag=$1,limit=1] InLove" \
        | jq -r '.chat[0] // empty' | sed -n 's/.*: \(-\?[0-9][0-9]*\)$/\1/p')
    echo "${value:-0}"
}

# One slot of the feeder's input container as `<item> x<count>` or `empty`.
feeder_slot() { # feeder_slot N
    ctl container "$FX" 101 0 | jq -r --argjson n "$1" \
        '.slots[$n] | if . == null then "empty" else "\(.item) x\(.count)" end'
}

echo "== GF: the animal feeder places, faces its placer, and is empty =="
feeder_arena
place_any "$FX" 101 0 "$FEEDER_ID"
fd progress 100
ctl wait 2 >/dev/null
fd_info
expect "the block" "$(block_name "$FX" 101 0)" "$FEEDER_ID"
expect "the facing (its working area is the block behind it)" "$FD_FACING" west
expect "the buffer" "$FD_ENERGY" 0
expect "the animals in the working area" "$FD_ANIMALS" 0
expect "the input" "$FD_INPUT" 0
expect "the bar's length" "$FD_BAR" 100
echo "  block $FEEDER_ID facing $FD_FACING, $FD_ENERGY FE, bar $FD_PROGRESS/$FD_BAR"

echo "== GG: two cows in the pen are paired from the input and enter love =="
# `work()`: adults there that can fall in love and have food, the first same-class pair fed one
# item each, for 400 FE and `WorkAction(0.5f, …)`. The love timer is the pin's `InLove` saved key.
fd progress 100
fd energy 10000
ctl command "item replace block $FX 101 0 container.0 with minecraft:wheat 3" >/dev/null
summon_pen_cow feeder-a
summon_pen_cow feeder-b
fd_info
expect "the animals in the working area" "$FD_ANIMALS" 2
expect "the ready animals" "$FD_READY" 2
expect "the input before" "$FD_INPUT" 3
# Re-arm the bar right before priming it: the slow reads above must not have let the
# 100-tick bar expire into an earlier attempt, which would rest it full after the pair
# and make the post-pair bar assertion read the idle rest instead of the pair's.
fd progress 100
fd progress 2
ctl wait 4 >/dev/null
# Read the love timers before the slower info round trip: they fall a tick at a time.
FD_LOVE_A=$(pen_cow_in_love feeder-a)
FD_LOVE_B=$(pen_cow_in_love feeder-b)
fd_info
FD_WANT_INPUT=1
if [ "$SELFTEST" = feeder ]; then
    echo "(selftest: must fail - asserting 0 wheat left, not the pair's 1)"
    FD_WANT_INPUT=0
fi
expect "the input after the pair (3 - 2)" "$FD_INPUT" "$FD_WANT_INPUT"
expect "the slot after the pair" "$(feeder_slot 0)" "minecraft:wheat x$FD_WANT_INPUT"
expect "the buffer after the pair (10,000 - 400 FE)" "$FD_ENERGY" 9600
expect_le "the bar after the pair (floor(100 * 0.5))" "$FD_PROGRESS" 50
expect_ge "the first cow's love timer" "$FD_LOVE_A" 400
expect_ge "the second cow's love timer" "$FD_LOVE_B" 400
echo "  the pair: $FD_ENERGY FE, bar $FD_PROGRESS/$FD_BAR, $FD_WANT_INPUT wheat left, cows in love"

echo "== GH: one cow alone changes nothing =="
# A single animal has no partner: nothing is eaten and nothing is spent.
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:cow]" >/dev/null
ctl wait 4 >/dev/null
summon_pen_cow feeder-c
fd energy 10000
fd progress 2
ctl wait 4 >/dev/null
fd_info
expect "the single cow's input (nothing eaten)" "$FD_INPUT" 1
expect "the buffer (nothing spent)" "$FD_ENERGY" 10000
expect "the single cow's love timer" "$(pen_cow_in_love feeder-c)" 0
echo "  one cow: $FD_INPUT wheat, $FD_ENERGY FE, no love"

echo "== GI: an area over 35 animals refuses the attempt =="
# `mobs.size() > maxAnimalInTheArea`: 36 chickens + the cow is over the cap, so no FE is spent.
ctl command "gamerule max_entity_cramming 0" >/dev/null
for _ in $(seq 1 36); do
    ctl command "execute in minecraft:the_end run summon minecraft:chicken $((FX + 1)).5 101 0.5 {NoAI:1b,Silent:1b,PersistenceRequired:1b}" >/dev/null
done
ctl wait 4 >/dev/null
fd energy 10000
fd progress 2
ctl wait 4 >/dev/null
fd_info
expect "the animals in the working area" "$FD_ANIMALS" 37
expect "the buffer (refused, nothing spent)" "$FD_ENERGY" 10000
expect "the input (nothing eaten)" "$FD_INPUT" 1
ctl command "execute in minecraft:the_end run kill @e[type=minecraft:chicken]" >/dev/null
ctl command "gamerule max_entity_cramming 24" >/dev/null
ctl wait 4 >/dev/null
echo "  37 animals: $FD_ANIMALS read, $FD_ENERGY FE kept, $FD_INPUT wheat kept"

# Vision (owner ruling 2026-11-25): one frame of the feeder in this same default leg.
SHOT_DIR=${SHOT_DIR:-$SCRATCH/shots}
mkdir -p "$SHOT_DIR"
ctl command "execute in minecraft:the_end run tp @s $((FX - 3)).5 101 0.5" >/dev/null
ctl look 90 0 >/dev/null
if ctl screenshot "$SHOT_DIR/animal-feeder.png" >/dev/null 2>&1; then
    echo "  frame: $SHOT_DIR/animal-feeder.png"
else
    echo "  frame capture failed: ctl screenshot refused under --offscreen"
fi
echo "  animal feeder: two cows in the pen were fed from its 18-slot input and entered love for 400 FE, one cow changed nothing, and an area over 35 animals refused the attempt"



echo "PASS: a placed machine is empty with no sources and faces its placer; two sources condense 200 mB for exactly 1,000 FE and one condenses nothing; without 1,000 FE two sources give half for free; three and six sources give 300 and 600 mB; a nearly full tank stops at 16,000 mB while still spending the FE; the declared tank drains 400 mB of water through the fluid handler; and left alone the machine keeps condensing on its own 10-tick bar; the Core ids of these slices register and read back, the four frames place and read back, an unregistered item and block id are refused, and a frame broken in survival drops itself; the condensator crafts from the tags (#c:plastics, #c:gears/iron, machine_frame/pity) with the grid empty afterwards while slice 2's stand-ins stay empty, the pity frame and the three gears craft, all 16 lens recolours craft from the lens tag and c:dyes with the player's counts before and after, the mob duplicator crafts from #c:plastics and machine_frame/advanced, and the Mob Imprisonment Tool crafts from plastic and a ghast tear; a machine broken with 7,000 FE and 5,000 mB comes back with exactly those numbers on the item it dropped; a seated speed augment of 4 makes the bar fall four a tick where an empty slot falls one, a second speed augment is refused and stays in the hand, an efficiency augment of 0.8 shortens the bar to 80 with an 8-tick cooldown at the same 1,000 FE, and both augments travel on the machine's item; the dissolution chamber places and faces its placer, reads its own recipe type from this package's data (26 files), holds its own fluids in a declared tank the capability reports back, runs the white lens recipe in exactly 100 ticks for 9,000 FE and 250 mB of latex, does nothing with an empty tank and starts when 250 mB arrive, empties its output into a hopper and a barrel, runs the simple machine frame's 300 ticks at exactly 90 FE a tick, makes the advanced frame from #c:plastics, the crafted #c:gears/diamond gear and the simple frame, and a broken chamber carries its buffer and latex back on its item; and the latex chain: a fluid extractor works on the oak log behind it, giving 2 mB for free and 6 mB for 500 FE, nothing at all when the block behind it is stone, and — on its eighth hit — consuming the log into a stripped one and bursting 400 mB that drain back out of its declared tank, where a roll over its break chance moves nothing; a latex processing unit takes 1,000 mB of latex through the command path and 1,000 mB of water through the declared capability (which refuses the mod fluid, so no fluid move can fill it), turns 750 mB of latex and 500 mB of water into one dry rubber for 2,000 FE, a hopper feeds that rubber into a furnace which smelts it into one plastic, and a broken unit carries its latex, water and buffer back on its item; and the laser drill: placed above its ore base it faces up and finds it, reads the base's own ten-recipe table, resolves no ore in the End's biome and the emerald recipe at weight 1 in a mountain one, a lime lens raises that weight to 9, one completed base bar yields the recipe's emerald ore for exactly 1,000 FE while the same charge in the End's own biome yields nothing, and — with the add-on's own laser_drill_ore file and biome tag installed as its package ships them — the base's table reads 11/11 and that recipe runs, yielding one echo shard; a broken base carries its output slots back on its item; and the fluid laser base, under its own drill, answers no recipe without the wither its ether file names and leaves the tank empty while the drill still pays 1,000 FE, then with a wither in its box one completed bar yields 10 mB of industrialforegoing:ether_gas into the tank the declared capability reports, a second bar adds ten more, the tank drains through that capability, and the dissolution chamber runs its one carried recipe naming ether gas (supreme_machine_frame, 135 mB) to the product; and the mob slaughter factory: placed facing its placer it is empty, a bar with no mob in the working area kills nothing and spends no FE, a cow in the box is killed for 10 mB of meat and 200 mB of pink slime for exactly 400 FE (both tanks reported back by the declared capability), the same box with no FE leaves a villager alive and adds nothing, 5,000 FE then kills the villager for 400 mB of meat and 20 mB of pink slime, both tanks drain through the capability, the factory's own shaped recipe crafts from #c:plastics, #c:gears/gold and machine_frame/pity, the pink slime block crafts from nine pink slime and gives them back shapeless and drops itself, a broken factory carries both tanks and its buffer back on its item, and the dissolution chamber runs the jar's only outputFluid recipe — 300 mB of pink slime and a glass pane for one pink slime ball and 150 mB of minecraft:water in its output tank; and the fluid laser base's dimension-and-depth pair: the lava recipe's band at depth 11 answers no recipe in the End (the dimension filter), in the Nether at depth 0 it answers none and leaves an empty tank, and at depth 11 in the Nether one completed bar of the drill fills the tank with 100 mB of minecraft:lava, reported by the declared capability, for 1,000 FE; and the mob crusher: placed facing its placer it is empty, a bar with no mob spends nothing, a cow in its box is killed for its own experience at 20 mB a point (1-3 points, so 20, 40 or 60 mB) for exactly 50 FE, its loot lands in the machine's 18-slot output instead of the floor and a hopper under it pulls that loot into a barrel, the same box with no FE leaves the cow alive and adds nothing, the crusher's own shaped recipe crafts from #c:plastics, #c:gears/gold and machine_frame/advanced, and a broken crusher carries its essence, its buffer and its last kill's experience back on its item; and the mob duplicator: its tool captures a cow and the machine reads its type and 120 mB cost, one operation with 120 mB in the tank spawns exactly one cow for 5,000 FE, the same box with 0 essence spawns nothing and spends no FE, 33 cows in the working area refuse the attempt while holding both the charge and the essence, the tool releases its cow on a block face and empties itself, and a broken duplicator's item carries its buffer and tank while its tool drops beside it; and the Mob Imprisonment Tool crafts from #c:plastics and a ghast tear; and the animal rancher: placed facing its placer it is empty with its working area the single block behind it, a cow there fills its 8,000 mB tank with 1,000 mB of industrialforegoing:milk and the declared capability reports it, for exactly 400 FE; a red sheep there gives one wool of its colour into the 15-slot output (the pinned nextInt(3) of 0) and is left with Sheared: 1b, so the same box again produces nothing and spends nothing; an empty box spends nothing and rests the bar full; 399 FE refuses a cow it could otherwise milk; a squid's black dye needs a free output slot, four passing draws and 400 FE (a full container and four failing draws each refuse it); the tank drains 1,000 mB of milk through the declared capability; and a broken rancher's item carries its buffer and tank while its output drops beside it; and the Animal Rancher crafts from #c:plastics, a bucket, shears, #c:gears/gold and machine_frame/pity; and the review's four: a broken latex processing unit's item carries its own machine data and no Items while the five dry rubber in its slots drop themselves, a named stack keeps its name and its count when a cow's plain beef arrives (and a named, damaged sword beside it keeps its 17), a full output container puts the cow's reward on the floor instead of losing it, and a fluid laser base at depth 300 runs no recipe and leaves the wither in its box at full health; and the sewage chain: a sewer places facing its placer with an empty tank, an empty pen adds no sewage and spends no FE, one NoAI cow in the block above adds exactly 50 mB of industrialforegoing:sewage (reported by the block entity and the declared capability) for 20 FE, and the composter turns 1,000 mB of sewage into one industrialforegoing:fertilizer in its 12-slot output over 100 ticks for 4,000 FE; and the plant fertilizer: placed facing its placer it points at the single block behind it, an equally powered box with no fertilizer leaves a cocoa crop at age 0 and keeps all 10,000 FE, and one fertilizer grows the crop exactly 0 -> 1 on a 50-tick bar for exactly 1,000 FE, consumes the one input and rests at the floor(50 * 0.25) = 12-tick cooldown; the plant gatherer harvests the mature wheat behind it into its 15-slot output for exactly 400 FE and leaves an immature crop untouched; and the plant sower: its own shaped recipe crafts from #c:plastics, a flower pot, pistons, a pity frame, redstone and #c:gears/iron, it places facing its placer and points two blocks above itself with the soil one above, one wheat seed there plants minecraft:wheat[age=0] for exactly 1,000 FE and consumes the seed, an empty input with power leaves the cell and the farmland as they were but still spends the artefact's 20 FE powered miss, and an uncharged buffer plants nothing and spends nothing; and the fluid placer writes one bucket of water into its pointed cell for exactly 1,000 FE, draining 1,000 mB from its declared tank and resting 100 ticks, while an empty tank leaves the cell, the tank and the FE untouched; and the block placer places one minecraft:stone from its 18-slot input into the cell opposite its facing for exactly 1,000 FE and a 100-tick rest, consuming the one stone, while an empty input leaves the cell and the FE untouched; and the block breaker breaks one minecraft:stone in the cell opposite its facing into container.0 of its 18-slot output for exactly 1,000 FE and a 100-tick rest, leaving air behind, while an empty cell leaves the cell, the output and the FE untouched; and the fluid collector clears one water source in the cell opposite its facing, forces 1,000 mB of minecraft:water into its declared 16,000 mB drain-only tank for exactly 1,000 FE and a 100-tick rest (the saved fluids list reads the same id and amount), while a cell with no source leaves the cell, the tank and the FE untouched; the fluid sieving machine places with its four-way subfacing, seeds 8,000 mB of fermented ore meat, and one 40-FE tick consumes one sand, drains 100 mB and inserts the artefact's declared minecraft:redstone x1 into container.0, while an empty tank leaves the buffer, tank, sand and output untouched; the washing factory places with its four-way subfacing, seeds 8,000 mB of meat and one raw iron, and one 60-FE tick drains 100 mB of meat and inserts 100 mB of the artefact's declared raw ore meat, while an empty slot leaves the buffer and both tanks untouched; the fermentation station places with its four-way subfacing, seeds 4,000 mB of raw ore meat, and one 40-FE tick drains the whole sealed tank and inserts 8,000 mB of the artefact's declared fermented ore meat, while an empty input leaves the buffer and all three tanks untouched; the magma mycelial generator places with its four-way subfacing, seeds 1,000 mB of lava, and one primed tick drains the artefacts 250 mB field and raises the buffer by exactly 50 FE at the plain rate (100 FE with one redstone dust from its slot, which it consumes), while an empty tank leaves the buffer and tank untouched and only sets the fallback rate; and the furnace mycelial generator places with its four-way subfacing, seeds two coal, and one primed tick consumes one coal (the saved slot reads 2 -> 1), raises the buffer by exactly 80 FE and reads the bar at burn-time minus one (1599/1600), while a non-fuel stone in the slot or an empty slot leaves the buffer and slot untouched and only sets the fallback rate; and the ender mycelial generator places with its four-way subfacing, seeds two ender pearls, and one primed tick consumes one pearl (the saved slot reads 2 -> 1), raises the buffer by exactly 40 FE and reads the bar at 1599/1600, while a non-fuel stone in the slot or an empty slot leaves the buffer and slot untouched and only sets the fallback rate; and the explosive mycelial generator places with its four-way subfacing, seeds two gunpowder, and one primed tick consumes one gunpowder (the saved slot reads 2 -> 1), raises the buffer by exactly 160 FE and reads the bar at 399/400, while a non-fuel stone in the slot or an empty slot leaves the buffer and slot untouched and only sets the fallback rate 80 FE/t; and the frosty mycelial generator places with its four-way subfacing, seeds two snowballs, and one primed tick consumes one snowball (the saved slot reads 2 -> 1), raises the buffer by exactly 5 FE and reads the bar at 399/400, while a non-fuel stone in the slot or an empty slot leaves the buffer and slot untouched and only sets the fallback rate 80 FE/t; and the halitosis mycelial generator places with its four-way subfacing, seeds two dragon breath, and one primed tick consumes one dragon breath (the saved slot reads 2 -> 1), raises the buffer by exactly 40 FE and reads the bar at 11999/12000, while a non-fuel stone in the slot or an empty slot leaves the buffer and slot untouched and only sets the fallback rate 80 FE/t; and the pink mycelial generator places with its four-way subfacing, seeds two pink dye, and one primed tick consumes one pink dye (the saved slot reads 2 -> 1), raises the buffer by exactly 135 FE and reads the bar at 68/69, while a non-fuel stone in the slot or an empty slot leaves the buffer and slot untouched and only sets the fallback rate 80 FE/t; and the netherstar mycelial generator places with its four-way subfacing, seeds two nether stars, and one primed tick consumes one nether star (the saved slot reads 2 -> 1), raises the buffer by exactly 4000 FE and reads the bar at 2399/2400, while a non-fuel stone in the slot or an empty slot leaves the buffer and slot untouched and only sets the fallback rate 80 FE/t; and the death mycelial generator places with its four-way subfacing, seeds two rotten flesh, and one primed tick consumes one rotten flesh (the saved slot reads 2 -> 1), raises the buffer by exactly 20 FE and reads the bar at 199/200, while a non-fuel stone in the slot or an empty slot leaves the buffer and slot untouched and only sets the fallback rate 80 FE/t; and the rocket mycelial generator places with its four-way subfacing, seeds two plain rockets, and one primed tick consumes one rocket (the saved slot reads 2 -> 1), raises the buffer by exactly 60 FE and reads the bar at 79/80, while a non-fuel stone in the slot or an empty slot leaves the buffer and slot untouched and only sets the fallback rate 80 FE/t; and the crimed mycelial generator places with its four-way subfacing, seeds two crimson fungus, and one primed tick consumes one crimson fungus (the saved slot reads 2 -> 1), raises the buffer by exactly 20 FE and reads the bar at 199/200, while a non-fuel stone in the slot or an empty slot leaves the buffer and slot untouched and only sets the fallback rate 80 FE/t; and the meatallurgic mycelial generator places with its four-way subfacing, seeds two iron ingots and 1,000 mB of meat, and one primed tick consumes one ingot (the saved slot reads 2 -> 1) and drains 250 mB of meat (the saved tank reads 1000 -> 750 mB), raises the buffer by exactly 200 FE and reads the bar at 399/400, while a non-fuel stone in the slot, an empty slot or an empty tank leaves the buffer, tank and slot untouched and only sets the fallback rate 80 FE/t; and the culinary mycelial generator places with its four-way subfacing, seeds two cooked beef, and one primed tick consumes one cooked beef (the saved slot reads 2 -> 1), raises the buffer by exactly 1024 FE and reads the bar at 1279/1280, while a non-fuel stone in the slot or an empty slot leaves the buffer and slot untouched and only sets the fallback rate 80 FE/t; and the potion mycelial generator places with its four-way subfacing, defers a seeded brewed potion honestly (blocked(potion_effects_readback) in the readout, buffer and slot untouched, fallback rate 80 FE/t), burns a plain potion for exactly 80 ticks at 10 FE/t leaving one glass bottle and a custom-effects-only potion for exactly 680 ticks at 90 FE/t (a seeded plain pair shrinks 2 -> 1, one-stacks leave glass_bottle x1 in the saved slot), and a non-potion stone in the slot or an empty slot leaves the buffer and slot untouched and only sets the fallback rate 80 FE/t; and the disenchantment mycelial generator places with its four-way subfacing, seeds one sharpness sword, and one primed tick empties the fuel slot and leaves one plain sword in its output slot (the saved slots read empty + sword x1), raises the buffer by exactly 160 FE and reads the bar at 319/320, while a seeded pair empties whole, a plain sword or an empty slot leaves the buffer and both slots untouched and only sets the fallback rate 80 FE/t, and a stored-sharpness enchanted book leaves a plain book; and the death mycelial generator's onTick aura: over five stepped ticks of a primed burn the NoAI cow inside its ±3 box takes exactly one 0.5 generic application (health 10 -> 9.5) while the cow outside the box stays at 10; and the frosty mycelial generator's onTick aura: over five stepped ticks of a primed snowball burn the NoAI cow inside its ±3 box reads active minecraft:slowness at amplifier 4 (data get entity) while the cow outside the box reads no active effect, with the bar at 395/400 and the buffer at exactly 25 FE; and the netherstar mycelial generator's onTick aura: over five stepped ticks of a primed nether star burn the NoAI cow inside its ±3 box reads active minecraft:wither at amplifier 2 (data get entity) while the cow outside the box reads no active effect, with the bar at 2395/2400 and the buffer at exactly 20,000 FE; and the rocket mycelial generator's onTick aura: over five stepped ticks of a primed plain-rocket burn the NoAI cow inside its ±3 box reads active minecraft:levitation at amplifier 2 (data get entity) while the cow outside the box reads no active effect, with the bar at 75/80 and the buffer at exactly 300 FE; and the explosive mycelial generator's onTick explosion: over five stepped ticks of a primed gunpowder burn with the roll pinned to explode, the NoAI cow 5.5 blocks away loses health while the glass beside the generator survives, with the bar at 395/400 and the buffer at exactly 800 FE; and the mycelial generators' neighbour FE push: a primed explosive generator beside a Water Condensator pushes the 160 FE it generates in one stepped tick into it (the generator reads 0 FE, the neighbour 160 FE), while the same burning generator with the neighbour removed keeps the next tick's 160 FE; and the mycelial reactor: fourteen of the fifteen shipped generator types running leave it unlatched at 0 FE, the fifteenth latches the network and one bar tick makes exactly 25,000,000 FE; and the bio reactor: two tagged inputs turn 268 mB of water into 268 mB of biofuel for exactly 400 FE, an unlisted input fills a slot but does nothing, a listed input without water is not consumed, and one slot makes 95 mB; and the biofuel generator: one mB of biofuel burns four ticks at 160 FE/t into exactly 640 FE while the tank falls to 0 and the bar resets to 4, and a dry tank burns nothing; and the pitiful generator places with its four-way subfacing, seeds two coal, and one primed tick consumes one coal (the saved slot reads 2 -> 1), raises the buffer by exactly 30 FE and reads the bar at 1599/1600, a full buffer still consumes a coal and burns the bar while the buffer stays at its 100,000 FE capacity, a neighbouring condensator pulls exactly the artefacts 1,000 FE extract limit out of a 5,000 FE buffer (and the same tick keeps the FE with the neighbour removed), while a non-fuel stone in the slot or an empty slot leaves the buffer and slot untouched and collapses the bar to 0; and the resourceful furnace smelts one iron ore into one iron ingot and 14 mB of essence for exactly 40 FE on its shared 100-tick bar, smelts three ores on one tick into 48 mB, does nothing on an empty input, and keeps an input whose product has no room; and the sludge refiner completes a 500 mB operation into one tag item for 40 FE, refuses 499 mB with no FE, still spends the tick's FE when the output is full but drains nothing, and draws a different tag member at a pinned second index; and the animal baby separator: placed facing its placer, one baby and one adult cow behind it, one completion moves the baby into the front block and leaves the adult for exactly 400 FE on a 25-tick rest, an empty buffer moves nobody, and the mode toggle moves the adult instead; and the animal feeder: two cows in its pen are fed from its input and enter love for 400 FE, one cow alone changes nothing, and an area over 35 animals refuses the attempt"
