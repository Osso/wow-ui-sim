const PREFIX_BYTE_LIMIT: usize = 16;
const PREFIX_CAPACITY: usize = 512;
const SUCCESS: u32 = 0;
const DUPLICATE_PREFIX: u32 = 1;
const INVALID_PREFIX: u32 = 2;
const MAX_PREFIXES: u32 = 3;

#[derive(Debug, Default)]
pub struct AddonMessagePrefixes {
    pub prefixes: Vec<Vec<u8>>,
}

impl AddonMessagePrefixes {
    pub fn is_registered(&self, prefix: &[u8]) -> bool {
        self.prefixes.iter().any(|known| known == prefix)
    }

    pub fn register(&mut self, prefix: Vec<u8>) -> u32 {
        if prefix.is_empty() || prefix.len() > PREFIX_BYTE_LIMIT {
            return INVALID_PREFIX;
        }
        if self.prefixes.contains(&prefix) {
            return DUPLICATE_PREFIX;
        }
        if self.prefixes.len() == PREFIX_CAPACITY {
            return MAX_PREFIXES;
        }
        self.prefixes.push(prefix);
        SUCCESS
    }
}
