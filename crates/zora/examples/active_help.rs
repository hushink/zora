use zora::{Candidate, Command, CompletionResult, Directive, Flag, ValueParser};

fn main() -> zora::ExitCode {
    Command::new("app")
        .about("Completion active help")
        .subcommand(
            Command::new("deploy")
                .about("Deploy an environment")
                .flag(
                    Flag::new("profile", ValueParser::string())
                        .help("Deployment profile")
                        .complete_values(|ctx| {
                            let candidates = ["dev", "staging", "prod"]
                                .into_iter()
                                .filter(|profile| profile.starts_with(ctx.partial()))
                                .map(Candidate::new)
                                .collect();
                            CompletionResult::new(candidates, Directive::Default)
                                .with_active_help("Choose a deployment profile")
                        }),
                )
                .action(|ctx| {
                    let profile = ctx
                        .matches
                        .get_one::<String>("profile")
                        .cloned()
                        .unwrap_or_else(|| "dev".to_owned());
                    println!("deploying {profile}");
                    Ok(())
                }),
        )
        .run()
}
