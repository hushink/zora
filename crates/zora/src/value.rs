use std::any::Any;
use std::ffi::OsStr;

pub(crate) type ParsedAny = Box<dyn Any + Send + Sync>;

/// Parses raw command-line values into typed values.
#[derive(Clone, Copy)]
pub struct ValueParser {
    pub(crate) parse: fn(&OsStr) -> Result<ParsedAny, String>,
    pub(crate) takes_value: bool,
}

impl std::fmt::Debug for ValueParser {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ValueParser").finish_non_exhaustive()
    }
}

macro_rules! numeric_parser {
    ($name:ident, $ty:ty) => {
        #[doc = concat!("Creates a parser for `", stringify!($ty), "` values.")]
        pub fn $name() -> Self {
            Self {
                parse: |value| {
                    let text = value
                        .to_str()
                        .ok_or_else(|| "value is not valid UTF-8".to_owned())?;
                    text.parse::<$ty>()
                        .map(|parsed| Box::new(parsed) as ParsedAny)
                        .map_err(|error| error.to_string())
                },
                takes_value: true,
            }
        }
    };
}

impl ValueParser {
    /// Creates a parser for boolean values (`true`/`false`/`1`/`0`).
    pub fn bool() -> Self {
        Self {
            parse: |value| {
                let text = value
                    .to_str()
                    .ok_or_else(|| "value is not valid UTF-8".to_owned())?;
                match text.to_ascii_lowercase().as_str() {
                    "true" | "1" => Ok(Box::new(true) as ParsedAny),
                    "false" | "0" => Ok(Box::new(false) as ParsedAny),
                    _ => Err("expected true or false".to_owned()),
                }
            },
            takes_value: false,
        }
    }

    /// Creates a parser for UTF-8 strings.
    pub fn string() -> Self {
        Self {
            parse: |value| {
                let text = value
                    .to_str()
                    .ok_or_else(|| "value is not valid UTF-8".to_owned())?;
                Ok(Box::new(text.to_owned()) as ParsedAny)
            },
            takes_value: true,
        }
    }

    /// Creates a parser for counted flag occurrences (`-vvv` counts three).
    pub fn count() -> Self {
        Self {
            parse: |value| {
                let text = value
                    .to_str()
                    .ok_or_else(|| "value is not valid UTF-8".to_owned())?;
                match text.to_ascii_lowercase().as_str() {
                    "true" | "1" => Ok(Box::new(1u8) as ParsedAny),
                    _ => Err("expected a count".to_owned()),
                }
            },
            takes_value: false,
        }
    }

    /// Creates a parser for single-character values.
    pub fn char() -> Self {
        Self {
            parse: |value| {
                let text = value
                    .to_str()
                    .ok_or_else(|| "value is not valid UTF-8".to_owned())?;
                let mut characters = text.chars();
                let Some(character) = characters.next() else {
                    return Err("expected a single character".to_owned());
                };
                if characters.next().is_some() {
                    return Err("expected a single character".to_owned());
                }
                Ok(Box::new(character) as ParsedAny)
            },
            takes_value: true,
        }
    }

    /// Creates a parser for filesystem paths.
    pub fn path() -> Self {
        Self {
            parse: |value| Ok(Box::new(std::path::PathBuf::from(value)) as ParsedAny),
            takes_value: true,
        }
    }

    /// Creates a parser for raw OS strings.
    pub fn os_string() -> Self {
        Self {
            parse: |value| Ok(Box::new(value.to_os_string()) as ParsedAny),
            takes_value: true,
        }
    }

    /// Creates a parser from any [`std::str::FromStr`] type.
    pub fn from_str<T>() -> Self
    where
        T: std::str::FromStr + Send + Sync + 'static,
        T::Err: std::fmt::Display,
    {
        Self {
            parse: |value| {
                let text = value
                    .to_str()
                    .ok_or_else(|| "value is not valid UTF-8".to_owned())?;
                text.parse::<T>()
                    .map(|parsed| Box::new(parsed) as ParsedAny)
                    .map_err(|error| error.to_string())
            },
            takes_value: true,
        }
    }

    numeric_parser!(u8, u8);
    numeric_parser!(u16, u16);
    numeric_parser!(u32, u32);
    numeric_parser!(u64, u64);
    numeric_parser!(u128, u128);
    numeric_parser!(usize, usize);
    numeric_parser!(i8, i8);
    numeric_parser!(i16, i16);
    numeric_parser!(i32, i32);
    numeric_parser!(i64, i64);
    numeric_parser!(i128, i128);
    numeric_parser!(isize, isize);
    numeric_parser!(f32, f32);
    numeric_parser!(f64, f64);
}
