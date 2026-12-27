#!/bin/bash
# Runs one heavy command. When the variable HEAVY names a gate (a program that waits until this computer has room), the command goes through it
# and is tried again while the gate answers 75 (no room). Without HEAVY it just runs.
[ -n "${HEAVY:-}" ] || exec "$@"
for i in 1 2 3 4 5 6 7 8; do "$HEAVY" "$@"; c=$?; [ $c -eq 75 ] || exit $c; done
exit 75
