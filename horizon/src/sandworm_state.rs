#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SandwormState {
    Burrowed = 0,
    Breaching = 1,
    SurfacedAssault = 2,
    Submerging = 3,
}

impl SandwormState {
    pub fn is_subterranean(self) -> bool {
        matches!(self, Self::Burrowed | Self::Submerging)
    }

    pub fn is_surfaced(self) -> bool {
        matches!(self, Self::Breaching | Self::SurfacedAssault)
    }

    pub fn ordinal(self) -> i32 {
        self as i32
    }

    pub fn from_ordinal(ordinal: i32) -> Self {
        match ordinal {
            1 => Self::Breaching,
            2 => Self::SurfacedAssault,
            3 => Self::Submerging,
            _ => Self::Burrowed,
        }
    }
}
