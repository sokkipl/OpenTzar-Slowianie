from pathlib import Path
import sys,os,subprocess
root=Path(sys.argv[1]).resolve()
for d in ('Maps','Campaign','IMAGES/TERRAIN','DATA/OBJECTS'):
 (root/d).mkdir(parents=True,exist_ok=True)
for f in ['IMAGES','ICONS','SOUNDS','TECHNOLOGIES','UPGRADES','MENU','BONUS','HEROES','TECHTREE EURO','TECHTREE ASIA','TECHTREE ARAB']:
 (root/'DATA'/(f+'.INI')).write_bytes(b'[test]\n')
for f,v in [('DATA/COMM UNITS.TXT','UNIT\tCLASS\tHEALTH\tSIGHT\nTest\tpeon\t100\t8\n'),('IMAGES/TERRAIN/GRASS.TERRAIN.INI','[terrain]\nclouds=0\n'),('DATA/OBJECTS/PEON.INI','[general]\nclass=peon\ntype=unit\nteren=1\n[comm]\nmenu=worker\nimage=test\n'),('DATA/MENU.INI','[worker]\nmove=M\n'),('DATA/ORDERS.INI','[move]\nACTION=move\n')]:
 (root/f).write_bytes(v.encode('ascii'))
exe=Path.cwd()/('duel.exe' if os.name=='nt' else 'duel')
subprocess.run([str(exe),'test13_native_wmp','--nocapture'],env=dict(os.environ,OT13_TEST_SOURCE=str(root)),check=True)
