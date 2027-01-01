//! Explicit local-instance authorization. No token is stored alongside island data.
use crate::{Error, Revision, Store};
use subtle::ConstantTimeEq;

/// A 256-bit caller-supplied random secret, represented as 64 lowercase hex characters.
/// Intentionally not Debug/Display, and never persisted to the SQLite database.
pub struct LocalToken([u8; 32]);
fn nibble(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        _ => None,
    }
}
impl LocalToken {
    pub fn from_hex(value: &str) -> Option<Self> {
        if value.len() != 64 {
            return None;
        }
        let mut bytes = [0; 32];
        for (byte, [hi, lo]) in bytes.iter_mut().zip(value.as_bytes().as_chunks::<2>().0) {
            *byte = (nibble(*hi)? << 4) | nibble(*lo)?;
        }
        Some(Self(bytes))
    }
    fn allows(&self, header: Option<&str>) -> bool {
        let Some((scheme, value)) = header.and_then(|header| header.split_once(' ')) else {
            return false;
        };
        if !scheme.eq_ignore_ascii_case("Bearer") {
            return false;
        }
        let Some(candidate) = Self::from_hex(value) else {
            return false;
        };
        bool::from(self.0.as_slice().ct_eq(candidate.0.as_slice()))
    }
}
#[derive(Debug)]
pub enum ApiError {
    Unauthorized,
    Store(Error),
}
impl From<Error> for ApiError {
    fn from(error: Error) -> Self {
        Self::Store(error)
    }
}
/// A local token grants access only to this instance's configured SQLite file.
/// It is not a network account, household permission system, or cloud identity.
pub struct LocalApi {
    store: Store,
    token: LocalToken,
}
impl LocalApi {
    pub fn new(store: Store, token: LocalToken) -> Self {
        Self { store, token }
    }
    fn authorize(&self, header: Option<&str>) -> Result<(), ApiError> {
        if self.token.allows(header) {
            Ok(())
        } else {
            Err(ApiError::Unauthorized)
        }
    }
    pub fn get(&self, header: Option<&str>, slot: &str) -> Result<Option<Revision>, ApiError> {
        self.authorize(header)?;
        Ok(self.store.get(slot)?)
    }
    pub fn put(
        &self,
        header: Option<&str>,
        slot: &str,
        expected: i64,
        snapshot: &str,
    ) -> Result<Revision, ApiError> {
        self.authorize(header)?;
        Ok(self.store.put(slot, expected, snapshot)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use driftwillow_world::World;
    #[test]
    fn local_instance_rejects_unauthorized_reads_and_writes_before_slot_validation() {
        let token = "0123456789abcdef".repeat(4);
        let correct = format!("Bearer {token}");
        let lower = format!("bearer {token}");
        let wrong = format!("Bearer {}", "a".repeat(64));
        let wrong_scheme = format!("Basic {token}");
        let malformed = format!("Bearer {}", "x".repeat(64));
        let mixed = format!("Bearer {}", "aA".repeat(32));
        let missing_space = format!("Bearer{token}");
        let extra_space = format!("Bearer  {token}");
        let short = "Bearer a";
        let api = LocalApi::new(
            Store::memory().unwrap(),
            LocalToken::from_hex(&token).unwrap(),
        );
        let original = World::new(42).save_hex();
        let modified = World::new(43).save_hex();
        let version = api.put(Some(&correct), "island", 0, &original).unwrap();
        for header in [
            None,
            Some(wrong.as_str()),
            Some(wrong_scheme.as_str()),
            Some(malformed.as_str()),
            Some(mixed.as_str()),
            Some(missing_space.as_str()),
            Some(extra_space.as_str()),
            Some(short),
        ] {
            assert!(matches!(
                api.get(header, "island"),
                Err(ApiError::Unauthorized)
            ));
            assert!(matches!(
                api.get(header, "bad/slot"),
                Err(ApiError::Unauthorized)
            ));
            assert!(matches!(
                api.put(header, "island", 1, &modified),
                Err(ApiError::Unauthorized)
            ));
            assert!(matches!(
                api.put(header, "bad/slot", 1, "bad"),
                Err(ApiError::Unauthorized)
            ));
        }
        assert_eq!(api.get(Some(&lower), "island").unwrap(), Some(version));
        assert_eq!(api.get(Some(&correct), "other").unwrap(), None);
        assert!(matches!(
            api.get(Some(&correct), "bad/slot"),
            Err(ApiError::Store(Error::InvalidSlot))
        ));
        assert!(matches!(
            api.put(Some(&correct), "island", 0, &modified),
            Err(ApiError::Store(Error::Conflict))
        ));
        assert!(matches!(
            api.put(Some(&correct), "island", 1, "bad"),
            Err(ApiError::Store(Error::InvalidSave))
        ));
        assert_eq!(
            api.put(Some(&correct), "island", 1, &modified).unwrap(),
            Revision {
                number: 2,
                snapshot: modified
            }
        );
        assert!(LocalToken::from_hex(&"0g".repeat(32)).is_none());
    }
}
