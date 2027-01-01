/// The line of a passive spell in the place of the cast row. Only Retail, PTR and Forever.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PassiveLine {
    Passive,
    Upgrade,
    Curio,
}
