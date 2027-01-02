use driftwillow_world::{World,improvements};
use std::{hint::black_box,time::Instant};
fn digest(bytes:&[u8])->u64{bytes.iter().fold(14695981039346656037u64,|h,&b|(h^u64::from(b)).wrapping_mul(1099511628211))}
fn main(){
    for (name,path) in [
        ("cottage_counter","web/tests/fixtures/side-table-counter.hex"),
        ("mail_counter","web/tests/fixtures/dw67-mail-counter.hex"),
        ("outdoor","web/tests/fixtures/copperwake-shore.hex"),
    ] {
        let document=std::fs::read_to_string(path).unwrap();
        let world=World::load_hex(document.trim()).unwrap();
        let before=world.save_hex();
        let mut samples=[0u64;1024];let mut checksum=0u64;
        for i in 0..1056{
            let start=Instant::now();let mut result=0u64;
            for _ in 0..128{
                for id in 0..improvements::COUNT as u32{
                    result+=u64::from(black_box(improvements::preview(black_box(&world),black_box(id))));
                }
            }
            let elapsed=start.elapsed().as_nanos() as u64/128;
            if i>=32{samples[i-32]=elapsed;checksum+=result;}
        }
        samples.sort_unstable();
        println!("{name} p50_ns={} p99_ns={} checksum={checksum}",samples[512],samples[1013]);
        assert_eq!(world.save_hex(),before);
        for id in 0..improvements::COUNT as u32{
            let mut w=world.clone();let result=improvements::purchase(&mut w,id);
            assert_eq!(result,improvements::preview(&world,id));
            println!("commit {name} {id} {result} {}",digest(w.save_hex().as_bytes()));
        }
    }
}
