"""Drop traffic silently on a single existing TCP connection, leaving new sockets unaffected."""
from pathlib import Path
def patch(path, pairs):
    p=Path(path)
    s=p.read_text()
    for a,b in pairs:
        assert s.count(a)==1,a
        s=s.replace(a,b)
    p.write_text(s)
patch('Online29/outage.py',[
 ('self.pair=()', 'self.pair=()\n        self.blackhole=()'),
 ('for s in self.pair:', """if self.seat==10:
                self.blackhole=self.pair
                self.until=self.start
                return
            for s in self.pair:"""),
 ('    @staticmethod\n    def copy(a,b):','    def copy(self,a,b):'),
 ('while data:=a.recv(65536):b.sendall(data)','while data:=a.recv(65536):\n                if a not in self.blackhole:b.sendall(data)')])
patch('Online29/worker.py',[('interruptions={0:2,','interruptions={10:0,0:2,')])
patch('Online29/host.py',[
 ('assert {i for i in range(80) if results[i][\'offline\']}==set(affected)',"""assert {i for i in range(80) if i!=10 and results[i]['offline']}==set(affected)
r=results[10]
print('BLACKHOLE34',r['reopened'],r['max_pause_ms'],r['max_gap'],r['own_ack'])
assert 2.5<=r['reopened']<6 and r['max_gap'][2]<20"""),
 ("for line in log28)==4","for line in log28)==5"),
 ("print('PASS29',", """ranking=ask(dict(Action='board',Nick='Test80',Session=tokens[80]))
assert len(ranking)==60
assert {r['Nick'].lower() for r in ranking}=={f'test{i}' for i,(_,ranked,_) in enumerate(flat) if ranked}
assert [r['Elo'] for r in ranking]==[1016]*30+[984]*30
assert all(r['W']+r['L']==1 for r in ranking)
print('RANK34 simultaneous finish: 12 ranked, 60 players, 30 wins, 30 losses, 20 casual excluded')
print('PASS29',""")])
