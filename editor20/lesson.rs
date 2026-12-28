
#[test]
fn editor20_held_book_player_order() {
    let (c,lib,mut m,g,mut sim)=magic165_fixture(2,class::MAGE);
    for j in [1,2] {
        let o=&mut m.objects[j];
        o.class=class::ITEM_MAGIC;
        o.data.resize(110,0);
        o.data[96]=2;
        o.flags=FLAG_HELD;
        sim.objects[j].holder=Some(0);
        sim.objects[0].contents.push(j);
    }
    let learn=|j|Request::command("item_learn_book",vec![j]);
    // sync() restores an empty mage mana pool to 100. Use a mundane holder first.
    m.objects[0].class=class::PEON;
    sim.objects[0].max_mana=0;
    assert!(issue(&mut sim,&mut m,&g,&lib,&c,&learn(1)).is_err());
    assert_eq!(sim.objects[0].contents,vec![1,2]);
    m.objects[0].class=class::MAGE;
    sim.objects[0].max_mana=100;
    sim.objects[0].mana=0;
    issue(&mut sim,&mut m,&g,&lib,&c,&learn(1)).unwrap();
    assert_eq!(sim.gameplay.actors[0].spells,vec![2]);
    assert!(m.objects[1].flags&FLAG_INACTIVE!=0);
    assert_eq!(sim.objects[1].holder,None);
    assert!(issue(&mut sim,&mut m,&g,&lib,&c,&learn(2)).is_err());
    assert_eq!(sim.objects[0].contents,vec![2]);
    assert_eq!(sim.objects[2].holder,Some(0));
    assert_eq!(m.objects[2].flags,FLAG_HELD);
    assert_eq!(sim.gameplay.actors[0].spells,vec![2]);
}
