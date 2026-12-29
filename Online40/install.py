from pathlib import Path
src=Path('build-editor/src')
p=src/'src/hud.rs'
s=p.read_text()
a=s.index('pub mod tv36 {')
b=s.index('pub struct Resign37',a)
v=s[a:b]
def swap(old,new):
 global v
 assert v.count(old)==1,old
 v=v.replace(old,new)
swap('[247,202,117]','[216,190,143]')
swap('[241,227,196]','[220,213,196]')
swap('[255,209,111,255]','[235,204,141,255]')
swap('[192,168,123,255]','[155,150,134,255]')
swap('fill(b,area,[25,21,16,255]);frame(b,area,[183,141,72,255]);', '''fill(b,area,[22,23,22,255]);
   frame(b,area,[54,51,43,255]);
   frame(b,r(area.x+1,1,area.w-2,area.h-2),[123,111,87,255]);
   if self.open {
     for j in 0..24 {
       let c=47-j as u8/2;
       fill(b,r(area.x+5,4+j,area.w-10,1),[c,c-2,c-6,255]);
     }
     if self.read.live && !self.read.edge {
       fill(b,r(w-22,12,5,7),[166,69,55,255]);
       fill(b,r(w-23,13,7,5),[166,69,55,255]);
     }
   }''')
swap('[86,63,38,255]','[65,61,51,255]')
swap('''fill(b,q,if hover{[105,72,34,255]}else if active{[76,58,27,255]}else{[47,38,27,255]});
     frame(b,q,if hover||active{[225,175,87,255]}else{[118,91,53,255]});''','''let seat=matches!(a,A::Player(_));
     let base=if hover{[68,62,49,255]}else if active{[53,49,39,255]}else if seat{[29,30,29,255]}else{[38,38,35,255]};
     fill(b,q,base);
     if !seat {
       fill(b,r(q.x,q.y,q.w,1),if hover{[153,132,91,255]}else{[76,72,60,255]});
       fill(b,r(q.x,q.y+q.h-1,q.w,1),[12,13,12,255]);
     }
     if active {fill(b,r(q.x,q.y,2,q.h),[190,155,94,255]);}''')
swap('area.w-18,22),GOLD,true','area.w-18,22),[170,162,143],true')
p.write_text(s[:a]+v+s[b:])
with (src/'Cargo.toml').open('a') as f:
 f.write('\n[profile.dev.package.retzar]\nopt-level = 2\n[profile.test.package.retzar]\nopt-level = 2\n')
