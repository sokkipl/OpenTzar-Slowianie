#!/usr/bin/env python3
"""Original procedural 8-direction test sprites, RGB555 with separate player mask."""
import math
import struct
import sys
from pathlib import Path

OUT=Path(sys.argv[1])
OUT.mkdir(parents=True,exist_ok=True)
W=64
H=64
DIRS=8
POSES={"idle":4,"walk":8,"attack":6,"die":6,"fly":8,"hover":8,"flyattack":6}
COLORS={
 "outline":(48,35,25),"dark":(84,54,30),"mid":(138,89,44),
 "gold":(182,125,62),"light":(218,163,91),"wing0":(61,44,31),
 "wing1":(92,64,40),"wing2":(135,96,55),"wing3":(170,124,70),
 "white0":(110,109,98),"white1":(173,171,153),"white2":(224,220,194),
 "beak":(222,169,46),"beakdark":(144,91,29),"claw":(225,206,151),
 "eye":(23,19,17),"gray":(148,148,148),
}
def rgb555(rgb):
    r,g,b=rgb
    return ((r>>3)<<10)|((g>>3)<<5)|(b>>3)

def render(direction, pose, row, rows):
    ang=direction*math.pi/4
    fx,fy=math.sin(ang),math.cos(ang)
    lx,ly=math.cos(ang),-math.sin(ang)
    airborne=pose in ("fly","hover","flyattack")
    phase=2*math.pi*row/rows
    stride=3.0*math.sin(phase) if pose=="walk" else 0
    flap=math.sin(phase) if airborne else 0
    thrust=3.8*math.sin(math.pi*row/max(rows-1,1)) if pose in ("attack","flyattack") else 0
    collapse=row/(rows-1) if pose=="die" else 0
    lift=(10+1.5*math.cos(phase)) if airborne else 0
    bob=0.8*math.cos(phase*2) if pose=="walk" else (0.45*math.sin(phase) if pose=="idle" else 0)
    body=[None]*(W*H); mask=[None]*(W*H)
    def project(p):
        u,v,z=p
        if collapse:
            z*=1-0.8*collapse
            v+=collapse*2.0
        return (32+fx*u+lx*v,47+0.58*(fy*u+ly*v)-z-lift-bob)
    def paint(poly,color,shade=None):
        ps=[project(p) for p in poly]
        x0=max(0,math.floor(min(p[0] for p in ps)))
        x1=min(W-1,math.ceil(max(p[0] for p in ps)))
        y0=max(0,math.floor(min(p[1] for p in ps)))
        y1=min(H-1,math.ceil(max(p[1] for p in ps)))
        val=rgb555(COLORS.get(color,color))
        m=None if shade is None else rgb555((shade,shade,shade))
        for y in range(y0,y1+1):
            for x in range(x0,x1+1):
                inside=False
                px,py=x+0.5,y+0.5
                for i,(ax,ay) in enumerate(ps):
                    bx,by=ps[i-1]
                    if (ay>py)!=(by>py) and px<(bx-ax)*(py-ay)/(by-ay)+ax:
                        inside=not inside
                if inside:
                    k=y*W+x
                    body[k]=val
                    mask[k]=m
    def ell(u,v,z,ru,rv,rz,col,shade=None):
        # A silhouette in the vertical plane of the animal plus a broad top.
        points=[]
        for i in range(16):
            t=i*math.tau/16
            points.append((u+ru*math.cos(t),v,z+rz*math.sin(t)))
        # Vertical plane can be edge-on when viewed from front. Add lateral width
        # through two projected ellipses, then the highlighted upper surface.
        for off in (-rv,0,rv):
            paint([(a,b+off,c) for a,b,c in points],col,shade)
        paint([(u+ru*math.cos(i*math.tau/16),v+rv*math.sin(i*math.tau/16),z)
               for i in range(16)],col,shade)
    def limb(u,v,step,front):
        z=3 if airborne else 0
        endu=u+step
        if airborne:
            endu=u-3
            z=4
        paint([(u-2,v,11),(u+2,v,11),(endu+1,v,5+z),(endu+3,v,1+z),(endu-2,v,1+z),(endu-2,v,4+z)],"outline")
        paint([(u-1,v,10),(u+1,v,10),(endu+1,v,5+z),(endu+2,v,2+z),(endu-1,v,2+z)],"gold" if not front else "white1")
        paint([(endu-2,v-1,z+1),(endu+4,v-1,z+1),(endu+4,v+2,z+1),(endu-1,v+2,z+2)],"claw" if front else "dark")
    def wing(sign,far=False):
        if airborne:
            tipz=15+11*flap
            midz=15+5*flap
            # Leading edge, broad shoulder, long feathered trailing edge.
            paint([(6,sign*4,16),(5,sign*12,midz),(-2,sign*25,tipz),
                   (-8,sign*24,tipz-2),(-12,sign*18,midz-3),
                   (-13,sign*9,13),(-4,sign*4,14)],"wing0")
            paint([(5,sign*5,17),(4,sign*12,midz+1),(-2,sign*23,tipz+1),
                   (-6,sign*19,tipz),(-10,sign*12,midz),(-7,sign*5,15)],"wing2")
            for j in range(5):
                v=9+j*3
                z=midz+(tipz-midz)*j/4
                paint([(-1,sign*v,z+1),(-5,sign*(v+2),z),(-10-j*0.4,sign*(v+1),z-3),(-7,sign*(v-1),z-2)],"wing1")
                paint([(-1,sign*v,z+1),(-4,sign*(v+1),z+1),(-7,sign*v,z-1)],"wing3")
        else:
            paint([(6,sign*3,17),(2,sign*8,18),(-10,sign*8,14),(-15,sign*5,8),(-8,sign*4,11),(-3,sign*3,15)],"wing0")
            paint([(5,sign*4,18),(1,sign*7,18),(-10,sign*7,14),(-13,sign*5,10),(-5,sign*4,14)],"wing2")
            for j in range(4):
                u=2-j*3
                paint([(u,sign*5,17-j),(u-5,sign*7,15-j),(u-8,sign*6,11-j),(u-4,sign*4,14-j)],"wing1")
                paint([(u,sign*5,17-j),(u-4,sign*6,16-j),(u-6,sign*5,14-j)],"wing3")
    # Far side first; tail, legs, lion torso, nearer wing, eagle neck and head.
    near=1 if ly>=0 else -1
    far=-near
    paint([(-9,0,11),(-16,0,12),(-20,1,16),(-18,3,18),(-17,2,15),(-13,1,10),(-9,0,9)],"outline")
    paint([(-10,0,11),(-16,0,13),(-19,1,16),(-18,2,17),(-17,1,14),(-12,0,10)],"gold")
    paint([(-20,1,16),(-22,2,18),(-21,4,19),(-17,3,17)],"dark")
    limb(-7,far*3,-stride,False)
    limb(7,far*3,stride,True)
    wing(far,True)
    ell(-2,0,10,12,4,6,"outline")
    ell(-2,0,11,11,3.8,5,"dark")
    ell(-2,0,12,10,3.4,4.4,"gold")
    ell(-5,0,14,7,2.4,2.5,"light")
    limb(-7,near*3,stride,False)
    limb(7,near*3,-stride,True)
    wing(near)
    # White feathered breast and neck; head projects forward with attack.
    h=thrust
    paint([(4,0,9),(7+h,-3,15),(9+h,-3,23),(14+h,0,25),(15+h,3,20),(11+h,4,13),(7,3,8)],"outline")
    paint([(5,0,10),(8+h,-2,15),(10+h,-2,23),(13+h,0,24),(14+h,2,20),(11+h,3,14),(7,2,10)],"white1")
    paint([(8+h,-2,18),(11+h,-2,23),(14+h,0,24),(12+h,2,20),(10+h,2,17)],"white2")
    paint([(7,near*3,14),(10+h,near*3,15),(10+h,near*3,12),(7,near*3,11)],"gray",170)
    paint([(8,near*3,15),(10+h,near*3,16),(10+h,near*3,14),(8,near*3,13)],"gray",225)
    ell(13+h,0,23,5,2.3,4,"outline")
    ell(13+h,0,24,4,2,3,"white1")
    ell(12.5+h,0,25,3,1.6,2,"white2")
    # Eagle's pointed ear feather and hooked golden beak.
    paint([(10+h,near*1.5,26),(8+h,near*2,30),(13+h,near*1.5,27)],"white2")
    paint([(16+h,-1,25),(20+h,0,23),(19+h,0,20),(17+h,1,22),(16+h,1,24)],"beakdark")
    paint([(16+h,-1,25),(20+h,0,23),(18+h,1,23),(16+h,1,24)],"beak")
    paint([(14+h,near*2.2,25),(16+h,near*2.2,25),(16+h,near*2.2,24),(14+h,near*2.2,24)],"eye")
    return body,mask

def encode(frames,rows):
    scan=[]
    for frame in frames:
        assert len(frame)==W*H
        for y in range(H):
            line=frame[y*W:(y+1)*W]
            out=bytearray();x=0
            while x<W:
                skip=0
                while x<W and line[x] is None:
                    skip+=1;x+=1
                start=x
                while x<W and line[x] is not None:
                    x+=1
                count=x-start
                out.extend((skip,count))
                for v in line[start:x]:
                    out.extend(struct.pack("<H",v))
            scan.append(bytes(out))
    height=len(scan)
    hdr=bytearray(38)
    hdr[:4]=b" elr"
    struct.pack_into("<II",hdr,4,DIRS,rows)
    hdr[16:20]=b"RLE\0"
    struct.pack_into("<HHH",hdr,20,W,height,3)
    offset=4*height
    directory=bytearray()
    for line in scan:
        directory.extend(struct.pack("<I",offset));offset+=len(line)
    return bytes(hdr)+directory+b"".join(scan)

ini=[]
for pose,rows in POSES.items():
    frames=[]; masks=[]
    for direction in range(DIRS):
        for row in range(rows):
            frame,mask=render(direction,pose,row,rows)
            assert sum(p is not None for p in frame)>60,(pose,direction,row)
            frames.append(frame);masks.append(mask)
    (OUT/(pose+".rle")).write_bytes(encode(frames,rows))
    (OUT/(pose+"_mask.rle")).write_bytes(encode(masks,rows))
    speed=72 if pose in ("fly","hover","flyattack") else 40
    duration=720 if pose in ("fly","hover","flyattack","attack") else (900 if pose in ("walk","die") else 1600)
    ini.append(f"[hy_griffin_{pose}]\nimage=hybrid\\griffin_{pose}.bmp\ncols=8\nrows={rows}\nobject=16,32,32,32\nselection=4,3,56,52\nmove_len={speed}\nanim_time={duration}\nactionrow=3\n")
(OUT/"motion.ini").write_text("\n".join(ini),encoding="ascii")
print("Generated seven original RGB555 griffin sheets and player masks.")
