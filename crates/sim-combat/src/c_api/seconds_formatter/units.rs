use crate::c_api::native_icu::Error;
use crate::c_api::native_icu::validate_finite;
pub(super) use sim_base::c_api::seconds_formatter::units::DurationPart;

pub fn validate_parts(parts: &[DurationPart], width: i32, whitespace: i32) -> Result<(), Error> {
    if !(1..=4).contains(&parts.len())
        || !(0..=2).contains(&width)
        || !(0..=2).contains(&whitespace)
    {
        return Err(Error(
            "invalid duration unit list, width, or whitespace mode".into(),
        ));
    }
    for part in parts {
        validate_finite(part.value)?;
        let valid_unit = (0..=3).contains(&part.unit);
        let valid_precision = matches!(part.fraction_digits, 0 | 3);
        if part.value < 0.0 || !valid_unit || !valid_precision {
            return Err(Error(
                "invalid duration unit value, interval, or precision".into(),
            ));
        }
    }
    Ok(())
}
