/// One boss of the instance lock: name, texture, killed, ineligible.
#[derive(Clone, Debug, PartialEq)]
pub struct LockEncounter {
    pub name: String,
    pub texture: String,
    pub killed: bool,
    pub ineligible: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct InstanceLock {
    pub expires_at: f64,
    pub extending: bool,
    pub encounters: Vec<LockEncounter>,
}

#[derive(Clone, Debug, Default)]
pub struct SessionTimers {
    pub instance_boot_at: Option<f64>,
    pub instance_lock: Option<InstanceLock>,
    /// INFERRED local response; server settlement remains separate.
    pub instance_lock_response: Option<bool>,
}
