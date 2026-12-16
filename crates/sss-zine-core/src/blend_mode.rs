/// How the colors of an object are put together with the colors under it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlendMode {
    /// The object covers what is under it.
    Normal,
    /// The colors are multiplied, which makes them darker.
    Multiply,
    /// The inverted colors are multiplied and inverted again, which makes them lighter.
    Screen,
}

impl BlendMode {
    /// Every blend mode, in the order of the blend mode menu.
    pub const ALL: [Self; 3] = [Self::Normal, Self::Multiply, Self::Screen];

    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Multiply => "multiply",
            Self::Screen => "screen",
        }
    }

    pub(crate) fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|blend| blend.name() == name)
    }
}
