/// NTFS default; the real cluster size is not queried.
const CLUSTER_BYTES: u64 = 4096;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SizeBasis {
    #[default]
    Apparent,
    Allocated,
}

impl SizeBasis {
    pub fn next(self) -> Self {
        match self {
            Self::Apparent => Self::Allocated,
            Self::Allocated => Self::Apparent,
        }
    }

    pub fn measure(self, size: u64) -> u64 {
        match self {
            Self::Apparent => size,
            Self::Allocated => size.div_ceil(CLUSTER_BYTES) * CLUSTER_BYTES,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Apparent => "apparent",
            Self::Allocated => "block",
        }
    }
}
