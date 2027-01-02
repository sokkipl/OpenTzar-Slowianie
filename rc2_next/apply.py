from pathlib import Path
import hashlib
root=Path(__file__).resolve().parent.parent
here=Path(__file__).resolve().parent
sha=lambda x:hashlib.sha256(x).hexdigest()
def overlay(dest,src,before,after):
 p=root/dest; data=(here/src).read_bytes().replace(b'\r\n',b'\n')
 actual=p.read_bytes().replace(b'\r\n',b'\n')
 assert sha(actual)==before,(dest,sha(actual))
 assert sha(data)==after,(src,sha(data))
 p.write_bytes(data)

def patch_hud():
    p=root/'build-editor/src/src/hud.rs'
    raw=p.read_bytes().replace(b'\r\n',b'\n')
    assert sha(raw)=='cad4cc37ba610f5b0c231457da4d70adb1611c986326b000eaea2dd98b56b1a9'
    lines=raw.decode('utf-8').splitlines(keepends=True)
    diff=(here/'worker-icons.patch').read_text(encoding='utf-8').splitlines(keepends=True)
    out=[];pos=0;i=2
    import re
    while i<len(diff):
        h=re.fullmatch(r'@@ -(\d+),(\d+) \+(\d+),(\d+) @@.*\n',diff[i])
        assert h,diff[i];start=int(h[1])-1
        assert pos<=start
        out+=lines[pos:start];pos=start;i+=1
        consumed=produced=0
        while i<len(diff) and not diff[i].startswith('@@ '):
            q=diff[i];assert q[0] in ' +-'
            if q[0] in ' -':
                assert lines[pos]==q[1:],(pos,q,lines[pos])
                pos+=1;consumed+=1
            if q[0] in ' +':
                out.append(q[1:]);produced+=1
            i+=1
        assert consumed==int(h[2]) and produced==int(h[4])
    out+=lines[pos:];data=''.join(out).encode('utf-8')
    assert sha(data)=='839881773291f456e7ac7a7b63f5dabb29ef7110184228c77dff45e38a4411d1'
    p.write_bytes(data)
patch_hud()
print('RC2.1: HUD enlarged 12 to 16 pixels; exact source verified')
overlay('package/src/Portal.cs','avatar/Portal.cs','13fe8ec8d32f2543ae67f1f6d31f6fd4c271639f43da01e79f9eb44f76ac3817','75048a647111f936304847410c46ad434a140cef02de71d50672d45c7ec3758d')
overlay('package/ui/portal.js','avatar/portal.js','1cc7b0315392dafcbf282f9a37448913bf8a428633f4680567cac3602eff2d72','85f3384c0b5cd08de898d4e63d9a406c2eed1bc69c5302539f42e07475a3703e')
overlay('package/ui/style.css','avatar/style.css','7a519ca14ef1e7adff640f730b22eb8e92705450e274227af659d5835181c8fc','3b92c90b9a65a4708db758d0fc955a686d65754007aeb059ed6ff7c1b1ea8f03')
overlay('package/ui/index.html','avatar/index.html','1d070885482a1002bb0d62cf378c8308dd1ffc0cdc8e78c863b2151d5da598d5','97504e0465847384d5e42956d580dcf58bba21a48a72f6c087085fbae673888b')
print('RC2.1: avatar source overlay verified')
