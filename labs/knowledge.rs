fn knows(world: usize, cells: &[u8], live: u8, fact: u8) -> bool {
    assert!(live & (1 << world) != 0);
    cells.iter().enumerate().all(|(i, &cell)| {
        cell != cells[world] || live & (1 << i) == 0 || fact & (1 << i) != 0
    })
}
fn announce(live: u8, fact: u8) -> u8 { live & fact }
fn main() {
    let cells = [0, 0, 1];
    println!("gallery lamp known before: {}", u8::from(knows(0,&cells,7,5)));
    println!("gallery lamp known after: {}", u8::from(knows(0,&cells,announce(7,5),5)));
}
#[test]
fn all_three_world_masks() {
    for a in 0..8 {
        let cells = [a & 1, a >> 1 & 1, a >> 2 & 1];
        for b in 0..8 {
            for p in 0..8 {
                let live = announce(7,b);
                let survivors: Vec<_> = (0..3).filter(|&i| b & (1 << i) != 0).collect();
                for &w in &survivors {
                    let mut bad = 0;
                    for &i in &survivors {
                        if cells[i] == cells[w] && p & (1 << i) == 0 { bad += 1; }
                    }
                    assert_eq!(knows(w,&cells,live,p), bad == 0);
                }
            }
        }
    }
}
