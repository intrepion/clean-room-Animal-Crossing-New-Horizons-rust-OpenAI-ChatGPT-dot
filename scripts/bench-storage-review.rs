use driftwillow_world::World;
use std::{hint::black_box,time::Instant};
fn digest(bytes:&[u8])->u64{bytes.iter().fold(14695981039346656037u64,|h,&b|(h^u64::from(b)).wrapping_mul(1099511628211))}
#[cfg(before)] fn preview(w:&World,kind:u32,count:u32,deposit:bool)->u32{w.clone().storage_transfer(kind,count,deposit)}
#[cfg(not(before))] fn preview(w:&World,kind:u32,count:u32,deposit:bool)->u32{w.storage_preview(kind,count,deposit)}
fn main(){
 let kinds=[1,2,6,8,4,5,10,12,13,16,18,20,99];let amounts=[0,1,2,100,101];
 for (name,path) in [("shell_chest","web/tests/fixtures/dw38-stored-shell.hex"),("fish_chest","web/tests/fixtures/copperwake-chest.hex"),("outdoor","web/tests/fixtures/copperwake-shore.hex")]{
  let document=std::fs::read_to_string(path).unwrap();let w=World::load_hex(document.trim()).unwrap();let saved=w.save();
  let mut samples=[0u64;1024];let mut checksum=0u64;
  for i in 0..1056{
   let start=Instant::now();let mut result=0u64;
   for _ in 0..32{for kind in kinds{for count in amounts{for deposit in [true,false]{result+=u64::from(black_box(preview(black_box(&w),black_box(kind),black_box(count),black_box(deposit))));}}}}
   let ns=start.elapsed().as_nanos() as u64/32;
   if i>=32{samples[i-32]=ns;checksum+=result;}
  }
  samples.sort_unstable();
  println!("{name} p50_ns={} p99_ns={} checksum={checksum}",samples[512],samples[1013]);
  assert_eq!(w.save(),saved);
  for kind in kinds{for count in amounts{for deposit in [true,false]{
   let mut changed=w.clone();let result=changed.storage_transfer(kind,count,deposit);assert_eq!(result,preview(&w,kind,count,deposit));
   println!("commit {name} {kind} {count} {deposit} {result} {}",digest(&changed.save()));
  }}}
 }
}
