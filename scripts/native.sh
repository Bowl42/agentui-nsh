#!/bin/sh
# Runs a native-window command (`nsh test --target macos|ios`, a benchmark, a
# capture) while holding a machine-wide lock, so parallel sessions take turns
# instead of stealing each other's focus, clipboard and keyboard.
#
#   scripts/native.sh nsh test --target macos tests/foo.test.tsx
#
# The lock is a directory (mkdir is atomic). A lock left by a process that is
# gone is taken over. Waiting is reported every 30 seconds.
set -u
lock="${NSH_NATIVE_LOCK:-/tmp/nsh-native.lock}"
waited=0
while ! mkdir "$lock" 2>/dev/null; do
  owner=$(cat "$lock/pid" 2>/dev/null || echo "")
  if [ -n "$owner" ] && ! kill -0 "$owner" 2>/dev/null; then
    rm -rf "$lock"
    continue
  fi
  if [ $((waited % 30)) -eq 0 ]; then
    echo "native.sh: waiting for $(cat "$lock/what" 2>/dev/null || echo "another native run") (pid ${owner:-?})" >&2
  fi
  sleep 1
  waited=$((waited + 1))
done
echo $$ > "$lock/pid"
echo "$(pwd): $*" > "$lock/what"
trap 'rm -rf "$lock"' EXIT HUP INT TERM
if [ -f nsh.json ]; then
  mkdir -p out
fi
"$@"
