use std::sync::LazyLock;

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
const ROWS: &str =
    include_str!("../../../../data/blizzard/db2/retail-12.1.5.70688/CreatureFamily.tsv");
#[cfg(feature = "client-wowforever")]
const ROWS: &str =
    include_str!("../../../../data/blizzard/db2/wowforever-1.60.1.70707/CreatureFamily.tsv");
/// INFERRED: Wrath has the names of Mists; its own rows are not in the tables of this project.
#[cfg(any(feature = "client-mists", feature = "client-wrath"))]
const ROWS: &str =
    include_str!("../../../../data/blizzard/db2/mists-5.5.4.70268/CreatureFamily.tsv");
#[cfg(vanilla_client_api)]
const ROWS: &str =
    include_str!("../../../../data/blizzard/db2/era-1.15.9.70003/CreatureFamily.tsv");

pub struct CreatureFamily {
    pub id: u32,
    pub name: &'static str,
    pub icon: Option<u32>,
}

pub static FAMILIES: LazyLock<Vec<CreatureFamily>> = LazyLock::new(|| {
    ROWS.lines()
        .skip(1)
        .map(|row| parse(row).expect("CreatureFamily row"))
        .collect()
});

fn parse(row: &'static str) -> Option<CreatureFamily> {
    let mut fields = row.split('\t');
    Some(CreatureFamily {
        id: fields.next()?.parse().ok()?,
        name: fields.next()?,
        icon: fields.next()?.parse().ok().filter(|icon| *icon != 0),
    })
}

pub fn by_id(id: u32) -> Option<&'static CreatureFamily> {
    FAMILIES.iter().find(|family| family.id == id)
}
