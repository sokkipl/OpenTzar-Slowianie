"""Public Legacy DLL smoke test on a Windows runner, no retail game files."""
from pathlib import Path
import ctypes as c,hashlib,zipfile,os
root=Path("angle-probe").resolve()
root.mkdir()
assert hashlib.sha256(Path('angle.zip').read_bytes()).hexdigest()=='e57ac5ce6fb20f24dde931b96ade3ddfbbb7518a52cf17811d996a97de6b7ef9'
with zipfile.ZipFile('angle.zip') as archive:
    for dll,sha in [('libEGL.dll','c2c818f0af637798f40d87902884b7a28be1ddedcef7b34bd3d1550da858c24d'),
                    ('libGLESv2.dll','bbc6f86fb2793372bce0d898dae8a239a0a51b290bf7666657c0e278587b8fe6')]:
        data=archive.read('bin/'+dll)
        assert hashlib.sha256(data).hexdigest()==sha
        (root/dll).write_bytes(data)
path=os.add_dll_directory(str(root))
g=c.WinDLL(str(root/'libGLESv2.dll'))
e=c.WinDLL(str(root/'libEGL.dll'))
ptr,I,F=c.c_void_p,c.c_int,c.c_float
def attrs(*items):
    return (I*(len(items)+1))(*items,0x3038)
def fun(dll,name,ret,*args):
    f=getattr(dll,name)
    f.argtypes=args
    f.restype=ret
    return f
getDisplay=fun(e,'eglGetPlatformDisplayEXT',ptr,I,ptr,ptr)
init=fun(e,'eglInitialize',I,ptr,ptr,ptr)
for warp in (False,True):
    device=(0x3209,0x320B) if warp else ()
    display=getDisplay(0x3202,None,attrs(0x3203,0x3208,*device))
    if display and init(display,None,None):
        print('D3D11 explicit WARP request:',warp)
        break
else: raise RuntimeError('No D3D11 display on runner')
config=ptr()
count=I()
assert fun(e,'eglChooseConfig',I,ptr,ptr,ptr,I,ptr)(display,attrs(0x3033,1,0x3040,64,0x3024,8,0x3023,8,0x3022,8,0x3021,8),c.byref(config),1,c.byref(count))
assert count.value==1
surf=fun(e,'eglCreatePbufferSurface',ptr,ptr,ptr,ptr)(display,config,attrs(0x3057,32,0x3056,32))
ctx=fun(e,'eglCreateContext',ptr,ptr,ptr,ptr,ptr)(display,config,None,attrs(0x3098,3))
assert surf and ctx and fun(e,'eglMakeCurrent',I,ptr,ptr,ptr,ptr)(display,surf,surf,ctx)
print('Renderer',fun(g,'glGetString',c.c_char_p,I)(0x1F01))
print('Version',fun(g,'glGetString',c.c_char_p,I)(0x1F02))
pixel=(c.c_ubyte*4)()
for v in [(1,0,0,1),(0,1,0,1),(0,0,1,1)]:
    fun(g,'glClearColor',None,F,F,F,F)(*v)
    fun(g,'glClear',None,I)(0x4000)
    fun(g,'glReadPixels',None,I,I,I,I,I,I,ptr)(12,17,1,1,0x1908,0x1401,pixel)
    assert g.glGetError()==0 and list(pixel)==[x*255 for x in v]
    print('GPU readback',list(pixel))
assert fun(e,'eglMakeCurrent',I,ptr,ptr,ptr,ptr)(display,None,None,None)
assert fun(e,'eglDestroyContext',I,ptr,ptr)(display,ctx)
assert fun(e,'eglDestroySurface',I,ptr,ptr)(display,surf)
assert fun(e,'eglTerminate',I,ptr)(display)
