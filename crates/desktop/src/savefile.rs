//! Native portable island storage. One cooperating writer per exact file.
//! Refuse stale writes, preserve malformed snapshots, and never overwrite an unrelated temp file.
use driftwillow_world::World;
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};
const MAX_FILE: u64 = 8194;
static NEXT_DRAFT: AtomicU64 = AtomicU64::new(0);
fn suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut os = path.as_os_str().to_os_string();
    os.push(suffix);
    PathBuf::from(os)
}
fn read(path: &Path) -> io::Result<Option<String>> {
    let file = match File::open(path) {
        Ok(f) => f,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    let mut value = String::new();
    file.take(MAX_FILE + 1).read_to_string(&mut value)?;
    if value.len() as u64 > MAX_FILE {
        return Err(io::Error::other(
            "Island save exceeds its portable size limit",
        ));
    }
    Ok(Some(value))
}
fn write_new(path: &Path, value: &str) -> io::Result<()> {
    write_new_with(path, &mut |file| {
        file.write_all(value.as_bytes())
            .and_then(|_| file.sync_all())
    })
}
fn write_new_with(
    path: &Path,
    write: &mut dyn FnMut(&mut File) -> io::Result<()>,
) -> io::Result<()> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    let result = write(&mut file);
    drop(file);
    if result.is_err() {
        let _ = fs::remove_file(path);
    }
    result
}
fn atomic_write(path: &Path, temp: &Path, value: &str) -> io::Result<()> {
    write_new(temp, value)?;
    let result = fs::rename(temp, path);
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}
pub struct SaveSlot {
    path: PathBuf,
    baseline: Option<String>,
    _lock: File,
}
impl SaveSlot {
    pub fn open(path: PathBuf) -> io::Result<(Self, Option<World>)> {
        if path.file_name().is_none() {
            return Err(io::Error::other("Choose a save filename"));
        }
        fs::create_dir_all(path.parent().unwrap_or(Path::new(".")))?;
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(suffix(&path, ".lock"))?;
        lock.try_lock().map_err(io::Error::other)?;
        let baseline = read(&path)?;
        let world = baseline
            .as_ref()
            .map(|value| {
                World::load_hex(value.trim()).map_err(|e| {
                    io::Error::other(format!(
                        "Damaged island save ({e:?}); choose another file to preserve this one"
                    ))
                })
            })
            .transpose()?;
        Ok((
            Self {
                path,
                baseline,
                _lock: lock,
            },
            world,
        ))
    }
    pub fn save(&mut self, world: &World) -> io::Result<()> {
        if read(&self.path)? != self.baseline {
            return Err(io::Error::other(
                "Island changed on disk; export your draft instead",
            ));
        }
        let mut value = world.save_hex();
        value.push('\n');
        let temp = suffix(&self.path, &format!(".tmp.{}", std::process::id()));
        atomic_write(&self.path, &temp, &value)?;
        self.baseline = Some(value);
        Ok(())
    }
    pub fn export_draft(&self, world: &World) -> io::Result<PathBuf> {
        let path = suffix(
            &self.path,
            &format!(
                ".draft.{}.{}.driftwillow",
                std::process::id(),
                NEXT_DRAFT.fetch_add(1, Ordering::Relaxed)
            ),
        );
        let mut value = world.save_hex();
        value.push('\n');
        write_new(&path, &value)?;
        Ok(path)
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "driftwillow-test-{}-{}",
                std::process::id(),
                NEXT_DRAFT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }
    #[test]
    fn portable_interchange_canonical_developed_island() {
        let expected =
            include_str!("../../../web/tests/fixtures/dw59-developed-interchange.hex").trim();
        let developed = World::load_hex(expected).unwrap();
        let historical =
            include_str!("../../../web/tests/fixtures/dw54-developed-interchange.hex").trim();
        assert_eq!(World::load_hex(historical).unwrap(), developed);
        assert_eq!(developed.save_hex(), expected);
        assert_eq!(developed.daily_key(), 20270110);
        assert_eq!(developed.stored_material(1), 1);
        assert_eq!(developed.pockets.count(), 1);
        assert_eq!(developed.island_stamps(), 1);
        let dir = Temp::new();
        for (name, ending) in [("mobile", ""), ("desktop", "\n"), ("crlf", "\r\n")] {
            let path = dir.0.join(name);
            fs::write(&path, format!("{expected}{ending}")).unwrap();
            let (mut slot, world) = SaveSlot::open(path.clone()).unwrap();
            assert_eq!(world.unwrap(), developed);
            slot.save(&developed).unwrap();
            assert_eq!(fs::read_to_string(path).unwrap(), format!("{expected}\n"));
        }
        // Boundary envelope and payload validation are independent.
        let maximum = dir.0.join("maximum");
        fs::write(&maximum, format!("{}\r\n", "a".repeat(8192))).unwrap();
        let text = read(&maximum).unwrap().unwrap();
        assert_eq!(text.len(), 8194);
        assert!(World::load_hex(text.trim()).is_err());
        fs::write(&maximum, "a".repeat(8195)).unwrap();
        assert!(read(&maximum).is_err());
    }
    #[test]
    fn exact_portable_roundtrip_lock_conflict_and_separate_draft() {
        let dir = Temp::new();
        let path = dir.0.join("island.driftwillow");
        let (mut slot, initial) = SaveSlot::open(path.clone()).unwrap();
        assert!(initial.is_none());
        assert_eq!(slot.path(), path);
        let mut w = World::new(42);
        slot.save(&w).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap().trim(), w.save_hex());
        assert!(SaveSlot::open(path.clone()).is_err());
        w.step(100, 0, true);
        slot.save(&w).unwrap();
        drop(slot);
        let (mut slot, reopened) = SaveSlot::open(path.clone()).unwrap();
        assert_eq!(reopened.unwrap(), w);
        let other = World::new(99);
        fs::write(&path, other.save_hex()).unwrap();
        assert!(slot.save(&w).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), other.save_hex());
        let draft = slot.export_draft(&w).unwrap();
        assert_ne!(draft, path);
        assert_eq!(
            World::load_hex(fs::read_to_string(draft).unwrap().trim()).unwrap(),
            w
        );
    }
    #[test]
    fn invalid_files_and_io_failures_never_overwrite_existing_bytes() {
        let dir = Temp::new();
        let path = dir.0.join("damaged.driftwillow");
        assert!(SaveSlot::open(PathBuf::new()).is_err());
        for data in [b"damaged".to_vec(), vec![255], vec![b'a'; 8195]] {
            fs::write(&path, &data).unwrap();
            assert!(SaveSlot::open(path.clone()).is_err());
            assert_eq!(fs::read(&path).unwrap(), data);
        }
        assert!(read(&path.join("no-child")).is_err());
        let existing = dir.0.join("existing");
        fs::write(&existing, b"keep").unwrap();
        assert!(write_new(&existing, "no").is_err());
        assert_eq!(fs::read(&existing).unwrap(), b"keep");
        let failed = dir.0.join("failed");
        assert!(
            write_new_with(&failed, &mut |_| Err(io::Error::other("injected failure"))).is_err()
        );
        assert!(!failed.exists());
        let tmp = dir.0.join("tmp");
        assert!(atomic_write(&dir.0, &tmp, "invalid").is_err());
        assert!(!tmp.exists());
        let good = dir.0.join("good");
        let (mut slot, _) = SaveSlot::open(good.clone()).unwrap();
        let temp = suffix(&good, &format!(".tmp.{}", std::process::id()));
        fs::write(&temp, b"unrelated").unwrap();
        assert!(slot.save(&World::new(42)).is_err());
        assert!(!good.exists());
        assert_eq!(fs::read(temp).unwrap(), b"unrelated");
    }
}
