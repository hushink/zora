/// A heading group for subcommands or flags in help output.
#[derive(Debug, Clone)]
pub struct Group {
    pub(crate) id: String,
    pub(crate) heading: String,
    pub(crate) order: u32,
}

impl Group {
    /// Creates a group with the given identifier and heading.
    pub fn new(id: impl Into<String>, heading: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            heading: heading.into(),
            order: 0,
        }
    }

    /// Sets the display order of the group.
    pub fn order(mut self, order: u32) -> Self {
        self.order = order;
        self
    }
}
