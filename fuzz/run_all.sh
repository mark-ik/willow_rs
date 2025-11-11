#!/bin/sh
FUZZ_TIME=$1
TARGETS=$(cargo fuzz list)

if [ -z $FUZZ_TIME ] || ! [ $FUZZ_TIME -gt 0 ]; then
  echo "usage: $0 <time per fuzz tests in seconds> [infinite]"
  exit 1
fi

while true; do
  for target in $TARGETS; do
    cargo fuzz run "$target" -- -max_total_time="$FUZZ_TIME"
  done
  if ! [ "$2" = "infinite" ]; then
    echo "Finished, to run indefinitely, do: $0 $FUZZ_TIME infinite"
    break
  fi
done
