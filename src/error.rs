#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Error {
    OutOfRange,
    ParseInt,
    InvalidString,
}

impl std::error::Error for Error {}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::OutOfRange => "out of range",
            Self::ParseInt => "parse int",
            Self::InvalidString => "invalid string",
        };

        f.write_str(s)
    }
}
