#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct Error(pub String);

pub fn validate_finite(value: f64) -> Result<(), Error> {
    if !value.is_finite() {
        return Err(Error("ICU4C formatting requires a finite number".into()));
    }
    Ok(())
}
