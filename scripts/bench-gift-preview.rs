use driftwillow_world::World;
use std::{hint::black_box,time::Instant};
#[cfg(not(optimized))]
fn review(w:&World,resident:u32,kind:u32)->u32{
    let mut copy=w.clone();
    match (resident,kind){
        (1,1)=>copy.gift_alder_shell(),
        (1,6)=>copy.gift_alder_flower(),
        (1,8)=>copy.gift_alder_fruit(),
        (2,_)=>copy.gift_mira(kind),
        _=>0,
    }
}
#[cfg(optimized)]
fn review(w:&World,resident:u32,kind:u32)->u32{w.gift_preview(resident,kind)}
fn main(){
    for(name,path,resident)in[
        ("mira_errand","web/tests/fixtures/dw44-accepted-shell.hex",2),
        ("mira_completed","web/tests/fixtures/dw45-completed-twig.hex",2),
        ("not_near_resident","web/tests/fixtures/copperwake-shore.hex",1),
    ]{
        let document=std::fs::read_to_string(path).unwrap();
        let world=World::load_hex(document.trim()).unwrap();
        let baseline=world.save_hex();let mut samples=[0u64;1024];let mut checksum=0u64;
        for i in 0..1056{
            let start=Instant::now();let mut result=0u64;
            for _ in 0..128{for kind in [1,6,8]{result+=u64::from(black_box(review(black_box(&world),black_box(resident),black_box(kind))));}}
            let elapsed=start.elapsed().as_nanos() as u64/128;
            if i>=32{samples[i-32]=elapsed;checksum+=result;}
        }
        samples.sort_unstable();println!("{name} p50_ns={} p99_ns={} checksum={checksum}",samples[512],samples[1013]);
        assert_eq!(world.save_hex(),baseline);
    }
}
