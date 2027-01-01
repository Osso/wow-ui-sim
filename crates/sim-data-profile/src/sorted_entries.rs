//! Search in the data files of the generators: entries of the same length that begin with an ID and are
//! sorted by it.

/// Entries of `stride` bytes from the byte `start`.
#[derive(Clone, Copy)]
pub(crate) struct Entries {
    pub bytes: &'static [u8],
    pub start: usize,
    pub stride: usize,
    pub count: usize,
}

impl Entries {
    /// The first entry with the ID.
    pub fn first(self, id: u32) -> Option<&'static [u8]> {
        self.with_id(id).next()
    }

    /// All entries with the ID.
    pub fn with_id(self, id: u32) -> impl Iterator<Item = &'static [u8]> {
        (self.first_place(id)..self.count)
            .map(move |place| self.entry(place))
            .take_while(move |entry| u32_at(entry, 0) == id)
    }

    /// The place of the first entry whose ID is not below `id`.
    fn first_place(self, id: u32) -> usize {
        let (mut low, mut high) = (0, self.count);
        while low < high {
            let middle = low + (high - low) / 2;
            if u32_at(self.entry(middle), 0) < id {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        low
    }

    pub fn entry(self, place: usize) -> &'static [u8] {
        let start = self.start + place * self.stride;
        &self.bytes[start..start + self.stride]
    }

    /// The byte behind the last entry.
    pub fn end(self) -> usize {
        self.start + self.count * self.stride
    }
}

pub(crate) fn u32_at(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(array_at(bytes, offset))
}

pub(crate) fn u16_at(bytes: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes(array_at(bytes, offset))
}

pub(crate) fn i16_at(bytes: &[u8], offset: usize) -> i16 {
    i16::from_le_bytes(array_at(bytes, offset))
}

pub(crate) fn i32_at(bytes: &[u8], offset: usize) -> i32 {
    i32::from_le_bytes(array_at(bytes, offset))
}

pub(crate) fn f32_at(bytes: &[u8], offset: usize) -> f32 {
    f32::from_le_bytes(array_at(bytes, offset))
}

fn array_at<const N: usize>(bytes: &[u8], offset: usize) -> [u8; N] {
    std::array::from_fn(|place| bytes[offset + place])
}
