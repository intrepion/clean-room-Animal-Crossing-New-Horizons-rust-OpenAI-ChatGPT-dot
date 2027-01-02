//! Process-level conformance driven by test-portable-interchange.sh.
use driftwillow_desktop::savefile::SaveSlot;
use driftwillow_world::World;
use std::path::PathBuf;

#[test]
fn portable_interchange_canonical_developed_island() {
    let expected =
        include_str!("../../../web/tests/fixtures/dw58-developed-interchange.hex").trim();
    let developed = World::load_hex(expected).unwrap();
    if let Some(directory) = std::env::var_os("DRIFTWILLOW_INTERCHANGE") {
        let dir = PathBuf::from(directory);
        match std::env::var("DRIFTWILLOW_INTERCHANGE_PHASE")
            .unwrap()
            .as_str()
        {
            "desktop-export" => {
                let (_, web) = SaveSlot::open(dir.join("web.driftwillow")).unwrap();
                let web = web.unwrap();
                assert_eq!(web, developed);
                let (mut desktop, previous) =
                    SaveSlot::open(dir.join("desktop.driftwillow")).unwrap();
                assert!(previous.is_none());
                desktop.save(&web).unwrap();
            }
            "desktop-verify" => {
                for name in ["android.driftwillow", "ios.driftwillow"] {
                    let (_, world) = SaveSlot::open(dir.join(name)).unwrap();
                    assert_eq!(world.unwrap().save_hex(), expected);
                }
            }
            _ => panic!("Unknown interchange phase"),
        }
    }
}
