
// Compiled into the CI test crate only. Use the engine's lake terrain and
// corner encoding. Reserve a land corridor through the opposing deployments.
#[cfg(test)]
pub(crate) fn field23(seed:u64,teams:usize)->MapGrid {
    let side=256;
    let mut v=vertices(side,seed,4,&[]);
    let mut safe=vec![false;side*side];
    for j in 0..teams {
        let cy=(2*j+1)*128/teams;
        for y in cy-14..=cy+14 {
            for x in 20..=236 {
                v[y*(side+1)+x]=1;
                safe[y*side+x]=true;
            }
        }
    }
    // A guaranteed pond away from all deployment lanes.
    for y in 4..15 { for x in 4..19 {v[y*(side+1)+x]=0;} }
    let mut g=grid_from_vertices(side,seed,&v);
    let forest=plasma(seed^0x23571,3,1);
    for y in 0..side {for x in 0..side {
        let i=y*side+x;
        if !safe[i] && g.cells[i]==encode([1;4]) && sample(&forest,side,x,y)>160 {
            g.cells[i]|=4<<11;
        }
    }}
    g
}
