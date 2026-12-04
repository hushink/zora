use crate::Matches;

/// The execution context passed to command handlers.
pub struct Ctx<'a> {
    /// The command path from the root command to the executing command.
    pub path: &'a [String],
    /// The parsed command-line values for the executing command.
    pub matches: &'a Matches,
}
