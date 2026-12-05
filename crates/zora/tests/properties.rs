use std::ffi::OsString;

use proptest::prelude::*;
use zora::{Command, Flag, Invocation, Parsed, Positional, ValueParser};

fn runnable() -> Command {
    Command::new("app").action(|_| Ok(()))
}

fn expect_run(parsed: Parsed) -> Invocation {
    match parsed {
        Parsed::Run(invocation) => invocation,
        other => panic!("expected a runnable invocation, got {other:?}"),
    }
}

proptest! {
    #[test]
    fn boolean_flags_reflect_presence(presence in prop::collection::vec(any::<bool>(), 3)) {
        let names = ["a", "b", "c"];
        let command = runnable()
            .flag(Flag::new("a", ValueParser::bool()))
            .flag(Flag::new("b", ValueParser::bool()))
            .flag(Flag::new("c", ValueParser::bool()));

        let mut args = vec![OsString::from("app")];
        for (index, present) in presence.iter().enumerate() {
            if *present {
                args.push(OsString::from(format!("--{}", names[index])));
            }
        }

        let invocation = expect_run(command.try_parse_from(args).unwrap());
        for (index, present) in presence.iter().enumerate() {
            prop_assert_eq!(invocation.matches().get_flag(names[index]), *present);
        }
    }

    #[test]
    fn short_clusters_set_every_present_flag(presence in prop::collection::vec(any::<bool>(), 3)) {
        let names = ["a", "b", "c"];
        let command = runnable()
            .flag(Flag::new("a", ValueParser::bool()).short('a'))
            .flag(Flag::new("b", ValueParser::bool()).short('b'))
            .flag(Flag::new("c", ValueParser::bool()).short('c'));

        let mut cluster = String::from("-");
        for (index, present) in presence.iter().enumerate() {
            if *present {
                cluster.push(names[index].chars().next().unwrap());
            }
        }
        prop_assume!(cluster != "-");

        let invocation = expect_run(
            command
                .try_parse_from([OsString::from("app"), OsString::from(cluster)])
                .unwrap(),
        );
        for (index, present) in presence.iter().enumerate() {
            prop_assert_eq!(invocation.matches().get_flag(names[index]), *present);
        }
    }

    #[test]
    fn terminator_moves_every_token_to_positionals(
        tokens in prop::collection::vec(any::<String>(), 0..5)
    ) {
        let command = runnable().positional(Positional::new("args").num_args(0..));

        let mut args = vec![OsString::from("app"), OsString::from("--")];
        args.extend(tokens.iter().map(OsString::from));

        let invocation = expect_run(command.try_parse_from(args).unwrap());

        prop_assert_eq!(invocation.matches().args_len_at_dash(), Some(0));
        let values: Vec<OsString> = invocation
            .matches()
            .get_positional_many("args")
            .to_vec();
        let expected: Vec<OsString> = tokens.into_iter().map(OsString::from).collect();
        prop_assert_eq!(values, expected);
    }

    #[test]
    fn arbitrary_tokens_never_panic(
        tokens in prop::collection::vec(any::<String>(), 0..8)
    ) {
        let command = Command::new("app")
            .allow_unknown_flags()
            .flag(Flag::new("verbose", ValueParser::bool()).short('v'))
            .flag(
                Flag::new("color", ValueParser::string())
                    .default_missing_value("auto"),
            )
            .subcommand(Command::new("serve").action(|_| Ok(())))
            .positional(Positional::new("args").num_args(0..))
            .action(|_| Ok(()));

        let mut args = vec![OsString::from("app")];
        args.extend(tokens.into_iter().map(OsString::from));
        drop(command.try_parse_from(args));
    }
}
