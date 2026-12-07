#[derive(Copy, Clone, Default, PartialEq, Eq, Debug)]
pub enum Theme {
    #[default]
    Dark,
    Light,
}

impl Theme {
    #[allow(dead_code)]
    pub const ALL: [Theme; 2] = [Theme::Dark, Theme::Light];

    pub fn as_str(self) -> &'static str {
        match self {
            Theme::Dark => "dark",
            Theme::Light => "light",
        }
    }

    pub fn parse(input: &str) -> Option<Theme> {
        match normalize(input).as_str() {
            "dark" | "d" | "night" => Some(Theme::Dark),
            "light" | "l" | "day" => Some(Theme::Light),
            _ => None,
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum DevelopmentType {
    Backend,
    Frontend,
    Fullstack,
    DataScience,
    DevOps,
    Blockchain,
    MachineLearning,
    SystemsProgramming,
    GameDevelopment,
    Security,
}

impl DevelopmentType {
    #[allow(dead_code)]
    pub const ALL: [DevelopmentType; 10] = [
        DevelopmentType::Backend,
        DevelopmentType::Frontend,
        DevelopmentType::Fullstack,
        DevelopmentType::DataScience,
        DevelopmentType::DevOps,
        DevelopmentType::Blockchain,
        DevelopmentType::MachineLearning,
        DevelopmentType::SystemsProgramming,
        DevelopmentType::GameDevelopment,
        DevelopmentType::Security,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            DevelopmentType::Backend => "backend",
            DevelopmentType::Frontend => "frontend",
            DevelopmentType::Fullstack => "fullstack",
            DevelopmentType::DataScience => "data-science",
            DevelopmentType::DevOps => "devops",
            DevelopmentType::Blockchain => "blockchain",
            DevelopmentType::MachineLearning => "machine-learning",
            DevelopmentType::SystemsProgramming => "systems",
            DevelopmentType::GameDevelopment => "game-dev",
            DevelopmentType::Security => "security",
        }
    }

    pub fn parse(input: &str) -> Option<DevelopmentType> {
        match normalize(input).as_str() {
            "backend" | "back" => Some(DevelopmentType::Backend),
            "frontend" | "front" => Some(DevelopmentType::Frontend),
            "fullstack" | "full" => Some(DevelopmentType::Fullstack),
            "datascience" | "data" | "ds" => Some(DevelopmentType::DataScience),
            "devops" | "ops" => Some(DevelopmentType::DevOps),
            "blockchain" | "web3" => Some(DevelopmentType::Blockchain),
            "machinelearning" | "ml" | "ai" => Some(DevelopmentType::MachineLearning),
            "systems" | "systemsprogramming" | "rust" => Some(DevelopmentType::SystemsProgramming),
            "gamedev" | "gamedevelopment" | "game" => Some(DevelopmentType::GameDevelopment),
            "security" | "sec" => Some(DevelopmentType::Security),
            _ => None,
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum JargonLevel {
    Low,
    Medium,
    High,
    Extreme,
}

impl JargonLevel {
    #[allow(dead_code)]
    pub const ALL: [JargonLevel; 4] = [
        JargonLevel::Low,
        JargonLevel::Medium,
        JargonLevel::High,
        JargonLevel::Extreme,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            JargonLevel::Low => "low",
            JargonLevel::Medium => "medium",
            JargonLevel::High => "high",
            JargonLevel::Extreme => "extreme",
        }
    }

    pub fn parse(input: &str) -> Option<JargonLevel> {
        match normalize(input).as_str() {
            "low" | "l" => Some(JargonLevel::Low),
            "medium" | "med" | "m" => Some(JargonLevel::Medium),
            "high" | "h" => Some(JargonLevel::High),
            "extreme" | "x" => Some(JargonLevel::Extreme),
            _ => None,
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Complexity {
    Low,
    Medium,
    High,
    Extreme,
}

impl Complexity {
    #[allow(dead_code)]
    pub const ALL: [Complexity; 4] = [
        Complexity::Low,
        Complexity::Medium,
        Complexity::High,
        Complexity::Extreme,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Complexity::Low => "low",
            Complexity::Medium => "medium",
            Complexity::High => "high",
            Complexity::Extreme => "extreme",
        }
    }

    pub fn parse(input: &str) -> Option<Complexity> {
        match normalize(input).as_str() {
            "low" | "l" => Some(Complexity::Low),
            "medium" | "med" | "m" => Some(Complexity::Medium),
            "high" | "h" => Some(Complexity::High),
            "extreme" | "x" => Some(Complexity::Extreme),
            _ => None,
        }
    }
}

/// Playback speed stored as tenths (e.g. `10` = `1.0x`, range `0.2x..=5.0x`).
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Speed(u8);

impl Default for Speed {
    fn default() -> Self {
        Self(Self::DEFAULT_TENTHS)
    }
}

impl Speed {
    pub const MIN_TENTHS: u8 = 2;
    pub const MAX_TENTHS: u8 = 50;
    pub const DEFAULT_TENTHS: u8 = 10;

    pub fn from_tenths(tenths: u8) -> Self {
        Self(tenths.clamp(Self::MIN_TENTHS, Self::MAX_TENTHS))
    }

    #[allow(dead_code)]
    pub fn tenths(self) -> u8 {
        self.0
    }

    pub fn format(self) -> String {
        format!("{}.{}", self.0 / 10, self.0 % 10)
    }

    #[allow(dead_code)]
    pub fn step(self, delta_tenths: i8) -> Self {
        let next = (self.0 as i16 + delta_tenths as i16)
            .clamp(Self::MIN_TENTHS as i16, Self::MAX_TENTHS as i16) as u8;
        Self(next)
    }

    /// Parses a numeric speed (`0.2..=5.0`, optional trailing `x`) or legacy alias
    /// (`slow` = `0.5`, `normal` = `1.0`, `fast` = `2.0`, `turbo` = `4.0`).
    /// Rejects non-finite or out-of-range numeric inputs with `None`.
    pub fn parse(input: &str) -> Option<Speed> {
        let trimmed = input.trim();
        match normalize(trimmed).as_str() {
            "slow" | "s" => return Some(Self(5)),
            "normal" | "norm" | "n" => return Some(Self(10)),
            "fast" | "f" => return Some(Self(20)),
            "turbo" | "t" => return Some(Self(40)),
            _ => {}
        }
        let num_str = trimmed
            .strip_suffix('x')
            .or_else(|| trimmed.strip_suffix('X'))
            .unwrap_or(trimmed)
            .trim();
        let val = num_str.parse::<f32>().ok()?;
        if !val.is_finite() || !(0.2..=5.0).contains(&val) {
            return None;
        }
        let tenths = (val * 10.0).round() as u8;
        Some(Self::from_tenths(tenths))
    }

    /// Delay multiplier applied to base delays (`1.0 / speed`).
    pub fn delay_factor(self) -> f32 {
        10.0 / self.0 as f32
    }
}

fn normalize(input: &str) -> String {
    input
        .trim()
        .to_ascii_lowercase()
        .chars()
        .filter(|c| *c != '-' && *c != '_' && *c != ' ')
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speed_parse_numeric_and_aliases() {
        assert_eq!(Speed::parse("0.2"), Some(Speed::from_tenths(2)));
        assert_eq!(Speed::parse("1.0"), Some(Speed::default()));
        assert_eq!(Speed::parse("1.5x"), Some(Speed::from_tenths(15)));
        assert_eq!(Speed::parse("5.0X"), Some(Speed::from_tenths(50)));
        assert_eq!(Speed::parse("slow"), Some(Speed::from_tenths(5)));
        assert_eq!(Speed::parse("normal"), Some(Speed::from_tenths(10)));
        assert_eq!(Speed::parse("fast"), Some(Speed::from_tenths(20)));
        assert_eq!(Speed::parse("turbo"), Some(Speed::from_tenths(40)));
    }

    #[test]
    fn speed_parse_rejects_out_of_range_and_non_finite() {
        assert_eq!(Speed::parse("0.0"), None);
        assert_eq!(Speed::parse("0.1"), None);
        assert_eq!(Speed::parse("5.1"), None);
        assert_eq!(Speed::parse("-1.0"), None);
        assert_eq!(Speed::parse("NaN"), None);
        assert_eq!(Speed::parse("inf"), None);
        assert_eq!(Speed::parse("abc"), None);
    }

    #[test]
    fn speed_step_format_and_delay_factor() {
        assert_eq!(Speed::default().format(), "1.0");
        assert_eq!(Speed::from_tenths(2).step(-1), Speed::from_tenths(2));
        assert_eq!(Speed::from_tenths(50).step(5), Speed::from_tenths(50));
        assert_eq!(Speed::default().step(3).format(), "1.3");
        assert!(Speed::from_tenths(5).delay_factor() > Speed::default().delay_factor());
        assert!(Speed::default().delay_factor() > Speed::from_tenths(20).delay_factor());
    }
}
