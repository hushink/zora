use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::num::{NonZeroI32, NonZeroU32};
use std::time::Duration;

use zora::{Command, Flag, Parsed, ValueParser};

fn parsed(command: &Command, args: &[&str]) -> zora::Invocation {
    match command.try_parse_from(args.iter().copied()).unwrap() {
        Parsed::Run(invocation) => invocation,
        other => panic!("expected a runnable invocation, got {other:?}"),
    }
}

#[test]
fn parses_durations() {
    let command = Command::new("app")
        .flag(Flag::new("timeout", ValueParser::duration()))
        .flag(Flag::new("delay", ValueParser::duration()))
        .action(|_| Ok(()));

    let invocation = parsed(&command, &["app", "--timeout", "1h30m", "--delay", "500ms"]);

    assert_eq!(
        invocation.matches().get_one::<Duration>("timeout"),
        Some(&Duration::from_secs(5400))
    );
    assert_eq!(
        invocation.matches().get_one::<Duration>("delay"),
        Some(&Duration::from_millis(500))
    );
}

#[test]
fn rejects_invalid_durations() {
    let command = Command::new("app")
        .flag(Flag::new("timeout", ValueParser::duration()))
        .action(|_| Ok(()));

    let error = command
        .try_parse_from(["app", "--timeout", "5"])
        .unwrap_err();

    assert!(error.to_string().contains("duration"), "{error}");
}

#[test]
fn parses_ip_and_socket_addresses() {
    let command = Command::new("app")
        .flag(Flag::new("addr", ValueParser::ip_addr()))
        .flag(Flag::new("v4", ValueParser::ipv4_addr()))
        .flag(Flag::new("v6", ValueParser::ipv6_addr()))
        .flag(Flag::new("socket", ValueParser::socket_addr()))
        .action(|_| Ok(()));

    let invocation = parsed(
        &command,
        &[
            "app",
            "--addr",
            "::1",
            "--v4",
            "127.0.0.1",
            "--v6",
            "::1",
            "--socket",
            "127.0.0.1:8080",
        ],
    );

    assert_eq!(
        invocation.matches().get_one::<IpAddr>("addr"),
        Some(&IpAddr::V6(Ipv6Addr::LOCALHOST))
    );
    assert_eq!(
        invocation.matches().get_one::<Ipv4Addr>("v4"),
        Some(&Ipv4Addr::LOCALHOST)
    );
    assert_eq!(
        invocation.matches().get_one::<Ipv6Addr>("v6"),
        Some(&Ipv6Addr::LOCALHOST)
    );
    assert_eq!(
        invocation.matches().get_one::<SocketAddr>("socket"),
        Some(&"127.0.0.1:8080".parse().unwrap())
    );
}

#[test]
fn parses_nonzero_values() {
    let command = Command::new("app")
        .flag(Flag::new("jobs", ValueParser::nonzero_u32()))
        .flag(Flag::new("offset", ValueParser::nonzero_i32()))
        .action(|_| Ok(()));

    let invocation = parsed(&command, &["app", "--jobs", "4", "--offset", "-2"]);

    assert_eq!(
        invocation.matches().get_one::<NonZeroU32>("jobs"),
        NonZeroU32::new(4).as_ref()
    );
    assert_eq!(
        invocation.matches().get_one::<NonZeroI32>("offset"),
        NonZeroI32::new(-2).as_ref()
    );
}

#[test]
fn rejects_zero_for_nonzero_values() {
    let command = Command::new("app")
        .flag(Flag::new("jobs", ValueParser::nonzero_u32()))
        .action(|_| Ok(()));

    let error = command.try_parse_from(["app", "--jobs", "0"]).unwrap_err();

    assert!(error.to_string().contains("zero"), "{error}");
}
