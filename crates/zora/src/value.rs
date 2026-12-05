use std::any::Any;
use std::ffi::OsStr;
use std::time::Duration;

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

macro_rules! nonzero_parser {
    ($name:ident, $ty:ty) => {
        #[doc = concat!("Creates a parser for `", stringify!($ty), "` values.")]
        pub fn $name() -> Self {
            Self::from_str::<$ty>()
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

    /// Creates a parser for durations such as `1h30m`, `500ms`, or `2d`.
    pub fn duration() -> Self {
        Self {
            parse: |value| {
                let text = value
                    .to_str()
                    .ok_or_else(|| "value is not valid UTF-8".to_owned())?;
                parse_duration(text).map(|duration| Box::new(duration) as ParsedAny)
            },
            takes_value: true,
        }
    }

    /// Creates a parser for IP addresses.
    pub fn ip_addr() -> Self {
        Self::from_str::<std::net::IpAddr>()
    }

    /// Creates a parser for IPv4 addresses.
    pub fn ipv4_addr() -> Self {
        Self::from_str::<std::net::Ipv4Addr>()
    }

    /// Creates a parser for IPv6 addresses.
    pub fn ipv6_addr() -> Self {
        Self::from_str::<std::net::Ipv6Addr>()
    }

    /// Creates a parser for socket addresses.
    pub fn socket_addr() -> Self {
        Self::from_str::<std::net::SocketAddr>()
    }

    nonzero_parser!(nonzero_u8, std::num::NonZeroU8);
    nonzero_parser!(nonzero_u16, std::num::NonZeroU16);
    nonzero_parser!(nonzero_u32, std::num::NonZeroU32);
    nonzero_parser!(nonzero_u64, std::num::NonZeroU64);
    nonzero_parser!(nonzero_u128, std::num::NonZeroU128);
    nonzero_parser!(nonzero_usize, std::num::NonZeroUsize);
    nonzero_parser!(nonzero_i8, std::num::NonZeroI8);
    nonzero_parser!(nonzero_i16, std::num::NonZeroI16);
    nonzero_parser!(nonzero_i32, std::num::NonZeroI32);
    nonzero_parser!(nonzero_i64, std::num::NonZeroI64);
    nonzero_parser!(nonzero_i128, std::num::NonZeroI128);
    nonzero_parser!(nonzero_isize, std::num::NonZeroIsize);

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

fn parse_duration(text: &str) -> Result<Duration, String> {
    let bytes = text.as_bytes();
    let mut index = 0;
    let mut total_nanos: u128 = 0;
    let mut components = 0;

    while index < bytes.len() {
        let number_start = index;
        while index < bytes.len() && bytes[index].is_ascii_digit() {
            index += 1;
        }
        if number_start == index {
            return Err("expected a duration such as 1h30m".to_owned());
        }
        let number: u64 = text[number_start..index]
            .parse()
            .map_err(|_| "duration is too large".to_owned())?;

        let unit_start = index;
        while index < bytes.len() && bytes[index].is_ascii_alphabetic() {
            index += 1;
        }
        let multiplier: u128 = match &text[unit_start..index] {
            "ns" => 1,
            "us" => 1_000,
            "ms" => 1_000_000,
            "s" => 1_000_000_000,
            "m" => 60 * 1_000_000_000,
            "h" => 3_600 * 1_000_000_000,
            "d" => 86_400 * 1_000_000_000,
            "" => return Err("expected a duration such as 1h30m".to_owned()),
            unit => return Err(format!("unknown duration unit '{unit}'")),
        };

        let component = (number as u128)
            .checked_mul(multiplier)
            .ok_or_else(|| "duration is too large".to_owned())?;
        total_nanos = total_nanos
            .checked_add(component)
            .ok_or_else(|| "duration is too large".to_owned())?;
        components += 1;
    }

    if components == 0 {
        return Err("expected a duration such as 1h30m".to_owned());
    }

    let seconds = total_nanos / 1_000_000_000;
    let nanos = (total_nanos % 1_000_000_000) as u32;
    if seconds > u64::MAX as u128 {
        return Err("duration is too large".to_owned());
    }
    Ok(Duration::new(seconds as u64, nanos))
}
