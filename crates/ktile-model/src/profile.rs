use crate::{ProfileId, RuleSet};

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ProfilePreferences {
    pub default_layout: Option<String>,
    pub inner_gap: Option<u32>,
    pub outer_gap: Option<u32>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    pub id: ProfileId,
    pub name: String,
    pub enabled: bool,
    pub preferences: ProfilePreferences,
    pub rules: RuleSet,
}
