use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use hkdf::Hkdf;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::crypt::{self, Salt};

const FILE_NAME: &str = "bluetooth.bin";

/// Derive a deterministic locally-administered unicast Bluetooth MAC address
/// shared across all PCs that boot from the same Mio stick.
pub fn shared_mac(salt: &Salt) -> [u8; 6] {
    let mut hasher = Sha256::new();
    hasher.update(b"mio-bt-shared-mac-v1:");
    hasher.update(salt);
    let digest = hasher.finalize();
    let mut out = [
        digest[0], digest[1], digest[2], digest[3], digest[4], digest[5],
    ];
    // Locally administered (bit 1 = 1) and unicast (bit 0 = 0).
    // Also guarantees the result is neither 00:00:00:00:00:00 nor FF:FF:FF:FF:FF:FF.
    out[0] = (out[0] | 0x02) & !0x01;
    out
}

pub fn format_shared_mac(salt: &Salt) -> String {
    let m = shared_mac(salt);
    format!(
        "{:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
        m[0], m[1], m[2], m[3], m[4], m[5]
    )
}

fn derive_key(salt: &Salt) -> [u8; 32] {
    let mut key = [0u8; 32];
    Hkdf::<Sha256>::new(Some(salt), b"mio shared bluetooth")
        .expand(b"mio shared bluetooth key", &mut key)
        .expect("32 bytes fit");
    key
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SharedBluetoothData {
    pub enabled: bool,
    pub keys: BTreeMap<String, String>,
}

/// Encrypted stick-wide Bluetooth state (`<stick>/mio/bluetooth.bin`) readable
/// on every PC booted from the same stick.
#[derive(Clone)]
pub struct SharedBluetooth {
    path: PathBuf,
    key: [u8; 32],
    mac: String,
}

impl SharedBluetooth {
    pub fn new(mio_root: &Path, salt: &Salt) -> Self {
        Self {
            path: mio_root.join(FILE_NAME),
            key: derive_key(salt),
            mac: format_shared_mac(salt),
        }
    }

    pub fn mac(&self) -> &str {
        &self.mac
    }

    pub fn load(&self) -> Result<SharedBluetoothData> {
        let bytes = match fs::read(&self.path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Ok(SharedBluetoothData::default());
            }
            Err(e) => {
                return Err(e).with_context(|| format!("reading {}", self.path.display()));
            }
        };
        let plain = crypt::open(&self.key, &bytes)?;
        Ok(serde_json::from_slice(&plain)?)
    }

    pub fn save(&self, data: &SharedBluetoothData) -> Result<()> {
        let Some(parent) = self.path.parent() else {
            anyhow::bail!("missing parent directory for {}", self.path.display());
        };
        if !parent.is_dir() {
            anyhow::bail!("{} is not mounted", parent.display());
        }
        let plain = serde_json::to_vec(data)?;
        let sealed = crypt::seal(&self.key, &plain)?;
        crypt::write_atomic(&self.path, &sealed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_mac_is_deterministic_valid_laa_unicast_and_varies_by_salt() {
        let s1 = [1u8; 32];
        let s2 = [2u8; 32];
        let m1 = shared_mac(&s1);
        let m2 = shared_mac(&s2);
        assert_eq!(m1, shared_mac(&s1));
        assert_ne!(m1, m2);
        assert_eq!(m1[0] & 0x03, 0x02);
        assert_eq!(m2[0] & 0x03, 0x02);
        assert_eq!(format_shared_mac(&s1).len(), 17);
    }

    #[test]
    fn shared_bluetooth_defaults_off_and_round_trips_encrypted() {
        let dir = tempfile::tempdir().unwrap();
        let salt = [42u8; 32];
        let pc_a = SharedBluetooth::new(dir.path(), &salt);
        assert_eq!(pc_a.load().unwrap(), SharedBluetoothData::default());

        let mut data = SharedBluetoothData {
            enabled: true,
            keys: BTreeMap::new(),
        };
        data.keys.insert(
            format!("bt.{}/11:22:33:44:55:66", pc_a.mac()),
            "[LinkKey]\nKey=SECRETKEY123\n".into(),
        );
        pc_a.save(&data).unwrap();

        let raw = fs::read(dir.path().join(FILE_NAME)).unwrap();
        assert!(!String::from_utf8_lossy(&raw).contains("SECRETKEY123"));

        // Another PC with the same stick salt reads the exact same state & MAC.
        let pc_b = SharedBluetooth::new(dir.path(), &salt);
        assert_eq!(pc_b.mac(), pc_a.mac());
        assert_eq!(pc_b.load().unwrap(), data);

        // A different stick salt cannot decrypt it.
        let other_stick = SharedBluetooth::new(dir.path(), &[99u8; 32]);
        assert!(other_stick.load().is_err());
    }

    #[test]
    fn save_does_not_recreate_a_detached_stick_folder() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("detached").join("mio");
        let shared = SharedBluetooth::new(&missing, &[7u8; 32]);
        assert!(shared.save(&SharedBluetoothData::default()).is_err());
        assert!(!dir.path().join("detached").exists());
    }
}
