"""Measure four disjoint entry points in the CI replay. Preserve parity checks."""
from pathlib import Path
src=Path('build-editor/src/src')
with (src/'lib.rs').open('a') as f:
 f.write('''
#[cfg(test)]
pub(crate) mod perf25 {
    use std::{time::Instant,sync::atomic::{AtomicU64,Ordering::Relaxed}};
    pub static NS:[AtomicU64;4]=[const{AtomicU64::new(0)};4];
    pub struct Span(pub usize,pub Instant);
    impl Drop for Span{
        fn drop(&mut self){NS[self.0].fetch_add(self.1.elapsed().as_nanos() as u64,Relaxed);}
    }
}
''')
for k,(file,fn) in enumerate([('simulation','refresh_view25'),('gameplay/movement','refresh'),('gameplay/movement','walk'),('gameplay/combat','search')]):
 p=src/(file+'.rs')
 s=p.read_text()
 i=s.index('{',s.index('fn '+fn+'('))+1
 p.write_text(s[:i]+f'\n    #[cfg(test)] let _profile25=crate::perf25::Span({k},std::time::Instant::now());\n'+s[i:])
p=Path('Online04/duel.rs')
s=p.read_text()
assert s.count('println!("END24')==1
p.write_text(s.replace('println!("END24','''println!("COST25 {} {:?}",n,crate::perf25::NS.each_ref().map(|x|x.load(std::sync::atomic::Ordering::Relaxed)/ticks));
        println!("END24'''))
with (src/'simulation.rs').open('a') as f:f.write('\n'+Path('Online25/fog_test.rs').read_text())
