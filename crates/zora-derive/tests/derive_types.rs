use std::net::{IpAddr, Ipv6Addr, SocketAddr};
use std::num::NonZeroU32;
use std::time::Duration;

use zora::Parsed;
use zora_derive::ZoraParser;

#[derive(ZoraParser)]
#[allow(dead_code)]
#[zora(name = "app", action = "noop")]
struct App {
    timeout: Duration,
    addr: IpAddr,
    socket: SocketAddr,
    jobs: NonZeroU32,
}

fn noop(_: &zora::Ctx<'_>) -> zora::Result<()> {
    Ok(())
}

#[test]
fn derives_extra_value_parsers() {
    let command = App::command();

    let Parsed::Run(invocation) = command
        .try_parse_from([
            "app",
            "--timeout",
            "250ms",
            "--addr",
            "::1",
            "--socket",
            "127.0.0.1:8080",
            "--jobs",
            "4",
        ])
        .unwrap()
    else {
        panic!("expected a runnable invocation");
    };

    assert_eq!(
        invocation.matches().get_one::<Duration>("timeout"),
        Some(&Duration::from_millis(250))
    );
    assert_eq!(
        invocation.matches().get_one::<IpAddr>("addr"),
        Some(&IpAddr::V6(Ipv6Addr::LOCALHOST))
    );
    assert_eq!(
        invocation.matches().get_one::<SocketAddr>("socket"),
        Some(&"127.0.0.1:8080".parse().unwrap())
    );
    assert_eq!(
        invocation.matches().get_one::<NonZeroU32>("jobs"),
        NonZeroU32::new(4).as_ref()
    );
}
