use driftwillow_world::{World,Feature,Pickup,calendar::CivilTime,economy::Sale};
fn main(){
 let output=std::env::args().nth(1).expect("output directory");
 for (fixture,day,kind,name) in [("dw46-stone",7,3,"stone"),("dw48-wood",14,4,"wood")] {
  let mut w=World::load_hex(std::fs::read_to_string(format!("web/tests/fixtures/{fixture}.hex")).unwrap().trim()).unwrap();
  for day in 2..=6 {
   w.refresh_day(CivilTime::new(2027,1,day,12,0).unwrap());
   for z in 0..32 {for x in 0..32 {
     if w.cell(x,z).feature!=Feature::Shell || w.balance()>=500 {continue}
     w.x=x*1000+500;w.z=z*1000+500;
     if w.pickup()!=Pickup::Collected{continue}
     w.x=13500;w.z=14250;w.facing=(0,-1);assert_eq!(w.sell_shell(),Sale::Sold);
   }}
   if w.balance()>=500 {break}
  }
  assert!(w.balance()>=500);
  w.x=13500;w.z=14250;w.facing=(0,-1);assert_eq!(w.buy_cottage_expansion(),1);assert_eq!(w.invite_mira(),1);
  let tile=i32::from(w.mira_site())-1;w.x=tile%32*1000+500;w.z=tile/32*1000+1250;w.facing=(0,-1);
  w.refresh_day(CivilTime::new(2027,1,day,12,0).unwrap());assert_eq!(w.greet_mira(),1);assert_eq!(w.mira_errand_kind(),kind);
  let save=w.save_hex();assert_eq!(World::load_hex(&save).unwrap(),w);
  std::fs::write(format!("{output}/mira-{name}-request.hex"),save).unwrap();
  println!("{name} coins={} held stone={} wood={} day={}",w.balance(),w.pockets.stones(),w.pockets.wood(),w.daily_key());
 }
}
