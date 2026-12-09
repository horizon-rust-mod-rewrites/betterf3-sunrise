//! Styled multi-segment debug lines for BetterF3 HUD rendering.

/// One colored text span within a debug line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StyledSegment {
    pub text: String,
    /// `0xRRGGBB` foreground color.
    pub rgb: u32,
}

impl StyledSegment {
    pub fn new(text: impl Into<String>, rgb: u32) -> Self {
        Self {
            text: text.into(),
            rgb: rgb & 0x00FF_FFFF,
        }
    }
}

/// A single horizontal line in the BetterF3 overlay, made of one or more colored segments.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StyledLine {
    pub segments: Vec<StyledSegment>,
}

impl StyledLine {
    /// An empty spacer line (draws no background bar).
    pub fn blank() -> Self {
        Self {
            segments: Vec::new(),
        }
    }

    /// Standard BetterF3 `Label: Value` line with distinct name and value colors.
    pub fn kv(label: &str, name_rgb: u32, value: impl Into<String>, value_rgb: u32) -> Self {
        Self {
            segments: vec![
                StyledSegment::new(format!("{label}: "), name_rgb),
                StyledSegment::new(value, value_rgb),
            ],
        }
    }

    /// Standard BetterF3 `Label: ` prefix followed by custom colored segments.
    pub fn labeled(label: &str, name_rgb: u32, values: Vec<StyledSegment>) -> Self {
        let mut segments = Vec::with_capacity(values.len() + 1);
        segments.push(StyledSegment::new(format!("{label}: "), name_rgb));
        segments.extend(values);
        Self { segments }
    }

    /// Whether this line has no visible characters.
    pub fn is_empty(&self) -> bool {
        self.segments.iter().all(|s| s.text.is_empty())
    }

    /// Flatten all segments into plain text (useful for width measurement and tests).
    pub fn to_plain_string(&self) -> String {
        let mut out = String::new();
        for seg in &self.segments {
            out.push_str(&seg.text);
        }
        out
    }
}
