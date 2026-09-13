#[derive(Clone, Copy, Debug, thiserror::Error)]
pub enum Error {
    #[error("Value out of range: {value} (min: {min}, max: {max})")]
    OutOfRange { min: f64, max: f64, value: f64 },
}
