use driftwillow_world::World;
use std::{hint::black_box,time::Instant};
fn main(){
 let fixture=std::fs::read_to_string("web/tests/fixtures/side-table-counter.hex").unwrap();
 let mut w=World::load_hex(fixture.trim()).unwrap();
 assert_eq!(w.buy_window_seat(),1);
 assert_eq!(w.buy_side_table(),1);
 assert!(w.enter_cottage());
 assert_eq!(w.change_side_table(1,22),1);
 let work=|w:&World|{
  let mut mask=0u32;for code in 2..=129{mask=mask.wrapping_add(black_box(w.window_seat_preview(1,code)));}
  black_box(mask)
 };
 let expected=work(&w);for _ in 0..64{assert_eq!(work(&w),expected);}
 let mut nanos=Vec::with_capacity(2000);
 for _ in 0..2000{let t=Instant::now();assert_eq!(work(black_box(&w)),expected);nanos.push(t.elapsed().as_nanos());}
 nanos.sort_unstable();println!("mask checksum {} p50 {} ns p99 {} ns",expected,nanos[999],nanos[1979]);
}
