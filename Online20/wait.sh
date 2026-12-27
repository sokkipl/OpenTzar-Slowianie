set -eu
if [ "$CASE" = login ]; then exit 0; fi
while ! test -f metrics/status; do
  if test -s "metrics/$CASE.csv"; then
    step=$(tail -1 "metrics/$CASE.csv" | cut -d, -f4)
    if [[ "$step" =~ ^[0-9]+$ ]] && [ "$step" -ge "$1" ]; then
      tail -1 "metrics/$CASE.csv"
      exit 0
    fi
  fi
  sleep 5
done
tail -45 trial.log
test "$(cat metrics/status)" = 0
