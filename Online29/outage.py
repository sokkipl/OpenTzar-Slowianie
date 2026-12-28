"""Close one client's private test connection. Refuse retries during the outage."""
import socket,threading,time
from contextlib import suppress

class Link:
    def __init__(self,seat,seconds):
        self.seat,self.seconds=seat,seconds
        self.lock=threading.Lock()
        self.pair=()
        self.until=0
        self.retries=0
        self.recovered=0
        self.listener=socket.create_server(('127.0.0.1',0))
        self.address='127.0.0.1:'+str(self.listener.getsockname()[1])
        threading.Thread(target=self.accept,daemon=True).start()

    def cut(self):
        with self.lock:
            assert self.pair
            self.start=time.monotonic()
            self.until=self.start+self.seconds
            for s in self.pair:
                with suppress(OSError):s.shutdown(socket.SHUT_RDWR)

    def accept(self):
        while True:
            c,_=self.listener.accept()
            with self.lock:
                if time.monotonic()<self.until:
                    self.retries+=1
                    c.close()
                    continue
                r=socket.create_connection(('127.0.0.1',18762))
                self.pair=(c,r)
                if self.until:
                    self.recovered=round(time.monotonic()-self.start,3)
                    print('REOPEN29',self.seat,self.recovered,self.retries)
                for sock in (c,r):sock.setsockopt(socket.IPPROTO_TCP,socket.TCP_NODELAY,1)
                for a,b in [(c,r),(r,c)]:
                    threading.Thread(target=self.copy,args=(a,b),daemon=True).start()

    @staticmethod
    def copy(a,b):
        try:
            while data:=a.recv(65536):b.sendall(data)
        except OSError:pass
        finally:
            with suppress(OSError):b.shutdown(socket.SHUT_WR)
            a.close()
