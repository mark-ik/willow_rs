#!/bin/sh
rm targets.txt
[ -e targets.txt ] || cargo fuzz list > targets.txt
i=1; N="$(cat targets.txt | wc -l)"

if [ -z "$@" ]
then
  while cargo fuzz run "$(head -n$i targets.txt | tail -n1)" -- -max_total_time=20; do
    i=$(( i % N + 1 ))
  done
else
  while cargo fuzz run "$(head -n$i targets.txt | tail -n1)" "$@"; do
    i=$(( i % N + 1 ))
  done
fi

