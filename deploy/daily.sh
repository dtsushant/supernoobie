#!/usr/bin/env bash
# The daily job: improve the maths page, prove it still works, put it live.
#
#     bash deploy/daily.sh            # the whole thing
#     bash deploy/daily.sh --no-think # skip the Claude step, just test and ship
#     bash deploy/daily.sh --dry      # test, but do not deploy
#
# ## Why this exists rather than a cloud scheduled task
#
# A cloud agent needs this repository on GitHub and a GitHub account connected
# to the Claude account. Neither is true here. But none of the work actually
# needs GitHub: `ship.sh` sends a TARBALL over ssh and builds on the server, so
# the server has never pulled from a remote and does not care that there isn't
# one. So the whole loop runs on this machine, whenever it happens to be on,
# and GitHub is reduced to what it should have been all along -- an off-machine
# copy, not a link in the chain.
#
# ## The order, and why it is that order
#
#   1. think   -- one Claude session on today's brief. It commits its own work.
#   2. gate    -- `cargo test -p lessons`, then the figure checker.
#   3. push    -- so the work exists off this laptop. A warning if it fails.
#   4. ship    -- only if the gate passed.
#   5. confirm -- fetch the live page, and the neighbours behind the proxy.
#
# Step 3 never runs on an unproven tree. A broken lesson that reaches the
# server is worse than no new lesson, because the page is read in the morning
# by somebody who is not going to debug it.
#
# ## What gets shipped is exactly what is committed
#
# `ship.sh` tars the working directory, which means an uncommitted edit rides
# along silently. That is how a local change to `deploy/own/Caddyfile` -- one
# that removes the proxy's `basic_auth` -- came within one command of being
# published without anybody deciding to publish it. So this script exports
# `HEAD` with `git archive` into a scratch directory and ships THAT. The
# working tree is then free to hold whatever half-finished thing it likes.

set -uo pipefail

cd "$(dirname "$0")/.."
ROOT="$(pwd)"
THINK=1
SHIP=1
# How long the thinking step may keep working. Two hours is the standing brief;
# `THINK_MINUTES=20 bash deploy/daily.sh` is how you try a short one by hand.
THINK_MINUTES="${THINK_MINUTES:-120}"
for a in "$@"; do
  case "$a" in
    --no-think) THINK=0 ;;
    --dry) SHIP=0 ;;
    *) echo "unknown option: $a" >&2; exit 2 ;;
  esac
done

LOG="$ROOT/deploy/daily.log"
STUCK="$ROOT/deploy/STUCK"
say() { printf '%s  %s\n' "$(date '+%Y-%m-%d %H:%M')" "$*" | tee -a "$LOG"; }
die() { say "STOPPED: $*"; exit 1; }

# ---------------------------------------------------------------------------
# One run at a time.
# ---------------------------------------------------------------------------
# On 2026-12-17 two of these loops ran at once for an hour. Stopping the
# scheduled task killed the task and the `claude` child, but NOT this script --
# so the loop simply noted a failed pass and started another, while a second
# run I had started deliberately worked the same repository. Both edited the
# same files and both would have reached `git push` and `ship.sh`. Nothing
# broke, which is luck rather than design.
#
# Task Scheduler's own guard is now `StopExisting`, but that only governs runs
# IT starts; a hand-run `bash deploy/daily.sh` goes straight past it. Hence a
# lock here as well.
#
# A dead process must not be able to block tomorrow, which is the other half of
# what went wrong that night: the 20:18 run froze when the laptop slept, the
# task stayed "Running" for eight hours, and the 05:43 trigger was ignored
# because the policy was then `IgnoreNew`. A whole day produced nothing. So the
# lock holds a PID and is only honoured while that PID is actually alive.
LOCK="$ROOT/deploy/daily.lock"
if [ -e "$LOCK" ]; then
  OTHER="$(cat "$LOCK" 2>/dev/null)"
  if [ -n "$OTHER" ] && kill -0 "$OTHER" 2>/dev/null; then
    say "a run is already going (pid $OTHER) -- not starting a second"
    exit 0
  fi
  say "clearing a stale lock left by pid ${OTHER:-unknown}"
fi
printf '%s\n' "$$" > "$LOCK"
trap 'rm -f "$LOCK"' EXIT INT TERM

say "=== daily run starting ==="

# ---------------------------------------------------------------------------
# Where the server is. Not in the repository, and not in this file.
# ---------------------------------------------------------------------------
# `deploy/own/.env.local` is gitignored and holds two lines:
#
#     DEPLOY_HOST=studio@<ip>
#     DEPLOY_KEY=/c/Users/<you>/.ssh/<key>
#
# A missing one is not a crash: the thinking and the testing are worth doing
# on their own, and a laptop that cannot reach the server can still write
# tomorrow's lesson.
ENVF="$ROOT/deploy/own/.env.local"
if [ -f "$ENVF" ]; then
  # shellcheck disable=SC1090
  . "$ENVF"
fi

# ---------------------------------------------------------------------------
# 1. Think.
# ---------------------------------------------------------------------------
# One non-interactive Claude session. The brief itself lives in the repository
# at `.claude/skills/daily-maths/SKILL.md` -- this prompt only points at it, so
# that changing what the daily job does is a commit and not an edit to a
# scheduled task nobody can see.
if [ "$THINK" = 1 ]; then
  if ! command -v claude >/dev/null 2>&1; then
    say "no claude CLI on PATH -- skipping the thinking step"
  else
    # **Two hours of work, not one item of it.**
    #
    # The standing brief is two autonomous hours a day. A single session was
    # finishing a plan item in about twenty minutes and stopping -- a sixth of
    # the budget -- because the prompt used to say "one phase is about one
    # session". So the step is a LOOP against a deadline now: finish an item,
    # commit it, take the next one, until the time is gone.
    #
    # Each pass is a FRESH session that reads `git log` to see where the last
    # one stopped. That is what makes restarting cheap rather than wasteful:
    # the handover between passes is the repository itself, not a conversation,
    # so a pass can end anywhere without losing its place. It is also why the
    # prompt insists on a commit per item -- an uncommitted change is invisible
    # to the next pass and simply gets done twice.
    DEADLINE=$(( $(date +%s) + THINK_MINUTES * 60 ))
    PASS=0
    say "thinking for up to ${THINK_MINUTES} min (this is the slow part)"
    while :; do
      LEFT=$(( (DEADLINE - $(date +%s)) / 60 ))
      # A quarter of an hour is not enough to finish an item AND watch its
      # tests pass, and a half-finished item is worse than an unstarted one.
      if [ "$LEFT" -lt 15 ]; then
        say "thinking done: ${LEFT} min left, too little to finish another item"
        break
      fi
      PASS=$(( PASS + 1 ))
      say "thinking: pass $PASS, ~${LEFT} min of the budget left"
      PASS_START=$(date +%s)
      STUCK_NOTE=""
      [ -f "$STUCK" ] && STUCK_NOTE="
A previous run left deploy/STUCK, which means its tests failed and nothing was
deployed. Read that file and fix what it names BEFORE adding anything new, then
delete it."
      # **A pass gets the rest of the budget and not a second more.**
      #
      # The deadline used to be checked only BETWEEN passes, which assumes a
      # pass ends. On 2026-12-21 one did not: pass 1 committed five lessons,
      # went silent at 06:14 and was still sitting there six hours later,
      # holding the lock, with the loop never reaching its own deadline test.
      # The budget was spent, the gate never ran, and the day's work shipped
      # only because somebody looked. `timeout` makes the deadline true rather
      # than intended: the pass is killed, the loop comes round, sees no time
      # left and goes on to test and ship whatever was committed before the
      # wedge -- which is the whole reason the prompt insists on committing each
      # item as it is finished.
      #
      # `-k 30` because a killed session should be given half a minute to put
      # its files down before SIGKILL.
      timeout -k 30 "$(( (DEADLINE - $(date +%s)) ))s"         claude --permission-mode acceptEdits -p "Read .claude/skills/daily-maths/SKILL.md in full before anything else,
including the four settled constraints under 'who this is actually for' -- the
child is four to six and cannot read, which most of the current kid pool
ignores.

Then run \`git log --oneline -15\` to see where the last session stopped, and
take the next unfinished item from the fifteen-day plan.

You have about ${LEFT} minutes, which is usually enough for more than one item.
When an item is finished -- tests green and COMMITTED -- take the next one and
keep going until the time is gone. Commit each item separately as you finish
it, never as one commit at the end: this session can be cut off at any point,
and only what is committed survives or is visible to the next one. Add at least
one new lesson to the thinner pool as well, whatever else you do. As of
2026-12-17 the thinner pool is level 1 of the kid track, which has five lessons
against the grown-up pool's fourteen, so a four-year-old sees a repeat every
fifth day.

Make the change, see \`cargo test -p lessons\` pass, run
\`node scripts/check-figures.mjs \$(date +%F) 90\` against a server you start and
stop yourself if you touched anything to do with figures, and commit with a
message saying what somebody can now learn that they could not yesterday. If a
command you need is refused for want of permission, say so plainly in the
commit message -- as the 2026-12-17 session did for the figure checker -- so
the gap is visible rather than silently skipped.

Do not push and do not deploy: the script that called you does both, in that
order, and only if the tests pass. Never commit
something you have not seen the tests pass on -- the owner is away for about a
fortnight and a broken commit blocks every following day.$STUCK_NOTE" \
        >>"$LOG" 2>&1 || {
        # 124 is `timeout`'s own: the pass ran out of budget, which after a
        # long pass is the ordinary way a busy session ends, not a fault.
        RC=$?
        if [ "$RC" -eq 124 ] || [ "$RC" -eq 137 ]; then
          say "pass $PASS hit the end of the budget and was stopped"
        else
          say "pass $PASS exited non-zero ($RC)"
        fi
      }
      PASS_SECS=$(( $(date +%s) - PASS_START ))
      # A pass back in under a minute did no work at all: no credentials, a
      # rate limit, a crash on startup. Looping on that would spend the entire
      # budget restarting a session that cannot start, and would fill the log
      # with the attempt, so stop and let the gate run against what is already
      # committed.
      if [ "$PASS_SECS" -lt 60 ]; then
        say "pass $PASS came back in ${PASS_SECS}s without working -- stopping the thinking step"
        break
      fi
    done
    say "thinking finished after ${PASS} pass(es)"
  fi
fi

# ---------------------------------------------------------------------------
# 2. The gate.
# ---------------------------------------------------------------------------
# `cargo test -p lessons` and not `--workspace`: one suite in this workspace
# takes three quarters of an hour, and a daily job that takes an hour is a
# daily job that gets turned off. The workspace test is a before-you-merge
# gate, not a before-you-ship one, and nothing outside `lessons/` moves here.
say "testing"
if ! cargo test -p lessons --offline >>"$LOG" 2>&1; then
  {
    echo "cargo test -p lessons failed on $(date '+%Y-%m-%d')."
    echo "Nothing was deployed. Fix this before adding anything new;"
    echo "the tail of deploy/daily.log says what broke."
  } >"$STUCK"
  die "tests failed -- see deploy/STUCK"
fi

# The figure check needs a server to ask and node to run. A NaN coordinate in
# an SVG does not throw, does not warn and does not draw, so this is the only
# thing standing between a broken figure and a page that looks completely
# normal while teaching nothing.
if command -v node >/dev/null 2>&1; then
  say "building the server for the figure check"
  taskkill //F //IM web.exe >/dev/null 2>&1 || true
  if cargo build -p web --offline >>"$LOG" 2>&1; then
    ./target/debug/web.exe >/dev/null 2>&1 &
    WEB=$!
    sleep 4
    if timeout 600 node scripts/check-figures.mjs "$(date +%F)" 90 >>"$LOG" 2>&1; then
      say "figures are finite and on the canvas"
    else
      kill "$WEB" >/dev/null 2>&1 || true
      taskkill //F //IM web.exe >/dev/null 2>&1 || true
      echo "scripts/check-figures.mjs failed on $(date '+%Y-%m-%d'). Nothing was deployed." >"$STUCK"
      die "a figure is broken -- see deploy/STUCK"
    fi
    # And that the browser's copy of the engine is this checkout's engine.
    # `web/static/engine.wasm` is built and committed, so it is exactly the
    # kind of thing that goes stale without anything looking wrong.
    if node scripts/check-wasm.mjs >>"$LOG" 2>&1; then
      say "the browser and the server agree on the physics"
    else
      kill "$WEB" >/dev/null 2>&1 || true
      taskkill //F //IM web.exe >/dev/null 2>&1 || true
      echo "scripts/check-wasm.mjs failed on $(date '+%Y-%m-%d'). engine.wasm is stale: rebuild it with
  cargo build -p wasm --target wasm32-unknown-unknown --release
  cp target/wasm32-unknown-unknown/release/wasm.wasm web/static/engine.wasm
Nothing was deployed." >"$STUCK"
      die "the committed wasm disagrees with the physics -- see deploy/STUCK"
    fi
    # And that the ear and the mouth agree: play a fart from known numbers,
    # hand the samples back, and get the numbers. The unit tests cover the
    # maths; this covers the serving -- a wrong sample rate or a body read as
    # text would pass every Rust test and fail a person at the microphone.
    if timeout 300 node scripts/check-ear.mjs >>"$LOG" 2>&1; then
      say "the ear hears what the mouth says"
    else
      kill "$WEB" >/dev/null 2>&1 || true
      taskkill //F //IM web.exe >/dev/null 2>&1 || true
      echo "scripts/check-ear.mjs failed on $(date '+%Y-%m-%d'). The server cannot hear back
the sound it just played. Nothing was deployed." >"$STUCK"
      die "the sound analysis is wrong -- see deploy/STUCK"
    fi
    # And that the world can actually be played. The Rust tests prove every
    # puzzle is solvable; this proves it survives the trip to a browser -- a
    # real Chrome walks the character to every thing in the world, solves what
    # it finds there and flies the rocket. A child cannot be sent to a world
    # with a puzzle that cannot be finished or a button that does nothing.
    if timeout 1200 node scripts/check-quest.mjs >>"$LOG" 2>&1; then
      say "the world can be played to the Moon"
    else
      kill "$WEB" >/dev/null 2>&1 || true
      taskkill //F //IM web.exe >/dev/null 2>&1 || true
      echo "scripts/check-quest.mjs failed on $(date '+%Y-%m-%d'). The world served
today cannot be played to the end. Nothing was deployed." >"$STUCK"
      die "the world cannot be played -- see deploy/STUCK"
    fi
    kill "$WEB" >/dev/null 2>&1 || true
    taskkill //F //IM web.exe >/dev/null 2>&1 || true
  else
    say "the web crate did not build -- skipping the figure check"
  fi
else
  say "no node on PATH -- skipping the figure check"
fi

rm -f "$STUCK"

# ---------------------------------------------------------------------------
# 3. Push, so the work exists somewhere other than this laptop.
# ---------------------------------------------------------------------------
# Deliberately AFTER the gate and BEFORE the deploy. After, because pushing a
# commit whose tests fail puts the problem somewhere harder to fix. Before,
# because a commit that passed its tests is worth keeping even if the server is
# unreachable -- those are independent failures and should not take each other
# down.
#
# `GIT_TERMINAL_PROMPT=0` on purpose: nobody is sitting here. If the stored
# credential has expired the push must fail immediately and loudly rather than
# block the run for three hours waiting at a prompt no one will ever see.
#
# A failure here is a WARNING and not a stop. GitHub is an off-machine copy,
# not a link in the chain -- the server is built from a tarball and has never
# pulled from a remote. A day whose work deployed but did not push is a day
# with a backup gap, not a lost day.
# And it is bounded, because on this machine it is SLOW. Git Credential Manager
# takes about three minutes over a push with nothing at all to push, somewhere
# inside the Windows credential store rather than anything here.
#
# It also SERIALISES. Two pushes at once block on each other: one measured at
# fourteen minutes on 2026-12-17 turned out to be a three-minute push waiting
# behind another three-minute push, not a push that had got slower. Worth
# writing down, because the obvious reading of that log line was wrong and the
# obvious fix -- a longer timeout -- would have been fixing nothing.
#
# Ten minutes was the first answer and it was the wrong one. On both 26 and 27
# December the push burned the whole ten and then failed, and an interactive
# `git push` run by hand straight afterwards finished in about two seconds. So
# it was never slow: Git Credential Manager wanted to ASK something, found no
# terminal to ask it in, and sat there. `GIT_TERMINAL_PROMPT=0` only closes the
# terminal prompt; GCM's own dialog is a separate door, and `GCM_INTERACTIVE=never`
# is the one that shuts it.
#
# What that buys is not a push that works -- an expired credential still needs a
# human -- but a push that FAILS IN SECONDS. Ten minutes of hanging sat between
# the tests passing and the deploy starting, so a backup problem was delaying
# the one part of the run that the person reading the page actually sees. Four
# minutes now: still comfortably over the three a real slow push costs here,
# and no longer able to hold the day's lesson hostage.
#
# The warning names the fix, because the fix needs a person and a warning that
# does not say what to do is a warning that gets read and forgotten. Twice.
if git remote get-url origin >/dev/null 2>&1; then
  if timeout 240 env GIT_TERMINAL_PROMPT=0 GCM_INTERACTIVE=never git push origin HEAD:main >>"$LOG" 2>&1; then
    say "pushed to $(git remote get-url origin)"
  else
    say "WARNING: push failed -- committed locally but not backed up"
    say "         the credential needs a person: run 'git push' from a terminal here"
    say "         (it refreshes the stored token, and unattended runs work again)"
  fi
fi

# ---------------------------------------------------------------------------
# 4. Ship, from a clean export of HEAD.
# ---------------------------------------------------------------------------
if [ "$SHIP" = 0 ]; then
  say "--dry: not deploying"
  say "=== done ==="
  exit 0
fi
if [ -z "${DEPLOY_HOST:-}" ]; then
  say "no DEPLOY_HOST (expected in deploy/own/.env.local) -- tested but not deployed"
  say "=== done ==="
  exit 0
fi

HEAD_SHA="$(git rev-parse --short HEAD)"
STAGE="$(mktemp -d)"
# **Both, not just this one.** `trap ... EXIT` REPLACES any earlier EXIT trap,
# so this line used to quietly disarm the lock's cleanup two hundred lines up,
# and every clean run left its lockfile behind for the next morning to report
# as stale. Harmless -- the real guard is whether the recorded pid is alive --
# but a daily "clearing a stale lock" in the log is a daily invitation to stop
# reading the log.
trap 'rm -rf "$STAGE"; rm -f "$LOCK"' EXIT
say "exporting $HEAD_SHA for deployment"
git archive HEAD | tar -x -C "$STAGE" || die "could not export HEAD"

# **The proxy is not ours to deploy.**
#
# `deploy/own/docker-compose.yml` holds two services, `ludo` and `caddy`, so a
# `--force-recreate` recreates the proxy as well -- and that proxy also fronts
# Corporate Mapper, on `bidnwin.supernoobie.com` and `market.supernoobie.com`,
# from a different container and a different repository.
#
# The live Caddyfile is AHEAD of this repository in both directions: it has a
# `market.supernoobie.com` block that was never committed here, and it has had
# `basic_auth` taken off bidnwin. Shipping the committed copy would delete one
# subdomain and lock the other; shipping the working copy would still delete
# the subdomain. The maths page has no opinion about either.
#
# So the proxy's configuration is read FROM THE SERVER and put back unchanged.
# A deploy of the maths page can then never alter what the proxy serves, which
# is the only guarantee worth having when two products share one port 443.
say "preserving the live proxy configuration"
LIVEC="$STAGE/deploy/own/Caddyfile"
if ! ssh -i "${DEPLOY_KEY:-$HOME/.ssh/id_ed25519}" -o ConnectTimeout=20 "$DEPLOY_HOST" \
      "cat ~/${DEPLOY_DIR:-ludo}/deploy/own/Caddyfile" > "$LIVEC" 2>>"$LOG" || [ ! -s "$LIVEC" ]; then
  die "could not read the live Caddyfile -- refusing to ship one that might replace it"
fi
say "proxy config carried over unchanged ($(wc -l < "$LIVEC") lines)"

# **And it must still hold every front door.**
#
# Carrying the live configuration over unchanged protects the neighbours from
# anything this deploy does. It does not protect them from what has already
# happened to them: if a host has gone missing on the server, an unchanged copy
# faithfully preserves its absence, and the next restart makes that permanent.
#
# That is exactly how `market.supernoobie.com` was lost. Its block had been
# added to the RUNNING Caddy at runtime and never written to the file, so it
# served until the next restart and then vanished leaving nothing behind but a
# certificate. Every deploy after that dutifully carried over a file without
# it, and the only complaint was one WARNING line, after the fact, in a log
# nobody reads twice.
#
# So the carried file is checked for every name that is supposed to be on this
# machine, BEFORE anything ships. A missing block is a person's problem, not a
# thing to paper over: the maths page can wait, and a neighbour that is down
# with its certificate expiring is the more expensive failure.
for MUST in supernoobie.com bidnwin.supernoobie.com market.supernoobie.com; do
  if ! grep -qE "^${MUST} \{" "$LIVEC"; then
    die "the live Caddyfile has no '${MUST}' block -- refusing to ship.
       Something has already removed it on the server. Shipping this copy
       would make that permanent. Put the block back in
       ~/${DEPLOY_DIR:-ludo}/deploy/own/Caddyfile on $DEPLOY_HOST first --
       in the FILE, not with a runtime API call, which is how it was lost."
  fi
done
say "all three front doors present in the carried config"

say "shipping $HEAD_SHA to $DEPLOY_HOST"
if (cd "$STAGE" && DEPLOY_HOST="$DEPLOY_HOST" DEPLOY_KEY="${DEPLOY_KEY:-$HOME/.ssh/id_ed25519}" \
      LUDO_NET="${LUDO_NET:-proxy_net}" COMPOSE="${COMPOSE:-deploy/own/docker-compose.yml}" \
      bash deploy/ship.sh) >>"$LOG" 2>&1; then
  say "shipped"
else
  die "ship.sh failed -- the previous version is still serving"
fi

# ---------------------------------------------------------------------------
# 5. Confirm, by asking the actual internet.
# ---------------------------------------------------------------------------
# A deploy script's exit code says the commands ran. It does not say the page
# is there -- that has been believed twice in this repository and been wrong
# both times. So fetch the thing a reader would fetch.
SITE="${SITE:-https://supernoobie.com}"
CODE="$(curl -s -o /dev/null -w '%{http_code}' -m 20 "$SITE/learn" || echo 000)"
TODAY="$(curl -s -m 20 "$SITE/learn/day.json" | head -c 400)"
if [ "$CODE" = "200" ]; then
  say "live: $SITE/learn -> 200"
  say "today: $(printf '%s' "$TODAY" | grep -o '"title":"[^"]*"' | head -2 | tr '\n' ' ')"
else
  die "deployed, but $SITE/learn answers $CODE"
fi

# And the neighbours. Recreating the proxy touches every site behind it, so a
# deploy of the maths page is not finished until Corporate Mapper's two front
# doors answer too. 401 counts as a pass: it means the proxy is up and asking
# for a password, which is a working site and not a broken one.
for NEIGHBOUR in bidnwin market; do
  N="$(curl -s -o /dev/null -w '%{http_code}' -m 20 "https://$NEIGHBOUR.supernoobie.com/" || echo 000)"
  case "$N" in
    2*|3*|401) say "neighbour ok: $NEIGHBOUR.supernoobie.com -> $N" ;;
    *) say "WARNING: $NEIGHBOUR.supernoobie.com answers $N after this deploy" ;;
  esac
done
say "=== done ==="
