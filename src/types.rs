use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum RuleId {
    MinFontSize,
    ThinFontWeight,
    TypeScale,
    Contrast,
    TouchTarget,
    IconButtonLabel,
    HardcodedColor,
    TextScalingDisabled,
}

impl RuleId {
    pub const ALL: [RuleId; 8] = [
        RuleId::MinFontSize,
        RuleId::ThinFontWeight,
        RuleId::TypeScale,
        RuleId::Contrast,
        RuleId::TouchTarget,
        RuleId::IconButtonLabel,
        RuleId::HardcodedColor,
        RuleId::TextScalingDisabled,
    ];

    pub fn id(self) -> &'static str {
        match self {
            RuleId::MinFontSize => "min-font-size",
            RuleId::ThinFontWeight => "thin-font-weight",
            RuleId::TypeScale => "type-scale",
            RuleId::Contrast => "contrast",
            RuleId::TouchTarget => "touch-target",
            RuleId::IconButtonLabel => "icon-button-label",
            RuleId::HardcodedColor => "hardcoded-color",
            RuleId::TextScalingDisabled => "text-scaling-disabled",
        }
    }

    pub fn from_id(id: &str) -> Option<RuleId> {
        Self::ALL.into_iter().find(|r| r.id() == id)
    }

    pub fn source(self) -> &'static str {
        match self {
            RuleId::MinFontSize | RuleId::ThinFontWeight => {
                "https://developer.apple.com/design/human-interface-guidelines/typography#Ensuring-legibility"
            }
            RuleId::TypeScale => "https://developer.apple.com/design/human-interface-guidelines/typography#Specifications",
            RuleId::Contrast => "https://developer.apple.com/design/human-interface-guidelines/accessibility#Vision",
            RuleId::TouchTarget => "https://developer.apple.com/design/human-interface-guidelines/accessibility#Mobility",
            RuleId::IconButtonLabel => "https://developer.apple.com/design/human-interface-guidelines/voiceover#Descriptions",
            RuleId::HardcodedColor => "https://developer.apple.com/design/human-interface-guidelines/color#System-colors",
            RuleId::TextScalingDisabled => {
                "https://developer.apple.com/design/human-interface-guidelines/typography#Supporting-Dynamic-Type"
            }
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Finding {
    pub rule: RuleId,
    pub severity: Severity,
    pub file: String,
    pub line: usize,
    pub message: String,
    pub actual: String,
    pub expected: String,
    pub source: &'static str,
}

#[derive(Clone, Debug)]
pub struct Located<T> {
    pub value: T,
    pub line: usize,
}

#[derive(Clone, Debug)]
pub struct Scaling {
    pub actual: String,
    pub severity: Severity,
}

/// What one style rule or UI element says about itself, in the same terms for every language.
/// Sizes are pt = px = dp.
#[derive(Clone, Debug, Default)]
pub struct Subject {
    pub font_size: Option<Located<f64>>,
    pub font_weight: Option<Located<f64>>,
    pub color: Option<Located<String>>,
    pub background: Option<Located<String>>,
    pub width: Option<Located<f64>>,
    pub height: Option<Located<f64>>,
    pub min_width: Option<Located<f64>>,
    pub min_height: Option<Located<f64>>,
    pub interactive: bool,
    pub unlabeled_icon_button: Option<Located<String>>,
    pub raw_colors: Vec<Located<String>>,
    pub scaling: Vec<Located<Scaling>>,
}

#[derive(Debug, Serialize)]
pub struct Skipped {
    pub file: String,
    pub reason: String,
}

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub files_checked: usize,
    pub findings: Vec<Finding>,
    pub skipped: Vec<Skipped>,
}
