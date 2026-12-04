//! Validators for positional arguments.

use std::ffi::OsString;

/// Accepts exactly `count` arguments.
pub fn exact(count: usize) -> impl Fn(&[OsString]) -> Result<(), String> + 'static {
    move |args| {
        if args.len() == count {
            Ok(())
        } else {
            Err(format!(
                "expected exactly {count} arguments, got {}",
                args.len()
            ))
        }
    }
}

/// Accepts at least `count` arguments.
pub fn min(count: usize) -> impl Fn(&[OsString]) -> Result<(), String> + 'static {
    move |args| {
        if args.len() >= count {
            Ok(())
        } else {
            Err(format!(
                "expected at least {count} arguments, got {}",
                args.len()
            ))
        }
    }
}

/// Accepts at most `count` arguments.
pub fn max(count: usize) -> impl Fn(&[OsString]) -> Result<(), String> + 'static {
    move |args| {
        if args.len() <= count {
            Ok(())
        } else {
            Err(format!(
                "expected at most {count} arguments, got {}",
                args.len()
            ))
        }
    }
}

/// Accepts between `minimum` and `maximum` arguments, inclusive.
pub fn range(
    minimum: usize,
    maximum: usize,
) -> impl Fn(&[OsString]) -> Result<(), String> + 'static {
    move |args| {
        if (minimum..=maximum).contains(&args.len()) {
            Ok(())
        } else {
            Err(format!(
                "expected {minimum} to {maximum} arguments, got {}",
                args.len()
            ))
        }
    }
}

/// Accepts any number of arguments.
pub fn arbitrary() -> impl Fn(&[OsString]) -> Result<(), String> + 'static {
    |_| Ok(())
}

/// Accepts only arguments listed in `allowed`.
pub fn only_valid(allowed: Vec<String>) -> impl Fn(&[OsString]) -> Result<(), String> + 'static {
    move |args| {
        for arg in args {
            let value = arg.to_string_lossy();
            if !allowed.iter().any(|allowed| allowed == value.as_ref()) {
                return Err(format!(
                    "invalid argument '{value}', expected one of: {}",
                    allowed.join(", ")
                ));
            }
        }
        Ok(())
    }
}

/// Requires every value in `required` to appear among the arguments.
pub fn match_all(required: Vec<String>) -> impl Fn(&[OsString]) -> Result<(), String> + 'static {
    move |args| {
        for value in &required {
            if !args
                .iter()
                .any(|arg| arg.to_string_lossy() == value.as_str())
            {
                return Err(format!("missing argument '{value}'"));
            }
        }
        Ok(())
    }
}
