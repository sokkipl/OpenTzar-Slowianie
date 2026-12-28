# Called only on disposable client runners. Shape loopback transport for
# port 18762 exclusively, leaving the CI and measurement traffic intact.
set -euo pipefail
case "$1" in
  3|7)
    tc qdisc add dev lo root handle 1: prio bands 3 priomap 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0
    tc qdisc add dev lo parent 1:3 handle 30: netem delay 12ms 4ms loss random "$1%"
    tc filter add dev lo protocol ip parent 1: prio 1 u32 match ip dport 18762 0xffff flowid 1:3
    tc filter add dev lo protocol ip parent 1: prio 2 u32 match ip sport 18762 0xffff flowid 1:3
    ;;
  stop)
    tc -s qdisc show dev lo
    tc qdisc del dev lo root
    ;;
  *) exit 2;;
esac
