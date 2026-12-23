#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    Touch,
    Desktop,
}

pub struct Limits {
    pub text_min: f64,
    pub text_scale: &'static [f64],
    pub control_min: f64,
    pub control_default: f64,
}

impl Profile {
    pub fn from_name(name: &str) -> Option<Profile> {
        match name {
            "touch" => Some(Profile::Touch),
            "desktop" => Some(Profile::Desktop),
            _ => None,
        }
    }

    pub fn limits(self) -> Limits {
        match self {
            Profile::Touch => Limits {
                text_min: 11.0,
                text_scale: &[11.0, 12.0, 13.0, 15.0, 16.0, 17.0, 20.0, 22.0, 28.0, 34.0],
                control_min: 28.0,
                control_default: 44.0,
            },
            Profile::Desktop => Limits {
                text_min: 10.0,
                text_scale: &[10.0, 11.0, 12.0, 13.0, 15.0, 17.0, 22.0, 26.0],
                control_min: 20.0,
                control_default: 28.0,
            },
        }
    }
}
