/// Owned input observations, not the native reader's output or wire fields.
/// Opaque values retain no VM references and expose no Lua object to the host.
#[derive(Clone, Debug, PartialEq)]
pub enum ObservedArgument {
    String(Vec<u8>),
    Number(f64),
    Boolean(bool),
    Opaque,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CreateCharacterCall {
    pub name: ObservedArgument,
    pub surname: ObservedArgument,
    pub use_npe: ObservedArgument,
    pub race_faction: Option<ObservedArgument>,
}

#[derive(Debug, Default)]
pub struct PtrCharacterCreationState {
    pub last_call: Option<CreateCharacterCall>,
    /// R78c #282 VERIFIED byte write; no Lua reader or inferred gameplay effect.
    pub interaction_state: u8,
}
