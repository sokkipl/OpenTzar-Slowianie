#[test]
fn fog_equivalence25(){
    for side in [1usize,9,64,256] {
        let n=side+1;
        let mut f=Fog::new(side);
        let mut seen=vec![false;n*n];
        for r in 0i32..=31 {
            f.clear_visible();
            let mut view=vec![false;n*n];
            for (x,y) in [(0,0),(side as i32/2,side as i32/2),(side as i32,side as i32),(-3,6)] {
                f.reveal(x,y,r);
                for dy in 1-r..=r {for dx in 1-r..=r {
                    let d=((dx as f64-0.5).powi(2)+(dy as f64-0.5).powi(2)).sqrt();
                    let (a,b)=(x+dx,y+dy);
                    if (d+0.9999999).trunc() as i32<=r && (0..n as i32).contains(&a) && (0..n as i32).contains(&b) {
                        view[b as usize*n+a as usize]=true;
                    }
                }}
            }
            assert_eq!(f.visible_vertices,view);
            for (a,b) in seen.iter_mut().zip(&view){*a|=*b;}
            f.remember();
            for y in 0..side {for x in 0..side{
                let i=y*n+x;
                let any=|v:&[bool]|[i,i+1,i+n,i+n+1].iter().any(|&j|v[j]);
                assert_eq!(f.at(x,y),(any(&seen),any(&view)));
            }}
        }
    }
}
