//! Reader of the garrison catalogues; `tools/garrison_rows.py` writes them.

use std::collections::BTreeMap;
use std::str::Split;

/// The columns of one row, read from left to right. The generator writes each column.
pub(crate) struct Columns<'a>(Split<'a, char>);

impl Columns<'_> {
    fn raw(&mut self) -> &str {
        self.0.next().expect("a garrison row has all its columns")
    }

    pub(crate) fn read<T: Column>(&mut self) -> T {
        T::parse(self.raw())
    }
}

/// A value of one column.
pub(crate) trait Column {
    fn parse(text: &str) -> Self;
}

macro_rules! number_columns {
    ($($number:ty),*) => {$(
        impl Column for $number {
            fn parse(text: &str) -> Self {
                text.parse()
                    .unwrap_or_else(|_| panic!("a garrison row has a number, not {text:?}"))
            }
        }
    )*};
}

number_columns!(u32, i32, usize, f64);

impl Column for String {
    fn parse(text: &str) -> Self {
        text.replace("\\n", "\n")
    }
}

/// A list of IDs with commas between them.
impl Column for Vec<u32> {
    fn parse(text: &str) -> Self {
        text.split(',')
            .filter(|id| !id.is_empty())
            .map(u32::parse)
            .collect()
    }
}

/// The columns of a row after its ID, or all columns of a row without one.
pub(crate) trait Row {
    fn read(row: Columns) -> Self;
}

impl Row for String {
    fn read(mut row: Columns) -> Self {
        row.read()
    }
}

/// Adds a row that begins with its ID.
pub(crate) fn insert_row<T: Row>(rows: &mut BTreeMap<u32, T>, mut row: Columns) {
    let id = row.read();
    rows.insert(id, T::read(row));
}

/// Calls `add` with the tag and the columns of each row.
pub(crate) fn read_rows(rows: &str, mut add: impl FnMut(&str, Columns)) {
    for row in rows.lines().filter(|row| !row.starts_with('#')) {
        let (tag, columns) = row.split_once('\t').expect("a garrison row has a tag");
        add(tag, Columns(columns.split('\t')));
    }
}

/// Row structs whose fields are the columns in their order. A keyed row has its ID before them.
macro_rules! garrison_rows {
    ($($(#[$meta:meta])* pub struct $name:ident {
        $($(#[$field_meta:meta])* pub $field:ident: $kind:ty,)*
    })*) => {$(
        $(#[$meta])*
        #[derive(Clone, Debug, PartialEq)]
        pub struct $name {
            $($(#[$field_meta])* pub $field: $kind,)*
        }

        impl $crate::garrison_rows::Row for $name {
            fn read(mut row: $crate::garrison_rows::Columns) -> Self {
                Self { $($field: row.read(),)* }
            }
        }
    )*};
}

pub(crate) use garrison_rows;
