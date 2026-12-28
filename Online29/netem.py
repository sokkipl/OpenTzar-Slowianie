"""Read the impairment queue only. Its parent mirrors the drop counter."""
import re

def loss_stats(text):
    queue = re.search(r'qdisc netem 30: [^\n]*\n[^\n]*? (\d+) pkt \(dropped (\d+),', text)
    if not queue:
        raise ValueError('Missing netem 30: counters')
    return tuple(map(int, queue.groups()))
