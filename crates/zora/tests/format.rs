#![cfg(feature = "color")]

use zora::{ColorChoice, Command};

fn render(command: &Command) -> String {
    let mut output = Vec::new();
    command.render_help_to(&mut output).unwrap();
    String::from_utf8(output).unwrap()
}

#[test]
fn always_emits_ansi_styles() {
    let command = Command::new("app")
        .color_choice(ColorChoice::Always)
        .action(|_| Ok(()));

    let text = render(&command);

    assert!(text.contains("\u{1b}[1mUsage:"), "{text:?}");
    assert!(text.contains("\u{1b}[0m"), "{text:?}");
}

#[test]
fn never_emits_plain_text() {
    let command = Command::new("app")
        .color_choice(ColorChoice::Never)
        .action(|_| Ok(()));

    let text = render(&command);

    assert!(!text.contains("\u{1b}["), "{text:?}");
}

#[test]
fn aligns_wide_characters_by_display_width() {
    let command = Command::new("app")
        .disable_help_command()
        .disable_completion_command()
        .subcommand(Command::new("服务").about("Wide").action(|_| Ok(())))
        .subcommand(Command::new("a").about("Narrow").action(|_| Ok(())));

    let text = render(&command);

    assert!(text.contains("  服务  Wide"), "{text}");
    assert!(text.contains("  a     Narrow"), "{text}");
}

#[test]
fn wraps_long_descriptions_without_spaces() {
    let command = Command::new("app")
        .term_width(20)
        .color_choice(ColorChoice::Never)
        .disable_help_command()
        .disable_completion_command()
        .subcommand(
            Command::new("serve")
                .about("这是一个很长的中文描述需要在终端宽度内自动折行显示")
                .action(|_| Ok(())),
        );

    let text = render(&command);

    let expected = format!("  serve  这是一个很\n{}{}", " ".repeat(9), "长的中文描");
    assert!(text.contains(&expected), "{text}");

    for line in text.lines().filter(|line| !line.is_ascii()) {
        let width: usize = line
            .chars()
            .map(|character| if character.is_ascii() { 1 } else { 2 })
            .sum();
        assert!(width <= 20, "line exceeds width: {line:?} ({width})");
    }
}

#[test]
fn wraps_long_descriptions_at_term_width() {
    let command = Command::new("app")
        .term_width(40)
        .disable_help_command()
        .disable_completion_command()
        .subcommand(
            Command::new("serve")
                .about("Start the server with a very long description that must wrap")
                .action(|_| Ok(())),
        );

    let text = render(&command);

    assert!(
        text.contains(
            "  serve  Start the server with a very\n         long description that must wrap"
        ),
        "{text}"
    );
}
