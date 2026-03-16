use serde::{Deserialize, Serialize};
use sha256::digest;

use crate::U256;

#[derive(Copy, Clone, Serialize, Deserialize, Debug, PartialEq, Eq, Hash)]
pub struct Hash(U256);
impl Hash {
    pub fn hash<T: serde::Serialize>(data: &T) -> Self {
        let mut serializer = vec![];
        if let Err(e) = ciborium::into_writer(data, &mut serializer) {
            panic!(
                "Failed to serialize data: {:?}. \
                This should not happen",
                e
            );
        }
        let hash = digest(&serializer);
        let hash_bytes = hex::decode(hash).expect("Failed to decode hash");
        let hash_array: [u8; 32] = hash_bytes
            .as_slice()
            .try_into()
            .expect("Hash length is not 32 bytes");
        Hash(U256::from_little_endian(&hash_array))
    }

    pub fn matches_target(&self, target: U256) -> bool {
        self.0 <= target
    }
    pub fn zero() -> Self {
        Hash(U256::zero())
    }
    pub fn as_bytes(&self) -> [u8; 32] {
        let bytes: [u8; 32] = self.0.to_little_endian();
        bytes
    }
}

use std::fmt;
impl fmt::Display for Hash {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:x}", self.0)
    }
}
