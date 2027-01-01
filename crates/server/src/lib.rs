//! Optional local island revision store. No networking or account policy lives here.
pub mod auth;
#[cfg(feature = "rpc")]
pub mod proto {
    connectrpc::include_generated!();
}
#[cfg(feature = "rpc")]
pub mod rpc;
use driftwillow_world::World;
use rusqlite::{Connection, OptionalExtension, params};
use std::{path::Path, time::Duration};

#[derive(Debug)]
pub enum Error {
    InvalidSlot,
    InvalidSave,
    InvalidRevision,
    Conflict,
    Database(rusqlite::Error),
}
impl From<rusqlite::Error> for Error {
    fn from(error: rusqlite::Error) -> Self {
        Self::Database(error)
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Revision {
    pub number: i64,
    pub snapshot: String,
}
#[derive(Debug)]
pub struct Store {
    db: Connection,
}
fn validate_slot(name: &str) -> Result<(), Error> {
    if name.is_empty()
        || name.len() > 64
        || !name
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-' || c == b'_')
    {
        return Err(Error::InvalidSlot);
    }
    Ok(())
}
fn canonical(snapshot: &str) -> Result<String, Error> {
    World::load_hex(snapshot)
        .map(|world| world.save_hex())
        .map_err(|_| Error::InvalidSave)
}
impl Store {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, Error> {
        Self::initialize(Connection::open(path)?)
    }
    pub fn memory() -> Result<Self, Error> {
        Self::initialize(Connection::open_in_memory()?)
    }
    fn initialize(db: Connection) -> Result<Self, Error> {
        db.busy_timeout(Duration::from_secs(2))?;
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS islands(
            slot TEXT PRIMARY KEY NOT NULL,
            revision INTEGER NOT NULL CHECK(revision>0),
            snapshot TEXT NOT NULL CHECK(length(snapshot)<=8192)
        ) STRICT;",
        )?;
        Ok(Self { db })
    }
    pub fn get(&self, slot: &str) -> Result<Option<Revision>, Error> {
        validate_slot(slot)?;
        let row = self
            .db
            .query_row(
                "SELECT revision,snapshot FROM islands WHERE slot=?1",
                [slot],
                |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)),
            )
            .optional()?;
        row.map(|(number, snapshot)| {
            Ok(Revision {
                number,
                snapshot: canonical(&snapshot)?,
            })
        })
        .transpose()
    }
    /// Atomic compare-and-set. Expected zero creates an absent slot only. A stale
    /// writer cannot overwrite another process's committed island revision.
    pub fn put(&self, slot: &str, expected: i64, snapshot: &str) -> Result<Revision, Error> {
        validate_slot(slot)?;
        if expected < 0 {
            return Err(Error::InvalidRevision);
        }
        let number = expected.checked_add(1).ok_or(Error::InvalidRevision)?;
        let snapshot = canonical(snapshot)?;
        let changed = if expected == 0 {
            self.db.execute("INSERT INTO islands(slot,revision,snapshot) VALUES (?1,?2,?3) ON CONFLICT(slot) DO NOTHING",params![slot,number,snapshot])?
        } else {
            self.db.execute(
                "UPDATE islands SET revision=?2,snapshot=?3 WHERE slot=?1 AND revision=?4",
                params![slot, number, snapshot, expected],
            )?
        };
        if changed != 1 {
            return Err(Error::Conflict);
        }
        Ok(Revision { number, snapshot })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_slots_are_isolated_with_exact_conflict_and_legacy_migration() {
        let s = Store::memory().unwrap();
        let old = include_str!("../../../web/tests/fixtures/v0.10-save.hex").trim();
        let migrated = World::load_hex(old).unwrap().save_hex();
        assert_ne!(old, migrated);
        let v = s.put("island-1_a", 0, old).unwrap();
        assert_eq!(
            v,
            Revision {
                number: 1,
                snapshot: migrated
            }
        );
        assert_eq!(s.get("island-1_a").unwrap(), Some(v.clone()));
        assert_eq!(s.get("absent").unwrap(), None);
        let other = World::new(7).save_hex();
        assert!(matches!(
            s.put("island-1_a", 0, &other),
            Err(Error::Conflict)
        ));
        assert!(matches!(s.put("absent", 1, &other), Err(Error::Conflict)));
        let next = s.put("island-1_a", 1, &other).unwrap();
        assert_eq!(
            next,
            Revision {
                number: 2,
                snapshot: other.clone()
            }
        );
        assert!(matches!(
            s.put("island-1_a", 1, &v.snapshot),
            Err(Error::Conflict)
        ));
        assert_eq!(s.get("island-1_a").unwrap(), Some(next.clone()));
        s.put("separate", 0, &v.snapshot).unwrap();
        assert_eq!(s.get("island-1_a").unwrap(), Some(next));
        assert_eq!(s.get("separate").unwrap(), Some(v));
    }
    #[test]
    fn validation_and_database_failure_never_replace_a_valid_slot() {
        let s = Store::memory().unwrap();
        let snapshot = World::new(42).save_hex();
        let v = s.put("test", 0, &snapshot).unwrap();
        for name in ["", "UPPER", "a/b", "a b", "é", &"a".repeat(65)] {
            assert!(matches!(s.get(name), Err(Error::InvalidSlot)));
            assert!(matches!(s.put(name, 0, &snapshot), Err(Error::InvalidSlot)));
        }
        for invalid in ["", "xx", &"0".repeat(8194)] {
            assert!(matches!(s.put("test", 1, invalid), Err(Error::InvalidSave)));
        }
        assert!(matches!(
            s.put("test", -1, &snapshot),
            Err(Error::InvalidRevision)
        ));
        assert!(matches!(
            s.put("test", i64::MAX, &snapshot),
            Err(Error::InvalidRevision)
        ));
        assert_eq!(s.get("test").unwrap(), Some(v));
        // Corrupted database contents are never accepted as a validated island.
        s.db.execute("UPDATE islands SET snapshot='xx' WHERE slot='test'", [])
            .unwrap();
        assert!(matches!(s.get("test"), Err(Error::InvalidSave)));
        s.db.execute("DROP TABLE islands", []).unwrap();
        assert!(matches!(s.get("test"), Err(Error::Database(_))));
        assert!(matches!(
            s.put("test", 0, &snapshot),
            Err(Error::Database(_))
        ));
        assert!(matches!(
            s.put("test", 1, &snapshot),
            Err(Error::Database(_))
        ));
    }
    #[test]
    fn separate_connections_preserve_revisions_after_close_and_reopen() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("islands.sqlite3");
        let a = Store::open(&file).unwrap();
        let b = Store::open(&file).unwrap();
        let before = World::new(1).save_hex();
        let after = World::new(2).save_hex();
        a.put("home", 0, &before).unwrap();
        let read = b.get("home").unwrap().unwrap();
        a.put("home", read.number, &after).unwrap();
        assert!(matches!(
            b.put("home", read.number, &before),
            Err(Error::Conflict)
        ));
        drop(a);
        drop(b);
        assert_eq!(
            Store::open(&file).unwrap().get("home").unwrap(),
            Some(Revision {
                number: 2,
                snapshot: after
            })
        );
        assert!(matches!(Store::open(dir.path()), Err(Error::Database(_))));
        let bad = dir.path().join("bad.sqlite3");
        std::fs::write(&bad, b"not a SQLite database").unwrap();
        assert!(matches!(Store::open(&bad), Err(Error::Database(_))));
    }
}
