fn holds(state:u8,pos:u8,neg:u8)->bool { state & pos == pos && state & neg == 0 }
fn regress(pre:u8,add:u8,delete:u8,pos:u8,neg:u8)->Option<(u8,u8)> {
    assert!(add & delete == 0 && pos & neg == 0);
    if delete & pos != 0 || add & neg != 0 { return None; }
    let required = pre | (pos & !add);
    let forbidden = neg & !delete;
    (required & forbidden == 0).then_some((required,forbidden))
}
fn main() {
    let (pos,neg)=regress(1,2,4,2,4).unwrap();
    assert!(holds(1,pos,neg));
    println!("book cart predecessor: positive={pos}, negative={neg}");
}
#[test]
fn all_three_fluent_transitions() {
    for pre in 0..8 {
        for add in 0..8 {
            for delete in 0..8 {
                if add & delete != 0 { continue; }
                for pos in 0..8 {
                    for neg in 0..8 {
                        if pos & neg != 0 { continue; }
                        let guess = regress(pre,add,delete,pos,neg);
                        for state in 0..8 {
                            let before = guess.is_some_and(|(p,n)| holds(state,p,n));
                            let mut after = 0;
                            for i in 0..3 {
                                let b = 1 << i;
                                if add & b != 0 || (state & b != 0 && delete & b == 0) {
                                    after += b;
                                }
                            }
                            assert_eq!(before,holds(state,pre,0) && holds(after,pos,neg));
                        }
                    }
                }
            }
        }
    }
}
