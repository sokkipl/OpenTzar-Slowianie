"""Inject delay only into the uplink of Test72, with TLS left end-to-end."""
import queue
import socket
import threading
import time

slow = threading.Event()
delayed = 0


def spawn(fn, *args):
    threading.Thread(target=fn, args=args, daemon=True).start()


def endpoint():
    listen = socket.create_server(('127.0.0.1', 0))
    spawn(accept, listen)
    return '127.0.0.1:' + str(listen.getsockname()[1])


def accept(listen):
    with listen:
        local, _ = listen.accept()
    uplink = socket.create_connection(('127.0.0.1', 18762))
    for stream in (local, uplink):
        stream.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
    fifo = queue.Queue(maxsize=256)
    spawn(transmit, uplink, fifo)
    spawn(receive, local, fifo)
    try:
        while data := uplink.recv(65536):
            local.sendall(data)
    finally:
        local.close()
        uplink.close()


def receive(local, fifo):
    global delayed
    try:
        while data := local.recv(65536):
            lag = slow.is_set()
            delayed += int(lag)
            fifo.put((time.monotonic() + (1.35 if lag else 0), data))
    finally:
        fifo.put(None)


def transmit(uplink, fifo):
    while item := fifo.get():
        due, data = item
        time.sleep(max(0, due-time.monotonic()))
        uplink.sendall(data)
    uplink.shutdown(socket.SHUT_WR)

